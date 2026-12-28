//! A waiting request whose caller has gone, in process and on every platform (spec 011,
//! contracts/scenario-matrix.md §1). The caller's presence is a flag the test sets, so no
//! socket is involved; what was read is the provider's own count. All data is synthetic.

mod harness;
mod support;

use std::io;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use harness::clock::ManualClock;
use harness::leaving::{Hooked, Leaver, start_leaving};
use harness::owner::{await_pending, reload_of};
use harness::{
    HostWith, PATIENCE, Rig, Sink, Spy, WAIT_MS, default_read, engine, line, rig, search, send_as,
    store, tool_error,
};
use sammy::approvals::{ApprovalId, Closed, Event as OwnerEvent};
use sammy::audit::{AnyWriter, AuditLog};
use sammy::service::{Service, Setup};
use sammy_core::Policy;
use sammy_mail_memory::MemoryProvider;
use serde_json::{Value, json as value};

/// The bound of SC-003 on noticing a departure.
const NOTICED: Duration = Duration::from_secs(1);

fn reply(call: &Receiver<String>, within: Duration) -> String {
    call.recv_timeout(within).expect("the call ends in time")
}

/// T3: the one denial, as a request with no interface attached is answered.
fn denial(request: &str) -> String {
    let rig = rig("example");
    let reply = send_as(&rig.service, 1, request);
    let reply = line(&reply).to_owned();
    assert_eq!(
        tool_error(&support::json(&reply)),
        value!({ "code": "denied" })
    );
    reply
}

fn watched(policy: &str) -> Rig<MemoryProvider> {
    let rig = rig(policy);
    assert!(rig.service.owner_port().attach());
    rig
}

fn id(n: u32) -> ApprovalId {
    ApprovalId::parse(&format!("a-{n}")).expect("an identifier")
}

/// The one `call` record.
fn the_call(audit: &Sink) -> Value {
    let mut calls = audit.of("call");
    assert_eq!(calls.len(), 1, "{calls:?}");
    calls.remove(0)
}

fn said(record: &Value) -> (&str, &str, Option<&str>) {
    (
        record["reason"].as_str().expect("a reason"),
        record["outcome"].as_str().expect("an outcome"),
        record["approval"].as_str(),
    )
}

/// `DR` waits, its caller leaves, and the call has ended. Gives the reply.
fn left_while_waiting(rig: &Rig<MemoryProvider>, request: &str) -> String {
    let caller = Leaver::default();
    let call = start_leaving(&rig.service, 1, &caller, request);
    await_pending(&rig.service, 1);
    caller.leave();
    reply(&call, NOTICED)
}

#[test]
fn cg01_gone_while_waiting() {
    let rig = watched("example");
    let caller = Leaver::default();
    let call = start_leaving(&rig.service, 1, &caller, &default_read("1"));
    await_pending(&rig.service, 1);
    let left = Instant::now();
    caller.leave();
    assert_eq!(reply(&call, NOTICED), denial(&default_read("1")));
    assert!(left.elapsed() < NOTICED);
    let closed: Vec<OwnerEvent> = rig.service.owner_port().events();
    assert!(
        closed
            .iter()
            .any(|event| matches!(event, OwnerEvent::Closed(n, Closed::CallerGone) if *n == id(1))),
        "{closed:?}"
    );
    assert!(rig.service.owner_port().pending().is_empty());
    assert_eq!((rig.spy().calls(), rig.spy().previews()), (0, 1));
    assert_eq!(
        said(&the_call(&rig.audit)),
        ("caller_gone", "abandoned", Some("a-1"))
    );
}

#[test]
fn cg02_answers_after_it() {
    let rig = watched("example");
    left_while_waiting(&rig, &default_read("1"));
    let before = rig.audit.text();
    assert!(!rig.service.owner_port().approve(id(1)));
    assert!(!rig.service.owner_port().deny(id(1)));
    assert_eq!(rig.audit.text(), before);
    assert_eq!(rig.spy().calls(), 0);
}

