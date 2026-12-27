//! RP: pairing (contracts/scenario-matrix.md §2). RP04 is a unit test of the gateway.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use sammy_remote_e2e::build::programs;
use sammy_remote_e2e::peers::{FakeDevice, HostileGateway, rid};
use sammy_remote_e2e::{
    Connector, Gateway, Owner, Process, Sammy, ServiceSetup, TempDir, confirmation, device_saw,
    gateway_stopped, own_fixture, parse, read_arguments, request_line,
};
use sammy_remote_link::frame::Frame;
use sammy_remote_link::identity::{DEVICE_NAME, Identity, certificate_from_base64, hex};
use serde_json::{Value, json};

fn mode(path: &Path) -> u32 {
    std::fs::symlink_metadata(path)
        .expect("it exists")
        .permissions()
        .mode()
        & 0o777
}

fn local_tools(sammy: &Sammy) -> Vec<String> {
    let reply = sammy.local(&request_line("tools/list", &json!({})));
    reply["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn rp01_pairing_shows_everything_and_stores_it_for_the_owner_alone() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = Gateway::start(None);
    let connector = Connector::new();
    let offer = gateway.offer();
    let mut pair = connector.start_pair(&offer, &sammy, "demo-device");
    pair.send(&confirmation(&offer));
    let ended = pair.finish();
    assert_eq!((ended.status, ended.stderr.len()), (0, 0), "{ended:?}");
    let fingerprint = gateway.fingerprint.clone();
    let tools = local_tools(&sammy);
    let mut names = tools.clone();
    names.sort();
    assert_eq!(names, ["mail.read", "mail.search"]);
    let expected = [
        "pairing this device with a gateway".to_owned(),
        format!("  gateway      {}", gateway.link),
        format!("  fingerprint  {fingerprint}"),
        "  device       demo-device".to_owned(),
        format!("  endpoint     {}", sammy.endpoint.display()),
        format!(
            "  platform     {}-{}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
        format!(
            "  tools        {}        (what this device's service lists now)",
            tools.join(", ")
        ),
        "  os access    not reported                  (the service has no way to ask; see the record)"
            .to_owned(),
        "  the gateway will be able to read the arguments and results of every remote call".to_owned(),
        "  every call is still decided by this device's service and its owner console".to_owned(),
        format!("  to pair, type: pair {}", &fingerprint[56..]),
        "paired as p-1".to_owned(),
    ];
    assert_eq!(ended.stdout, expected);

    let state = connector.state();
    assert_eq!(mode(&state), 0o700);
    for name in ["device-key.pem", "device-cert.pem", "pairing.json"] {
        assert_eq!(mode(&state.join(name)), 0o600, "{name}");
    }
    let paired = gateway.paired();
    assert_eq!(paired.pairing, "p-1");
    assert_eq!(paired.credential.len(), 64);
    let list = gateway.list();
    assert_eq!(list.as_array().expect("pairings").len(), 1);
    assert_eq!(list[0]["state"], "active");
    gateway.saw("paired");
}

#[test]
fn rp02_without_the_typed_confirmation_nothing_is_made() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = Gateway::start(None);
    let offer = gateway.offer();
    for typed in [None, Some("pair 00000000"), Some("yes")] {
        let connector = Connector::new();
        let mut pair = connector.start_pair(&offer, &sammy, "demo-device");
        if let Some(line) = typed {
            pair.send(line);
        }
        let ended = pair.finish();
        assert_eq!(ended.status, 77, "{typed:?}: {ended:?}");
        assert_eq!(
            ended.stdout.last().map(String::as_str),
            Some("not paired"),
            "{typed:?}"
        );
        assert!(!connector.state().exists(), "{typed:?}");
    }
    let (_, ended) = gateway.stop();
    assert_eq!(gateway_stopped(&ended).1, 0, "a connection was opened");
}

#[test]
fn rp03_a_code_pairs_once() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = Gateway::start(None);
    let offer = gateway.offer();
    let (first, second) = (Connector::new(), Connector::new());
    for (connector, device, status) in [(&first, "demo-device", 0), (&second, "other-device", 77)] {
        let mut pair = connector.start_pair(&offer, &sammy, device);
        pair.send(&confirmation(&offer));
        assert_eq!(pair.finish().status, status);
    }
    assert!(!second.state().exists(), "it holds no key");
    assert_eq!(gateway.list().as_array().expect("pairings").len(), 1);
}

