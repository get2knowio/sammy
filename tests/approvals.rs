//! Approvals (scenario-matrix.md §5). Policy `example` asks about every read. A call runs on its
//! own thread; the test learns that it is waiting from the registry, never from a delay, and
//! moves the clock itself.

mod harness;
mod support;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Instant;

use harness::clock::{ManualClock, START_MS};
use harness::owner::{Waiting, attached, await_pending, key, start, tell};
use harness::{
    HostWith, PATIENCE, Rig, ScriptedRead, Sink, WAIT_MS, call, call_with, default_read, engine,
    five, ids, json, line, meta, protocol_error, read, read_of, request, rig, rig_of, search,
    send_as, store, structured, tool_error,
};
use sammy::approvals::{ApprovalId, Closed, Registry, Shown};
use sammy::audit::{AnyWriter, AuditLog};
use sammy::control::VERIFIED;
use sammy::service::{Host, Present, Service, Setup};
use sammy_core::{
    Call, ClaimedMetadata, Decision, HostState, MailError, MailProvider, OsPermission,
    ProviderSupport, RawValue,
};
use sammy_mail_memory::MemoryProvider;
use serde_json::{Value, json as value};

/// A rig under `policy` with an interface attached directly to its registry.
fn watched(policy: &str) -> Rig<MemoryProvider> {
    let rig = rig(policy);
    assert!(rig.service.owner_port().attach());
    rig
}

fn ask<P: MailProvider + Send + Sync + 'static>(rig: &Rig<P>, tag: u64, line: &str) -> Waiting {
    start(&rig.service, tag, line)
}

/// Starts `DR` and waits until it is the only one waiting.
fn one_waiting<P: MailProvider + Send + Sync + 'static>(rig: &Rig<P>) -> (Waiting, ApprovalId) {
    let waiting = ask(rig, 1, &default_read("1"));
    let id = await_pending(&rig.service, 1)[0].0;
    (waiting, id)
}

/// Waits until the provider has been asked for `count` reads.
fn await_reads<P: MailProvider>(rig: &Rig<P>, count: u64) {
    let started = Instant::now();
    let mut seen = 0;
    while rig.spy().reads() < count {
        assert!(started.elapsed() < PATIENCE, "{} reads", rig.spy().reads());
        seen = rig.service.owner_port().changes(seen);
    }
}

fn served_read(reply: &Value) {
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    assert_eq!(structured(reply)["message"]["id"], "p-receipt-06");
}

fn denied(reply: &Value) {
    assert_eq!(tool_error(reply), value!({ "code": "denied" }), "{reply}");
}

#[test]
fn q01_and_q02_an_approval_permits_one_read() {
    let rig = watched("example");
    let (waiting, id) = one_waiting(&rig);
    assert_eq!(rig.spy().reads(), 0);
    assert!(rig.service.owner_port().approve(id));
    served_read(&waiting.json());
    assert!(rig.service.owner_port().pending().is_empty());
    assert_eq!((rig.spy().reads(), rig.spy().previews()), (1, 1));

    // Q02: the same request again asks again, and the approval is not there for it.
    let again = ask(&rig, 1, &default_read("1"));
    let next = await_pending(&rig.service, 1)[0].0;
    assert_ne!(next, id);
    assert!(!rig.service.owner_port().approve(id));
    rig.clock.advance(WAIT_MS);
    denied(&again.json());
    assert_eq!(rig.spy().reads(), 1);
}

#[test]
fn q03_what_the_owner_is_given() {
    let rig = rig("example");
    let mut session = attached(&rig.service, "example");
    let waiting = ask(
        &rig,
        2,
        &call_with(
            "3",
            "mail.read",
            harness::READ_ARGUMENTS,
            &meta(Some(("owner", "9.9"))),
        ),
    );
    await_pending(&rig.service, 1);
    let lines = tell(&mut session, "list");
    assert_eq!(
        lines[0],
        value!({ "pending": {
            "id": "a-1",
            "operation": "mail.read",
            "caller": "local-2",
            "verified": VERIFIED,
            "claimed_name": "owner",
            "claimed_version": "9.9",
            "device": "test-device",
            "alias": "personal-inbox",
            "account": "personal",
            "mailbox": "INBOX",
            "rule": "read-asks-each-time",
            "revision": 1,
            "message_id": "p-receipt-06",
            "sender_name": "Fixture Books",
            "sender_address": "orders@books.example",
            "subject": "Your RECEIPT from Fixture Books",
            "received_at": "2026-11-15T16:45:10Z",
            "search_text": null,
            "limit": null,
            "scope_kind": null,
            "scope_marker": null,
            "scope_count": null,
        } })
    );
    assert_eq!(rig.spy().reads(), 0);
    drop(session);
    denied(&waiting.json());
}

