//! RD: two devices, retirement, absence and reconnection (contracts/scenario-matrix.md §6).

#![cfg(unix)]

use sammy_remote_e2e::peers::{FakeDevice, Remote, rid};
use sammy_remote_e2e::{
    Connector, Gateway, Owner, Sammy, ServiceSetup, World, device_saw, device_stopped,
    gateway_stopped, own_fixture, parse, read_arguments, request_line, root_fixture,
    search_arguments,
};
use sammy_remote_link::frame::Frame;
use serde_json::{Value, json};

fn member(reply: &Value) -> Value {
    match reply.get("result") {
        Some(result) => json!({ "result": result }),
        None => json!({ "error": reply["error"] }),
    }
}

fn code(reply: &Value) -> i64 {
    reply["error"]["code"]
        .as_i64()
        .unwrap_or_else(|| panic!("no error: {reply}"))
}

/// Two services with different mail, one gateway, two connectors.
struct Two {
    a: (Sammy, Connector, sammy_remote_e2e::Process, String),
    b: (Sammy, Connector, sammy_remote_e2e::Process, String),
    gateway: Gateway,
}

fn two() -> Two {
    let mut gateway = Gateway::start(None);
    let mut start = |setup: ServiceSetup| {
        let sammy = Sammy::start(&setup);
        let connector = Connector::new();
        let paired = connector.pair(&mut gateway, &sammy, setup.device);
        let device = connector.run(&mut gateway, &sammy, &paired.pairing);
        (sammy, connector, device, paired.credential)
    };
    let a = start(ServiceSetup {
        device: "device-a",
        ..ServiceSetup::default()
    });
    let b = start(ServiceSetup {
        device: "device-b",
        store: own_fixture("store-b.json"),
        bodies: own_fixture("bodies-b.json"),
        ..ServiceSetup::default()
    });
    Two { a, b, gateway }
}

