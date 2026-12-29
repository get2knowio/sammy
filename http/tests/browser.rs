//! HB01, HB02: a web page in a browser gets nothing, and a name that is not this service's is
//! refused (FR-022 to FR-024).

#![cfg(unix)]

mod harness;

use harness::{Http, Request, Response, Service, World, search};

/// No answer of any kind grants a page anything.
fn grants_nothing(response: &Response, what: &str) {
    assert!(
        response
            .headers
            .iter()
            .all(|(name, _)| !name.starts_with("access-control-")),
        "{what}: {:?}",
        response.headers
    );
}

#[test]
fn hb01_any_request_with_an_origin_is_refused() {
    let world = World::start();
    let good = world.post(&search());
    let own = format!("http://{}", world.http.address);
    for origin in ["https://example.com", "null", own.as_str(), "", "file://"] {
        let response = good.clone().add("Origin", origin).send();
        assert_eq!(response.status, 403, "{origin:?}");
        assert!(response.body.is_empty());
        grants_nothing(&response, origin);
    }
    // A browser's permission probe.
    let mut probe = good
        .clone()
        .without("Authorization")
        .add("Origin", "https://example.com")
        .add("Access-Control-Request-Method", "POST")
        .add(
            "Access-Control-Request-Headers",
            "authorization, content-type",
        );
    probe.method = "OPTIONS".to_owned();
    probe.body = Vec::new();
    // G1 comes first: the verb is not one that is served.
    let response = probe.send();
    assert_eq!(response.status, 405);
    grants_nothing(&response, "the probe");
    // The other answers grant nothing either.
    for (what, request) in [
        ("served", good.clone()),
        ("401", good.clone().without("Authorization")),
        ("foreign host", good.clone().set("Host", "example.com")),
    ] {
        grants_nothing(&request.send(), what);
    }
    world.http.stop();
    assert_eq!(world.service.stop().0, 1);
}

#[test]
fn hb02_the_host_is_the_listen_address_localhost_or_a_listed_name() {
    let service = Service::start(Some(harness::LIKE_LOCAL));
    let mut owner = harness::Owner::greet(&service);
    let token = owner.add("agent");
    let http = Http::start_with(
        &service.remote,
        &[
            "--host",
            "sammy.example.test",
            "--host",
            "proxy.example.test:8443",
        ],
    );
    let port = http.address.port();
    let good = Request::post(http.address, &token, &search());
    let listen = http.address.to_string();
    for host in [
        listen.clone(),
        format!("localhost:{port}"),
        format!("LocalHost:{port}"),
        "sammy.example.test".to_owned(),
        "SAMMY.Example.Test".to_owned(),
        "proxy.example.test:8443".to_owned(),
    ] {
        assert_eq!(good.clone().set("Host", &host).send().status, 200, "{host}");
    }
    let refused = [
        "example.com".to_owned(),
        format!("evil.test:{port}"),
        "localhost".to_owned(),
        "127.0.0.1".to_owned(),
        format!("127.0.0.1:{}", port.wrapping_add(1)),
        format!("{listen}."),
        format!("{listen}@evil.test"),
        // A listed entry is compared as written.
        "sammy.example.test:443".to_owned(),
        "proxy.example.test".to_owned(),
        "other.sammy.example.test".to_owned(),
        String::new(),
    ];
    for host in &refused {
        let response = good.clone().set("Host", host).send();
        assert_eq!(response.status, 403, "{host:?}");
        assert!(response.body.is_empty());
    }
    for (what, request) in [
        ("none", good.clone().without("Host")),
        ("two", good.clone().add("Host", &listen)),
        ("two, one foreign", good.clone().add("Host", "example.com")),
    ] {
        assert_eq!(request.send().status, 403, "{what}");
    }
    // A target in absolute form names the host too, whatever the header says.
    let absolute = |host: &str| {
        let mut request = good.clone();
        request.target = format!("http://{host}/mcp");
        request.send()
    };
    assert_eq!(absolute(&listen).status, 200);
    let foreign = [
        "evil.test".to_owned(),
        format!("evil.test:{port}"),
        format!("{listen}@evil.test"),
        format!("user@{listen}"),
    ];
    for host in &foreign {
        let response = absolute(host);
        assert_eq!(response.status, 403, "{host}");
        assert!(response.body.is_empty());
    }
    // A forwarder's headers name nothing this program reads.
    let response = good
        .clone()
        .set("Host", "example.com")
        .add("X-Forwarded-Host", &listen)
        .add("Forwarded", &format!("host={listen}"))
        .send();
    assert_eq!(response.status, 403);
    let counted = http.stop().counts;
    assert_eq!(counted["host"], (refused.len() + foreign.len()) as u64 + 4);
    assert_eq!(service.stop().0, 7);
}
