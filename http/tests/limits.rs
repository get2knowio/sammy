//! HL01, HL02: every row of the table of limits (plan.md §5), held against a client that pushes
//! on it, while a local client is served (FR-041 to FR-044, SC-007).

#![cfg(unix)]

mod harness;

use std::io::Write;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use harness::{Connection, Response, World, read, search};
use sammy::mcp::MAX_LINE_BYTES;
use serde_json::{Value, json};

/// The local path is untouched by what the remote caller is doing.
fn local_is_served(world: &World) {
    let reply = world.service.local(&search());
    assert_eq!(reply["result"]["isError"], false, "{reply}");
}

/// `429` or `503` with a code that no denial of the policy uses.
fn limited(response: &Response, status: u16) {
    assert_eq!(
        response.status,
        status,
        "{}",
        String::from_utf8_lossy(&response.raw)
    );
    assert_eq!(
        response.json(),
        Some(json!({ "jsonrpc": "2.0", "id": 1,
                     "error": { "code": -32010, "message": "Limit reached" } }))
    );
}

/// Between four and a half and twenty seconds: the five seconds of a bound, on a slow machine.
fn about_five_seconds(started: Instant) {
    let taken = started.elapsed();
    assert!(
        taken > Duration::from_millis(4_500) && taken < Duration::from_secs(20),
        "{taken:?}"
    );
}

#[test]
fn hl01_the_thirty_third_connection_is_closed() {
    let mut world = World::start();
    let started = Instant::now();
    // Connections are taken in the order they were made.
    let held: Vec<Connection> = (0..31)
        .map(|_| Connection::open(world.http.address))
        .collect();
    // The last place is one: its request reaches the owner.
    let last = world.post(&read()).start();
    world.owner.pending();
    let refused = world.post(&search()).start().response();
    assert!(refused.is_none(), "{refused:?}");
    assert!(
        started.elapsed() < Duration::from_secs(4),
        "{:?}",
        started.elapsed()
    );
    local_is_served(&world);
    drop((held, last));
}

#[test]
fn hl02_headers_that_do_not_arrive_are_given_up() {
    let world = World::start();
    let mut connection = Connection::open(world.http.address);
    let started = Instant::now();
    connection.write(b"POST /mcp HTTP/1.1\r\nHost: ");
    local_is_served(&world);
    assert!(
        connection
            .response()
            .is_none_or(|response| response.status == 408)
    );
    about_five_seconds(started);
}

#[test]
fn hl02_a_slow_body_is_given_up_with_408() {
    let world = World::start();
    let request = world.post(&search());
    let mut connection = Connection::open(world.http.address);
    let started = Instant::now();
    connection.write(&request.head());
    connection.write(&request.body[..10]);
    local_is_served(&world);
    let response = connection.response().expect("an answer");
    assert_eq!(response.status, 408);
    assert!(response.body.is_empty());
    about_five_seconds(started);
    let counted = world.http.stop().counts;
    assert_eq!(counted["slow"], 1);
    assert_eq!(world.service.stop().0, 1);
}

/// A body without an end: chunks until the program closes. It is answered, and what it sent is
/// not kept.
#[test]
fn hl02_a_body_that_never_ends_is_refused() {
    let world = World::start();
    let head = String::from_utf8(world.post(b"").head())
        .expect("text")
        .replace("Content-Length: 0\r\n", "Transfer-Encoding: chunked\r\n")
        .into_bytes();
    let mut connection = Connection::open(world.http.address);
    connection.write(&head);
    let mut writer = connection.0.try_clone().expect("a second handle");
    let started = Instant::now();
    let sending = std::thread::spawn(move || {
        let mut chunk = b"4000\r\n".to_vec();
        chunk.resize(chunk.len() + 0x4000, b' ');
        chunk.extend_from_slice(b"\r\n");
        let mut sent = 0_usize;
        while writer.write_all(&chunk).is_ok() {
            sent += 0x4000;
            assert!(sent < 1 << 30, "the program took a gigabyte");
        }
        sent
    });
    local_is_served(&world);
    let response = connection.response();
    // The connection closes with bytes unread, which can lose the answer on its way.
    if let Some(response) = &response {
        assert!([408, 413].contains(&response.status), "{}", response.status);
    }
    let sent = sending.join().expect("the sender");
    assert!(sent > MAX_LINE_BYTES, "{sent}");
    assert!(started.elapsed() < Duration::from_secs(20));
    let counted = world.http.stop().counts;
    assert_eq!(counted["size"] + counted["slow"], 1, "{counted:?}");
    assert_eq!(world.service.stop().0, 1);
}