/// Every sender and subject of a store.
fn texts(path: std::path::PathBuf) -> Vec<String> {
    let store = parse(&std::fs::read_to_string(path).expect("a store"));
    store["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .flat_map(|m| [&m["subject"], &m["sender"]["name"], &m["sender"]["address"]])
        // A message may have no sender name, and an empty text would be found anywhere.
        .filter_map(|v| v.as_str().filter(|t| !t.is_empty()).map(str::to_owned))
        .collect()
}

#[test]
fn rd01_a_credential_reaches_its_own_device_alone() {
    let two = two();
    let remote = Remote::new(&two.gateway.http);
    let text = std::fs::read_to_string(root_fixture("mail/cases.json")).expect("cases");
    let a_texts = texts(root_fixture("mail/store.json"));
    let b_texts = texts(own_fixture("store-b.json"));
    assert!(a_texts.iter().all(|t| !b_texts.contains(t)));
    let mut seen = [false, false];
    for case in parse(&text)["cases"].as_array().expect("cases") {
        for (at, (side, others)) in [(&two.a, &b_texts), (&two.b, &a_texts)]
            .into_iter()
            .enumerate()
        {
            let arguments = &case["request"];
            let far = member(&remote.call(&side.3, "mail.search", arguments));
            let near = member(&side.0.local(&request_line(
                "tools/call",
                &json!({ "name": "mail.search", "arguments": arguments }),
            )));
            assert_eq!(far, near, "{}", case["label"]);
            let shown = far.to_string();
            for other in others.iter() {
                assert!(!shown.contains(other.as_str()), "{other}");
            }
            seen[at] |= far["result"]["structuredContent"]["messages"]
                .as_array()
                .is_some_and(|m| !m.is_empty());
        }
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn rd02_nothing_but_the_credential_chooses_the_device() {
    let two = two();
    let remote = Remote::new(&two.gateway.http);
    let search = request_line(
        "tools/call",
        &json!({ "name": "mail.search", "arguments": search_arguments() }),
    );
    let expected = member(&two.a.0.local(&search));
    let bearer = format!("Bearer {}", two.a.3);
    let headers = [
        ("authorization", bearer.as_str()),
        ("mcp-protocol-version", "2026-07-28"),
        ("mcp-method", "tools/call"),
        ("mcp-name", "mail.search"),
        ("x-sammy-device", "device-b"),
        ("x-sammy-pairing", "p-2"),
    ];
    assert_eq!(
        member(&remote.post(&headers, search.clone()).json()),
        expected
    );
    let query = remote.post_to("?device=device-b&pairing=p-2", &headers, search.clone());
    assert_eq!(member(&query.json()), expected);
    // A header naming the other device in place of the tool's name is at most refused.
    let mut wrong = headers.to_vec();
    wrong[3] = ("mcp-name", "device-b");
    let reply = remote.post(&wrong, search.clone());
    assert!(!reply.body.contains("Bravo"), "{}", reply.body);
    let mut arguments = search_arguments();
    arguments["device"] = json!("device-b");
    let far = remote.call(&two.a.3, "mail.search", &arguments);
    assert_eq!(
        far["result"]["structuredContent"]["error"]["code"], "invalid_request",
        "{far}"
    );
    let ended = two.b.2.finish();
    assert_eq!(device_stopped(&ended), (0, 0), "device B was contacted");
}

#[test]
fn rd03_an_absent_device_is_not_replaced_by_another() {
    let two = two();
    let remote = Remote::new(&two.gateway.http);
    let mut gateway = two.gateway;
    drop(two.a.2);
    gateway.link_is("p-1", "down");
    let reply = remote.call(&two.a.3, "mail.search", &search_arguments());
    assert_eq!(code(&reply), -32001, "{reply}");
    let ended = two.b.2.finish();
    assert_eq!(device_stopped(&ended), (0, 0));
    let (_, ended) = gateway.stop();
    assert_eq!(gateway_stopped(&ended).2, 0, "a frame was sent");
}

#[test]
fn rd04_unpairing_on_the_device_ends_access() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    assert_eq!(world.connector.unpair().status, 0);
    assert!(!world.connector.state().exists());
    let reply = remote.call(&world.paired.credential, "mail.search", &search_arguments());
    let refused = code(&reply) == -32003 && reply["error"]["data"]["why"] == "retired";
    assert!(refused || code(&reply) == -32001, "{reply}");
    let ended = world.device.wait();
    assert_eq!(ended.status, 0, "{ended:?}");
    assert_eq!(device_stopped(&ended).1, 0, "a bridge was started");
    assert_eq!(world.sammy.stop(), 0);
}

#[test]
fn rd05_retiring_at_the_gateway_ends_access() {
    let mut world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let mut owner = Owner::greet(&world.sammy);
    let call = remote.start_call(&world.paired.credential, "mail.read", &read_arguments());
    let (id, _) = owner.pending();
    world.gateway.retire(&world.paired.pairing);
    assert_eq!(code(&remote.finish(call)), -32001);
    let after = remote.post(
        &[(
            "authorization",
            &format!("Bearer {}", world.paired.credential),
        )],
        request_line("tools/list", &json!({})),
    );
    assert_eq!(after.status, 401, "{after:?}");
    assert_eq!(after.authenticate.as_deref(), Some("Bearer"));
    assert!(after.body.is_empty());
    let ended = world.device.wait();
    assert_eq!(ended.status, 0, "{ended:?}");
    assert!(
        ended
            .stderr
            .iter()
            .any(|l| l == "sammy-remote-device: pairing retired")
    );
    let again = world.connector.start_run(&world.sammy.endpoint).wait();
    assert_eq!(again.status, 77, "{again:?}");
    // Observed: the old request still waits, and approving it releases nothing to anyone.
    owner.approve(&id);
    assert_eq!(world.sammy.stop(), 1);
}

#[test]
fn rd06_nothing_is_kept_for_an_absent_device() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = Gateway::start(Some(600));
    let connector = Connector::new();
    let paired = connector.pair(&mut gateway, &sammy, "demo-device");
    let remote = Remote::new(&gateway.http);
    // The deadline is far beyond the harness's patience: this answer did not wait for it.
    let reply = remote.call(&paired.credential, "mail.search", &search_arguments());
    assert_eq!(code(&reply), -32001, "{reply}");
    let device = connector.run(&mut gateway, &sammy, &paired.pairing);
    gateway.process.send("list");
    gateway.told("pairings");
    let ended = device.finish();
    assert_eq!(device_stopped(&ended), (0, 0), "something was queued");
    assert_eq!(sammy.stop(), 0);
}

#[test]
fn rd07_a_killed_connector_leaves_no_answer_behind() {
    let mut world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let mut owner = Owner::greet(&world.sammy);
    let call = remote.start_call(&world.paired.credential, "mail.read", &read_arguments());
    let (id, _) = owner.pending();
    drop(world.device);
    assert_eq!(code(&remote.finish(call)), -32001);
    world.gateway.link_is(&world.paired.pairing, "down");
    let device = world
        .connector
        .run(&mut world.gateway, &world.sammy, &world.paired.pairing);
    // Observed, against the design: the request of the killed connector's bridge still waits,
    // and an approval given now makes one read that reaches nobody.
    assert_eq!(owner.waiting(), 1);
    owner.approve(&id);
    let reply = remote.call(&world.paired.credential, "mail.search", &search_arguments());
    assert!(reply["result"].is_object(), "{reply}");
    let ended = device.finish();
    assert_eq!(device_stopped(&ended), (1, 1), "only the new search");
    assert_eq!(world.sammy.stop(), 2);
}

#[test]
fn rd08_the_connector_comes_back_by_itself() {
    let world = World::start(&ServiceSetup::default(), None);
    let (http, link) = (world.gateway.http.clone(), world.gateway.link.clone());
    let fingerprint = world.gateway.fingerprint.clone();
    let mut device = world.device;
    let (directory, _) = world.gateway.stop();
    device_saw(&mut device, "link down");
    let mut gateway = Gateway::start_in(directory, &http, &link, None);
    assert_eq!(gateway.fingerprint, fingerprint);
    gateway.link_is(&world.paired.pairing, "up");
    let remote = Remote::new(&gateway.http);
    let reply = remote.call(&world.paired.credential, "mail.search", &search_arguments());
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    let list = gateway.list();
    assert_eq!(list[0]["pairing"], world.paired.pairing.as_str());
    assert_eq!(list[0]["state"], "active");
    let _ = (&world.sammy, &world.connector);
}

/// A gateway with one hand-written device paired with it.
fn fake(deadline: Option<u64>) -> (Gateway, FakeDevice, String) {
    let mut gateway = Gateway::start(deadline);
    let offer = gateway.offer();
    let device = FakeDevice::new(&offer, "fake-device");
    assert!(device.enrol(&offer));
    let credential = gateway.paired().credential;
    (gateway, device, credential)
}

/// The identifier and connection value of the next request frame.
fn request(frame: Option<Frame>) -> (String, String) {
    match frame {
        Some(Frame::Call { id, connection, .. } | Frame::List { id, connection, .. }) => {
            (id, connection)
        }
        other => panic!("not a request: {other:?}"),
    }
}

fn empty_list(id: &str, connection: &str) -> Frame {
    Frame::Result {
        id: id.to_owned(),
        connection: connection.to_owned(),
        reply: sammy_remote_link::frame::Opaque(json!({ "result": { "tools": [] } })),
    }
}

/// Starts a call that the hand-written device will receive.
fn start(remote: &Remote, credential: &str) -> sammy_remote_e2e::peers::InFlight {
    remote.start_call(credential, "mail.search", &search_arguments())
}

#[test]
fn rd09_a_newer_link_replaces_the_older() {
    let (mut gateway, device, credential) = fake(None);
    let remote = Remote::new(&gateway.http);
    let mut first = device.link().expect("a link");
    gateway.link_is("p-1", "up");
    let call = start(&remote, &credential);
    request(first.recv());
    let mut second = device.link().expect("a second link");
    assert_ne!(first.connection, second.connection);
    assert!(first.closed().is_empty());
    assert_eq!(code(&remote.finish(call)), -32001);
    let call = start(&remote, &credential);
    let (id, connection) = request(second.recv());
    assert_eq!(connection, second.connection);
    second.send(&Frame::Refused {
        id: Some(id),
        why: sammy_remote_link::frame::Why::Busy,
    });
    let reply = remote.finish(call);
    assert_eq!(code(&reply), -32003);
    assert_eq!(reply["error"]["data"]["why"], "busy");
}

#[test]
fn rd10_a_request_is_sent_once() {
    let (mut gateway, device, credential) = fake(None);
    let remote = Remote::new(&gateway.http);
    let mut link = device.link().expect("a link");
    gateway.link_is("p-1", "up");
    let mut ids = Vec::new();
    for _ in 0..3 {
        let call = start(&remote, &credential);
        let (id, connection) = request(link.recv());
        link.send(&empty_list(&id, &connection));
        remote.finish(call);
        ids.push(id);
    }
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3);
    drop(link);
    gateway.link_is("p-1", "down");
    let mut link = device.link().expect("a link again");
    gateway.link_is("p-1", "up");
    let (_, ended) = gateway.stop();
    assert_eq!(gateway_stopped(&ended).2, 3, "a request was sent again");
    assert!(link.closed().is_empty());
}

