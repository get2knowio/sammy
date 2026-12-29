//! RL: the local path is as it was (contracts/scenario-matrix.md §9). RL05 is a check of the
//! repository, made at the root.

#![cfg(unix)]

use sammy_remote_e2e::peers::Remote;
use sammy_remote_e2e::{
    Owner, Sammy, ServiceSetup, World, parse, read_arguments, request_line, root_fixture,
    search_arguments,
};
use serde_json::{Value, json};

/// Nothing but the product's own lines, from start to stop.
fn assert_products_lines(lines: &[String]) {
    assert_eq!(lines.first().map(String::as_str), Some("sammy: serving"));
    assert!(
        lines.iter().all(|line| line.starts_with("sammy: ")),
        "{lines:?}"
    );
    assert!(
        lines
            .last()
            .is_some_and(|l| l.starts_with("sammy: stopped provider_calls="))
    );
    let remote = ["gateway", "remote", "pairing", "link"];
    assert!(lines.iter().all(|l| remote.iter().all(|w| !l.contains(w))));
}

/// The local answers to the search cases, a refusal and a listing.
fn answers(sammy: &Sammy) -> Vec<Value> {
    let text = std::fs::read_to_string(root_fixture("mail/cases.json")).expect("cases");
    let call = |tool: &str, arguments: &Value| {
        request_line(
            "tools/call",
            &json!({ "name": tool, "arguments": arguments }),
        )
    };
    let mut lines: Vec<String> = parse(&text)["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .map(|case| call("mail.search", &case["request"]))
        .collect();
    lines.push(call("mail.send", &json!({})));
    lines.push(request_line("tools/list", &json!({})));
    lines.iter().map(|line| sammy.local(line)).collect()
}

fn expected_ids() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let text = std::fs::read_to_string(root_fixture("mail/cases.json")).expect("cases");
    let replies = answers(&sammy);
    for (case, reply) in parse(&text)["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .zip(replies)
    {
        // The example policy binds the personal inbox alone.
        let ids = case["expect"]["ids"].as_array();
        let Some(ids) = ids.filter(|_| case["request"]["mailbox"] == "personal-inbox") else {
            continue;
        };
        let got: Vec<&Value> = reply["result"]["structuredContent"]["messages"]
            .as_array()
            .expect("messages")
            .iter()
            .map(|m| &m["id"])
            .collect();
        assert_eq!(got, ids.iter().collect::<Vec<_>>(), "{}", case["label"]);
    }
    let (_, lines) = sammy.stop_with_diagnostics();
    assert_products_lines(&lines);
}

#[test]
fn rl01_no_gateway_no_connector() {
    expected_ids();
}

#[test]
fn rl02_linked_killed_and_restarted() {
    let alone = Sammy::start(&ServiceSetup::default());
    let baseline = answers(&alone);
    let world = World::start(&ServiceSetup::default(), None);
    assert_eq!(answers(&world.sammy), baseline, "linked");
    let (http, link) = (world.gateway.http.clone(), world.gateway.link.clone());
    let (directory, _) = world.gateway.stop();
    assert_eq!(answers(&world.sammy), baseline, "gateway gone");
    let mut gateway = sammy_remote_e2e::Gateway::start_in(directory, &http, &link, None);
    gateway.link_is(&world.paired.pairing, "up");
    assert_eq!(answers(&world.sammy), baseline, "gateway back");
    drop(world.device);
    let (_, lines) = world.sammy.stop_with_diagnostics();
    assert_products_lines(&lines);
}

#[test]
fn rl03_a_killed_connector_does_not_stop_the_service() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let mut owner = Owner::greet(&world.sammy);
    let call = remote.start_call(&world.paired.credential, "mail.read", &read_arguments());
    let (id, _) = owner.pending();
    drop(world.device);
    remote.finish(call);
    let reply = world.sammy.local(&request_line(
        "tools/call",
        &json!({ "name": "mail.search", "arguments": search_arguments() }),
    ));
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    owner.deny_or_gone(&id);
    assert_eq!(world.sammy.stop(), 1);
}

#[test]
fn rl04_a_second_service_is_not_reached() {
    let world = World::start(&ServiceSetup::default(), None);
    let second = Sammy::start(&ServiceSetup::default());
    let before = second.records().len();
    let remote = Remote::new(&world.gateway.http);
    remote.tools(&world.paired.credential);
    let reply = remote.call(&world.paired.credential, "mail.search", &search_arguments());
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    assert_eq!(second.records().len(), before);
    assert_eq!(second.stop(), 0);
}
