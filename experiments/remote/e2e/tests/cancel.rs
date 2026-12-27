//! RC: cancelling and deadlines (contracts/scenario-matrix.md §7).
//!
//! **Observed difference** (RC02, RC03): a cancelled read stays waiting for the owner, because
//! the product does not notice that its caller's connection closed, and an approval given then
//! makes it read the message once. No reply reaches anyone.

#![cfg(unix)]

use sammy_remote_e2e::peers::{FakeDevice, Remote};
use sammy_remote_e2e::{
    Gateway, Owner, ServiceSetup, World, device_saw, read_arguments, search_arguments,
};
use sammy_remote_link::frame::Frame;
use serde_json::Value;

fn fake(deadline: Option<u64>) -> (Gateway, FakeDevice, String) {
    let mut gateway = Gateway::start(deadline);
    let offer = gateway.offer();
    let device = FakeDevice::new(&offer, "fake-device");
    assert!(device.enrol(&offer));
    let credential = gateway.paired().credential;
    (gateway, device, credential)
}

fn call_id(frame: Option<Frame>) -> String {
    match frame {
        Some(Frame::Call { id, .. }) => id,
        other => panic!("not a call: {other:?}"),
    }
}

#[test]
fn rc01_a_caller_that_leaves_cancels_on_the_link() {
    let (mut gateway, device, credential) = fake(None);
    let remote = Remote::new(&gateway.http);
    let mut link = device.link().expect("a link");
    gateway.link_is("p-1", "up");
    let call = remote.start_call(&credential, "mail.search", &search_arguments());
    let id = call_id(link.recv());
    call.abandon();
    assert!(matches!(link.recv(), Some(Frame::Cancel { id: got }) if got == id));
    gateway.saw("request outcome=cancelled");
}

#[test]
fn rc02_a_caller_that_leaves_while_a_read_waits() {
    let mut world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let mut owner = Owner::greet(&world.sammy);
    let credential = world.paired.credential.clone();
    let call = remote.start_call(&credential, "mail.read", &read_arguments());
    let (id, _) = owner.pending();
    call.abandon();
    world.gateway.saw("request outcome=cancelled");
    device_saw(&mut world.device, "request outcome=cancelled");
    assert_eq!(
        owner.waiting(),
        1,
        "the product closes it now: update the record"
    );
    owner.approve(&id);
    let reply = remote.call(&credential, "mail.search", &search_arguments());
    assert!(reply["result"].is_object(), "{reply}");
    assert_eq!(world.sammy.stop(), 2);
}

#[test]
fn rc03_a_deadline_ends_a_waiting_read() {
    let mut world = World::start(
        &ServiceSetup {
            extra: vec!["--approval-wait", "60"],
            ..ServiceSetup::default()
        },
        Some(8),
    );
    let remote = Remote::new(&world.gateway.http);
    let mut owner = Owner::greet(&world.sammy);
    let reply = remote.call(&world.paired.credential, "mail.read", &read_arguments());
    assert_eq!(reply["error"]["code"], -32002, "{reply}");
    assert_eq!(reply["error"]["data"], Value::Null);
    let (id, _) = owner.pending();
    // The connector ends the exchange, on the cancel or on its own timer.
    world.device.stderr.until(|line| {
        line.ends_with("request outcome=cancelled") || line.ends_with("request outcome=expired")
    });
    assert_eq!(
        owner.waiting(),
        1,
        "the product closes it now: update the record"
    );
    owner.deny(&id);
    assert_eq!(world.sammy.stop(), 0);
}

#[test]
fn rc04_a_device_that_never_answers() {
    let (mut gateway, device, credential) = fake(Some(1));
    let remote = Remote::new(&gateway.http);
    let mut link = device.link().expect("a link");
    gateway.link_is("p-1", "up");
    let call = remote.start_call(&credential, "mail.search", &search_arguments());
    let id = call_id(link.recv());
    assert_eq!(remote.finish(call)["error"]["code"], -32002);
    assert!(matches!(link.recv(), Some(Frame::Cancel { id: got }) if got == id));
    gateway.saw("request outcome=deadline");
}

/// No credential, a wrong one and a malformed header all get the same answer.
#[test]
fn a_request_without_an_active_credential_is_401() {
    let (gateway, _device, credential) = fake(None);
    let remote = Remote::new(&gateway.http);
    let wrong = format!("Bearer {}", "0".repeat(64));
    let other_scheme = format!("Basic {credential}");
    let body = sammy_remote_e2e::request_line("tools/list", &serde_json::json!({}));
    for headers in [
        vec![],
        vec![("authorization", wrong.as_str())],
        vec![("authorization", credential.as_str())],
        vec![("authorization", other_scheme.as_str())],
        vec![("authorization", "Bearer ")],
    ] {
        let reply = remote.post(&headers, body.clone());
        assert_eq!(reply.status, 401, "{headers:?}");
        assert_eq!(reply.authenticate.as_deref(), Some("Bearer"));
        assert!(reply.body.is_empty());
    }
}