#[test]
fn q04_two_waiting_one_approved() {
    let rig = watched("example");
    let first = ask(&rig, 1, &default_read("1"));
    let first_id = await_pending(&rig.service, 1)[0].0;
    let second = ask(&rig, 2, &default_read("2"));
    let second_id = await_pending(&rig.service, 2)[1].0;
    let port = rig.service.owner_port();
    assert!(port.approve(first_id));
    served_read(&first.json());
    assert!(second.still_waiting());
    assert!(port.deny(second_id));
    denied(&second.json());
    assert_eq!(rig.spy().reads(), 1);
}

/// Q04, many times over identical requests: the approval serves the call it names, whichever
/// waiting call wakes first.
#[test]
fn q04_an_approval_is_for_the_call_it_names() {
    for round in 0..50 {
        let rig = watched("example");
        let mut calls: Vec<Waiting> = Vec::new();
        for tag in 1..=8 {
            calls.push(ask(&rig, tag, &default_read("4")));
            await_pending(&rig.service, calls.len());
        }
        let named = round % calls.len();
        let port = rig.service.owner_port();
        assert!(port.approve(port.pending()[named].0));
        served_read(&calls.remove(named).json());
        assert!(calls.iter().all(Waiting::still_waiting));
        port.detach();
        for call in &calls {
            denied(&call.json());
        }
        assert_eq!(rig.spy().reads(), 1);
    }
}

#[test]
fn q05_many_answers_to_one_request() {
    for _ in 0..100 {
        let rig = watched("example");
        let (waiting, id) = one_waiting(&rig);
        let barrier = Barrier::new(16);
        let port = rig.service.owner_port();
        let applied = thread::scope(|scope| {
            let threads: Vec<_> = (0..16)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        port.approve(id)
                    })
                })
                .collect();
            threads
                .into_iter()
                .filter_map(|t| t.join().ok())
                .filter(|applied| *applied)
                .count()
        });
        assert_eq!(applied, 1);
        served_read(&waiting.json());
        assert_eq!(rig.spy().reads(), 1);
        assert_eq!(rig.audit.of("approval_answered").len(), 1);
    }
}

#[test]
fn q06_fewer_approvals_than_calls() {
    let rig = watched("example");
    let calls: Vec<Waiting> = (1..=8)
        .map(|tag| ask(&rig, tag, &default_read("6")))
        .collect();
    let waiting = await_pending(&rig.service, 8);
    let port = rig.service.owner_port();
    for (id, _) in &waiting[2..5] {
        assert!(port.approve(*id));
    }
    // The approved calls read before the clock moves, or their grants would expire.
    await_reads(&rig, 3);
    rig.clock.advance(WAIT_MS);
    let replies: Vec<Value> = calls.iter().map(Waiting::json).collect();
    let served = replies
        .iter()
        .filter(|reply| reply["result"]["isError"] == false)
        .count();
    assert_eq!(served, 3);
    for reply in replies.iter().filter(|r| r["result"]["isError"] == true) {
        denied(reply);
    }
    assert_eq!(rig.spy().reads(), 3);
}

#[test]
fn q07_allowed_outright_asks_nobody() {
    let rig = watched("read-allow");
    served_read(&json(&send_as(&rig.service, 1, &default_read("7"))));
    assert!(rig.service.owner_port().events().is_empty());
    assert_eq!((rig.spy().reads(), rig.spy().previews()), (1, 0));
}

#[test]
fn q08_an_asked_search() {
    let rig = watched("ask-work");
    let waiting = ask(
        &rig,
        1,
        &search("8", &harness::arguments("work-inbox", "5")),
    );
    let (id, shown) = await_pending(&rig.service, 1).remove(0);
    assert!(shown.message.is_none());
    assert_eq!(shown.search, Some(("receipt".to_owned(), 5)));
    assert!(rig.service.owner_port().approve(id));
    let reply = waiting.json();
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    assert!(!ids(&reply).is_empty());
    assert_eq!((rig.spy().calls(), rig.spy().reads()), (1, 0));
}