#[test]
fn cg03_gone_before_the_owner_is_asked() {
    let rig = watched("example");
    let caller = Leaver::default();
    caller.leave();
    let call = start_leaving(&rig.service, 1, &caller, &default_read("1"));
    assert_eq!(reply(&call, NOTICED), denial(&default_read("1")));
    assert!(rig.service.owner_port().events().is_empty());
    assert!(rig.service.owner_port().pending().is_empty());
    assert!(rig.audit.of("approval_requested").is_empty());
    assert_eq!(
        said(&the_call(&rig.audit)),
        ("caller_gone", "abandoned", None)
    );
    assert_eq!((rig.spy().calls(), rig.spy().previews()), (0, 0));
    // No number was taken for the request the owner never saw.
    let call = start_leaving(&rig.service, 2, &Leaver::default(), &default_read("2"));
    assert_eq!(await_pending(&rig.service, 1)[0].0, id(1));
    assert!(rig.service.owner_port().deny(id(1)));
    reply(&call, PATIENCE);

    // With no interface attached it is refused as before (Q11).
    let rig = harness::rig("example");
    let call = start_leaving(&rig.service, 1, &caller, &default_read("1"));
    assert_eq!(reply(&call, NOTICED), denial(&default_read("1")));
    assert_eq!(
        said(&the_call(&rig.audit)),
        ("approval_unavailable", "refused", None)
    );
    assert_eq!((rig.spy().calls(), rig.spy().previews()), (0, 0));
}

type Watched = Arc<Service<Spy<MemoryProvider>, HostWith>>;

/// A service with an attached interface whose audit writer is `hook`.
fn hooked(hook: impl FnMut(&str) -> io::Result<()> + Send + 'static) -> (Watched, Sink) {
    let sink = Sink::default();
    let writer = Hooked {
        sink: sink.clone(),
        hook,
    };
    let service = Arc::new(Service::new(
        engine("example"),
        Spy::new(MemoryProvider::new(store())),
        HostWith::ready(),
        Setup {
            clock: Arc::new(ManualClock::new()),
            audit: AuditLog::new(Box::new(writer) as AnyWriter),
            approval_wait_ms: WAIT_MS,
        },
    ));
    assert!(service.owner_port().attach());
    (service, sink)
}

/// The owner approves and, while the answer is being recorded, the caller leaves: the waiting
/// thread cannot go on before the record is written.
fn approved_then_gone(request: &str) -> (Watched, Sink, String) {
    let caller = Leaver::default();
    let leaving = caller.clone();
    let (service, audit) = hooked(move |line| {
        if line.contains("\"approval_answered\"") {
            leaving.leave();
        }
        Ok(())
    });
    let call = start_leaving(&service, 1, &caller, request);
    await_pending(&service, 1);
    assert!(service.owner_port().approve(id(1)));
    let reply = reply(&call, PATIENCE);
    (service, audit, reply)
}

#[test]
fn cg04_approved_then_gone_before_the_read() {
    let (service, audit, got) = approved_then_gone(&default_read("1"));
    assert_eq!(got, denial(&default_read("1")));
    assert_eq!(service.provider().reads(), 0);
    assert_eq!(
        said(&the_call(&audit)),
        ("caller_gone", "abandoned", Some("a-1"))
    );
}

/// The owner's approval against the service's noticing. The caller has left before the owner
/// answers: that is what is promised (research R3). An approval that reaches the service before
/// the departure has happened at all can find the last check already passed, which is the
/// residual window, and no test can require nothing to be read there.
#[test]
fn cg05_approval_raced_with_departure() {
    let rig = watched("example");
    let t3 = denial(&default_read("1"));
    let (mut approved, mut refused) = (0, 0);
    for round in 0..300_u64 {
        let caller = Leaver::default();
        let call = start_leaving(&rig.service, 1, &caller, &default_read("1"));
        let request = await_pending(&rig.service, 1)[0].0;
        let barrier = Barrier::new(2);
        let answered = thread::scope(|scope| {
            let approving = scope.spawn(|| {
                barrier.wait();
                // In some rounds the answer comes after the wait has had a step to notice.
                if round % 10 == 0 {
                    thread::sleep(Duration::from_millis(40));
                }
                rig.service.owner_port().approve(request)
            });
            caller.leave();
            barrier.wait();
            approving.join().expect("the approving thread")
        });
        if answered {
            approved += 1;
        } else {
            refused += 1;
        }
        assert_eq!(reply(&call, PATIENCE), t3, "round {round}");
        assert_eq!(rig.spy().reads(), 0, "round {round}");
    }
    println!("CG05: 300 rounds, approve true {approved}, false {refused}, reads 0");
    assert_eq!(rig.spy().calls(), 0);
    assert!(
        rig.audit
            .of("call")
            .iter()
            .all(|r| r["outcome"] == "abandoned")
    );
}

#[test]
fn cg06_an_asked_search() {
    let rig = watched("ask-work");
    let request = search("6", &harness::arguments("work-inbox", "5"));
    assert_eq!(
        left_while_waiting(&rig, &request),
        denial_of_ask_work(&request)
    );
    assert!(rig.service.owner_port().pending().is_empty());
    assert_eq!(rig.spy().calls(), 0);
    assert_eq!(
        said(&the_call(&rig.audit)),
        ("caller_gone", "abandoned", Some("a-1"))
    );
}

