//! HP01, HP02, HP06: a request answered over HTTP is answered as over stdio (FR-064, SC-002).

#![cfg(unix)]

mod harness;

use harness::differences::DIFFERENCES;
use harness::{World, call, fixture, parse, request};
use serde_json::{Value, json};

fn cases(name: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(fixture(name)).expect("a fixture");
    parse(&text)["cases"].as_array().expect("cases").clone()
}

/// HP01, and the list and the discovery: what the SDK writes holds what the service wrote.
#[test]
fn hp01_every_search_case_the_list_and_the_discovery() {
    let cases = cases("mail/cases.json");
    assert_eq!(cases.len(), 23);
    let far = World::start();
    let near = World::start();
    for case in &cases {
        let body = call("mail.search", &case["request"]);
        let over_http = far.send(&body).reply();
        let over_stdio = near.service.local(&body);
        assert_eq!(over_http, over_stdio, "{}", case["label"]);
    }
    for method in ["tools/list", "server/discover"] {
        let body = request("7", method, &json!({}));
        let response = far.send(&body);
        assert_eq!(response.header("content-type"), Some("application/json"));
        let over_stdio = near.service.local(&body);
        assert!(over_stdio["result"].is_object(), "{method}");
        assert_eq!(response.reply(), over_stdio, "{method}");
    }
    far.http.stop();
    near.http.stop();
    let (far_calls, _) = far.service.stop();
    let (near_calls, _) = near.service.stop();
    assert_eq!(far_calls, near_calls);
    assert!(far_calls > 0);
}

/// HP02: the owner is asked for a remote read as for a local one, and answers at the console.
#[test]
fn hp02_every_read_case_approved() {
    let cases = cases("mail/read-cases.json");
    assert_eq!(cases.len(), 15);
    let run = |remotely: bool| {
        let mut world = World::start();
        let mut asked = 0;
        let replies: Vec<Value> = cases
            .iter()
            .map(|case| {
                let arguments = &case["request"];
                // The owner is asked about a message that the policy binds and holds.
                let asks =
                    case["expect"]["error"].is_null() && arguments["mailbox"] == "personal-inbox";
                let body = call("mail.read", arguments);
                // One client may put six requests a minute before the owner, so each asking
                // case is a client of its own.
                if remotely && asks {
                    asked += 1;
                    world.token = world.owner.add(&format!("reader-{asked}"));
                }
                if remotely {
                    let mut connection = world.post(&body).start();
                    if asks {
                        let (id, shown) = world.owner.pending();
                        assert_eq!(shown["caller"], format!("remote-reader-{asked}"));
                        world.owner.approve(&id);
                    }
                    connection.response().expect("an answer").reply()
                } else {
                    let mut bridge = world.service.bridge();
                    bridge.send(&body);
                    if asks {
                        let (id, _) = world.owner.pending();
                        world.owner.approve(&id);
                    }
                    parse(&bridge.stdout.line())
                }
            })
            .collect();
        world.http.stop();
        (replies, world.service.stop().0)
    };
    let (far, far_calls) = run(true);
    let (near, near_calls) = run(false);
    for ((near, far), case) in near.iter().zip(&far).zip(&cases) {
        assert_eq!(far, near, "{}", case["label"]);
    }
    assert!(near_calls >= 4);
    assert_eq!(far_calls, near_calls);
}

/// HP06: the list is exactly D1 to D6. A seventh needs a change here and in the record.
#[test]
fn hp06_the_differences_are_six() {
    let numbers: Vec<&str> = DIFFERENCES.iter().map(|(number, _)| *number).collect();
    assert_eq!(numbers, ["D1", "D2", "D3", "D4", "D5", "D6"]);
}