fn dr14() -> String {
    default_read("14")
}

fn owner_denies() -> String {
    let rig = watched("example");
    let waiting = ask(&rig, 1, &dr14());
    let id = await_pending(&rig.service, 1)[0].0;
    assert!(rig.service.owner_port().deny(id));
    let reply = waiting.reply();
    denied(&support::json(&reply));
    assert_eq!(rig.spy().reads(), 0);
    reply
}

fn nobody_answers() -> String {
    let rig = watched("example");
    let waiting = ask(&rig, 1, &dr14());
    let id = await_pending(&rig.service, 1)[0].0;
    rig.clock.advance(WAIT_MS - 1);
    assert_eq!(rig.service.owner_port().pending().len(), 1);
    assert!(waiting.still_waiting());
    rig.clock.advance(1);
    let reply = waiting.reply();
    denied(&support::json(&reply));
    assert!(!rig.service.owner_port().approve(id));
    assert_eq!(rig.spy().reads(), 0);
    assert_eq!(rig.audit.of("call")[0]["reason"], "approval_timeout");
    reply
}

fn no_interface() -> String {
    let rig = rig("example");
    let reply = line(&send_as(&rig.service, 1, &dr14())).to_owned();
    denied(&support::json(&reply));
    assert_eq!((rig.spy().reads(), rig.spy().previews()), (0, 0));
    assert_eq!(rig.audit.of("call")[0]["reason"], "approval_unavailable");
    reply
}

fn interface_leaves() -> String {
    let rig = watched("example");
    let waiting = ask(&rig, 1, &dr14());
    await_pending(&rig.service, 1);
    rig.service.owner_port().detach();
    let reply = waiting.reply();
    denied(&support::json(&reply));
    assert_eq!(rig.spy().reads(), 0);
    reply
}

fn grant_expires() -> String {
    // A wait long enough that the stepping clock cannot end it first.
    let rig = Rig::new(
        engine("example"),
        MemoryProvider::new(store()),
        HostWith::ready(),
        Sink::default(),
        u64::MAX / 2,
    );
    assert!(rig.service.owner_port().attach());
    let waiting = ask(&rig, 1, &dr14());
    let id = await_pending(&rig.service, 1)[0].0;
    rig.clock.arm(30_000);
    assert!(rig.service.owner_port().approve(id));
    let reply = waiting.reply();
    denied(&support::json(&reply));
    assert_eq!(rig.spy().reads(), 0);
    assert_eq!(rig.audit.of("call")[0]["reason"], "grant_expired");
    reply
}

#[test]
fn q09_a_denial_reads_nothing() {
    owner_denies();
}

#[test]
fn q10_a_timeout_reads_nothing() {
    nobody_answers();
}

#[test]
fn q11_no_interface() {
    no_interface();
}

#[test]
fn q12_the_interface_leaves() {
    interface_leaves();
}

#[test]
fn q13_the_grant_expires() {
    grant_expires();
}

#[test]
fn q14_one_denial() {
    let rig = rig("read-allow");
    let outside = line(&send_as(
        &rig.service,
        1,
        &read("14", &read_of("work-inbox", "w-receipt-01")),
    ))
    .to_owned();
    assert_eq!(support::json(&outside)["id"], 14);
    for reply in [
        owner_denies(),
        nobody_answers(),
        no_interface(),
        interface_leaves(),
        grant_expires(),
    ] {
        assert_eq!(reply, outside);
    }
}

#[test]
fn q15_an_unknown_message_asks_nobody() {
    let rig = watched("example");
    let reply = json(&send_as(
        &rig.service,
        1,
        &read("15", &read_of("personal-inbox", "w-receipt-01")),
    ));
    assert_eq!(tool_error(&reply), value!({ "code": "unknown_message" }));
    assert!(rig.service.owner_port().events().is_empty());
    assert_eq!((rig.spy().reads(), rig.spy().previews()), (0, 1));
}

#[test]
fn q16_a_failed_preview_asks_nobody() {
    let rig = rig_of(
        "example",
        ScriptedRead {
            preview: Some(MailError::Unavailable),
            read: Err(MailError::Unavailable),
        },
    );
    assert!(rig.service.owner_port().attach());
    let reply = json(&send_as(&rig.service, 1, &default_read("16")));
    assert_eq!(tool_error(&reply), value!({ "code": "unavailable" }));
    assert!(rig.service.owner_port().events().is_empty());
    assert_eq!(rig.spy().reads(), 0);
}