#[test]
fn rd11_late_unknown_wrong_and_second_answers() {
    let (mut gateway, device, credential) = fake(Some(5));
    let remote = Remote::new(&gateway.http);
    let mut link = device.link().expect("a link");
    gateway.link_is("p-1", "up");

    // After the deadline: the caller has its failure, and the link stays.
    let call = start(&remote, &credential);
    let (id, connection) = request(link.recv());
    // The gateway's `cancel` says that the deadline has passed. The answer is sent before the
    // caller's is read, so that a gateway that still took it would be seen to.
    assert!(matches!(link.recv(), Some(Frame::Cancel { id: cancelled }) if cancelled == id));
    link.send(&empty_list(&id, &connection));
    assert_eq!(code(&remote.finish(call)), -32002);

    // Twice: the second is dropped.
    let call = start(&remote, &credential);
    let (id, connection) = request(link.recv());
    let refused = Frame::Refused {
        id: Some(id.clone()),
        why: sammy_remote_link::frame::Why::Busy,
    };
    link.send(&refused);
    assert_eq!(code(&remote.finish(call)), -32003);
    link.send(&empty_list(&id, &connection));
    let call = start(&remote, &credential);
    let (id, _) = request(link.recv());
    link.send(&Frame::Refused {
        id: Some(id),
        why: sammy_remote_link::frame::Why::Busy,
    });
    assert_eq!(code(&remote.finish(call)), -32003, "the link went");

    // An identifier never sent closes the link.
    link.send(&empty_list(&rid(5), &link.connection.clone()));
    assert!(link.closed().is_empty());
    gateway.link_is("p-1", "down");

    // So does another connection value.
    let mut link = device.link().expect("a link");
    gateway.link_is("p-1", "up");
    let call = start(&remote, &credential);
    let (id, _) = request(link.recv());
    link.send(&empty_list(&id, &"0".repeat(32)));
    assert!(link.closed().is_empty());
    assert_eq!(code(&remote.finish(call)), -32001);
}

/// A retirement or an allow-list that could not be stored would be gone after a restart, so the
/// operator is not told `ok`. It is in force until then.
#[test]
fn a_change_that_is_not_stored_is_reported() {
    let (mut gateway, _device, credential) = fake(None);
    let pairings = gateway.directory.join("gw").join("pairings.json");
    std::fs::remove_file(&pairings).expect("removed");
    std::fs::create_dir(&pairings).expect("nothing can be renamed over it");
    for command in ["allow p-1 mail.search", "retire p-1"] {
        gateway.process.send(command);
        assert_eq!(gateway.told("error")["error"], "not_stored", "{command}");
    }
    gateway.saw("state cannot be used");
    let remote = Remote::new(&gateway.http);
    let bearer = format!("Bearer {credential}");
    let line = request_line("tools/list", &json!({}));
    let reply = remote.post(&[("authorization", &bearer)], line);
    assert_eq!(reply.status, 401);
    // Given again once it can be stored, it is.
    std::fs::remove_dir(&pairings).expect("removed");
    gateway.retire("p-1");
    let stored = parse(&std::fs::read_to_string(&pairings).expect("stored"));
    assert_eq!(stored["pairings"][0]["state"], "retired");
}
