//! The bounds the service keeps for remote callers (spec 012, scenario-matrix.md §1, RE04 and
//! RL01 to RL04), each while a local search through `sammy bridge`'s own endpoint succeeds.

#![cfg(unix)]

mod harness;
mod support;

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use harness::owner::{await_pending, tell};
use harness::process::{Process, TempDir};
use harness::remote::{Answer, Connection, LIKE_LOCAL, Remote, frame, with_remote};
use harness::{default_read, default_request, list};
use sammy::endpoint;
use sammy::limits::{ASKED_PER_MINUTE, CALLS_PER_MINUTE, WAITING_AT_ONCE};
use serde_json::Value;

/// A [`Remote`] with the local endpoint of the same service served too.
struct Both {
    remote: Remote,
    local: TempDir,
}

fn both() -> Both {
    let remote = Remote::start(&with_remote(LIKE_LOCAL));
    let local = TempDir::new();
    let listener = endpoint::open(&local.socket()).expect("the local socket");
    let service = Arc::clone(remote.service());
    thread::spawn(move || endpoint::serve(&listener, &service));
    Both { remote, local }
}

impl Both {
    /// A search through the real `sammy bridge`, which must be served.
    fn local_search_succeeds(&self) {
        let mut bridge = Process::start(
            [
                "bridge".into(),
                "--endpoint".into(),
                self.local.socket().into_os_string(),
            ],
            &[],
        );
        bridge.send(&default_request("99"));
        let reply = harness::support_json(&bridge.reply());
        assert_eq!(reply["result"]["isError"], false, "{reply}");
        assert_eq!(bridge.finish().status, 0);
    }
}

fn limit(which: &str) -> Answer {
    Answer {
        word: "limit".to_owned(),
        bytes: which.as_bytes().to_vec(),
    }
}