#[test]
fn q17_answers_to_nothing() {
    let rig = watched("example");
    let port = rig.service.owner_port();
    let never = ApprovalId::parse("a-999").expect("an identifier");
    assert!(!port.approve(never) && !port.deny(never));
    // One answered.
    let (waiting, answered) = one_waiting(&rig);
    assert!(port.deny(answered));
    waiting.reply();
    // One timed out.
    let (waiting, late) = one_waiting(&rig);
    rig.clock.advance(WAIT_MS);
    waiting.reply();
    // One closed by the interface leaving.
    let (waiting, closed) = one_waiting(&rig);
    port.detach();
    waiting.reply();
    assert!(port.attach());
    let records = rig.audit.records().len();
    for id in [answered, late, closed] {
        assert!(!port.approve(id) && !port.deny(id), "{id}");
    }
    assert_eq!(rig.audit.records().len(), records);
    assert_eq!(rig.spy().reads(), 0);
}

#[test]
fn q18_approve_racing_deny() {
    let mut approvals = 0;
    let mut reads = 0;
    for _ in 0..100 {
        let rig = watched("example");
        let (waiting, id) = one_waiting(&rig);
        let barrier = Barrier::new(2);
        let port = rig.service.owner_port();
        let (approved, denied_too) = thread::scope(|scope| {
            let approve = scope.spawn(|| {
                barrier.wait();
                port.approve(id)
            });
            let deny = scope.spawn(|| {
                barrier.wait();
                port.deny(id)
            });
            (
                approve.join().unwrap_or(false),
                deny.join().unwrap_or(false),
            )
        });
        assert!(approved != denied_too, "exactly one wins");
        let reply = waiting.json();
        if approved {
            served_read(&reply);
            approvals += 1;
        } else {
            denied(&reply);
        }
        reads += rig.spy().reads();
    }
    assert_eq!(reads, approvals);
}

#[test]
fn q19_independent_deadlines() {
    let rig = watched("example");
    let first = ask(&rig, 1, &default_read("1"));
    await_pending(&rig.service, 1);
    rig.clock.advance(10_000);
    let second = ask(&rig, 2, &default_read("2"));
    await_pending(&rig.service, 2);
    rig.clock.advance(WAIT_MS - 10_000);
    denied(&first.json());
    assert!(second.still_waiting());
    assert_eq!(rig.service.owner_port().pending().len(), 1);
    rig.clock.advance(10_000);
    denied(&second.json());
    assert_eq!(rig.spy().reads(), 0);
}

#[test]
fn q20_arguments_approve_nothing() {
    let rig = watched("example");
    let (waiting, _) = one_waiting(&rig);
    let reply = json(&send_as(
        &rig.service,
        2,
        &read(
            "20",
            r#"{"mailbox":"personal-inbox","id":"p-receipt-06","approve":true}"#,
        ),
    ));
    assert_eq!(
        tool_error(&reply),
        value!({ "code": "invalid_request", "field": "unknown_field" })
    );
    // A claim to be the owner is a claim: the call asks as any other.
    let claimed = ask(
        &rig,
        3,
        &call_with(
            "21",
            "mail.read",
            harness::READ_ARGUMENTS,
            &meta(Some(("owner", "1"))),
        ),
    );
    await_pending(&rig.service, 2);
    assert!(waiting.still_waiting() && claimed.still_waiting());
    assert_eq!(rig.spy().reads(), 0);
    rig.service.owner_port().detach();
    denied(&waiting.json());
    denied(&claimed.json());
}

#[test]
fn q21_identifiers_and_the_key_as_arguments() {
    let rig = watched("example");
    let (waiting, _) = one_waiting(&rig);
    for id in ["a-1", key().hex()] {
        let reply = json(&send_as(
            &rig.service,
            2,
            &read("21", &read_of("personal-inbox", id)),
        ));
        assert_eq!(tool_error(&reply), value!({ "code": "unknown_message" }));
    }
    assert!(waiting.still_waiting());
    assert_eq!(rig.spy().reads(), 0);
    rig.service.owner_port().detach();
    denied(&waiting.json());
}

