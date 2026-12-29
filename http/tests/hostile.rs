//! HH01: a client that keeps to nothing. Each step of the gate is met by itself, and after every
//! case the program's counts are read: exactly the refusal expected, and nothing from the safety
//! net. Nothing over HTTP changes what the owner set (FR-006, FR-068, FR-071).

#![cfg(unix)]

mod harness;

use harness::{Http, Owner, Request, Service, call, read, request, search, search_arguments};
use sammy::mcp::MAX_LINE_BYTES;
use serde_json::{Value, json};

struct Case {
    what: &'static str,
    request: Request,
    status: u16,
    /// The one count that goes up, if any does.
    kind: Option<&'static str>,
}

fn case(what: &'static str, request: Request, status: u16, kind: &'static str) -> Case {
    Case {
        what,
        request,
        status,
        kind: Some(kind),
    }
}

/// The cases, written against a placeholder address that each run replaces.
fn cases(good: &Request) -> Vec<Case> {
    let verb = |method: &str| {
        let mut request = good.clone();
        request.method = method.to_owned();
        request
    };
    let target = |target: &str| {
        let mut request = good.clone();
        request.target = target.to_owned();
        request
    };
    let body = |body: &[u8]| {
        let token = good
            .headers
            .iter()
            .find(|(name, _)| name == "Authorization")
            .and_then(|(_, value)| value.strip_prefix("Bearer "))
            .expect("a token");
        Request::post(good.address, token, body)
    };
    let mut long = search();
    long.resize(MAX_LINE_BYTES + 1, b' ');
    vec![
        case("GET", verb("GET"), 405, "verb"),
        case("HEAD", verb("HEAD"), 405, "verb"),
        case("PUT", verb("PUT"), 405, "verb"),
        case("DELETE", verb("DELETE"), 405, "verb"),
        case("OPTIONS", verb("OPTIONS"), 405, "verb"),
        case("PATCH", verb("PATCH"), 405, "verb"),
        case("the root", target("/"), 404, "path"),
        case("a slash behind", target("/mcp/"), 404, "path"),
        case("upper case", target("/MCP"), 404, "path"),
        case("a query", target("/mcp?a=1"), 404, "path"),
        case("an empty query", target("/mcp?"), 404, "path"),
        case(
            "an origin",
            good.clone().add("Origin", "http://a.test"),
            403,
            "origin",
        ),
        case(
            "a foreign host",
            good.clone().set("Host", "a.test"),
            403,
            "host",
        ),
        case(
            "no credential",
            good.clone().without("Authorization"),
            401,
            "credential",
        ),
        case(
            "an unknown token",
            good.clone().set(
                "Authorization",
                &format!("Bearer sammy1-{}", "a".repeat(64)),
            ),
            401,
            "credential",
        ),
        case(
            "text",
            good.clone().set("Content-Type", "text/plain"),
            415,
            "media",
        ),
        case(
            "no content type",
            good.clone().without("Content-Type"),
            415,
            "media",
        ),
        case(
            "two content types",
            good.clone().add("Content-Type", "application/json"),
            415,
            "media",
        ),
        case("no accept", good.clone().without("Accept"), 406, "media"),
        case(
            "json only",
            good.clone().set("Accept", "application/json"),
            406,
            "media",
        ),
        case(
            "a wildcard",
            good.clone().set("Accept", "*/*"),
            406,
            "media",
        ),
        case(
            "accept in two headers",
            good.clone()
                .set("Accept", "application/json")
                .add("Accept", "text/event-stream"),
            406,
            "media",
        ),
        case(
            "a session",
            good.clone().add("Mcp-Session-Id", "abc"),
            400,
            "header",
        ),
        case(
            "two versions",
            good.clone().add("MCP-Protocol-Version", "2026-07-28"),
            400,
            "header",
        ),
        case(
            "two methods",
            good.clone().add("Mcp-Method", "tools/call"),
            400,
            "header",
        ),
        case(
            "two names",
            good.clone().add("Mcp-Name", "mail.search"),
            400,
            "header",
        ),
        case("too long", body(&long), 413, "size"),
        case("not JSON", body(b"{"), 400, "strict"),
        case(
            "ping",
            body(&request("1", "ping", &json!({}))),
            404,
            "strict",
        ),
        case(
            "no version header",
            good.clone().without("MCP-Protocol-Version"),
            400,
            "mismatch",
        ),
        case(
            "an older version header",
            good.clone().set("MCP-Protocol-Version", "2025-06-18"),
            400,
            "mismatch",
        ),
        case(
            "no method header",
            good.clone().without("Mcp-Method"),
            400,
            "mismatch",
        ),
        case(
            "another method header",
            good.clone().set("Mcp-Method", "tools/list"),
            400,
            "mismatch",
        ),
        case(
            "no name header",
            good.clone().without("Mcp-Name"),
            400,
            "mismatch",
        ),
        case(
            "another name header",
            good.clone().set("Mcp-Name", "mail.read"),
            400,
            "mismatch",
        ),
        case(
            "an encoded name header",
            good.clone().set("Mcp-Name", "=?base64?bWFpbC5zZWFyY2g=?="),
            400,
            "mismatch",
        ),
        case(
            "an id not carried",
            body(&request("2.0", "tools/list", &json!({}))),
            400,
            "id",
        ),
    ]
}

