//! The audit log (scenario-matrix.md §7), written to memory with the manual clock.

mod harness;
mod support;

use std::collections::BTreeSet;
use std::sync::Arc;
use std::thread;

use harness::clock::{ManualClock, START_UNIX};
use harness::leaving::{Hooked, Leaver, start_leaving};
use harness::owner::{Waiting, attached, await_pending, start, tell};
use harness::{
    Gate, Gated, HostWith, MARKER, PATIENCE, Rig, ScriptedRead, Sink, Spy, WAIT_MS, call,
    call_with, default_read, default_request, discover, engine, forbidden_text, json, line, list,
    meta, read, read_of, request, rig, rig_of, search, send, send_as, store, tool_error,
};
use sammy::approvals::ApprovalId;
use sammy::audit::{Actor, AnyWriter, AuditLog, Event, OutcomeCode, ReasonCode, Record};
use sammy::control::Session;
use sammy::service::{Arguments, CallReply, CallerTag, Service, Setup};
use sammy::{bodies_file, store_file};
use sammy_core::{
    Call, Caller, ClaimedMetadata, Decision, Engine, Field, MailError, MailProvider, OsPermission,
    ProviderSupport, RawArguments, RawValue, Reason,
};
use sammy_mail_memory::MemoryProvider;
use serde_json::{Value, json as value};

const CONTRACT: &str =
    include_str!("../specs/006-approvals-revocation-audit/contracts/audit-log.md");

const MEMBERS: [&str; 13] = [
    "v", "seq", "time", "event", "caller", "tool", "decision", "reason", "outcome", "error",
    "rule", "revision", "approval",
];

fn id(n: u32) -> ApprovalId {
    ApprovalId::parse(&format!("a-{n}")).expect("an identifier")
}

fn watched(policy: &str) -> Rig<MemoryProvider> {
    let rig = rig(policy);
    assert!(rig.service.owner_port().attach());
    rig
}

fn waiting_read<P: MailProvider + Send + Sync + 'static>(rig: &Rig<P>) -> Waiting {
    let waiting = start(&rig.service, 1, &default_read("1"));
    await_pending(&rig.service, 1);
    waiting
}