/// T3 for the asked search: no interface is attached.
fn denial_of_ask_work(request: &str) -> String {
    let rig = rig("ask-work");
    let reply = send_as(&rig.service, 1, request);
    line(&reply).to_owned()
}

#[derive(Clone, Copy, Debug)]
enum Other {
    Deny,
    Revoke,
    Detach,
    Reload,
}

#[test]
fn cg07_one_reason_only() {
    for (other, reason) in [
        (Other::Deny, "denied_by_owner"),
        (Other::Revoke, "revoked"),
        (Other::Detach, "approval_unavailable"),
        (Other::Reload, "policy_changed"),
    ] {
        let mut gone = 0;
        for round in 0..100 {
            let rig = watched("example");
            let caller = Leaver::default();
            let call = start_leaving(&rig.service, 1, &caller, &default_read("1"));
            let request = await_pending(&rig.service, 1)[0].0;
            let barrier = Barrier::new(2);
            thread::scope(|scope| {
                scope.spawn(|| {
                    barrier.wait();
                    caller.leave();
                });
                scope.spawn(|| {
                    barrier.wait();
                    if round % 10 == 0 {
                        thread::sleep(Duration::from_millis(40));
                    }
                    let port = rig.service.owner_port();
                    match other {
                        Other::Deny => {
                            port.deny(request);
                        }
                        Other::Revoke => port.revoke(),
                        Other::Detach => port.detach(),
                        Other::Reload => {
                            let next: Result<Policy, ()> = reload_of("read-asks-r2")();
                            port.replace(next);
                        }
                    }
                });
            });
            reply(&call, PATIENCE);
            let record = the_call(&rig.audit);
            let recorded = record["reason"].as_str().expect("a reason");
            assert!(
                recorded == "caller_gone" || recorded == reason,
                "{other:?} round {round}: {recorded}"
            );
            gone += u32::from(recorded == "caller_gone");
            assert_eq!(rig.spy().reads(), 0, "{other:?} round {round}");
        }
        println!(
            "CG07 {other:?}: 100 rounds, caller_gone {gone}, {reason} {}",
            100 - gone
        );
    }
}

#[test]
fn cg08_the_deadline_and_the_departure() {
    let rig = watched("example");
    let caller = Leaver::default();
    let call = start_leaving(&rig.service, 1, &caller, &default_read("8"));
    await_pending(&rig.service, 1);
    rig.clock.advance(WAIT_MS);
    caller.leave();
    reply(&call, NOTICED);
    let record = the_call(&rig.audit);
    let reason = record["reason"].as_str().expect("a reason");
    assert!(
        reason == "approval_timeout" || reason == "caller_gone",
        "{reason}"
    );
    assert_eq!(rig.spy().reads(), 0);
}

#[test]
fn cg09_others_are_untouched() {
    let rig = watched("example");
    let callers: Vec<Leaver> = (0..17).map(|_| Leaver::default()).collect();
    let calls: Vec<Receiver<String>> = callers
        .iter()
        .zip(1..)
        .map(|(caller, tag)| start_leaving(&rig.service, tag, caller, &default_read("9")))
        .collect();
    let waiting = await_pending(&rig.service, 17);
    for caller in &callers[..16] {
        caller.leave();
    }
    let still = await_pending(&rig.service, 1);
    let seventeenth = waiting
        .iter()
        .find(|(_, shown)| shown.caller == 17)
        .expect("the seventeenth")
        .0;
    assert_eq!(still[0].0, seventeenth);
    let t3 = denial(&default_read("9"));
    for call in &calls[..16] {
        assert_eq!(reply(call, PATIENCE), t3);
    }
    assert!(rig.service.owner_port().approve(seventeenth));
    let served = support::json(&reply(&calls[16], PATIENCE));
    assert_eq!(served["result"]["isError"], false, "{served}");
    assert_eq!(rig.spy().reads(), 1);
    let abandoned = rig
        .audit
        .of("call")
        .iter()
        .filter(|record| record["reason"] == "caller_gone")
        .count();
    assert_eq!(abandoned, 16);
}

#[test]
fn cg10_the_denial_is_the_one_denial() {
    let request = default_read("10");
    let t3 = denial(&request);
    // CG01.
    let rig = watched("example");
    assert_eq!(left_while_waiting(&rig, &request), t3);
    // CG03.
    let rig = watched("example");
    let caller = Leaver::default();
    caller.leave();
    assert_eq!(
        reply(&start_leaving(&rig.service, 1, &caller, &request), NOTICED),
        t3
    );
    // CG04.
    assert_eq!(approved_then_gone(&request).2, t3);
}

