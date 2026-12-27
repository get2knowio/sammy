//! RV: the owner's revocation on the device governs remote calls
//! (contracts/scenario-matrix.md §8).
//!
//! RV04, a revocation while the provider is reading, is **not observed**: the in-memory
//! provider cannot be held from outside (the readiness record's NI-1).

#![cfg(unix)]

use sammy_remote_e2e::peers::Remote;
use sammy_remote_e2e::{
    Owner, ServiceSetup, TempDir, World, example_policy, own_fixture, parse, read_arguments,
    search_arguments,
};
use serde_json::{Value, json};

fn denied(reply: &Value) {
    assert_eq!(
        reply["result"]["structuredContent"]["error"],
        json!({ "code": "denied" }),
        "{reply}"
    );
}

#[test]
fn rv01_after_revoke_nothing_is_served_or_listed() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let credential = &world.paired.credential;
    let reply = remote.call(credential, "mail.search", &search_arguments());
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    let mut owner = Owner::greet(&world.sammy);
    assert_eq!(owner.tell("revoke")["ok"], "revoke");
    let reply = remote.call(credential, "mail.search", &search_arguments());
    // As a local client is answered after a revocation: the tool is no longer known.
    assert_eq!(reply["error"]["code"], -32602, "{reply}");
    assert!(remote.tools(credential).is_empty());
    assert_eq!(world.sammy.stop(), 1);
}

#[test]
fn rv02_revoke_closes_a_waiting_remote_read() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let mut owner = Owner::greet(&world.sammy);
    let call = remote.start_call(&world.paired.credential, "mail.read", &read_arguments());
    owner.pending();
    let first = owner.tell("revoke");
    let second = owner.line();
    let lines = [first, second];
    assert!(lines.iter().any(|l| l["ok"] == "revoke"), "{lines:?}");
    assert!(
        lines.iter().any(|l| l["closed"]["why"] == "revoked"),
        "{lines:?}"
    );
    denied(&remote.finish(call));
    assert_eq!(world.sammy.stop(), 0);
}

#[test]
fn rv03_a_reload_changes_what_a_remote_caller_gets() {
    let directory = TempDir::new();
    let policy = directory.join("policy.json");
    std::fs::copy(example_policy(), &policy).expect("a copy");
    let world = World::start(
        &ServiceSetup {
            policy: policy.clone(),
            ..ServiceSetup::default()
        },
        None,
    );
    let remote = Remote::new(&world.gateway.http);
    let credential = &world.paired.credential;
    let mut owner = Owner::greet(&world.sammy);
    let mut install = |from: std::path::PathBuf, revision: u64| {
        let mut document = parse(&std::fs::read_to_string(from).expect("a policy"));
        document["revision"] = revision.into();
        std::fs::write(&policy, document.to_string()).expect("replaced");
        assert_eq!(owner.tell("reload")["result"], "installed");
    };
    let names = || {
        let mut names = remote.tools(credential);
        names.sort();
        names
    };
    assert_eq!(names(), ["mail.read", "mail.search"]);
    install(own_fixture("policy-search-only.json"), 2);
    assert_eq!(names(), ["mail.search"]);
    let reply = remote.call(credential, "mail.read", &read_arguments());
    assert_eq!(reply["error"]["code"], -32602, "{reply}");
    install(example_policy(), 3);
    assert_eq!(names(), ["mail.read", "mail.search"]);
    denied(&remote.call(
        credential,
        "mail.read",
        &json!({ "mailbox": "work-inbox", "id": "x" }),
    ));
}
