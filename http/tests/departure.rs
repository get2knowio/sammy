//! HD01 to HD03: a caller that leaves while its request waits for the owner (FR-034 to
//! FR-039, SC-005). Departure is end of input on the HTTP connection; `sammy-http` then drops
//! its connection to the service.

#![cfg(unix)]

mod harness;

use std::net::Shutdown;
use std::time::{Duration, Instant};

use harness::{Connection, PATIENCE, World, read};
use serde_json::Value;

/// The call records of the remote caller: outcome and reason.
fn calls(records: Vec<Value>) -> Vec<(String, String)> {
    records
        .iter()
        .filter(|record| record["event"] == "call")
        .map(|record| {
            assert_eq!(record["caller"], "remote-agent");
            (
                record["outcome"].as_str().unwrap_or("").to_owned(),
                record["reason"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect()
}

/// The request leaves the owner's list within a second, is recorded as abandoned, and a later
/// approval finds nothing.
fn gone(world: &mut World, id: &str, left: Instant) {
    assert_eq!(world.owner.closed(id), "caller_gone");
    assert!(
        left.elapsed() < Duration::from_secs(1),
        "{:?}",
        left.elapsed()
    );
    assert_eq!(world.owner.waiting(), 0);
    let late = world.owner.tell(&format!("approve {id}"));
    assert_eq!(late["error"], "not_pending", "{late}");
}

#[test]
fn hd01_a_caller_that_closes_is_noticed() {
    let mut world = World::start();
    let connection = world.post(&read()).start();
    let (id, _) = world.owner.pending();
    let left = Instant::now();
    drop(connection);
    gone(&mut world, &id, left);
    // The record can follow the owner's notice.
    let started = Instant::now();
    while calls(world.service.records()).is_empty() && started.elapsed() < PATIENCE {
        std::thread::yield_now();
    }
    assert_eq!(
        calls(world.service.records()),
        [("abandoned".to_owned(), "caller_gone".to_owned())]
    );
    world.http.stop();
    assert_eq!(world.service.stop().0, 0);
}

#[test]
fn hd02_a_half_close_is_a_departure() {
    let mut world = World::start();
    let mut connection = world.post(&read()).start();
    let (id, _) = world.owner.pending();
    let left = Instant::now();
    connection.0.shutdown(Shutdown::Write).expect("half closed");
    gone(&mut world, &id, left);
    // Nothing is said to a caller that has said it is done.
    assert!(connection.response().is_none());
    world.http.stop();
    assert_eq!(world.service.stop().0, 0);
}

/// Bytes sent behind the request do not hide the end of input, though they are never read as a
/// request: one, a second request, and more than the system holds for a reader that has stopped.
#[test]
fn hd03_bytes_behind_the_request_do_not_hide_the_departure() {
    let mut world = World::start();
    for behind in [
        b"\n".to_vec(),
        b"GET /mcp HTTP/1.1\r\n\r\n".to_vec(),
        vec![b'a'; 60_000],
    ] {
        let mut connection = world.post(&read()).start();
        let (id, _) = world.owner.pending();
        connection.write(&behind);
        assert_eq!(world.owner.waiting(), 1);
        let left = Instant::now();
        drop(connection);
        gone(&mut world, &id, left);
    }
    // The same in one write with the request.
    let request = world.post(&read());
    let mut bytes = request.head();
    bytes.extend_from_slice(&request.body);
    bytes.extend_from_slice(b"GET /mcp HTTP/1.1\r\n\r\n");
    let mut connection = Connection::open(world.http.address);
    connection.write(&bytes);
    let (id, _) = world.owner.pending();
    let left = Instant::now();
    drop(connection);
    gone(&mut world, &id, left);
    world.http.stop();
    assert_eq!(world.service.stop().0, 0);
}

/// A caller that keeps sending behind a request that waits is let go.
#[test]
fn hd03_a_caller_that_sends_without_end_behind_its_request_is_let_go() {
    let mut world = World::start();
    let mut connection = world.post(&read()).start();
    let (id, _) = world.owner.pending();
    let left = Instant::now();
    connection.write(&vec![b'a'; 1 << 20]);
    gone(&mut world, &id, left);
    world.http.stop();
    assert_eq!(world.service.stop().0, 0);
}

/// And bytes behind a request whose caller stays change nothing: it is answered, once.
#[test]
fn hd03_a_caller_that_stays_is_answered() {
    let mut world = World::start();
    let mut connection = world.post(&read()).start();
    let (id, _) = world.owner.pending();
    connection.write(b"GET /mcp HTTP/1.1\r\n\r\n");
    world.owner.approve(&id);
    let reply = connection.response().expect("an answer").reply();
    assert_eq!(reply["result"]["isError"], false, "{reply}");
}