#[test]
fn hl02_a_header_block_over_sixteen_kibibytes_is_refused() {
    let world = World::start();
    let under = world
        .post(&search())
        .add("X-Long", &"a".repeat(12 * 1024))
        .send();
    assert_eq!(under.status, 200);
    let over = world.post(&search()).add("X-Long", &"a".repeat(17 * 1024));
    let response = over.start().response();
    // Closed with bytes unread, which can lose the answer on its way.
    if let Some(response) = response {
        assert_eq!(response.status, 431);
    }
    local_is_served(&world);
    world.http.stop();
    assert_eq!(world.service.stop().0, 2);
}

#[test]
fn hl02_a_body_of_the_bound_is_served_and_one_byte_more_is_not() {
    let world = World::start();
    let mut body = search();
    body.resize(MAX_LINE_BYTES, b' ');
    assert_eq!(world.send(&body).reply()["result"]["isError"], false);
    body.push(b' ');
    let response = world.send(&body);
    assert_eq!(response.status, 413);
    assert_eq!(
        response.json(),
        Some(json!({ "jsonrpc": "2.0",
                     "error": { "code": -32600, "message": "Invalid request" } }))
    );
    local_is_served(&world);
    world.http.stop();
    assert_eq!(world.service.stop().0, 2);
}

#[test]
fn hl02_one_request_to_a_connection() {
    let world = World::start();
    let request = world.post(&search());
    let mut bytes = request.head();
    bytes.extend_from_slice(&request.body);
    let mut twice = bytes.clone();
    twice.extend_from_slice(&bytes);
    let mut connection = Connection::open(world.http.address);
    connection.write(&twice);
    let response = connection.response().expect("an answer");
    assert_eq!(response.status, 200);
    assert_eq!(response.header("connection"), Some("close"));
    let answers = String::from_utf8_lossy(&response.raw)
        .matches("HTTP/1.1")
        .count();
    assert_eq!(answers, 1);
    world.http.stop();
    assert_eq!(world.service.stop().0, 1);
}

/// The service's own 32 places for the access point: `503`.
#[test]
fn hl01_the_services_remote_places_are_all_taken() {
    let world = World::start();
    let held: Vec<UnixStream> = (0..32)
        .map(|_| UnixStream::connect(&world.service.remote).expect("a connection"))
        .collect();
    limited(&world.send(&search()), 503);
    local_is_served(&world);
    drop(held);
    assert_eq!(world.http.stop().counts["busy"], 1);
}

#[test]
fn hl01_the_sixty_first_call_of_a_minute_is_refused() {
    let world = World::start();
    for _ in 0..60 {
        assert_eq!(world.send(&search()).status, 200);
    }
    limited(&world.send(&search()), 429);
    local_is_served(&world);
    assert_eq!(world.http.stop().counts["limit"], 1);
    assert_eq!(world.service.stop().0, 61);
}

#[test]
fn hl01_the_third_waiting_request_is_refused() {
    let mut world = World::start();
    let first = world.post(&read()).start();
    world.owner.pending();
    let second = world.post(&read()).start();
    world.owner.pending();
    limited(&world.send(&read()), 429);
    assert_eq!(world.owner.waiting(), 2);
    local_is_served(&world);
    drop((first, second));
}

#[test]
fn hl01_the_seventh_request_put_before_the_owner_in_a_minute_is_refused() {
    let mut world = World::start();
    for _ in 0..6 {
        let mut connection = world.post(&read()).start();
        let (id, _) = world.owner.pending();
        world.owner.send(&format!("deny {id}"));
        assert_eq!(world.owner.line()["ok"], "deny");
        assert_eq!(world.owner.closed(&id), "denied_by_owner");
        assert_eq!(connection.response().expect("an answer").status, 200);
    }
    limited(&world.send(&read()), 429);
    assert_eq!(world.owner.waiting(), 0);
    local_is_served(&world);
}

#[test]
fn hl01_there_are_at_most_thirty_two_clients() {
    let mut world = World::start();
    for number in 1..32 {
        world.owner.add(&format!("c{number}"));
    }
    let refused: Value = world.owner.tell("client add one-more");
    assert_eq!(refused["error"], "too_many_clients", "{refused}");
}