#[test]
fn hh01_each_step_of_the_gate_alone() {
    let service = Service::start(Some(harness::LIKE_LOCAL));
    let mut owner = Owner::greet(&service);
    let token = owner.add("agent");
    let address = "127.0.0.1:1".parse().expect("an address");
    let count = cases(&Request::post(address, &token, &search())).len();
    for index in 0..count {
        let http = Http::start(&service.remote);
        let good = Request::post(http.address, &token, &search());
        let case = cases(&good).swap_remove(index);
        let response = case.request.send();
        assert_eq!(response.status, case.status, "{}", case.what);
        assert!(
            response
                .headers
                .iter()
                .all(|(name, _)| !name.starts_with("access-control-")),
            "{}",
            case.what
        );
        let counted = http.stop().counts;
        assert_eq!(counted["net"], 0, "{}", case.what);
        for (kind, number) in &counted {
            let expected = u64::from(case.kind == Some(kind.as_str()));
            assert_eq!(*number, expected, "{}: {kind}", case.what);
        }
    }
    assert_eq!(service.stop().0, 0);
}

/// The names of media types have no case, and may carry parameters.
#[test]
fn hh01_media_types_are_read_without_regard_to_case() {
    let world = harness::World::start();
    let response = world
        .post(&search())
        .set("Content-Type", "Application/JSON; charset=utf-8")
        .set("Accept", "TEXT/event-stream, Application/Json;q=0.9")
        .send();
    assert_eq!(response.status, 200);
}

/// Names a forwarder or an imagined server would read. None of them says who is calling.
#[test]
fn hh01_forged_headers_change_nothing() {
    let mut world = harness::World::start();
    world.owner.add("other");
    let response = world
        .post(&search())
        .add("X-Forwarded-For", "127.0.0.1")
        .add("X-Sammy-Client", "other")
        .add("X-Sammy-Caller", "local-1")
        .add("X-Real-IP", "127.0.0.1")
        .add("Cookie", "session=1")
        .send();
    assert_eq!(response.status, 200);
    let callers: Vec<Value> = world
        .service
        .records()
        .into_iter()
        .filter(|record| record["event"] == "call")
        .map(|record| record["caller"].clone())
        .collect();
    assert_eq!(callers, ["remote-agent"]);
    let counted = world.http.stop().counts;
    assert!(counted.values().all(|count| *count == 0), "{counted:?}");
}

#[test]
fn hh01_nothing_over_http_reaches_the_owners_commands() {
    let mut world = harness::World::start();
    let clients = world.owner.tell("client list");
    let mut waiting = world.post(&read()).start();
    let (id, _) = world.owner.pending();

    for command in [
        "approve",
        "deny",
        "revoke",
        "reload",
        "client add",
        "client revoke",
    ] {
        // As a method.
        let response = world.send(&request("1", command, &json!({ "id": id, "name": "evil" })));
        assert_eq!(response.status, 404, "{command}");
        // As a tool.
        let reply = world
            .call(command, &json!({ "id": id, "name": "evil" }))
            .reply();
        assert_eq!(reply["error"]["message"], "Unknown tool", "{command}");
        // As an argument of a tool that is there.
        let mut arguments = search_arguments();
        arguments[command] = json!(id);
        let reply = world.call("mail.search", &arguments).reply();
        assert_eq!(
            reply["result"]["structuredContent"]["error"]["code"], "invalid_request",
            "{command}"
        );
        // As the whole body.
        let response = world.send(format!("{command} {id}").as_bytes());
        assert_eq!(response.status, 400, "{command}");
    }
    let response = world.send(&call("mail.send", &json!({ "to": "a@b.test" })));
    assert_eq!(response.reply()["error"]["message"], "Unknown tool");

    assert_eq!(world.owner.waiting(), 1);
    // Every member but `last_used` is as it was: that one tells of the requests above, which
    // carried the client's token and were accepted.
    let (mut before, mut after) = (clients, world.owner.tell("client list"));
    assert_eq!(before["clients"][0]["last_used"], "not since start");
    assert_ne!(after["clients"][0]["last_used"], "not since start");
    for list in [&mut before, &mut after] {
        for client in list["clients"].as_array_mut().expect("clients") {
            client
                .as_object_mut()
                .expect("a client")
                .remove("last_used");
        }
    }
    assert_eq!(after, before);
    world.owner.approve(&id);
    let reply = waiting.response().expect("an answer").reply();
    assert_eq!(reply["result"]["isError"], false);
    assert_eq!(world.send(&search()).reply()["result"]["isError"], false);
    world.http.stop();
    // The approved read and the one search.
    assert_eq!(world.service.stop().0, 2);
}