#[test]
fn q22_mcp_has_no_owner_method() {
    let rig = watched("example");
    let (waiting, _) = one_waiting(&rig);
    for word in [
        "approve", "deny", "revoke", "reload", "list", "hello", "scope",
    ] {
        let method = json(&send_as(
            &rig.service,
            2,
            &request("22", word, &harness::default_meta()),
        ));
        assert_eq!(protocol_error(&method).0, -32601, "{word}");
        let tool = json(&send_as(
            &rig.service,
            2,
            &call("22", word, r#"{"id":"a-1"}"#),
        ));
        assert_eq!(protocol_error(&tool).0, -32602, "{word}");
    }
    assert!(waiting.still_waiting());
    assert_eq!(rig.service.owner_port().pending().len(), 1);
    assert_eq!(rig.spy().reads(), 0);
    rig.service.owner_port().detach();
    denied(&waiting.json());
    // Searching is unharmed.
    let reply = json(&send_as(&rig.service, 2, &harness::default_request("3")));
    assert_eq!(ids(&reply), five());
}

/// A host whose permission can be withdrawn while a request waits.
struct Withdrawn(Arc<AtomicBool>);

impl Host for Withdrawn {
    fn state(&self) -> HostState {
        let permission = if self.0.load(Ordering::SeqCst) {
            OsPermission::Missing
        } else {
            OsPermission::Granted
        };
        HostWith::new(permission, ProviderSupport::Supported).0
    }
}

/// The host is asked again after the owner has answered, not only when the call was decided.
#[test]
fn the_permission_is_withdrawn_while_the_owner_decides() {
    let withdrawn = Arc::new(AtomicBool::new(false));
    let service = Arc::new(Service::new(
        engine("example"),
        MemoryProvider::new(store()),
        Withdrawn(Arc::clone(&withdrawn)),
        Setup {
            clock: Arc::new(ManualClock::new()),
            audit: AuditLog::new(Box::new(Sink::default()) as AnyWriter),
            approval_wait_ms: WAIT_MS,
        },
    ));
    let port = service.owner_port();
    assert!(port.attach());
    let waiting = start(&service, 1, &default_read("1"));
    let id = await_pending(&service, 1)[0].0;
    withdrawn.store(true, Ordering::SeqCst);
    assert!(port.approve(id));
    assert_eq!(
        tool_error(&waiting.json()),
        value!({ "code": "permission_required" })
    );
    assert_eq!(service.provider().reads(), 0);
}

#[test]
fn one_interface_at_a_time() {
    let rig = watched("example");
    assert!(!rig.service.owner_port().attach());
    rig.service.owner_port().detach();
    assert!(rig.service.owner_port().attach());
}

/// Q10 and Q17 with no thread waiting: an answer at the deadline is refused by itself, not only
/// because the waiting call has already closed the request.
#[test]
fn q10_an_answer_at_the_deadline_with_nothing_else_looking() {
    let engine = engine("example");
    let arguments = support::arguments(&[
        ("mailbox", RawValue::Text("personal-inbox".to_owned())),
        ("id", RawValue::Text("p-receipt-06".to_owned())),
    ]);
    let decision = engine.decide(Call {
        caller: &harness::verified(),
        claimed: &ClaimedMetadata::none(),
        operation: "mail.read",
        arguments: &arguments,
        host: &HostWith::ready().0,
    });
    let Decision::Ask(pending) = decision else {
        panic!("the policy asks");
    };
    let provenance = pending.provenance();
    let shown = Shown {
        operation: pending.operation(),
        caller: 1,
        client: None,
        claimed_name: None,
        claimed_version: None,
        device: provenance.device().as_str().to_owned(),
        alias: "personal-inbox".to_owned(),
        account: "personal".to_owned(),
        mailbox: "INBOX".to_owned(),
        rule: provenance.rule().expect("a rule").clone(),
        revision: provenance.revision().expect("a revision"),
        message: None,
        search: None,
        scope_kind: None,
        scope_marker: None,
        scope_count: None,
    };
    let clock = ManualClock::new();
    let registry = Registry::new();
    assert!(registry.attach());
    let id = registry.reserve().expect("an identifier");
    let deadline = START_MS + WAIT_MS;
    assert!(registry.register(id, pending, shown, deadline).is_ok());
    clock.advance(WAIT_MS);
    assert!(!registry.approve(&engine, id, &clock, |_| panic!("approved")));
    assert!(!registry.deny(id, &clock, |_| panic!("denied")));
    assert!(matches!(
        registry.wait(id, &clock, &mut Present),
        Err(Closed::Timeout)
    ));
}
