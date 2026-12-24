//! Revocation while the service runs (scenario-matrix.md §6). The gate provider holds a call
//! inside the provider until the test opens it.

mod harness;
mod support;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Barrier};
use std::thread;

use harness::owner::{Waiting, await_pending, start};
use harness::{
    Gate, Gated, MARKER, PATIENCE, Rig, default_read, default_request, json, list, protocol_error,
    rig, rig_of, search, send, send_as, store, structured, tool_error,
};
use sammy::policy_file;
use sammy_core::{MailProvider, Policy, Replacement};
use sammy_mail_memory::MemoryProvider;
use serde_json::{Value, json as value};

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

fn denied(reply: &Value) {
    assert_eq!(tool_error(reply), value!({ "code": "denied" }), "{reply}");
}

/// The answer to a tool that is not there.
fn gone(reply: &Value) {
    assert_eq!(protocol_error(reply).0, -32602, "{reply}");
}

fn reload<P: MailProvider>(rig: &Rig<P>, policy: Result<Policy, ()>) -> Replacement {
    rig.service.owner_port().replace(policy)
}

fn named(name: &str) -> Result<Policy, ()> {
    support::named(name).ok_or(())
}

fn a1() -> sammy::approvals::ApprovalId {
    sammy::approvals::ApprovalId::parse("a-1").expect("an identifier")
}

fn call_of<P: MailProvider>(rig: &Rig<P>, line: &str) -> Value {
    json(&send(&rig.service, line))
}

#[test]
fn rv01_waiting_requests_die() {
    let rig = watched("example");
    let waiting = waiting_read(&rig);
    rig.service.owner_port().revoke();
    denied(&waiting.json());
    assert!(!rig.service.owner_port().approve(a1()));
    assert_eq!(rig.spy().reads(), 0);
    assert_eq!(rig.audit.of("call")[0]["reason"], "revoked");
}

#[test]
fn rv02_later_searches() {
    let rig = rig("example");
    let served = call_of(&rig, &default_request("3"));
    assert_eq!(served["result"]["isError"], false);
    rig.service.owner_port().revoke();
    gone(&call_of(&rig, &default_request("3")));
    let listed = call_of(&rig, &list("2"));
    assert_eq!(listed["result"]["tools"], value!([]));
    assert_eq!(rig.spy().calls(), 1);
}

/// RV03 and RV04.
fn revoked_in_progress(line: String, reads: bool) {
    let gate = Gate::default();
    let rig = rig_of(
        "read-allow",
        Gated {
            inner: MemoryProvider::new(store()),
            gate: gate.clone(),
            reads,
            searches: !reads,
            previews: false,
        },
    );
    let running = start(&rig.service, 1, &line);
    gate.await_entered();
    rig.service.owner_port().revoke();
    gate.open();
    let reply = running.reply();
    denied(&support::json(&reply));
    for text in [MARKER, "Fixture Books", "p-receipt-06", "messages"] {
        assert!(!reply.contains(text), "{text}");
    }
    assert_eq!(rig.spy().calls(), 1);
    let record = &rig.audit.of("call")[0];
    assert_eq!(record["outcome"], "suppressed");
    assert_eq!(record["reason"], "allowed_by_rule");
}

#[test]
fn rv03_a_read_in_progress() {
    revoked_in_progress(default_read("1"), true);
}

#[test]
fn rv04_a_search_in_progress() {
    revoked_in_progress(default_request("1"), false);
}

#[test]
fn rv05_reload_to_a_narrower_policy() {
    let rig = watched("example");
    let waiting = waiting_read(&rig);
    assert!(matches!(
        reload(&rig, named("example-r2")),
        Replacement::Installed(_)
    ));
    denied(&waiting.json());
    assert_eq!(rig.audit.of("call")[0]["reason"], "policy_changed");
    gone(&call_of(&rig, &default_read("1")));
    let search = call_of(&rig, &default_request("3"));
    assert_eq!(search["result"]["isError"], false, "{search}");
    assert_eq!(rig.spy().reads(), 0);
}

#[test]
fn rv06_reload_of_the_same_policy() {
    let rig = watched("example");
    let waiting = waiting_read(&rig);
    assert_eq!(reload(&rig, named("example")), Replacement::Unchanged);
    assert!(waiting.still_waiting());
    assert!(rig.service.owner_port().approve(a1()));
    assert_eq!(structured(&waiting.json())["message"]["id"], "p-receipt-06");
    assert_eq!(rig.spy().reads(), 1);
}

#[test]
fn rv07_a_reload_that_fails() {
    let invalid = policy_file::load("{}").map_err(|_| ());
    assert!(invalid.is_err());
    // Invalid, unreadable, and the revision in force with other content.
    for candidate in [invalid, Err(()), named("no-read")] {
        let rig = watched("example");
        let waiting = waiting_read(&rig);
        assert_eq!(reload(&rig, candidate), Replacement::Locked);
        denied(&waiting.json());
        gone(&call_of(&rig, &default_read("1")));
        gone(&call_of(&rig, &default_request("3")));
        assert_eq!(rig.spy().calls(), 0);
    }
}

#[test]
fn rv08_after_a_revoke() {
    let rig = watched("example");
    let waiting = waiting_read(&rig);
    let port = rig.service.owner_port();
    port.revoke();
    waiting.reply();
    assert!(matches!(
        reload(&rig, named("example")),
        Replacement::Installed(_)
    ));
    let search = call_of(&rig, &default_request("3"));
    assert_eq!(search["result"]["isError"], false, "{search}");
    assert!(!port.approve(a1()));
}

#[test]
fn rv09_idempotent() {
    let rig = watched("example");
    rig.service.owner_port().revoke();
    rig.service.owner_port().revoke();
    assert_eq!(rig.audit.of("revoked").len(), 2);
    assert_eq!(rig.spy().calls(), 0);
}

