//! HR01, HR02: the owner takes access away while a request waits (FR-018, FR-029, SC-006).

#![cfg(unix)]

mod harness;

use std::time::{Duration, Instant};

use harness::{World, read, search};

#[test]
fn hr01_revoking_a_client_closes_its_waiting_request_and_refuses_the_next() {
    let mut world = World::start();
    let other = world.owner.add("other");
    let mut waiting = world.post(&read()).start();
    let (id, _) = world.owner.pending();
    let revoked = Instant::now();
    world.owner.send("client revoke agent");
    // The notice and the reply may come in either order.
    let lines = [world.owner.line(), world.owner.line()];
    assert!(
        lines
            .iter()
            .any(|line| line["closed"]["id"] == id && line["closed"]["why"] == "client_revoked"),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line["ok"] == "client_revoked" && line["closed"] == 1)
    );
    let reply = waiting.response().expect("an answer").reply();
    assert!(
        revoked.elapsed() < Duration::from_secs(1),
        "{:?}",
        revoked.elapsed()
    );
    assert_eq!(
        reply["result"]["structuredContent"]["error"]["code"], "denied",
        "{reply}"
    );

    let response = world.send(&search());
    assert_eq!(response.status, 401);
    assert_eq!(response.header("www-authenticate"), Some("Bearer"));
    world.token = other;
    assert_eq!(world.send(&search()).status, 200);
    world.http.stop();
    assert_eq!(world.service.stop().0, 1);
}

#[test]
fn hr02_revoking_the_policy_stops_both_paths() {
    let mut world = World::start();
    assert_eq!(world.send(&search()).reply()["result"]["isError"], false);
    assert_eq!(world.owner.tell("revoke")["ok"], "revoke");
    let over_http = world.send(&search()).reply();
    assert_eq!(over_http["error"]["message"], "Unknown tool");
    assert_eq!(world.service.local(&search()), over_http);
    world.http.stop();
    assert_eq!(world.service.stop().0, 1);
}
