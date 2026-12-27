//! RN and RS04: an allow-list removes and never adds (contracts/scenario-matrix.md §4).

#![cfg(unix)]

use sammy_remote_e2e::peers::Remote;
use sammy_remote_e2e::{
    Gateway, ServiceSetup, World, device_stopped, gateway_stopped, request_line, search_arguments,
};
use serde_json::{Value, json};

fn member(reply: &Value) -> Value {
    match reply.get("result") {
        Some(result) => json!({ "result": result }),
        None => json!({ "error": reply["error"] }),
    }
}

fn local_names(world: &World) -> Vec<String> {
    let reply = world.sammy.local(&request_line("tools/list", &json!({})));
    reply["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn rn01_a_tool_outside_the_list_is_unknown_and_the_device_is_not_asked() {
    let mut world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let credential = world.paired.credential.clone();
    world.gateway.allow(&world.paired.pairing, "mail.search");
    assert_eq!(remote.tools(&credential), ["mail.search"]);
    let reply = remote.call(
        &credential,
        "mail.read",
        &json!({ "mailbox": "personal-inbox", "id": "p-receipt-06" }),
    );
    assert_eq!(reply["error"]["code"], -32602, "{reply}");
    assert_eq!(reply["error"]["message"], "Unknown tool");
    world.gateway.saw("request outcome=narrowed");
    let ended = world.device.finish();
    // The one bridge is the list's.
    assert_eq!(device_stopped(&ended), (1, 1));
    assert_eq!(world.sammy.stop(), 0);
}

#[test]
fn rn02_and_rs04_a_name_in_the_list_adds_no_authority() {
    let mut world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let credential = world.paired.credential.clone();
    let local = local_names(&world);
    for allow in [
        "mail.search",
        "mail.search,mail.send,mail.delete,shell.run",
        "mail.send",
        "*",
    ] {
        world.gateway.allow(&world.paired.pairing, allow);
        let listed = remote.tools(&credential);
        assert!(
            listed.iter().all(|name| local.contains(name)),
            "{allow}: {listed:?}"
        );
    }
    world.gateway.allow(
        &world.paired.pairing,
        "mail.search,mail.send,mail.delete,shell.run",
    );
    assert_eq!(remote.tools(&credential), ["mail.search"]);
    for tool in ["mail.send", "mail.delete", "shell.run"] {
        let far = member(&remote.call(&credential, tool, &json!({})));
        let near = member(&world.sammy.local(&request_line(
            "tools/call",
            &json!({ "name": tool, "arguments": {} }),
        )));
        assert_eq!(far, near, "{tool}");
        assert_eq!(far["error"]["code"], -32602);
    }
    assert_eq!(world.sammy.stop(), 0);
}

#[test]
fn rn03_a_star_is_everything_the_device_lists() {
    let mut world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let credential = world.paired.credential.clone();
    world.gateway.allow(&world.paired.pairing, "mail.read");
    world.gateway.allow(&world.paired.pairing, "*");
    assert_eq!(remote.tools(&credential), local_names(&world));
    let reply = remote.call(&credential, "mail.search", &search_arguments());
    let near = world.sammy.local(&request_line(
        "tools/call",
        &json!({ "name": "mail.search", "arguments": search_arguments() }),
    ));
    assert_eq!(member(&reply), member(&near));
}

#[test]
fn rn04_the_list_survives_a_restart_of_the_gateway() {
    let mut world = World::start(&ServiceSetup::default(), None);
    world.gateway.allow(&world.paired.pairing, "mail.search");
    let (http, link) = (world.gateway.http.clone(), world.gateway.link.clone());
    let (directory, ended) = world.gateway.stop();
    assert!(gateway_stopped(&ended).1 >= 2);
    let mut gateway = Gateway::start_in(directory, &http, &link, None);
    gateway.link_is(&world.paired.pairing, "up");
    assert_eq!(gateway.list()[0]["allow"], json!(["mail.search"]));
    let remote = Remote::new(&gateway.http);
    assert_eq!(remote.tools(&world.paired.credential), ["mail.search"]);
    let _ = (&world.connector, &world.sammy, &world.device);
}
