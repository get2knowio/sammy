//! HO01, HO02, HF01: the owner's remote rules decide, and the local path does not change.

#![cfg(unix)]

mod harness;

use harness::{
    Http, LIKE_LOCAL, Owner, Process, SAMMY_HTTP, Service, World, read, request, search,
};
use serde_json::json;

#[test]
fn ho01_without_remote_rules_everything_is_denied() {
    let mut world = World::with(None);
    let listed = world.send(&request("1", "tools/list", &json!({}))).reply();
    assert_eq!(listed["result"]["tools"], json!([]));
    for body in [search(), read()] {
        let reply = world.send(&body).reply();
        assert_eq!(reply["error"]["message"], "Unknown tool", "{reply}");
    }
    assert_eq!(world.owner.waiting(), 0);
    // The local path is granted what it was.
    let local = world.service.local(&request("1", "tools/list", &json!({})));
    assert_eq!(local["result"]["tools"].as_array().map(Vec::len), Some(2));
    world.http.stop();
    assert_eq!(world.service.stop().0, 0);
}

#[test]
fn ho02_an_allow_rule_serves_a_read_and_an_ask_rule_asks() {
    let rules = r#"[{"id": "remote-read", "operation": "mail.read", "effect": "allow"}]"#;
    let mut world = World::with(Some(rules));
    let reply = world.send(&read()).reply();
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    assert_eq!(world.owner.waiting(), 0);
    let asked = world
        .service
        .records()
        .iter()
        .filter(|record| record["event"] == "approval_requested")
        .count();
    assert_eq!(asked, 0);

    let mut world = World::with(Some(LIKE_LOCAL));
    let mut connection = world.post(&read()).start();
    let (id, shown) = world.owner.pending();
    assert_eq!(shown["caller"], "remote-agent");
    world.owner.approve(&id);
    let reply = connection.response().expect("an answer").reply();
    assert_eq!(reply["result"]["isError"], false, "{reply}");
}

#[test]
fn hf01_the_stdio_path_is_unchanged_beside_the_access_point() {
    let service = Service::start(Some(LIKE_LOCAL));
    let mut owner = Owner::greet(&service);
    let token = owner.add("agent");
    let before = service.local(&search());

    // While it runs and serves.
    let http = Http::start(&service.remote);
    let over_http = harness::Request::post(http.address, &token, &search())
        .send()
        .reply();
    assert_eq!(over_http, before);
    assert_eq!(service.local(&search()), before);

    // After it is killed.
    http.kill();
    assert_eq!(service.local(&search()), before);

    // When it cannot start.
    let mut failed = Process::start(
        SAMMY_HTTP.as_ref(),
        &[
            "--listen".into(),
            "0.0.0.0:0".into(),
            "--service".into(),
            service.remote.clone().into(),
        ],
    );
    assert_eq!(failed.wait(), 64);
    assert_eq!(service.local(&search()), before);
}

/// With the service stopped every request is unavailable, the list included: nothing is
/// answered from memory.
#[test]
fn a_stopped_service_is_unavailable_and_nothing_is_kept() {
    let mut world = World::start();
    let list = request("1", "tools/list", &json!({}));
    assert_eq!(world.send(&list).status, 200);
    assert_eq!(world.send(&search()).status, 200);
    world.service.kill();
    for body in [list, search(), request("1", "server/discover", &json!({}))] {
        let response = world.send(&body);
        assert_eq!(response.status, 503);
        assert_eq!(
            response.json(),
            Some(json!({ "jsonrpc": "2.0", "id": 1,
                         "error": { "code": -32603, "message": "Unavailable" } }))
        );
    }
    let counted = world.http.stop();
    assert_eq!(counted.counts["unavailable"], 3);
    let said = counted
        .stderr
        .iter()
        .filter(|line| *line == "sammy-http: the service cannot be reached")
        .count();
    assert_eq!(said, 1, "{:?}", counted.stderr);
}
