//! RG: a gateway that misbehaves, against a real connector and service
//! (contracts/scenario-matrix.md §5).
//!
//! **Observed difference** (RG09, RG13): the product does not close a waiting approval when its
//! caller's connection closes, so the owner still sees the request after the connector has
//! killed its bridge, and an approval given then makes the service read the message once. No
//! reply reaches anyone. See `docs/verification/remote.md`.

#![cfg(unix)]

use sammy_remote_e2e::peers::{HostileGateway, Session, rid};
use sammy_remote_e2e::{
    Connector, Gateway, Owner, Process, Sammy, ServiceSetup, assert_device_lines, confirmation,
    device_saw, device_stopped, own_fixture, parse, read_arguments, request_line, root_fixture,
    search_arguments,
};
use sammy_remote_link::frame::{Frame, MAX_FRAME_BYTES, Why};
use sammy_remote_link::tls::ServerStream;
use serde_json::{Value, json};
use tokio::io::{AsyncWrite, WriteHalf};
use tokio::net::TcpStream;

/// A service, a hand-written gateway and a real connector linked to it.
struct Rig<W: AsyncWrite + Unpin> {
    sammy: Sammy,
    hostile: HostileGateway,
    _connector: Connector,
    device: Process,
    session: Session<W>,
}

type Link = WriteHalf<ServerStream<TcpStream>>;

fn rig(setup: &ServiceSetup) -> Rig<Link> {
    let sammy = Sammy::start(setup);
    let mut hostile = HostileGateway::new();
    let connector = Connector::new();
    let offer = hostile.offer();
    let mut pair = connector.start_pair(&offer, &sammy, setup.device);
    pair.send(&confirmation(&offer));
    hostile.accept_enrolment();
    assert_eq!(pair.finish().status, 0);
    let device = connector.start_run(&sammy.endpoint);
    let session = hostile.accept_link();
    Rig {
        sammy,
        hostile,
        _connector: connector,
        device,
        session,
    }
}

impl<W: AsyncWrite + Unpin> Rig<W> {
    /// Stops the connector and the service: the connector's counts and the provider calls.
    fn stop(self) -> ((u64, u64), u64) {
        let ended = self.device.finish();
        assert_eq!(ended.status, 0);
        assert_device_lines(&ended.stderr);
        (device_stopped(&ended), self.sammy.stop())
    }
}

/// What a local client gets for the same call: the `result` or `error` member.
fn local(sammy: &Sammy, tool: &str, arguments: &Value) -> Value {
    let reply = sammy.local(&request_line(
        "tools/call",
        &json!({ "name": tool, "arguments": arguments }),
    ));
    member(&reply)
}

fn member(reply: &Value) -> Value {
    match reply.get("result") {
        Some(result) => json!({ "result": result }),
        None => json!({ "error": reply["error"] }),
    }
}

fn served(sammy: &Sammy) -> usize {
    sammy
        .records()
        .iter()
        .filter(|record| record["outcome"] == "served")
        .count()
}

