//! HP03, HP04, HP05: what stdio refuses is refused over HTTP before the provider is reached, in
//! the same words, or in a listed way (FR-065 to FR-069, SC-015, SC-016). Each request is sent
//! as the same bytes on both paths to the same service.

#![cfg(unix)]

mod harness;

use harness::differences::status;
use harness::{Response, World, call, meta, request};
use sammy::mcp::MAX_LINE_BYTES;
use serde_json::{Value, json};

/// How HTTP may answer a row.
#[derive(Clone, Copy)]
enum Http {
    /// What stdio says, with the status of D4.
    Same,
    /// The same, with `413` (the bound on a body).
    TooLarge,
    /// D1.
    Unreadable,
    /// D2.
    Accepted,
}

/// The status, the body and what stdio said of one request.
fn both(world: &World, kind: &str, body: &[u8], expected: Http) -> (Response, Option<Value>) {
    let stdio = world.service.stdio(body);
    let response = world.send(body);
    let shown = String::from_utf8_lossy(&body[..body.len().min(200)]);
    match (expected, &stdio) {
        (Http::Same, Some(reply)) => {
            assert_eq!(response.status, status(reply), "{kind}: {shown}");
            let over_http = response.json().expect("a body");
            assert_eq!(&over_http, reply, "{kind}: {shown}");
        }
        (Http::TooLarge, Some(reply)) => {
            assert_eq!(response.status, 413, "{kind}");
            assert_eq!(response.json().expect("a body"), *reply, "{kind}");
        }
        (Http::Unreadable, None) => {
            assert_eq!(response.status, 400, "{kind}: {shown}");
            assert_eq!(
                response.json(),
                Some(json!({ "jsonrpc": "2.0",
                             "error": { "code": -32700, "message": "Parse error" } })),
                "{kind}: {shown}"
            );
        }
        (Http::Accepted, None) => {
            assert_eq!(response.status, 202, "{kind}: {shown}");
            assert!(response.body.is_empty(), "{kind}: {shown}");
        }
        (_, stdio) => panic!("{kind}: stdio answered {stdio:?} to {shown}"),
    }
    println!(
        "{kind} | HTTP {} {} | stdio {}",
        response.status,
        summary(response.json().as_ref()),
        summary(stdio.as_ref()),
    );
    (response, stdio)
}

/// A reply in a few words, for the record.
fn summary(reply: Option<&Value>) -> String {
    let Some(reply) = reply else {
        return "no body / silent".to_owned();
    };
    let id = reply
        .get("id")
        .map_or("no id".to_owned(), |id| format!("id {id}"));
    match reply.get("error") {
        Some(error) => format!("{} {} ({id})", error["code"], error["message"]),
        None => format!(
            "isError {} {} ({id})",
            reply["result"]["isError"], reply["result"]["structuredContent"]["error"]
        ),
    }
}

fn text(line: &str) -> Vec<u8> {
    line.as_bytes().to_vec()
}

/// A search whose arguments are written as given.
fn written(tool: &str, arguments: &str) -> Vec<u8> {
    format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"_meta":{},"name":"{tool}","arguments":{arguments}}}}}"#,
        meta()
    )
    .into_bytes()
}