/// The records of one event, once there are `count` of them.
fn records(remote: &Remote, event: &str, count: usize) -> Vec<Value> {
    let started = Instant::now();
    loop {
        let found = remote.rig.audit.of(event);
        if found.len() >= count {
            return found;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "{event}: {found:?}"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn re04_a_thirty_third_connection_is_busy_and_local_places_are_untouched() {
    let both = both();
    let mut owner = both.remote.owner();
    // Thirty-two requests waiting for the owner hold the thirty-two places for as long as the
    // test likes: sixteen clients with two each.
    let mut held = Vec::new();
    for n in 0..endpoint::MAX_REMOTE_CONNECTIONS / WAITING_AT_ONCE {
        let token = Remote::add(&mut owner, &format!("c{n}"));
        for _ in 0..WAITING_AT_ONCE {
            held.push(Connection::send(
                &both.remote.socket(),
                &frame(&token, default_read("1").as_bytes()),
            ));
            await_pending(both.remote.service(), held.len());
        }
    }
    assert_eq!(held.len(), endpoint::MAX_REMOTE_CONNECTIONS);
    let mut over = Connection::send(&both.remote.socket(), b"");
    assert_eq!(
        over.answer(),
        Some(Answer {
            word: "busy".to_owned(),
            bytes: Vec::new()
        })
    );
    // All sixteen local places are still there.
    let mut locals: Vec<Process> = (0..endpoint::MAX_CONNECTIONS)
        .map(|_| {
            Process::start(
                [
                    "bridge".into(),
                    "--endpoint".into(),
                    both.local.socket().into_os_string(),
                ],
                &[],
            )
        })
        .collect();
    for bridge in &mut locals {
        bridge.send(&default_request("99"));
        let reply = harness::support_json(&bridge.reply());
        assert_eq!(reply["result"]["isError"], false, "{reply}");
    }
    let full = records(&both.remote, "limit_reached", 1);
    assert_eq!(full[0]["caller"], "service");
    assert_eq!(full[0]["reason"], "connection_limit");
    assert_eq!(full[0]["count"], 1);
    // A held request is still answered: its place was held.
    tell(&mut owner, "deny a-1");
    assert_eq!(held[0].answer().expect("an answer").word, "reply");
    drop(locals);
}

/// Callers that say nothing hold the thirty-two places for five seconds and no longer.
#[test]
fn re04_silent_connections_give_their_places_back() {
    let both = both();
    let token = both.remote.register("laptop-agent");
    let silent: Vec<Connection> = (0..endpoint::MAX_REMOTE_CONNECTIONS)
        .map(|_| Connection::open(&both.remote.socket()))
        .collect();
    let started = Instant::now();
    assert_eq!(both.remote.call(&token, &default_request("1")).word, "busy");
    both.local_search_succeeds();
    while both.remote.call(&token, &default_request("1")).word == "busy" {
        assert!(started.elapsed() < Duration::from_secs(20), "still busy");
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(both.remote.rig.spy().calls(), 2, "one local, one remote");
    drop(silent);
}

#[test]
fn rl01_the_sixty_first_call_of_a_minute_is_refused() {
    let both = both();
    let token = both.remote.register("laptop-agent");
    let other = both.remote.register("other");
    for n in 0..CALLS_PER_MINUTE {
        let answer = both.remote.call(&token, &default_request("1"));
        assert_eq!(answer.word, "reply", "call {n}");
    }
    let calls = both.remote.rig.spy().calls();
    assert_eq!(calls, CALLS_PER_MINUTE as u64);
    assert_eq!(
        both.remote.call(&token, &default_request("1")),
        limit("calls")
    );
    assert_eq!(both.remote.call(&token, &list("2")), limit("calls"));
    assert_eq!(both.remote.rig.spy().calls(), calls);
    assert_eq!(both.remote.rig.audit.of("call").len(), CALLS_PER_MINUTE);
    both.local_search_succeeds();
    assert_eq!(
        both.remote.call(&other, &default_request("1")).word,
        "reply"
    );
    // A minute after the first call there is room again.
    both.remote.rig.clock.advance(60_000);
    assert_eq!(
        both.remote.call(&token, &default_request("1")).word,
        "reply"
    );
}

#[test]
fn rl02_the_third_waiting_request_of_a_client_is_refused() {
    let both = both();
    let token = both.remote.register("laptop-agent");
    let other = both.remote.register("other");
    let mut owner = both.remote.owner();
    let socket = both.remote.socket();
    let mut waiting = Vec::new();
    for n in 1..=WAITING_AT_ONCE {
        waiting.push(Connection::send(
            &socket,
            &frame(&token, default_read("1").as_bytes()),
        ));
        await_pending(both.remote.service(), n);
    }
    let previews = both.remote.rig.spy().previews();
    assert_eq!(
        both.remote.call(&token, &default_read("3")),
        limit("waiting")
    );
    assert_eq!(both.remote.rig.spy().previews(), previews);
    assert_eq!(
        both.remote.rig.audit.of("approval_requested").len(),
        WAITING_AT_ONCE
    );
    // A search is not put before the owner, and another client has its own two.
    assert_eq!(
        both.remote.call(&token, &default_request("4")).word,
        "reply"
    );
    waiting.push(Connection::send(
        &socket,
        &frame(&other, default_read("5").as_bytes()),
    ));
    await_pending(both.remote.service(), WAITING_AT_ONCE + 1);
    both.local_search_succeeds();
    let said = records(&both.remote, "limit_reached", 1);
    assert_eq!(said[0]["caller"], "remote-laptop-agent");
    assert_eq!(said[0]["reason"], "waiting_limit");
    // One answered, one place free again.
    tell(&mut owner, "deny a-1");
    waiting.remove(0).answer();
    waiting.push(Connection::send(
        &socket,
        &frame(&token, default_read("6").as_bytes()),
    ));
    await_pending(both.remote.service(), WAITING_AT_ONCE + 1);
}

#[test]
fn rl03_asking_and_leaving_reaches_the_owner_at_most_six_times_a_minute() {
    let both = both();
    let token = both.remote.register("laptop-agent");
    let _owner = both.remote.owner();
    for n in 0..ASKED_PER_MINUTE {
        let connection = Connection::send(
            &both.remote.socket(),
            &frame(&token, default_read("1").as_bytes()),
        );
        await_pending(both.remote.service(), 1);
        drop(connection);
        await_pending(both.remote.service(), 0);
        assert_eq!(both.remote.rig.spy().previews(), n as u64 + 1);
    }
    for _ in 0..3 {
        assert_eq!(both.remote.call(&token, &default_read("1")), limit("asked"));
    }
    assert_eq!(both.remote.rig.spy().previews(), ASKED_PER_MINUTE as u64);
    assert_eq!(
        both.remote.rig.audit.of("approval_requested").len(),
        ASKED_PER_MINUTE
    );
    both.local_search_succeeds();
}

#[test]
fn rl04_one_record_at_the_first_and_one_at_the_minutes_end() {
    let both = both();
    let token = both.remote.register("laptop-agent");
    let unknown = sammy::clients::token_of(&"0".repeat(64));
    for _ in 0..5 {
        assert_eq!(both.remote.call(&unknown, "x").word, "credential");
    }
    for _ in 0..CALLS_PER_MINUTE + 4 {
        both.remote.call(&token, &list("1"));
    }
    let refused = records(&both.remote, "credentials_refused", 1);
    let reached = records(&both.remote, "limit_reached", 1);
    assert_eq!((refused.len(), reached.len()), (1, 1));
    assert_eq!(refused[0]["count"], 1);
    assert_eq!(reached[0]["count"], 1);
    assert_eq!(reached[0]["caller"], "remote-laptop-agent");
    assert_eq!(reached[0]["reason"], "rate_limit");
    both.local_search_succeeds();
    // The end of the minute is noticed with nobody calling.
    both.remote.rig.clock.advance(60_000);
    let refused = records(&both.remote, "credentials_refused", 2);
    let reached = records(&both.remote, "limit_reached", 2);
    assert_eq!(refused[1]["count"], 5);
    assert_eq!(reached[1]["count"], 4);
    thread::sleep(Duration::from_millis(600));
    assert_eq!(both.remote.rig.audit.of("credentials_refused").len(), 2);
    assert_eq!(both.remote.rig.audit.of("limit_reached").len(), 2);
    // A minute with one refusal has one record.
    both.remote.call(&unknown, "x");
    records(&both.remote, "credentials_refused", 3);
    both.remote.rig.clock.advance(60_000);
    thread::sleep(Duration::from_millis(600));
    assert_eq!(both.remote.rig.audit.of("credentials_refused").len(), 3);
}
