//! HV01, HV02: nothing a caller chose comes back or is written, beyond what stdio returns, and
//! no token or piece of one is anywhere (FR-070, SC-011).

#![cfg(unix)]

mod harness;

use harness::{Request, Response, World, meta, read, search, search_arguments};
use serde_json::json;

const CANARY: &str = "CanaryZq9w7";

/// Requests with the canary in one caller-chosen position each.
fn requests(world: &World) -> Vec<(&'static str, Request)> {
    let good = world.post(&search());
    let body = |text: String| world.post(text.as_bytes());
    let line = |method: &str, params: serde_json::Value| {
        body(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string())
    };
    let call = |name: &str, arguments: serde_json::Value| {
        line(
            "tools/call",
            json!({ "_meta": meta(), "name": name, "arguments": arguments }),
        )
    };
    let mut argument = search_arguments();
    argument[CANARY] = json!(CANARY);
    let mut client = meta();
    client["io.modelcontextprotocol/clientInfo"] = json!({ "name": CANARY, "version": CANARY });
    client[CANARY] = json!(CANARY);
    let mut verb = good.clone();
    verb.method = CANARY.to_owned();
    let mut path = good.clone();
    path.target = format!("/{CANARY}");
    let mut query = good.clone();
    query.target = format!("/mcp?{CANARY}");
    vec![
        ("verb", verb),
        ("path", path),
        ("query", query),
        ("a header name", good.clone().add(CANARY, "x")),
        ("a header value", good.clone().add("X-Extra", CANARY)),
        ("origin", good.clone().add("Origin", CANARY)),
        ("host", good.clone().set("Host", CANARY)),
        ("authorization", good.clone().set("Authorization", CANARY)),
        (
            "bearer",
            good.clone()
                .set("Authorization", &format!("Bearer {CANARY}")),
        ),
        ("content type", good.clone().set("Content-Type", CANARY)),
        ("accept", good.clone().set("Accept", CANARY)),
        ("session", good.clone().add("Mcp-Session-Id", CANARY)),
        (
            "version header",
            good.clone().set("MCP-Protocol-Version", CANARY),
        ),
        ("method header", good.clone().set("Mcp-Method", CANARY)),
        ("name header", good.clone().set("Mcp-Name", CANARY)),
        ("an unreadable body", body(CANARY.to_owned())),
        ("a batch", body(json!([CANARY]).to_string())),
        (
            "a notification",
            line(CANARY, json!({})).set("Mcp-Method", CANARY),
        ),
        ("method", line(CANARY, json!({ "_meta": meta() }))),
        ("tool name", call(CANARY, json!({}))),
        ("argument name", call("mail.search", argument)),
        (
            "argument value",
            call(
                "mail.search",
                json!({ "mailbox": CANARY, "subject_contains": CANARY, "limit": 1 }),
            ),
        ),
        (
            "read id",
            call(
                "mail.read",
                json!({ "mailbox": "personal-inbox", "id": CANARY }),
            ),
        ),
        (
            "client info",
            line("tools/list", json!({ "_meta": client })),
        ),
        (
            "a parameter",
            line("tools/list", json!({ "_meta": meta(), "cursor": CANARY })),
        ),
        (
            "another member",
            body(format!(
                r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list","{CANARY}":1,"{CANARY}":2}}"#
            )),
        ),
    ]
}

/// The two places a caller's text comes back, as it does over stdio: the request's `id` and the
/// revision asked for.
#[test]
fn hv01_a_canary_is_in_no_answer_record_or_diagnostic() {
    let world = World::start();
    for (what, request) in requests(&world) {
        let mut connection = request.start();
        if let Some(response) = connection.response() {
            let answer = String::from_utf8_lossy(&response.raw).to_ascii_lowercase();
            assert!(
                !answer.contains(&CANARY.to_ascii_lowercase()),
                "{what}: {answer}"
            );
        }
    }
    // What stdio returns, and no more.
    let id = format!(
        r#"{{"jsonrpc":"2.0","id":"{CANARY}","method":"tools/list","params":{{"_meta":{}}}}}"#,
        meta()
    );
    let over_http = world.send(id.as_bytes()).reply();
    assert_eq!(over_http, world.service.local(id.as_bytes()));
    assert_eq!(over_http["id"], CANARY);

    let audit = std::fs::read_to_string(&world.service.audit).expect("the audit file");
    let counted = world.http.stop();
    let (_, service) = world.service.stop();
    let written = [
        audit,
        counted.stderr.join("\n"),
        counted.stdout.join("\n"),
        service.join("\n"),
    ]
    .join("\n")
    .to_ascii_lowercase();
    assert!(!written.contains(&CANARY.to_ascii_lowercase()), "{written}");
}

#[test]
fn hv02_no_token_or_piece_of_one_is_anywhere() {
    let mut world = World::start();
    let token = world.token.clone();
    let digits = token
        .strip_prefix("sammy1-")
        .expect("the prefix")
        .to_owned();
    let mut answers: Vec<Response> = vec![world.send(&search())];
    let mut waiting = world.post(&read()).start();
    let (id, shown) = world.owner.pending();
    world.owner.approve(&id);
    answers.push(waiting.response().expect("an answer"));
    let good = world.post(&search());
    for request in [
        good.clone().set("Authorization", &format!("Basic {token}")),
        good.clone()
            .set("Authorization", &format!("Bearer {token}0")),
        good.clone().add("Origin", &token),
        good.clone().set("Host", &token),
        good.clone().set("Mcp-Method", &token),
        world.post(token.as_bytes()),
    ] {
        answers.push(request.send());
    }
    assert_eq!(
        world.owner.tell("client revoke agent")["ok"],
        "client_revoked"
    );
    answers.push(world.send(&search()));

    let mut written = format!("{shown}").into_bytes();
    for answer in &answers {
        written.extend_from_slice(&answer.raw);
    }
    // With the service gone, the program still has nothing of the token to say.
    let directory = world.service.directory.path().to_owned();
    for entry in std::fs::read_dir(&directory).expect("readable") {
        let path = entry.expect("an entry").path();
        if path.is_file() {
            written.extend(std::fs::read(path).expect("readable"));
        }
    }
    world.service.kill();
    let unavailable = world.send(&search());
    assert_eq!(unavailable.status, 503);
    written.extend_from_slice(&unavailable.raw);
    let counted = world.http.stop();
    written.extend(counted.stderr.join("\n").into_bytes());
    written.extend(counted.stdout.join("\n").into_bytes());
    let written = String::from_utf8_lossy(&written).into_owned();
    for start in 0..=digits.len() - 8 {
        let piece = &digits[start..start + 8];
        assert!(!written.contains(piece), "a piece of the token at {start}");
    }
}