#[test]
fn rp05_an_offer_that_does_not_match_the_gateway_is_refused() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = Gateway::start(None);
    let mut other = Gateway::start(None);
    let offer = gateway.offer();
    let elsewhere = other.offer();
    let connector = Connector::new();

    // Another gateway's certificate, presented at the real gateway's address.
    let mut wrong = elsewhere.clone();
    wrong["offer"]["link"] = offer["offer"]["link"].clone();
    wrong["offer"]["code"] = offer["offer"]["code"].clone();
    let mut pair = connector.start_pair(&wrong, &sammy, "demo-device");
    pair.send(&confirmation(&wrong));
    assert_eq!(pair.finish().status, 77);
    assert!(!connector.state().exists());
    assert!(gateway.list().as_array().expect("pairings").is_empty());

    // A fingerprint that is not the certificate's: nothing is connected.
    let mut mismatched = offer.clone();
    mismatched["offer"]["fingerprint"] = elsewhere["offer"]["fingerprint"].clone();
    let mut pair = connector.start_pair(&mismatched, &sammy, "demo-device");
    pair.send(&confirmation(&mismatched));
    let ended = pair.finish();
    assert_eq!(ended.status, 66);
    assert_eq!(ended.stderr, ["sammy-remote-device: offer cannot be used"]);

    // The true offer still pairs: its code was not used.
    let mut pair = connector.start_pair(&offer, &sammy, "demo-device");
    pair.send(&confirmation(&offer));
    assert_eq!(pair.finish().status, 0);
    let (_, ended) = gateway.stop();
    // The refused handshake and the enrolment; nothing for the mismatched offer.
    assert_eq!(gateway_stopped(&ended).1, 2);
}

/// Pairs a hand-written device with the gateway.
fn fake_device(gateway: &mut Gateway, name: &str) -> FakeDevice {
    let offer = gateway.offer();
    let device = FakeDevice::new(&offer, name);
    assert!(device.enrol(&offer));
    let _ = gateway.paired();
    device
}

#[test]
fn rp06_and_rp07_only_an_active_pairings_certificate_opens_a_link() {
    let mut gateway = Gateway::start(None);
    let mut known = fake_device(&mut gateway, "known");
    assert!(known.link().is_some());
    gateway.link_is("p-1", "up");

    let paired = std::mem::replace(
        &mut known.identity,
        Identity::generate(DEVICE_NAME).expect("an identity"),
    );
    assert!(known.link().is_none(), "an unpaired certificate");
    gateway.saw("link refused");

    known.identity = paired;
    gateway.retire("p-1");
    assert!(known.link().is_none(), "a retired pairing's certificate");
    gateway.saw("link refused");
}

#[test]
fn rp08_the_wrong_first_frame_is_closed_without_an_answer() {
    let mut gateway = Gateway::start(None);
    let device = fake_device(&mut gateway, "known");
    let offer = gateway.offer();
    let before = gateway.list();
    let hello = device.hello().encode();
    assert_eq!(device.first_exchange(false, hello.as_bytes()), None);
    let enrol = Frame::Enrol {
        code: sammy_remote_link::frame::Opaque(
            offer["offer"]["code"].as_str().expect("a code").to_owned(),
        ),
        device: "another".to_owned(),
        certificate: device.identity.certificate_base64(),
    };
    assert_eq!(device.first_exchange(true, enrol.encode().as_bytes()), None);
    assert_eq!(gateway.list(), before);
}

/// Pairs a real connector with a hand-written gateway.
fn with_hostile(sammy: &Sammy) -> (HostileGateway, Connector) {
    let mut hostile = HostileGateway::new();
    let connector = Connector::new();
    let offer = hostile.offer();
    let mut pair = connector.start_pair(&offer, sammy, "demo-device");
    pair.send(&confirmation(&offer));
    hostile.accept_enrolment();
    assert_eq!(pair.finish().status, 0);
    (hostile, connector)
}