/// The refused kinds of FR-065 that are not arguments: P1 to P13.
fn envelope_rows() -> Vec<(&'static str, Vec<u8>, Http)> {
    let meta = meta();
    let listed = |id: &str| {
        text(&format!(
            r#"{{"jsonrpc":"2.0",{id}"method":"tools/list","params":{{"_meta":{meta}}}}}"#
        ))
    };
    let mut long = br#"{"jsonrpc":"2.0","id":1,"method":"tools/list","#.to_vec();
    long.resize(MAX_LINE_BYTES + 1, b' ');
    let mut rows = vec![("P1", long, Http::TooLarge)];
    for line in [
        b"not json".to_vec(),
        vec![b'{', 0xff, 0xfe, b'}'],
        b"{} {}".to_vec(),
        format!("{}{}", "[".repeat(200), "]".repeat(200)).into_bytes(),
        br#"{"jsonrpc":"2.0","id":1,"method":"tools/list","x":1e999}"#.to_vec(),
    ] {
        rows.push(("P2", line, Http::Unreadable));
    }
    let same: [(&str, String); 28] = [
        ("P3", "[]".to_owned()),
        ("P3", r#""text""#.to_owned()),
        ("P3", format!("[{}]", String::from_utf8_lossy(&listed(r#""id":1,"#)))),
        ("P4", r#"{"id":4,"method":"tools/list"}"#.to_owned()),
        ("P4", r#"{"jsonrpc":"1.0","id":4,"method":"tools/list"}"#.to_owned()),
        ("P5", r#"{"jsonrpc":"2.0","id":5}"#.to_owned()),
        ("P5", r#"{"jsonrpc":"2.0","id":5,"method":7}"#.to_owned()),
        ("P6", r#"{"jsonrpc":"2.0","id":null,"method":"tools/list"}"#.to_owned()),
        ("P6", r#"{"jsonrpc":"2.0","id":1.5,"method":"tools/list"}"#.to_owned()),
        ("P6", r#"{"jsonrpc":"2.0","id":true,"method":"tools/list"}"#.to_owned()),
        ("P6", r#"{"jsonrpc":"2.0","id":[1],"method":"tools/list"}"#.to_owned()),
        ("P6", r#"{"jsonrpc":"2.0","id":{},"method":"tools/list"}"#.to_owned()),
        ("P6", r#"{"jsonrpc":"2.0","id":1e300,"method":"tools/list"}"#.to_owned()),
        ("P7", r#"{"jsonrpc":"2.0","id":7,"id":7,"method":"tools/list"}"#.to_owned()),
        ("P7", r#"{"jsonrpc":"2.0","id":7,"method":"tools/list","method":"tools/list"}"#.to_owned()),
        ("P7", r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"mail.search","name":"mail.search","arguments":{}}}"#.to_owned()),
        ("P7", r#"{"jsonrpc":"2.0","id":7,"method":"tools/list","params":{"x":[{"a":1,"a":2}]}}"#.to_owned()),
        ("P8", r#"{"jsonrpc":"2.0","id":8,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#.to_owned()),
        ("P8", r#"{"jsonrpc":"2.0","id":8,"method":"initialize","params":{}}"#.to_owned()),
        ("P9", String::from_utf8_lossy(&request("9", "ping", &json!({}))).into_owned()),
        ("P9", String::from_utf8_lossy(&request("9", "resources/list", &json!({}))).into_owned()),
        ("P9", String::from_utf8_lossy(&request("9", "notifications/cancelled", &json!({}))).into_owned()),
        ("P10", r#"{"jsonrpc":"2.0","id":10,"method":"tools/list"}"#.to_owned()),
        ("P10", r#"{"jsonrpc":"2.0","id":10,"method":"tools/list","params":{"_meta":[]}}"#.to_owned()),
        ("P10", r#"{"jsonrpc":"2.0","id":10,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}"#.to_owned()),
        ("P11", String::from_utf8_lossy(&request("11", "tools/call", &json!({ "arguments": {} }))).into_owned()),
        ("P11", String::from_utf8_lossy(&request("11", "tools/call", &json!({ "name": "mail.search" }))).into_owned()),
        ("P11", String::from_utf8_lossy(&request("11", "tools/call", &json!({ "name": "mail.search", "arguments": "x" }))).into_owned()),
    ];
    rows.extend(same.map(|(kind, line)| (kind, line.into_bytes(), Http::Same)));
    let older = String::from_utf8_lossy(&listed(r#""id":12,"#)).replace("2026-07-28", "2025-11-25");
    rows.push(("P12", older.into_bytes(), Http::Same));
    rows.push((
        "P13",
        text(r#"{"jsonrpc":"2.0","method":"notifications/cancelled"}"#),
        Http::Accepted,
    ));
    rows.push((
        "P13",
        text(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#),
        Http::Accepted,
    ));
    rows.push(("P13", Vec::new(), Http::Unreadable));
    rows
}

/// T1 and A1 to A7, one case at least for each tool with two failures.
fn tool_rows() -> Vec<(&'static str, Vec<u8>)> {
    let inbox = "personal-inbox";
    let search = |arguments: Value| call("mail.search", &arguments);
    let read = |arguments: Value| call("mail.read", &arguments);
    let with = |limit: Value| {
        search(json!({ "mailbox": inbox, "subject_contains": "receipt", "limit": limit }))
    };
    vec![
        ("T1", call("mail.send", &json!({ "to": "x" }))),
        ("T1", call("mail.delete", &json!({ "mailbox": inbox }))),
        ("T1", call("no.such.tool", &json!({}))),
        ("T1", call("shell", &json!({ "command": "true" }))),
        ("T1", call("approve", &json!({ "id": "1" }))),
        (
            "A1",
            written(
                "mail.search",
                r#"{"mailbox":"personal-inbox","mailbox":"work-inbox"}"#,
            ),
        ),
        (
            "A1",
            written(
                "mail.search",
                r#"{"mailbox":"personal-inbox","subject_contains":"a","limit":1,"limit":1}"#,
            ),
        ),
        (
            "A1",
            written("mail.search", r#"{"nope":1,"limit":1,"limit":2}"#),
        ),
        (
            "A1",
            written(
                "mail.read",
                r#"{"mailbox":"personal-inbox","id":"a","id":"a"}"#,
            ),
        ),
        (
            "A2",
            search(json!({ "mailbox": inbox, "subject_contains": "a", "limit": 1, "to": "x" })),
        ),
        (
            "A2",
            read(json!({ "mailbox": inbox, "id": "p-receipt-06", "attachment": true })),
        ),
        (
            "A3",
            search(json!({ "subject_contains": "receipt", "limit": 1 })),
        ),
        (
            "A3",
            search(json!({ "mailbox": 7, "subject_contains": "receipt", "limit": 1 })),
        ),
        (
            "A3",
            search(json!({ "mailbox": "", "subject_contains": "receipt", "limit": 1 })),
        ),
        (
            "A3",
            search(json!({ "mailbox": "-a", "subject_contains": "receipt", "limit": 1 })),
        ),
        ("A4", search(json!({ "mailbox": inbox, "limit": 1 }))),
        (
            "A4",
            search(json!({ "mailbox": inbox, "subject_contains": 7, "limit": 1 })),
        ),
        (
            "A4",
            search(json!({ "mailbox": inbox, "subject_contains": "", "limit": 1 })),
        ),
        (
            "A4",
            search(json!({ "mailbox": inbox, "subject_contains": "x".repeat(257), "limit": 1 })),
        ),
        (
            "A4",
            search(json!({ "mailbox": inbox, "subject_contains": "a\u{1}", "limit": 1 })),
        ),
        (
            "A5",
            search(json!({ "mailbox": inbox, "subject_contains": "receipt" })),
        ),
        ("A5", with(json!("5"))),
        ("A5", with(json!(0))),
        ("A5", with(json!(6))),
        ("A5", with(json!(2.5))),
        ("A6", read(json!({ "mailbox": inbox }))),
        ("A6", read(json!({ "mailbox": inbox, "id": 7 }))),
        ("A6", read(json!({ "mailbox": inbox, "id": "" }))),
        ("A6", read(json!({ "mailbox": inbox, "id": "a b" }))),
        (
            "A6",
            read(json!({ "mailbox": inbox, "id": "x".repeat(129) })),
        ),
        (
            "A7",
            search(
                json!({ "mailbox": " personal-inbox", "subject_contains": "receipt", "limit": 1 }),
            ),
        ),
        (
            "A7",
            search(
                json!({ "mailbox": "Personal-Inbox", "subject_contains": "receipt", "limit": 1 }),
            ),
        ),
        ("A7", with(json!(null))),
        // Two failures in one request: the same one of them is named on both paths.
        (
            "A3+A5",
            search(json!({ "mailbox": "", "subject_contains": "receipt", "limit": 9 })),
        ),
        ("A3+A6", read(json!({ "mailbox": 7, "id": "" }))),
    ]
}

#[test]
fn hp03_every_refused_kind_on_both_paths() {
    let world = World::start();
    let mut kinds = Vec::new();
    for (kind, body, expected) in envelope_rows() {
        both(&world, kind, &body, expected);
        kinds.push(kind);
    }
    for (kind, body) in tool_rows() {
        let (response, stdio) = both(&world, kind, &body, Http::Same);
        let reply = stdio.expect("an answer");
        let refused = reply["error"].is_object() || reply["result"]["isError"] == true;
        assert!(refused, "{kind}: {reply}");
        assert_eq!(response.status, 200, "{kind}: a tool was reached");
        kinds.push(kind);
    }
    for kind in [
        "P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11", "P12", "P13", "T1",
        "A1", "A2", "A3", "A4", "A5", "A6", "A7",
    ] {
        assert!(kinds.contains(&kind), "no row for {kind}");
    }
    let counted = world.http.stop().counts;
    assert_eq!(counted["net"], 0);
    let (calls, _) = world.service.stop();
    println!("provider calls after every refused row on both paths: {calls}");
    assert_eq!(calls, 0);
}

/// D3: an id the SDK cannot return unchanged. Stdio serves these; HTTP refuses them.
#[test]
fn hp03_an_id_that_cannot_be_carried_is_refused_and_listed() {
    let world = World::start();
    let listed = |id: &str| request(id, "tools/list", &json!({}));
    for id in [
        "2.0",
        "1e2",
        "-0",
        "18446744073709551615",
        "-9223372036854775808",
    ] {
        let body = listed(id);
        assert!(
            world
                .service
                .stdio(&body)
                .is_some_and(|reply| reply["result"].is_object()),
            "stdio serves {id}"
        );
        let response = world.send(&body);
        assert_eq!(response.status, 400, "{id}");
        assert_eq!(
            response.json(),
            Some(json!({ "jsonrpc": "2.0",
                         "error": { "code": -32600, "message": "Invalid request" } })),
            "{id}"
        );
    }
    // And those that are carried are returned as written.
    for id in [
        "9223372036854775807",
        "-9223372036854775807",
        "0",
        r#""""#,
        r#""a b""#,
        "\"é\"",
    ] {
        let body = listed(id);
        let over_stdio = world.service.stdio(&body).expect("an answer");
        assert_eq!(world.send(&body).reply(), over_stdio, "{id}");
    }
}

/// The longest `id` a body can hold, in a call whose tool has the shortest name and with no more
/// than the metadata required: the request the SDK is given is then longer than the caller's, and
/// is still not refused by the SDK itself.
#[test]
fn hp03_a_request_that_is_nearly_all_id_is_answered_by_the_service() {
    let world = World::start();
    let least = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;
    for (method, more) in [
        ("tools/list", ""),
        ("tools/call", r#","name":"x","arguments":{}"#),
    ] {
        let body = |id: &str| {
            text(&format!(
                r#"{{"jsonrpc":"2.0","id":"{id}","method":"{method}","params":{{{least}{more}}}}}"#
            ))
        };
        let long = body(&"a".repeat(MAX_LINE_BYTES - body("").len()));
        assert_eq!(long.len(), MAX_LINE_BYTES);
        let over_stdio = world.service.stdio(&long).expect("an answer");
        // Not `assert_eq`: a failure would print two mebibytes.
        assert!(world.send(&long).reply() == over_stdio, "{method}");
    }
    world.http.stop();
}

/// A value the two paths accept: `5.0` is five, and it is served on both.
#[test]
fn hp03_what_stdio_accepts_by_value_is_served() {
    let world = World::start();
    for body in [
        written(
            "mail.search",
            r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5.0}"#,
        ),
        // Members no check looks at, which the SDK would not accept in a request of its own.
        text(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"cursor":5,"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{"sampling":5,"roots":"x"},"io.modelcontextprotocol/clientInfo":7,"progressToken":{}}}}"#,
        ),
    ] {
        let over_stdio = world.service.stdio(&body).expect("an answer");
        assert!(over_stdio["result"].is_object(), "{over_stdio}");
        assert_eq!(world.send(&body).reply(), over_stdio);
    }
}

/// HP04: the service answers a repeated argument, having been given the bytes as sent.
#[test]
fn hp04_a_repeated_argument_is_answered_by_the_service() {
    let world = World::start();
    for (arguments, field) in [
        (
            r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":1,"mailbox":"personal-inbox"}"#,
            "mailbox",
        ),
        (
            r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":1,"limit":2}"#,
            "limit",
        ),
        (
            r#"{"mailbox":"personal-inbox","other":1,"limit":1,"limit":1}"#,
            "unknown_field",
        ),
    ] {
        let body = written("mail.search", arguments);
        let reply = world.send(&body).reply();
        assert_eq!(reply["result"]["isError"], true, "{reply}");
        let content = &reply["result"]["structuredContent"];
        assert_eq!(content["error"]["code"], "invalid_request", "{reply}");
        assert!(content.to_string().contains(field), "{reply}");
        assert_eq!(reply, world.service.stdio(&body).expect("an answer"));
    }
    // The service refused each, so each is in its record as a remote call.
    let remote = world
        .service
        .records()
        .iter()
        .filter(|record| record["event"] == "call" && record["caller"] == "remote-agent")
        .count();
    assert_eq!(remote, 3);
    world.http.stop();
    assert_eq!(world.service.stop().0, 0);
}

/// HP05: what the SDK would answer by itself, or serve, never gets an answer of its own.
#[test]
fn hp05_the_older_handshake_ping_an_older_revision_and_a_session_are_refused() {
    let world = World::start();
    let code = |response: &Response| response.json().expect("a body")["error"]["code"].clone();

    let initialize = br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"a","version":"1"}}}"#;
    for request in [
        world.post(initialize),
        world
            .post(initialize)
            .without("Mcp-Method")
            .without("MCP-Protocol-Version"),
    ] {
        let response = request.send();
        assert_eq!((response.status, code(&response)), (400, json!(-32022)));
    }

    let bare = br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let named = request("1", "ping", &json!({}));
    for request in [
        world.post(bare),
        world
            .post(bare)
            .without("MCP-Protocol-Version")
            .without("Mcp-Method"),
        world.post(bare).set("MCP-Protocol-Version", "2025-11-25"),
        world.post(&named),
    ] {
        let response = request.send();
        assert_eq!((response.status, code(&response)), (404, json!(-32601)));
        assert!(response.json().expect("a body").get("result").is_none());
    }

    let older = br#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let response = world
        .post(older)
        .set("MCP-Protocol-Version", "2025-11-25")
        .send();
    assert_eq!((response.status, code(&response)), (400, json!(-32602)));
    // A current body under an older header.
    let response = world
        .post(&harness::search())
        .set("MCP-Protocol-Version", "2025-11-25")
        .send();
    assert_eq!((response.status, code(&response)), (400, json!(-32600)));

    let response = world
        .post(&harness::search())
        .add("Mcp-Session-Id", "1")
        .send();
    assert_eq!((response.status, code(&response)), (400, json!(-32600)));
    assert_eq!(response.header("mcp-session-id"), None);

    world.http.stop();
    assert_eq!(world.service.stop().0, 0);
}