#[test]
fn rv10_revoke_racing_approve() {
    for _ in 0..200 {
        let rig = watched("example");
        let waiting = waiting_read(&rig);
        let port = rig.service.owner_port();
        let barrier = Barrier::new(2);
        thread::scope(|scope| {
            scope.spawn(|| {
                barrier.wait();
                port.approve(a1());
            });
            scope.spawn(|| {
                barrier.wait();
                port.revoke();
            });
        });
        let reply = waiting.reply();
        let served = support::json(&reply)["result"]["isError"] == false;
        if served {
            assert_eq!(rig.spy().reads(), 1);
        } else {
            denied(&support::json(&reply));
            assert!(!reply.contains(MARKER) && !reply.contains("Fixture"));
            assert!(rig.spy().reads() <= 1);
        }
        let released = rig
            .audit
            .of("call")
            .iter()
            .filter(|record| record["outcome"] == "served")
            .count();
        assert_eq!(released, usize::from(served));
    }
}

#[test]
fn rv11_many_waiting() {
    let rig = watched("example");
    let calls: Vec<Waiting> = (1..=16)
        .map(|tag| start(&rig.service, tag, &default_read("1")))
        .collect();
    await_pending(&rig.service, 16);
    rig.service.owner_port().revoke();
    for call in calls {
        denied(&call.json());
    }
    assert_eq!(rig.spy().reads(), 0);
}

#[test]
fn rv12_nothing_waits_for_a_provider() {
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
    let held = start(&rig.service, 1, &default_read("1"));
    gate.await_entered();
    let found = start(&rig.service, 2, &search("3", harness::ARGUMENTS));
    assert_eq!(found.json()["result"]["isError"], false);
    rig.service.owner_port().revoke();
    assert!(held.still_waiting());
    gone(&json(&send_as(&rig.service, 3, &default_read("1"))));
    gate.open();
    denied(&held.json());
}

/// RV13: a preview is a provider call too, so a revocation and other calls do not wait for one
/// (FR-028), and a request whose policy changed meanwhile is put before nobody.
#[test]
fn rv13_nothing_waits_for_a_preview() {
    for reloaded in [None, Some("read-asks-r2")] {
        let gate = Gate::default();
        let rig = rig_of(
            "example",
            Gated {
                inner: MemoryProvider::new(store()),
                gate: gate.clone(),
                reads: false,
                searches: false,
                previews: true,
            },
        );
        assert!(rig.service.owner_port().attach());
        let held = start(&rig.service, 1, &default_read("1"));
        gate.await_entered();
        let (done, ended) = channel();
        let service = Arc::clone(&rig.service);
        thread::spawn(move || {
            let port = service.owner_port();
            match reloaded {
                None => port.revoke(),
                Some(name) => {
                    port.replace(named(name));
                }
            }
            let _ = done.send(());
        });
        ended
            .recv_timeout(PATIENCE / 4)
            .expect("the change did not wait for the preview");
        let found = call_of(&rig, &default_request("3"));
        assert_eq!(found["result"].is_object(), reloaded.is_some(), "{found}");
        assert!(held.still_waiting());
        gate.open();
        denied(&held.json());
        assert!(rig.service.owner_port().events().is_empty());
        assert!(rig.audit.of("approval_requested").is_empty());
        let calls = rig.audit.of("call");
        let read = calls.last().expect("a record");
        assert_eq!(read["reason"], "policy_changed");
        assert_eq!((rig.spy().reads(), rig.spy().previews()), (0, 1));
    }
}

/// RV14: a reload closes what was decided before it, and not a request decided under the
/// policy it installed.
#[test]
fn rv14_a_reload_spares_what_comes_after_it() {
    for _ in 0..300 {
        let rig = watched("example");
        let over = AtomicBool::new(false);
        let barrier = Barrier::new(9);
        thread::scope(|scope| {
            for tag in 1..=8 {
                let (service, over, barrier) = (&rig.service, &over, &barrier);
                scope.spawn(move || {
                    barrier.wait();
                    while !over.load(Ordering::SeqCst) {
                        send_as(service, tag, &default_read("1"));
                    }
                });
            }
            barrier.wait();
            reload(&rig, named("read-asks-r2"));
            over.store(true, Ordering::SeqCst);
            // Every request that still waits is one of the new policy.
            rig.service.owner_port().detach();
            // A guard against a hang: whatever is left waiting ends by itself.
            rig.clock.arm(harness::WAIT_MS);
        });
        for record in rig.audit.of("call") {
            assert!(
                record["revision"] == 1 || record["reason"] == "approval_unavailable",
                "{record}"
            );
        }
    }
}

/// RV15: asked at the moment of a revocation, a request is either never put before the owner or
/// is closed by it. None is left waiting for an answer that can approve nothing.
#[test]
fn rv15_a_revocation_leaves_nothing_waiting() {
    let line = search("1", &harness::arguments("work-inbox", "5"));
    for _ in 0..300 {
        let rig = watched("ask-work");
        let barrier = Barrier::new(9);
        thread::scope(|scope| {
            for tag in 1..=8 {
                let (service, barrier, line) = (&rig.service, &barrier, &line);
                scope.spawn(move || {
                    barrier.wait();
                    send_as(service, tag, line);
                });
            }
            barrier.wait();
            rig.service.owner_port().revoke();
            // From now on a request left waiting ends by itself, for another reason.
            rig.clock.arm(harness::WAIT_MS);
        });
        for record in rig.audit.of("call") {
            assert_ne!(record["reason"], "approval_timeout", "{record}");
        }
        assert_eq!(rig.spy().calls(), 0);
    }
}