#[test]
fn cg11_a_caller_that_stays() {
    let rig = watched("example");
    let caller = Leaver::default();
    let call = start_leaving(&rig.service, 1, &caller, &default_read("11"));
    let request = await_pending(&rig.service, 1)[0].0;
    let started = Instant::now();
    while caller.asked() < 2 {
        assert!(started.elapsed() < NOTICED, "the wait did not ask");
        thread::sleep(Duration::from_millis(1));
    }
    assert!(rig.service.owner_port().approve(request));
    let served = support::json(&reply(&call, PATIENCE));
    assert_eq!(
        served["result"]["structuredContent"]["message"]["id"],
        "p-receipt-06"
    );
    assert_eq!((rig.spy().reads(), rig.spy().previews()), (1, 1));
    assert!(caller.asked() >= 3);
}

#[test]
fn cg12_a_record_that_cannot_be_written() {
    let (service, audit) = hooked(|line| {
        if line.contains("\"event\":\"call\"") {
            Err(io::Error::other("told to fail"))
        } else {
            Ok(())
        }
    });
    let caller = Leaver::default();
    let call = start_leaving(&service, 1, &caller, &default_read("1"));
    await_pending(&service, 1);
    caller.leave();
    assert_eq!(reply(&call, NOTICED), denial(&default_read("1")));
    let before = (service.provider().calls(), service.provider().previews());
    let next = start_leaving(&service, 2, &Leaver::default(), &default_read("2"));
    assert_eq!(reply(&next, NOTICED), denial(&default_read("2")));
    assert_eq!(
        (service.provider().calls(), service.provider().previews()),
        before
    );
    assert!(audit.of("call").is_empty());
}

/// The approval and the departure with nothing between them, so that either may come first: the
/// caller is still there when the owner starts to answer. A read is then right only if the last
/// check came before the departure (the residual window). Whatever the order, the record, the
/// reply, the owner's answer and the provider's count tell one story.
#[test]
fn cg13_both_at_once_tell_one_story() {
    let t3 = denial(&default_read("1"));
    let rig = watched("example");
    let (mut served, mut dropped, mut refused) = (0, 0, 0);
    for round in 0..300_u64 {
        let caller = Leaver::default();
        let call = start_leaving(&rig.service, 1, &caller, &default_read("1"));
        let request = await_pending(&rig.service, 1)[0].0;
        let before = rig.spy().reads();
        let barrier = Barrier::new(2);
        let answered = thread::scope(|scope| {
            let approving = scope.spawn(|| {
                barrier.wait();
                rig.service.owner_port().approve(request)
            });
            barrier.wait();
            // Spread over the time the approved call needs.
            for _ in 0..round * 40 {
                std::hint::spin_loop();
            }
            caller.leave();
            approving.join().expect("the approving thread")
        });
        let got = reply(&call, PATIENCE);
        let read = rig.spy().reads() - before;
        let calls = rig.audit.of("call");
        assert_eq!(calls.len() as u64, round + 1, "one record a call");
        let record = calls.last().expect("a record");
        let number = request.to_string();
        match (answered, read) {
            (true, 1) => {
                served += 1;
                assert_eq!(said(record), ("approved", "served", Some(&*number)));
                assert_ne!(got, t3);
            }
            (_, 0) => {
                *(if answered { &mut dropped } else { &mut refused }) += 1;
                assert_eq!(said(record), ("caller_gone", "abandoned", Some(&*number)));
                assert_eq!(got, t3);
            }
            other => panic!("round {round}: {other:?}"),
        }
        assert!(rig.service.owner_port().pending().is_empty());
    }
    println!("CG13: 300 rounds, served {served}, approved and dropped {dropped}, closed {refused}");
}

/// An interface that takes nothing, such as a console whose terminal is held: callers that come
/// and go must not pile up lines for it. One it was never told of needs no telling.
#[test]
fn cg14_callers_that_come_and_go_leave_nothing_behind() {
    let rig = watched("example");
    for round in 1..=20 {
        let caller = Leaver::default();
        let call = start_leaving(&rig.service, 1, &caller, &default_read("1"));
        let started = Instant::now();
        while rig.audit.of("approval_requested").len() < round {
            assert!(started.elapsed() < PATIENCE);
            thread::yield_now();
        }
        caller.leave();
        reply(&call, PATIENCE);
    }
    let left = rig.service.owner_port().events();
    assert!(left.is_empty(), "{} left", left.len());

    // One that a `list` has shown is told of, although its own line was not yet taken.
    left_while_waiting(&rig, &default_read("1"));
    assert!(matches!(
        rig.service.owner_port().events().as_slice(),
        [OwnerEvent::Pending(a, _), OwnerEvent::Closed(b, Closed::CallerGone)] if a == b
    ));
}