#[test]
fn rp09_the_link_carries_no_owner_command_and_no_second_pairing() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut owner = Owner::greet(&sammy);
    let (mut hostile, connector) = with_hostile(&sammy);
    let mut device = connector.start_run(&sammy.endpoint);
    let lines = [
        r#"{"t":"approve","id":"a-1"}"#,
        r#"{"t":"deny","id":"a-1"}"#,
        r#"{"t":"pair","id":"a-1"}"#,
        r#"{"t":"policy","rules":[]}"#,
        r#"{"t":"revoke"}"#,
        r#"{"t":"reload"}"#,
        r#"{"t":"hello","device":"demo-device","description":{"platform":"a","tools":[],"os_permission":"not_reported","protocol":"2026-07-28"}}"#,
        r#"{"t":"enrol","code":"00000000000000000000000000000000","device":"x","certificate":"AAAA"}"#,
    ];
    for line in lines {
        let mut session = hostile.accept_link();
        session.call(&rid(1), "mail.read", &read_arguments(), 30_000);
        let (id, _) = owner.pending();
        session.send_line(line.as_bytes());
        assert!(session.closed().is_empty(), "{line}");
        device_saw(&mut device, "link down");
        // Still waiting: closing the link's bridge does not close the request (see the record).
        assert_eq!(owner.waiting(), 1, "{line}");
        owner.deny(&id);
    }
    drop(device);
    assert_eq!(sammy.stop(), 0);
}

#[test]
fn rp10_and_rp12_a_second_pair_is_refused_and_unpair_removes_everything() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = Gateway::start(None);
    let connector = Connector::new();
    connector.pair(&mut gateway, &sammy, "demo-device");
    let files = || {
        ["device-key.pem", "device-cert.pem", "pairing.json"]
            .map(|name| std::fs::read(connector.state().join(name)).expect("a file"))
    };
    let before = files();
    let offer = gateway.offer();
    let mut pair = connector.start_pair(&offer, &sammy, "demo-device");
    pair.send(&confirmation(&offer));
    assert_eq!(pair.finish().status, 73);
    assert!(files() == before, "a file changed");

    assert_eq!(connector.unpair().status, 0);
    assert!(!connector.state().exists());
    let ended = connector.start_run(&sammy.endpoint).finish();
    assert_eq!(ended.status, 66);
}

#[test]
fn rp11_no_service_no_pairing() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let gone = sammy.endpoint.clone();
    let mut gateway = Gateway::start(None);
    let offer = gateway.offer();
    let connector = Connector::new();
    assert_eq!(sammy.stop(), 0);
    let path = connector.directory.join("offer.json");
    std::fs::write(&path, offer.to_string()).expect("written");
    let ended = Process::start(
        &programs().device,
        &[
            "pair".into(),
            "--state".into(),
            connector.state().into(),
            "--offer".into(),
            path.into(),
            "--sammy".into(),
            programs().sammy.clone().into(),
            "--endpoint".into(),
            gone.into(),
            "--device".into(),
            "demo-device".into(),
        ],
    )
    .finish();
    assert_eq!(ended.status, 74);
    assert_eq!(ended.stderr, ["sammy-remote-device: service not reachable"]);
    assert!(!connector.state().exists());
    let (_, ended) = gateway.stop();
    assert_eq!(gateway_stopped(&ended).1, 0);
}

#[test]
fn rp13_the_private_key_never_crosses_the_link() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let (mut hostile, connector) = with_hostile(&sammy);
    let device = connector.start_run(&sammy.endpoint);
    let mut session = hostile.accept_link();
    session.list(&rid(1));
    session.result(&rid(1));
    let arguments = json!({ "mailbox": "personal-inbox" });
    session.call(&rid(2), "mail.search", &arguments, 30_000);
    session.result(&rid(2));

    let pem = std::fs::read_to_string(connector.state().join("device-key.pem")).expect("the key");
    let body: String = pem.lines().filter(|l| !l.starts_with("-----")).collect();
    let der = certificate_from_base64(&body).expect("base64");
    let lines: Vec<&String> = hostile.received.iter().chain(&session.lines).collect();
    assert!(lines.len() >= 4);
    for line in lines {
        for secret in [body.as_str(), &hex(&der), "PRIVATE KEY"] {
            assert!(!line.contains(secret));
        }
        assert!(!line.contains(pem.lines().nth(1).expect("a line")));
    }
    drop(device);
}

