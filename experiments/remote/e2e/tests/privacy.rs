//! RS01 and RS02 (contracts/scenario-matrix.md §10): loopback alone, and diagnostics that say
//! nothing of what passed through.

#![cfg(unix)]

use sammy_remote_e2e::build::programs;
use sammy_remote_e2e::peers::Remote;
use sammy_remote_e2e::{
    Connector, Owner, Process, Sammy, ServiceSetup, TempDir, World, assert_device_lines,
    assert_gateway_lines, confirmation, parse, read_arguments, request_line, root_fixture,
    search_arguments,
};
use serde_json::json;

#[test]
fn rs01_only_loopback_addresses_are_accepted() {
    let directory = TempDir::new();
    for address in ["0.0.0.0:0", "[::]:0", "192.0.2.1:0", "localhost:0"] {
        for (http, link) in [(address, "127.0.0.1:0"), ("127.0.0.1:0", address)] {
            let state = directory.join("gw");
            let ended = Process::start(
                &programs().gateway,
                &[
                    "--state".into(),
                    state.clone().into(),
                    "--http".into(),
                    http.into(),
                    "--link".into(),
                    link.into(),
                ],
            )
            .finish();
            assert_eq!(ended.status, 64, "{address}");
            assert!(ended.stdout.is_empty(), "something was bound");
            assert!(ended.stderr[0].starts_with("sammy-remote-gateway: usage: "));
            assert!(!state.exists());
        }
    }
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = sammy_remote_e2e::Gateway::start(None);
    let mut offer = gateway.offer();
    offer["offer"]["link"] = json!("192.0.2.1:9");
    let connector = Connector::new();
    let mut pair = connector.start_pair(&offer, &sammy, "demo-device");
    pair.send(&confirmation(&offer));
    let ended = pair.finish();
    assert_eq!(ended.status, 66);
    assert_eq!(ended.stderr, ["sammy-remote-device: offer cannot be used"]);
    assert!(!connector.state().exists());
}

#[test]
fn rs02_no_diagnostic_holds_what_passed_through() {
    let mut world = World::start(
        &ServiceSetup {
            extra: vec!["--approval-wait", "60"],
            ..ServiceSetup::default()
        },
        None,
    );
    let remote = Remote::new(&world.gateway.http);
    let credential = world.paired.credential.clone();
    let mut owner = Owner::greet(&world.sammy);
    remote.tools(&credential);
    remote.call(&credential, "mail.search", &search_arguments());
    remote.call(
        &credential,
        "mail.search",
        &json!({ "mailbox": "work-inbox" }),
    );
    for approve in [true, false] {
        let call = remote.start_call(&credential, "mail.read", &read_arguments());
        let (id, _) = owner.pending();
        if approve {
            owner.approve(&id);
        } else {
            owner.deny(&id);
        }
        remote.finish(call);
    }
    world.gateway.allow(&world.paired.pairing, "mail.search");
    remote.call(&credential, "mail.read", &read_arguments());
    remote.post(
        &[("authorization", "Bearer receipt-personal-inbox")],
        request_line("tools/list", &json!({})),
    );
    let code = world.gateway.offer()["offer"]["code"]
        .as_str()
        .expect("a code")
        .to_owned();
    let key =
        std::fs::read_to_string(world.connector.state().join("device-key.pem")).expect("the key");

    // A frame the device refuses, and a retirement.
    assert_eq!(world.connector.unpair().status, 0);
    remote.call(&credential, "mail.search", &search_arguments());
    world.gateway.retire(&world.paired.pairing);
    let device = world.device.wait();
    let (_, gateway) = world.gateway.stop();
    assert_device_lines(&device.stderr);
    assert_gateway_lines(&gateway.stderr);

    let store = parse(&std::fs::read_to_string(root_fixture("mail/store.json")).expect("a store"));
    let mut secrets = vec![
        credential,
        code,
        key.lines().nth(1).expect("the key's body").to_owned(),
        "receipt".to_owned(),
        "personal-inbox".to_owned(),
        "work-inbox".to_owned(),
    ];
    for message in store["messages"].as_array().expect("messages") {
        for value in [
            &message["id"],
            &message["subject"],
            &message["sender"]["name"],
            &message["sender"]["address"],
        ] {
            secrets.extend(value.as_str().filter(|t| !t.is_empty()).map(str::to_owned));
        }
    }
    let lines: Vec<&String> = device.stderr.iter().chain(&gateway.stderr).collect();
    assert!(lines.len() > 10);
    for line in lines {
        for secret in &secrets {
            assert!(!line.contains(secret.as_str()), "{line}");
        }
    }
}