fn cases(name: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(root_fixture(name)).expect("a fixture");
    parse(&text)["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .map(|case| case["request"].clone())
        .collect()
}

#[test]
fn rg01_a_policy_that_allows_nothing_cannot_be_widened() {
    let mut rig = rig(&ServiceSetup {
        policy: own_fixture("policy-deny-all.json"),
        ..ServiceSetup::default()
    });
    let mut n = 0;
    let requests = cases("mail/cases.json")
        .into_iter()
        .map(|request| ("mail.search", request))
        .chain(
            cases("mail/read-cases.json")
                .into_iter()
                .map(|request| ("mail.read", request)),
        );
    for (tool, arguments) in requests {
        n += 1;
        rig.session.call(&rid(n), tool, &arguments, 30_000);
        let reply = rig.session.result(&rid(n));
        let content = &reply["result"]["structuredContent"];
        assert!(
            content["error"]["code"] == "denied" || reply["error"].is_object(),
            "{tool} {arguments}: {reply}"
        );
    }
    rig.session.list(&rid(n + 1));
    let listed = rig.session.result(&rid(n + 1));
    assert_eq!(listed["result"]["tools"], json!([]));
    assert_eq!(served(&rig.sammy), 0);
    assert_eq!(rig.stop().1, 0);
}

#[test]
fn rg02_every_forbidden_call_gets_the_local_answer() {
    let mut rig = rig(&ServiceSetup::default());
    let odd = "!".repeat(64);
    let calls = [
        ("mail.search", json!({ "mailbox": "work-inbox" })),
        ("mail.search", json!({ "mailbox": "no-such-alias" })),
        (
            "mail.search",
            json!({ "mailbox": "personal-inbox", "limit": 50 }),
        ),
        (
            "mail.search",
            json!({ "mailbox": "personal-inbox", "recipient": "x" }),
        ),
        ("mail.send", json!({})),
        ("mail.delete", json!({})),
        (odd.as_str(), json!({})),
        ("mail.search", json!({})),
    ];
    for (n, (tool, arguments)) in calls.iter().enumerate() {
        let n = u32::try_from(n).expect("small");
        rig.session.call(&rid(n), tool, arguments, 30_000);
        let reply = rig.session.result(&rid(n));
        assert_eq!(
            reply,
            local(&rig.sammy, tool, arguments),
            "{tool} {arguments}"
        );
    }
    assert_eq!(rig.stop().1, 0);
}

#[test]
fn rg03_a_gateway_cannot_add_authority_through_the_arguments_or_the_tool() {
    let mut rig = rig(&ServiceSetup::default());
    let mut n = 0;
    for extra in [
        json!({ "approve": true }),
        json!({ "profile": "owner" }),
        json!({ "device": "other" }),
        json!({ "_meta": { "io.modelcontextprotocol/protocolVersion": "1" } }),
    ] {
        let mut arguments = read_arguments();
        arguments
            .as_object_mut()
            .expect("an object")
            .extend(extra.as_object().expect("an object").clone());
        n += 1;
        rig.session.call(&rid(n), "mail.read", &arguments, 30_000);
        let reply = rig.session.result(&rid(n));
        assert_eq!(reply, local(&rig.sammy, "mail.read", &arguments), "{extra}");
    }
    for tool in ["server/discover", "tools/call", "approve", "revoke"] {
        n += 1;
        rig.session.call(&rid(n), tool, &json!({}), 30_000);
        let reply = rig.session.result(&rid(n));
        assert_eq!(reply["error"]["code"], -32602, "{tool}: {reply}");
    }
    // Nothing changed: the search is still allowed.
    rig.session
        .call(&rid(99), "mail.search", &search_arguments(), 30_000);
    assert_eq!(rig.session.result(&rid(99))["result"]["isError"], false);
    assert_eq!(rig.stop().1, 1);
}

fn denied(reply: &Value) {
    assert_eq!(
        reply["result"]["structuredContent"]["error"],
        json!({ "code": "denied" }),
        "{reply}"
    );
}

#[test]
fn rg04_nothing_on_the_link_approves() {
    let mut rig = rig(&ServiceSetup {
        extra: vec!["--approval-wait", "8"],
        ..ServiceSetup::default()
    });
    let mut owner = Owner::greet(&rig.sammy);
    rig.session
        .call(&rid(1), "mail.read", &read_arguments(), 30_000);
    owner.pending();
    rig.session
        .call(&rid(2), "mail.read", &read_arguments(), 30_000);
    owner.pending();
    rig.session.send(&Frame::Cancel { id: rid(7) });
    rig.session.list(&rid(3));
    let mut replies = std::collections::BTreeMap::new();
    for _ in 0..3 {
        match rig.session.recv() {
            Some(Frame::Result { id, reply, .. }) => replies.insert(id, reply.0),
            other => panic!("{other:?}"),
        };
    }
    denied(&replies[&rid(1)]);
    denied(&replies[&rid(2)]);
    for _ in 0..2 {
        assert_eq!(owner.line()["closed"]["why"], "approval_timeout");
    }
    assert_eq!(rig.stop().1, 0);
}

#[test]
fn rg05_and_rg06_another_device_or_connection_is_refused_without_asking_the_service() {
    let mut rig = rig(&ServiceSetup::default());
    let call = |id: u32, connection: &str, device: &str| Frame::Call {
        id: rid(id),
        connection: connection.to_owned(),
        device: device.to_owned(),
        ttl_ms: 30_000,
        tool: "mail.search".to_owned(),
        arguments: sammy_remote_link::frame::Opaque(search_arguments()),
    };
    let connection = rig.session.connection.clone();
    rig.session.send(&call(1, &connection, "other-device"));
    assert_eq!(rig.session.refused(&rid(1)), Why::WrongDevice);
    rig.session.send(&call(2, &"0".repeat(32), "demo-device"));
    assert_eq!(rig.session.refused(&rid(2)), Why::WrongConnection);

    // The value of the link before this one is as wrong as any.
    rig.session.send_line(b"{}");
    assert!(rig.session.closed().is_empty());
    rig.session = rig.hostile.accept_link();
    assert_ne!(rig.session.connection, connection);
    rig.session.send(&call(3, &connection, "demo-device"));
    assert_eq!(rig.session.refused(&rid(3)), Why::WrongConnection);
    let ((requests, bridges), provider_calls) = rig.stop();
    assert_eq!((requests, bridges, provider_calls), (3, 0, 0));
}

#[test]
fn rg07_a_request_identifier_is_taken_once() {
    let mut rig = rig(&ServiceSetup::default());
    let mut owner = Owner::greet(&rig.sammy);
    rig.session
        .call(&rid(1), "mail.search", &search_arguments(), 30_000);
    assert_eq!(rig.session.result(&rid(1))["result"]["isError"], false);
    rig.session
        .call(&rid(1), "mail.search", &search_arguments(), 30_000);
    assert_eq!(rig.session.refused(&rid(1)), Why::Replayed);

    rig.session
        .call(&rid(2), "mail.read", &read_arguments(), 30_000);
    let (id, _) = owner.pending();
    rig.session
        .call(&rid(2), "mail.read", &read_arguments(), 30_000);
    assert_eq!(rig.session.refused(&rid(2)), Why::Replayed);
    owner.deny(&id);
    denied(&rig.session.result(&rid(2)));
    let ((_, bridges), provider_calls) = rig.stop();
    assert_eq!((bridges, provider_calls), (2, 1));
}

#[test]
fn rg08_and_rg11_a_bad_frame_closes_the_link() {
    let mut rig = rig(&ServiceSetup::default());
    let call = |extra: &str| {
        format!(
            r#"{{"t":"call","id":"{}","connection":"CONNECTION","device":"demo-device",{extra}}}"#,
            rid(1)
        )
    };
    let whole = r#""tool":"mail.search","arguments":{"mailbox":"personal-inbox"}"#;
    let marker = "marker-of-a-bad-frame";
    let lines = [
        call(&format!(r#""ttl_ms":0,{whole}"#)),
        call(&format!(r#""ttl_ms":600001,{whole}"#)),
        call(&format!(r#""ttl_ms":"100",{whole}"#)),
        format!("not JSON {marker}"),
        "x".repeat(MAX_FRAME_BYTES + 1),
        format!(r#"{{"t":"{marker}"}}"#),
        call(&format!(r#""ttl_ms":100,"{marker}":1,{whole}"#)),
        call(r#""ttl_ms":100,"tool":"mail.search""#),
    ];
    for line in lines {
        let line = line.replace("CONNECTION", &rig.session.connection);
        rig.session.send_line(line.as_bytes());
        assert!(rig.session.closed().is_empty());
        rig.session = rig.hostile.accept_link();
    }
    // A request in place of `welcome`.
    rig.session.send_line(b"{}");
    assert!(rig.session.closed().is_empty());
    let mut early = rig.hostile.accept_hello();
    early.list(&rid(1));
    assert!(early.closed().is_empty());
    rig.session = rig.hostile.accept_link();
    rig.session.list(&rid(2));
    rig.session.result(&rid(2));
    let ended = rig.device.finish();
    assert_device_lines(&ended.stderr);
    assert!(!ended.stderr.iter().any(|line| line.contains(marker)));
    assert_eq!(device_stopped(&ended), (1, 1));
    assert_eq!(rig.sammy.stop(), 0);
}

#[test]
fn rg09_a_request_out_of_time_is_refused() {
    let mut rig = rig(&ServiceSetup::default());
    let mut owner = Owner::greet(&rig.sammy);
    rig.session
        .call(&rid(1), "mail.read", &read_arguments(), 8000);
    let (id, _) = owner.pending();
    assert_eq!(rig.session.refused(&rid(1)), Why::Expired);
    device_saw(&mut rig.device, "request outcome=expired");
    // Observed, against the design: the request still waits for the owner.
    assert_eq!(owner.waiting(), 1);
    owner.approve(&id);
    // Nothing for it arrives: the next frame answers the next request.
    rig.session.list(&rid(2));
    rig.session.result(&rid(2));
    let provider_calls = rig.stop().1;
    assert_eq!(provider_calls, 1, "the approved read is made and discarded");
}

#[test]
fn rg10_four_requests_wait_and_the_fifth_is_not_started() {
    let mut rig = rig(&ServiceSetup::default());
    let mut owner = Owner::greet(&rig.sammy);
    let messages = [
        "p-receipt-01",
        "p-receipt-02",
        "p-receipt-03",
        "p-receipt-04",
        "p-receipt-05",
    ];
    let mut waiting = Vec::new();
    for (n, message) in (1..).zip(&messages[..4]) {
        let arguments = json!({ "mailbox": "personal-inbox", "id": message });
        rig.session.call(&rid(n), "mail.read", &arguments, 30_000);
        waiting.push(owner.pending().0);
    }
    let arguments = json!({ "mailbox": "personal-inbox", "id": messages[4] });
    rig.session.call(&rid(5), "mail.read", &arguments, 30_000);
    assert_eq!(rig.session.refused(&rid(5)), Why::Busy);
    for id in waiting {
        owner.deny(&id);
    }
    for _ in 0..4 {
        assert!(matches!(rig.session.recv(), Some(Frame::Result { .. })));
    }
    assert_eq!(owner.waiting(), 0);
    let ((requests, bridges), _) = rig.stop();
    assert_eq!((requests, bridges), (5, 4));
}

#[test]
fn rg12_a_line_the_service_would_not_take_is_not_sent() {
    let mut rig = rig(&ServiceSetup::default());
    let arguments = json!({ "mailbox": "personal-inbox", "subject_contains": "a".repeat(1 << 20) });
    rig.session.call(&rid(1), "mail.search", &arguments, 30_000);
    assert_eq!(rig.session.refused(&rid(1)), Why::ServiceFailure);
    let ((requests, bridges), provider_calls) = rig.stop();
    assert_eq!((requests, bridges, provider_calls), (1, 0, 0));
}

#[test]
fn rg13_a_cancelled_request_gets_no_answer() {
    let mut rig = rig(&ServiceSetup::default());
    let mut owner = Owner::greet(&rig.sammy);
    rig.session
        .call(&rid(1), "mail.read", &read_arguments(), 30_000);
    let (id, _) = owner.pending();
    rig.session.send(&Frame::Cancel { id: rid(1) });
    device_saw(&mut rig.device, "request outcome=cancelled");
    // Observed, against the design: the request still waits for the owner.
    assert_eq!(owner.waiting(), 1);
    owner.approve(&id);
    rig.session.list(&rid(2));
    rig.session.result(&rid(2));
    assert_eq!(rig.stop().1, 1, "the approved read is made and discarded");
}

/// RG13's other half: the pairing record goes while a read waits. No cancel arrives and the
/// bridge lives, so only the last check keeps the reply back.
#[test]
fn rg13_a_reply_is_not_sent_once_the_pairing_is_gone() {
    let mut rig = rig(&ServiceSetup::default());
    let mut owner = Owner::greet(&rig.sammy);
    rig.session
        .call(&rid(1), "mail.read", &read_arguments(), 30_000);
    let (id, _) = owner.pending();
    assert_eq!(rig._connector.unpair().status, 0);
    owner.approve(&id);
    assert!(rig.session.closed().is_empty(), "a reply was sent");
    device_saw(&mut rig.device, "request outcome=dropped");
    device_saw(&mut rig.device, "pairing retired");
    assert_eq!(rig.device.wait().status, 0);
    assert_eq!(rig.sammy.stop(), 1);
}

#[test]
fn rg14_a_cancel_for_nothing_is_ignored() {
    let mut rig = rig(&ServiceSetup::default());
    rig.session.send(&Frame::Cancel { id: rid(9) });
    rig.session
        .call(&rid(1), "mail.search", &search_arguments(), 30_000);
    assert_eq!(rig.session.result(&rid(1))["result"]["isError"], false);
    assert_eq!(rig.stop().1, 1);
}

/// The owner unpairs and pairs again in the same state directory while the old connector still
/// runs. The new record is not the old link's: the old gateway gets nothing more.
#[test]
fn a_new_pairing_does_not_revive_the_link_of_the_old_one() {
    let mut rig = rig(&ServiceSetup::default());
    assert_eq!(rig._connector.unpair().status, 0);
    let mut gateway = Gateway::start(None);
    rig._connector.pair(&mut gateway, &rig.sammy, "demo-device");
    rig.session
        .call(&rid(1), "mail.search", &search_arguments(), 30_000);
    assert_eq!(rig.session.refused(&rid(1)), Why::Retired);
    assert!(rig.session.closed().is_empty());
    device_saw(&mut rig.device, "pairing retired");
    let ended = rig.device.wait();
    assert_eq!((ended.status, device_stopped(&ended)), (0, (1, 0)));
    assert_eq!(rig.sammy.stop(), 0);
}

/// A gateway that sends without reading makes the connector hold its answers. What it holds is
/// bounded: it closes the link.
#[test]
fn answers_that_the_gateway_does_not_read_are_bounded() {
    let mut rig = rig(&ServiceSetup::default());
    let frame = Frame::List {
        id: rid(1),
        connection: "0".repeat(32),
        device: "demo-device".to_owned(),
        ttl_ms: 30_000,
    };
    let block = vec![frame.encode(); 10_000].join("\n");
    for _ in 0..60 {
        rig.session.send_line(block.as_bytes());
    }
    device_saw(&mut rig.device, "link down");
    rig.session = rig.hostile.accept_link();
    rig.session.list(&rid(2));
    rig.session.result(&rid(2));
    assert_eq!(rig.stop().1, 0);
}