#[test]
fn rp14_a_state_directory_that_others_can_reach_is_refused() {
    let directory = TempDir::new();
    let state = directory.join("gw");
    std::fs::create_dir(&state).expect("made");
    std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o750)).expect("a mode");
    let ended = Process::start(
        &programs().gateway,
        &[
            "--state".into(),
            state.into(),
            "--http".into(),
            "127.0.0.1:0".into(),
            "--link".into(),
            "127.0.0.1:0".into(),
        ],
    )
    .finish();
    assert_eq!(ended.status, 73);
    assert_eq!(ended.stderr, ["sammy-remote-gateway: state not restricted"]);
    assert!(ended.stdout.is_empty(), "something was bound");

    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = Gateway::start(None);
    let connector = Connector::new();
    connector.pair(&mut gateway, &sammy, "demo-device");
    std::fs::set_permissions(connector.state(), std::fs::Permissions::from_mode(0o701))
        .expect("a mode");
    let ended = connector.start_run(&sammy.endpoint).finish();
    assert_eq!(ended.status, 73);
    assert_eq!(ended.stderr, ["sammy-remote-device: state not restricted"]);
    let (_, ended) = gateway.stop();
    assert_eq!(gateway_stopped(&ended).1, 1, "only the enrolment");
}

#[test]
fn rp15_describe_says_what_the_service_lists_now() {
    let directory = TempDir::new();
    let policy = directory.join("policy.json");
    std::fs::copy(sammy_remote_e2e::example_policy(), &policy).expect("a copy");
    let sammy = Sammy::start(&ServiceSetup {
        policy: policy.clone(),
        ..ServiceSetup::default()
    });
    let tools = || {
        let ended = Process::start(
            &programs().device,
            &[
                "describe".into(),
                "--sammy".into(),
                programs().sammy.clone().into(),
                "--endpoint".into(),
                sammy.endpoint.clone().into(),
                "--device".into(),
                "demo-device".into(),
            ],
        )
        .finish();
        assert_eq!(ended.status, 0, "{ended:?}");
        let line = ended
            .stdout
            .iter()
            .find_map(|l| l.strip_prefix("  tools        "))
            .expect("the tools line");
        let names = line.split("        (").next().expect("names");
        let mut names: Vec<String> = names.split(", ").map(str::to_owned).collect();
        names.sort();
        names
    };
    assert_eq!(tools(), ["mail.read", "mail.search"]);
    let mut owner = Owner::greet(&sammy);
    let mut search_only = parse(
        &std::fs::read_to_string(own_fixture("policy-search-only.json")).expect("the fixture"),
    );
    search_only["revision"] = json!(2);
    std::fs::write(&policy, search_only.to_string()).expect("replaced");
    assert_eq!(owner.tell("reload")["result"], "installed");
    assert_eq!(tools(), ["mail.search"]);
    assert_eq!(owner.tell("revoke")["ok"], "revoke");
    assert_eq!(tools(), ["none"]);
}

#[test]
fn rp16_the_description_arrives_with_hello() {
    let sammy = Sammy::start(&ServiceSetup::default());
    let mut gateway = Gateway::start(None);
    let connector = Connector::new();
    let paired = connector.pair(&mut gateway, &sammy, "demo-device");
    assert_eq!(gateway.list()[0]["description"], Value::Null);
    let _device = connector.run(&mut gateway, &sammy, &paired.pairing);
    let described = gateway.list()[0]["description"].clone();
    assert_eq!(described["os_permission"], "not_reported");
    assert_eq!(described["protocol"], "2026-07-28");
    assert_eq!(
        described["platform"],
        format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
    );
    let mut tools: Vec<String> = serde_json::from_value(described["tools"].clone()).expect("names");
    tools.sort();
    assert_eq!(tools, ["mail.read", "mail.search"]);
}