#[test]
fn l01_the_line() {
    let rig = rig("example");
    let at = |second: u64| rig.clock.set_unix(START_UNIX + second);
    assert!(rig.service.started());
    at(5);
    assert!(rig.service.owner_port().attach());
    at(9);
    send(&rig.service, &default_request("3"));
    at(12);
    let waiting = waiting_read(&rig);
    at(20);
    assert!(rig.service.owner_port().approve(id(1)));
    waiting.reply();
    at(31);
    send(&rig.service, &call("7", "mail.delete", "{}"));
    let example: String = CONTRACT
        .lines()
        .filter(|line| line.starts_with(r#"{"v":1,"#))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(rig.audit.text(), example);
}

/// The decision, reason, outcome and error of a record.
type Said<'a> = (&'a str, &'a str, &'a str, Option<&'a str>);

/// The members of one `call` record that say what became of it.
fn said(record: &Value) -> Said<'_> {
    let text = |name: &str| record[name].as_str().unwrap_or("-");
    (
        text("decision"),
        text("reason"),
        text("outcome"),
        record["error"].as_str(),
    )
}

fn the_call<P: MailProvider>(rig: &Rig<P>) -> Value {
    let mut calls = rig.audit.of("call");
    assert_eq!(calls.len(), 1, "{calls:?}");
    calls.remove(0)
}

fn one(policy: &str, line: &str) -> Value {
    let rig = rig(policy);
    send(&rig.service, line);
    the_call(&rig)
}

/// The record of a `DR` that waits and is then ended by `end`.
fn asked(end: impl FnOnce(&Rig<MemoryProvider>)) -> Value {
    let rig = watched("example");
    let waiting = waiting_read(&rig);
    end(&rig);
    waiting.reply();
    the_call(&rig)
}

fn with_host(host: HostWith, line: &str) -> Value {
    let rig = Rig::new(
        engine("read-allow"),
        MemoryProvider::new(store()),
        host,
        Sink::default(),
        WAIT_MS,
    );
    send(&rig.service, line);
    the_call(&rig)
}

fn expired() -> Value {
    let rig = Rig::new(
        engine("example"),
        MemoryProvider::new(store()),
        HostWith::ready(),
        Sink::default(),
        u64::MAX / 2,
    );
    assert!(rig.service.owner_port().attach());
    let waiting = waiting_read(&rig);
    rig.clock.arm(30_000);
    assert!(rig.service.owner_port().approve(id(1)));
    waiting.reply();
    the_call(&rig)
}

fn suppressed() -> Value {
    let gate = Gate::default();
    let rig = rig_of(
        "read-allow",
        Gated {
            inner: MemoryProvider::new(store()),
            gate: gate.clone(),
            reads: true,
            searches: false,
            previews: false,
        },
    );
    let running = start(&rig.service, 1, &default_read("1"));
    gate.await_entered();
    rig.service.owner_port().revoke();
    gate.open();
    running.reply();
    the_call(&rig)
}

#[test]
fn l02_one_record_per_call() {
    let failed_preview = {
        let rig = rig_of(
            "example",
            ScriptedRead {
                preview: Some(MailError::Unavailable),
                read: Err(MailError::Unavailable),
            },
        );
        assert!(rig.service.owner_port().attach());
        send(&rig.service, &default_read("1"));
        the_call(&rig)
    };
    let failed_read = {
        let rig = rig_of(
            "read-allow",
            ScriptedRead::failing(MailError::ProviderFailure),
        );
        send(&rig.service, &default_read("1"));
        the_call(&rig)
    };
    let cases: Vec<(&str, Value, Said<'_>)> = vec![
        (
            "allowed search",
            one("example", &default_request("3")),
            ("allow", "allowed_by_rule", "served", None),
        ),
        (
            "approved read",
            asked(|rig| assert!(rig.service.owner_port().approve(id(1)))),
            ("ask", "approved", "served", None),
        ),
        (
            "denied by the owner",
            asked(|rig| assert!(rig.service.owner_port().deny(id(1)))),
            ("ask", "denied_by_owner", "refused", None),
        ),
        (
            "timeout",
            asked(|rig| rig.clock.advance(WAIT_MS)),
            ("ask", "approval_timeout", "refused", None),
        ),
        (
            "no interface",
            one("example", &default_read("1")),
            ("ask", "approval_unavailable", "refused", None),
        ),
        (
            "revoked",
            asked(|rig| rig.service.owner_port().revoke()),
            ("ask", "revoked", "refused", None),
        ),
        (
            "policy changed",
            asked(|rig| {
                rig.service
                    .owner_port()
                    .replace(support::named("example-r2").ok_or(()));
            }),
            ("ask", "policy_changed", "refused", None),
        ),
        (
            "grant expired",
            expired(),
            ("ask", "grant_expired", "refused", None),
        ),
        (
            "failed preview",
            failed_preview,
            ("ask", "preview_failed", "refused", Some("unavailable")),
        ),
        (
            "invalid request",
            one("example", &read("1", "{}")),
            ("deny", "invalid_request", "refused", None),
        ),
        (
            "unknown tool",
            one("example", &call("1", "mail.delete", "{}")),
            ("deny", "unknown_operation", "refused", None),
        ),
        (
            "denied by a rule",
            one("conflict", &default_request("1")),
            ("deny", "denied_by_rule", "refused", None),
        ),
        (
            "no matching rule",
            one(
                "example",
                &search("1", &harness::arguments("work-inbox", "5")),
            ),
            ("deny", "no_matching_rule", "refused", None),
        ),
        (
            "unsupported",
            with_host(HostWith::without_read(), &default_read("1")),
            ("deny", "unsupported", "refused", None),
        ),
        (
            "permission missing",
            with_host(
                HostWith::new(OsPermission::Missing, ProviderSupport::Supported),
                &default_read("1"),
            ),
            ("deny", "permission_required", "refused", None),
        ),
        (
            "provider failure",
            failed_read,
            (
                "allow",
                "allowed_by_rule",
                "failed",
                Some("provider_failure"),
            ),
        ),
        (
            "suppressed",
            suppressed(),
            ("allow", "allowed_by_rule", "suppressed", None),
        ),
    ];
    for (label, record, expected) in &cases {
        assert_eq!(said(record), *expected, "{label}");
        assert_eq!(record["event"], "call", "{label}");
    }
}

#[test]
fn l03_the_other_events() {
    let rig = rig("example");
    assert!(rig.service.started());
    let mut session = attached(&rig.service, "example-r2");
    let waiting = waiting_read(&rig);
    tell(&mut session, "deny a-1");
    waiting.reply();
    tell(&mut session, "reload");
    tell(&mut session, "reload");
    tell(&mut session, "revoke");
    drop(session);
    let mut wrong = Session::new(rig.service.owner_port(), &harness::owner::key(), || Err(()));
    wrong.handle_line(b"hello 1 nothing");
    rig.service.stopped();

    let row = |record: &Value| {
        let text = |name: &str| match &record[name] {
            Value::Null => "-".to_owned(),
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        MEMBERS[3..]
            .iter()
            .map(|name| text(name))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let rows: Vec<String> = rig.audit.records().iter().map(row).collect();
    assert_eq!(
        rows,
        [
            "service_started service - - started - - - 1 -",
            "owner_attached owner - - attached - - - - -",
            "approval_requested local-1 mail.read ask awaiting_owner - - read-asks-each-time 1 a-1",
            "approval_answered owner mail.read - denied_by_owner - - - - a-1",
            "call local-1 mail.read ask denied_by_owner refused - read-asks-each-time 1 a-1",
            "policy_reloaded owner - - installed - - - 2 -",
            "policy_reloaded owner - - unchanged - - - - -",
            "revoked owner - - revoked - - - - -",
            "owner_detached owner - - detached - - - - -",
            "owner_rejected owner - - bad_greeting - - - - -",
            "service_stopped service - - stopped - - - - -",
        ]
    );
}

#[test]
fn l04_the_pseudonym() {
    let rig = rig("example");
    for tag in [1, 2, 1] {
        send_as(&rig.service, tag, &default_request("3"));
    }
    let callers: Vec<Value> = rig
        .audit
        .records()
        .iter()
        .map(|record| record["caller"].clone())
        .collect();
    assert_eq!(callers, ["local-1", "local-2", "local-1"]);
    let sent = default_request("3");
    assert!(!sent.contains("local-1") && !sent.contains("local-2"));
}

#[test]
fn l05_concurrency() {
    let rig = rig("example");
    thread::scope(|scope| {
        for tag in 1..=16 {
            let service = &rig.service;
            scope.spawn(move || {
                for _ in 0..50 {
                    send_as(service, tag, &default_request("3"));
                }
            });
        }
    });
    let records = rig.audit.records();
    assert_eq!(records.len(), 800);
    for (index, record) in records.iter().enumerate() {
        assert_eq!(record["seq"], index + 1);
    }
}

#[test]
fn l06_the_time() {
    let rig = rig("example");
    let times = [
        (Some(0), "1970-01-01T00:00:00Z"),
        (Some(951_782_400), "2000-02-29T00:00:00Z"),
        (Some(1_798_761_599), "2026-12-31T23:59:59Z"),
        (None, "2026-12-24T10:00:00Z"),
    ];
    for (set, _) in times {
        rig.clock.set_unix(set.unwrap_or(START_UNIX));
        send(&rig.service, &default_request("3"));
    }
    let written: Vec<Value> = rig
        .audit
        .records()
        .iter()
        .map(|record| record["time"].clone())
        .collect();
    assert_eq!(written, times.map(|(_, text)| text));
}

#[test]
fn l07_the_bound() {
    let long = "r".repeat(64);
    let policy = support::policy(
        u64::MAX,
        vec![support::binding("personal-inbox", "personal", "INBOX")],
        vec![support::rule(
            &long,
            "mail.search",
            "allow",
            &["personal-inbox"],
        )],
    );
    let engine = Engine::new(support::device(), policy);
    let arguments = support::arguments(&[
        ("mailbox", RawValue::Text("personal-inbox".to_owned())),
        ("subject_contains", RawValue::Text("receipt".to_owned())),
        ("limit", RawValue::Number(5.0)),
    ]);
    let decision = engine.decide(Call {
        caller: &harness::verified(),
        claimed: &ClaimedMetadata::none(),
        operation: "mail.search",
        arguments: &arguments,
        host: &HostWith::ready().0,
    });
    let Decision::Allow(permit) = decision else {
        panic!("the search is allowed");
    };
    let mut record = Record::new(
        Event::ApprovalRequested,
        Actor::Local(u64::MAX),
        ReasonCode::ApprovalUnavailable,
    );
    record.tool = Some(sammy::audit::Tool::Search);
    record.decision = Some(sammy::audit::DecisionCode::Allow);
    record.outcome = Some(sammy::audit::OutcomeCode::Suppressed);
    record.error = Some(MailError::PermissionRequired);
    record.rule = permit.provenance().rule().cloned();
    record.revision = permit.provenance().revision();
    record.approval = ApprovalId::parse("a-9999999999");
    assert!(record.rule.is_some() && record.approval.is_some());
    let line = record.line(u64::MAX, 253_402_300_799);
    assert!(
        line.len() <= sammy::audit::MAX_RECORD_BYTES,
        "{}",
        line.len()
    );
    assert!(line.contains(&long));
}

/// L08 and L09.
fn a_failed_write(line_sent: &str) {
    let rig = rig("read-allow");
    rig.audit.fail();
    let reply = json(&send(&rig.service, line_sent));
    assert_eq!(tool_error(&reply), value!({ "code": "denied" }));
    for text in [MARKER, "Fixture Books", "messages"] {
        assert!(!reply.to_string().contains(text), "{text}");
    }
    let before = (rig.spy().calls(), rig.spy().previews());
    for next in [default_request("3"), default_read("4")] {
        assert_eq!(
            tool_error(&json(&send(&rig.service, &next))),
            value!({ "code": "denied" })
        );
    }
    assert_eq!((rig.spy().calls(), rig.spy().previews()), before);
    assert_eq!(rig.diagnostics(), ["sammy: audit write failed"]);
    assert_eq!(rig.audit.text(), "");
}

#[test]
fn l08_a_write_fails() {
    a_failed_write(&default_request("3"));
}

#[test]
fn l09_a_write_fails_on_a_read() {
    a_failed_write(&default_read("3"));
    // And on an approved read, whose request was recorded.
    let rig = watched("example");
    let waiting = waiting_read(&rig);
    rig.audit.fail();
    assert!(rig.service.owner_port().approve(id(1)));
    let reply = waiting.reply();
    assert_eq!(
        tool_error(&support::json(&reply)),
        value!({ "code": "denied" })
    );
    assert!(!reply.contains(MARKER) && !reply.contains("Fixture"));
    assert_eq!(rig.diagnostics(), ["sammy: audit write failed"]);
    // The answer could not be recorded, so nothing was read on the strength of it.
    assert_eq!(rig.spy().reads(), 0);
}

#[test]
fn l10_the_closed_set() {
    let mut seen = BTreeSet::new();
    for reason in ReasonCode::ALL {
        assert!(
            CONTRACT.contains(&format!("`{}`", reason.name())),
            "{} is not named in the contract",
            reason.name()
        );
        assert!(seen.insert(reason.name()));
    }
    for reason in [
        Reason::UnknownCaller,
        Reason::PolicyUnavailable,
        Reason::UnknownOperation,
        Reason::OperationNotGranted,
        Reason::OperationDenied,
        Reason::OperationUnavailable,
        Reason::InvalidRequest(Field::Id),
        Reason::DeniedByRule,
        Reason::NoMatchingRule,
        Reason::Unsupported,
        Reason::PermissionRequired,
        Reason::PolicyChanged,
        Reason::GrantExpired,
        Reason::GrantMismatch,
    ] {
        assert_eq!(ReasonCode::from(reason).name(), reason.code());
    }
}

/// CG21, L10 extended by spec 011: the two words of an abandoned request, in the code and in the
/// contract.
#[test]
fn cg21_the_closed_sets_hold_the_abandoned_words() {
    let reasons: Vec<&str> = ReasonCode::ALL.iter().map(|r| r.name()).collect();
    assert!(reasons.contains(&"caller_gone"), "{reasons:?}");
    let outcomes: Vec<&str> = OutcomeCode::ALL.iter().map(|o| o.name()).collect();
    assert_eq!(
        outcomes,
        ["served", "refused", "failed", "suppressed", "abandoned"]
    );
    // §3 lists the values of `outcome`; §6 has the row of an abandoned call.
    let section = |start: &str, end: &str| {
        let from = CONTRACT.find(start).expect("the section");
        let length = CONTRACT[from..].find(end).expect("the next section");
        CONTRACT[from..from + length].to_owned()
    };
    for text in [section("\n## 3.", "\n## 4."), section("\n## 6.", "\n## 7.")] {
        assert!(text.contains("`abandoned`"), "{text}");
        assert!(text.contains("`caller_gone`"), "{text}");
    }
    for name in outcomes {
        assert!(CONTRACT.contains(&format!("`{name}`")), "{name}");
    }
}

#[test]
fn l11_the_tool() {
    let rig = rig("example");
    send(&rig.service, &call("1", MARKER, "{}"));
    send(&rig.service, &call("2", "mail.send", "{}"));
    let tools: Vec<Value> = rig
        .audit
        .records()
        .iter()
        .map(|record| record["tool"].clone())
        .collect();
    assert_eq!(tools, ["other", "mail.send"]);
}

#[test]
fn l12_what_is_not_recorded() {
    let rig = rig("example");
    for line in [
        discover("1"),
        list("2"),
        request("3", "mail/other", &harness::default_meta()),
        "not json".to_owned(),
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/list"}"#.to_owned(),
        call("5", "mail.search", "7"),
    ] {
        send(&rig.service, &line);
    }
    assert_eq!(rig.audit.text(), "");
    send(
        &rig.service,
        &search("6", r#"{"mailbox":"personal-inbox","limit":1,"limit":2}"#),
    );
    let record = the_call(&rig);
    assert_eq!(said(&record), ("deny", "invalid_request", "refused", None));
    // Through the port, as the MCP layer asks it.
    let reply = rig.service.caller_port().call(
        CallerTag::new(1),
        &Caller::Unknown,
        &ClaimedMetadata::none(),
        "mail.search",
        Arguments::Written(&RawArguments::new()),
    );
    assert!(matches!(reply, CallReply::NoSuchOperation));
    assert_eq!(rig.audit.of("call").len(), 2);
}

#[test]
fn l13_separate_from_the_diagnostics() {
    let rig = rig("example");
    send(&rig.service, &default_request("3"));
    assert!(rig.diagnostics().is_empty());
    rig.audit.fail();
    send(&rig.service, &default_request("3"));
    send(&rig.service, &default_request("3"));
    let diagnostics = rig.diagnostics();
    assert_eq!(diagnostics, ["sammy: audit write failed"]);
    for line in diagnostics {
        assert!(!rig.audit.text().contains(&line));
    }
}

#[test]
fn l14_appending() {
    let held = "an earlier run's line\n";
    let rig = Rig::new(
        engine("example"),
        MemoryProvider::new(store()),
        HostWith::ready(),
        Sink::holding(held.as_bytes()),
        WAIT_MS,
    );
    send(&rig.service, &default_request("3"));
    let text = rig.audit.text();
    let after = text.strip_prefix(held).expect("kept");
    assert_eq!(support::json(after.trim_end())["seq"], 1);
}

// ---------------------------------------------------------------------------------------------
// CG20 and CG22: an abandoned request (spec 011)
// ---------------------------------------------------------------------------------------------

/// How a caller of a read that asks leaves.
#[derive(Clone, Copy, PartialEq)]
enum Leaves {
    /// Before the owner is asked: row A.
    BeforeAsking,
    /// While the request waits: row B.
    Waiting,
    /// After the owner's approval, before the read: row C.
    Approved,
}

/// The audit text of one read `request` under `store`, whose caller leaves as told, with the
/// clock at nine seconds past the start.
fn abandoned(leaves: Leaves, store: sammy_mail_memory::MemoryStore, request: &str) -> String {
    let caller = Leaver::default();
    let leaving = caller.clone();
    let sink = Sink::default();
    let writer = Hooked {
        sink: sink.clone(),
        hook: move |line: &str| {
            if leaves == Leaves::Approved && line.contains("\"approval_answered\"") {
                leaving.leave();
            }
            Ok(())
        },
    };
    let clock = Arc::new(ManualClock::new());
    clock.set_unix(START_UNIX + 9);
    let service = Arc::new(Service::new(
        engine("example"),
        Spy::new(MemoryProvider::new(store)),
        HostWith::ready(),
        Setup {
            clock: clock as _,
            audit: AuditLog::new(Box::new(writer) as AnyWriter),
            approval_wait_ms: WAIT_MS,
        },
    ));
    assert!(service.owner_port().attach());
    if leaves == Leaves::BeforeAsking {
        caller.leave();
    }
    let call = start_leaving(&service, 1, &caller, request);
    if leaves != Leaves::BeforeAsking {
        await_pending(&service, 1);
        if leaves == Leaves::Waiting {
            caller.leave();
        } else {
            assert!(service.owner_port().approve(id(1)));
        }
    }
    call.recv_timeout(PATIENCE).expect("the call ends");
    assert_eq!(service.provider().reads(), 0);
    harness::abandoned_means_caller_gone(&sink.text());
    sink.text()
}

#[test]
fn cg20_the_three_orders() {
    let attached = r#"{"v":1,"seq":1,"time":"2026-12-24T10:00:09Z","event":"owner_attached","caller":"owner","tool":null,"decision":null,"reason":"attached","outcome":null,"error":null,"rule":null,"revision":null,"approval":null}"#;
    let requested = r#"{"v":1,"seq":2,"time":"2026-12-24T10:00:09Z","event":"approval_requested","caller":"local-1","tool":"mail.read","decision":"ask","reason":"awaiting_owner","outcome":null,"error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-1"}"#;
    let answered = r#"{"v":1,"seq":3,"time":"2026-12-24T10:00:09Z","event":"approval_answered","caller":"owner","tool":"mail.read","decision":null,"reason":"approved","outcome":null,"error":null,"rule":null,"revision":null,"approval":"a-1"}"#;
    let call = |seq: u8, approval: &str| {
        format!(
            r#"{{"v":1,"seq":{seq},"time":"2026-12-24T10:00:09Z","event":"call","caller":"local-1","tool":"mail.read","decision":"ask","reason":"caller_gone","outcome":"abandoned","error":null,"rule":"read-asks-each-time","revision":1,"approval":{approval}}}"#
        )
    };
    let lines = |lines: &[&str]| {
        lines
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>()
    };
    let text = |leaves| abandoned(leaves, store(), &default_read("1"));
    assert_eq!(
        text(Leaves::BeforeAsking),
        lines(&[attached, &call(2, "null")])
    );
    assert_eq!(
        text(Leaves::Waiting),
        lines(&[attached, requested, &call(3, r#""a-1""#)])
    );
    assert_eq!(
        text(Leaves::Approved),
        lines(&[attached, requested, answered, &call(4, r#""a-1""#)])
    );
}

/// L12's scan over the records of an abandoned request: a claimed name and version, the request
/// identifier and the message's own text are seeded.
#[test]
fn cg22_nothing_of_the_caller() {
    let claims = meta(Some((&seed("claimed-name"), &seed("claimed-version"))));
    let request = call_with(
        &Value::from(seed("request-id")).to_string(),
        "mail.read",
        harness::READ_ARGUMENTS,
        &claims,
    );
    for leaves in [Leaves::BeforeAsking, Leaves::Waiting, Leaves::Approved] {
        let text = abandoned(leaves, seeded_store(), &request);
        assert!(text.contains("\"abandoned\""), "{text}");
        assert!(!text.contains(MARKER), "{text}");
        for value in forbidden_text() {
            assert!(!text.contains(&value), "{text}");
        }
        for value in ["personal-inbox", "p-receipt-06", "sammy-test"] {
            assert!(!text.contains(value), "{value}: {text}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// S01: the seeded scan
// ---------------------------------------------------------------------------------------------

fn seed(position: &str) -> String {
    format!("{MARKER}-{position}")
}

/// The fixture store and bodies with seeded text in the default read's message.
fn seeded_store() -> sammy_mail_memory::MemoryStore {
    let mut document = support::json(support::STORE);
    let messages = document["messages"].as_array_mut().expect("messages");
    for message in messages {
        if message["id"] == "p-receipt-06" {
            message["subject"] = format!("receipt {}", seed("subject")).into();
            message["sender"]["name"] = seed("sender-name").into();
            message["sender"]["address"] = seed("sender-address").into();
        }
    }
    let mut bodies = support::json(harness::BODIES);
    for body in bodies["bodies"].as_array_mut().expect("bodies") {
        if body["id"] == "p-receipt-06" {
            body["body"] = seed("body").into();
        }
    }
    let store = store_file::load(&document.to_string()).expect("the seeded store loads");
    bodies_file::load(&bodies.to_string(), &store).expect("the seeded bodies load")
}

#[test]
fn s01_the_seeded_scan() {
    let seeded = |policy: &str, host: HostWith, wait: u64| {
        Rig::new(
            engine(policy),
            MemoryProvider::new(seeded_store()),
            host,
            Sink::default(),
            wait,
        )
    };
    let claims = meta(Some((&seed("claimed-name"), &seed("claimed-version"))));
    let dr = call_with("1", "mail.read", harness::READ_ARGUMENTS, &claims);
    let mut audits = String::new();
    let mut diagnostics = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut calls = 0;
    let mut records = 0;
    let mut finish = |rig: &Rig<MemoryProvider>, sent: usize| {
        calls += sent;
        records += rig.audit.of("call").len();
        audits.push_str(&rig.audit.text());
        diagnostics.extend(rig.diagnostics());
    };

    // Calls that need no owner.
    let rig = seeded("example", HostWith::ready(), WAIT_MS);
    let lines = [
        search(
            "1",
            &format!(
                r#"{{"mailbox":"personal-inbox","subject_contains":"{}","limit":5}}"#,
                seed("search-text")
            ),
        ),
        read("2", &read_of("personal-inbox", &seed("read-id"))),
        read(
            "3",
            &format!(
                r#"{{"mailbox":"personal-inbox","id":"p-receipt-06","{}":1}}"#,
                seed("key")
            ),
        ),
        call("4", &seed("tool"), "{}"),
        dr.clone(),
        search("6", &harness::arguments("work-inbox", "5")),
        call("7", "mail.send", "{}"),
    ];
    for line_sent in &lines {
        let reply = send(&rig.service, line_sent);
        let parsed = json(&reply);
        if parsed["result"]["isError"] != false {
            errors.push(line(&reply).to_owned());
        }
    }
    let mut wrong = Session::new(rig.service.owner_port(), &harness::owner::key(), || Err(()));
    wrong.handle_line(format!("hello 1 {}", seed("wrong-key")).as_bytes());
    finish(&rig, lines.len());

    // Every way an asked read can end, and a preview of an unknown message.
    type End = fn(&Rig<MemoryProvider>);
    let ends: [End; 7] = [
        |rig| assert!(rig.service.owner_port().approve(id(1))),
        |rig| assert!(rig.service.owner_port().deny(id(1))),
        |rig| rig.clock.advance(WAIT_MS),
        |rig| rig.service.owner_port().revoke(),
        |rig| {
            rig.service
                .owner_port()
                .replace(support::named("example-r2").ok_or(()));
        },
        |rig| rig.service.owner_port().detach(),
        |rig| {
            rig.audit.fail();
            rig.service.owner_port().approve(id(1));
        },
    ];
    for (index, end) in ends.iter().enumerate() {
        let rig = seeded("example", HostWith::ready(), WAIT_MS);
        assert!(rig.service.owner_port().attach());
        let waiting = start(&rig.service, 1, &dr);
        await_pending(&rig.service, 1);
        end(&rig);
        let reply = waiting.reply();
        if support::json(&reply)["result"]["isError"] != false {
            errors.push(reply);
        }
        // The last one could write nothing after the request.
        finish(&rig, usize::from(index != 6));
    }
    for host in [
        HostWith::without_read(),
        HostWith::new(OsPermission::Missing, ProviderSupport::Supported),
    ] {
        let rig = seeded("read-allow", host, WAIT_MS);
        errors.push(line(&send(&rig.service, &dr)).to_owned());
        finish(&rig, 1);
    }

    assert_eq!(records, calls);
    let mut forbidden = forbidden_text();
    forbidden.push(MARKER.to_owned());
    let fixture = support::json(support::STORE);
    let bodies = support::json(harness::BODIES);
    for message in fixture["messages"].as_array().expect("messages") {
        for member in [
            &message["id"],
            &message["subject"],
            &message["sender"]["name"],
            &message["sender"]["address"],
        ] {
            forbidden.extend(member.as_str().map(str::to_owned));
        }
    }
    for body in bodies["bodies"].as_array().expect("bodies") {
        forbidden.extend(
            body["body"]
                .as_str()
                .filter(|body| !body.is_empty())
                .map(str::to_owned),
        );
    }
    assert!(errors.len() >= 14, "{}", errors.len());
    for text in &forbidden {
        assert!(!audits.contains(text), "the audit log holds {text}");
        assert!(!diagnostics.iter().any(|d| d.contains(text)), "{text}");
        assert!(!errors.iter().any(|e| e.contains(text)), "{text}");
    }
    for line_written in audits.lines() {
        assert!(line_written.len() < sammy::audit::MAX_RECORD_BYTES);
        let record = support::json(line_written);
        assert_eq!(record.as_object().map(serde_json::Map::len), Some(13));
        let mut from = 0;
        for member in MEMBERS {
            let at = line_written[from..]
                .find(&format!("\"{member}\":"))
                .expect("the members are in order");
            from += at;
        }
        assert!(
            ReasonCode::ALL
                .iter()
                .any(|reason| record["reason"] == reason.name())
        );
        for (member, allowed) in [
            (
                "tool",
                &["mail.search", "mail.read", "mail.send", "other"][..],
            ),
            ("decision", &["allow", "ask", "deny"]),
            ("outcome", &["served", "refused", "failed", "suppressed"]),
        ] {
            let found = &record[member];
            assert!(
                found.is_null() || allowed.iter().any(|a| found == a),
                "{member}: {found}"
            );
        }
    }
}

/// Spec 012, RA01: a remote call whose record cannot be written is denied.
#[cfg(unix)]
#[test]
fn ra01_a_remote_call_that_cannot_be_recorded_is_denied() {
    use harness::remote::{LIKE_LOCAL, Remote, with_remote};

    let remote = Remote::start(&with_remote(LIKE_LOCAL));
    let token = remote.register("laptop-agent");
    remote.rig.audit.fail();
    for _ in 0..2 {
        let answer = remote.call(&token, &default_request("1"));
        assert_eq!(
            answer.json()["result"]["structuredContent"]["error"]["code"],
            "denied"
        );
    }
    // The first was decided before the failure was found; nothing is asked after it.
    assert_eq!(remote.rig.spy().calls(), 1);
}

/// Spec 012, RA02: every record of a remote call says `remote-<name>`, no record of a local
/// call does, and `count` is a member of the two counted events only.
#[cfg(unix)]
#[test]
fn ra02_remote_records_name_the_client_and_only_counted_ones_count() {
    use harness::remote::{Connection, LIKE_LOCAL, Remote, frame, with_remote};

    let remote = Remote::start(&with_remote(LIKE_LOCAL));
    let token = remote.register("laptop-agent");
    let mut owner = remote.owner();
    send(remote.service(), &default_request("99"));
    remote.call(&token, &default_request("1"));
    remote.call(&token, &call("2", "mail.send", "{}"));
    let waiting = Connection::send(
        &remote.socket(),
        &frame(&token, default_read("3").as_bytes()),
    );
    await_pending(remote.service(), 1);
    harness::owner::tell(&mut owner, "approve a-1");
    let mut waiting = waiting;
    waiting.answer();
    remote.call(&sammy::clients::token_of(&"0".repeat(64)), "x");
    let records = remote.rig.audit.records();
    let of_calls: Vec<&str> = records
        .iter()
        .filter(|r| r["event"] == "call" || r["event"] == "approval_requested")
        .map(|r| r["caller"].as_str().expect("a caller"))
        .collect();
    let name = "remote-laptop-agent";
    assert_eq!(of_calls, ["local-1", name, name, name, name]);
    for record in &records {
        let counted =
            record["event"] == "credentials_refused" || record["event"] == "limit_reached";
        let object = record.as_object().expect("a record");
        assert_eq!(object.len(), if counted { 14 } else { 13 }, "{record}");
        assert_eq!(object.contains_key("count"), counted, "{record}");
        for member in MEMBERS {
            assert!(object.contains_key(member), "{record}");
        }
    }
    let text = remote.rig.audit.text();
    let last = text.lines().last().expect("a line");
    assert!(last.ends_with(r#""approval":null,"count":1}"#), "{last}");
}
