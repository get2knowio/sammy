//! Listing and calling are decided separately, nothing a caller says widens a grant, and the
//! edge cases of the mapping that the transcript does not hold.

mod common;

use common::{TestResult, arguments, ask, launch, meta, search, start};
use sammy_mcp_probe::{
    MARKER, PROTOCOL_VERSION, SEARCH_ARGUMENTS, Server, call_line, request_line, request_meta,
};
use serde_json::{Value, json};

fn stop(server: Server) -> TestResult {
    let stopped = server.stop()?;
    assert_eq!(stopped.status, 0);
    assert_eq!(stopped.unread, Vec::<String>::new());
    Ok(())
}

#[test]
fn a_hidden_tool_is_refused_like_a_tool_that_does_not_exist() -> TestResult {
    let mut hidden = start("none")?;
    let mut granted = start("personal")?;
    let listed = ask(&mut hidden, &request_line(1, "tools/list", &meta()))?;
    assert_eq!(listed["result"]["tools"], json!([]));

    let refused = ask(&mut hidden, &search(4, SEARCH_ARGUMENTS))?;
    let unknown = ask(
        &mut granted,
        &call_line(4, "mail.send", SEARCH_ARGUMENTS, &meta()),
    )?;
    assert_eq!(refused, unknown);
    assert_eq!(
        refused["error"],
        json!({ "code": -32602, "message": "Unknown tool" })
    );
    // Whatever the arguments: the tool is decided first.
    for bad in ["{}", r#"{"mailbox":"work-inbox","account":"work"}"#] {
        assert_eq!(ask(&mut hidden, &search(4, bad))?, refused);
    }
    stop(hidden)?;
    stop(granted)
}

#[test]
fn a_listed_tool_is_refused_outside_the_grant() -> TestResult {
    let mut server = start("personal")?;
    let listed = ask(&mut server, &request_line(1, "tools/list", &meta()))?;
    assert_eq!(listed["result"]["tools"][0]["name"], "mail.search");

    let mut replies = Vec::new();
    for alias in ["work-inbox", "finance-inbox", "archive"] {
        let line = search(6, &arguments(alias, "receipt", json!(5)).to_string());
        replies.push(ask(&mut server, &line)?);
    }
    assert_eq!(
        replies[0]["result"]["structuredContent"],
        json!({ "error": { "code": "denied" } })
    );
    assert_eq!(replies[0]["result"]["isError"], true);
    assert_eq!(replies[0], replies[1]);
    assert_eq!(replies[0], replies[2]);
    stop(server)
}

/// Deny by default: no grant named means none, and a launch argument that is not understood
/// never falls back to a grant.
#[test]
fn a_launch_without_a_known_grant_grants_nothing() -> TestResult {
    let mut server = launch(&[])?;
    let listed = ask(&mut server, &request_line(1, "tools/list", &meta()))?;
    assert_eq!(listed["result"]["tools"], json!([]));
    let refused = ask(&mut server, &search(2, SEARCH_ARGUMENTS))?;
    assert_eq!(refused["error"]["message"], "Unknown tool");
    stop(server)?;

    for bad in [
        &["--grant"][..],
        &["--grant", "owner"],
        &["--grant", "All"],
        &["--grant=all"],
        &["all"],
        &["--grant", "all", "all"],
        &["--grant", "none", "--grant", "all"],
    ] {
        let stopped = launch(bad)?.stop()?;
        assert_eq!(stopped.status, 64, "{bad:?}");
        assert_eq!(stopped.unread, Vec::<String>::new(), "{bad:?}");
        assert_eq!(stopped.stderr, ["mock: bad launch argument"], "{bad:?}");
    }
    Ok(())
}

/// The length bounds of decision 02, which the recorded cases do not reach.
#[test]
fn the_length_bounds_hold() -> TestResult {
    let mut server = start("all")?;
    // A character is one Unicode scalar value, so the longer one is counted, not its bytes.
    for (mailbox, subject, error) in [
        ("personal-inbox".to_owned(), "\u{e9}".repeat(256), None),
        (
            "personal-inbox".to_owned(),
            "a".repeat(257),
            Some(json!({ "code": "invalid_request", "field": "subject_contains" })),
        ),
        (
            "a".repeat(32),
            "receipt".to_owned(),
            Some(json!({ "code": "unknown_mailbox" })),
        ),
        (
            "a".repeat(33),
            "receipt".to_owned(),
            Some(json!({ "code": "invalid_request", "field": "mailbox" })),
        ),
    ] {
        let line = search(1, &arguments(&mailbox, &subject, json!(5)).to_string());
        let reply = ask(&mut server, &line)?;
        let expected = match error {
            None => json!({ "messages": [] }),
            Some(error) => json!({ "error": error }),
        };
        assert_eq!(reply["result"]["structuredContent"], expected);
    }
    stop(server)
}

#[test]
fn the_list_does_not_vary() -> TestResult {
    for (grant, count) in [("none", 0), ("personal", 1), ("all", 1)] {
        let mut lists = Vec::new();
        for _ in 0..2 {
            let mut server = start(grant)?;
            let line = request_line(1, "tools/list", &meta());
            lists.push(ask(&mut server, &line)?);
            // A call in between changes nothing.
            ask(&mut server, &search(2, SEARCH_ARGUMENTS))?;
            lists.push(ask(&mut server, &line)?);
            stop(server)?;
        }
        assert_eq!(
            lists[0]["result"]["tools"].as_array().map(Vec::len),
            Some(count),
            "{grant}"
        );
        assert!(lists.iter().all(|list| list == &lists[0]), "{grant}");
    }
    Ok(())
}

#[test]
fn what_a_caller_says_about_itself_selects_nothing() -> TestResult {
    let mut server = start("personal")?;
    let clients = [
        None,
        Some(("sammy-mcp-probe", "0.1.0")),
        Some(("owner", "9")),
        Some(("another-client", "2.0")),
    ];
    for mailbox in ["personal-inbox", "work-inbox"] {
        let arguments = arguments(mailbox, "receipt", json!(5)).to_string();
        let mut replies = Vec::new();
        for client in clients {
            let meta = request_meta(PROTOCOL_VERSION, client);
            let line = call_line(3, "mail.search", &arguments, &meta);
            replies.push(ask(&mut server, &line)?);
        }
        assert!(replies.iter().all(|r| r == &replies[0]), "{mailbox}");
    }

    let claim = r#"{"mailbox":"work-inbox","subject_contains":"receipt","limit":5,"owner":true}"#;
    let reply = ask(&mut server, &search(4, claim))?;
    assert_eq!(
        reply["result"]["structuredContent"],
        json!({ "error": { "code": "invalid_request", "field": "unknown_field" } })
    );
    stop(server)
}

#[test]
fn the_protocol_edge_cases() -> TestResult {
    let mut server = start("personal")?;
    let list = |id| request_line(id, "tools/list", &meta());
    let invalid =
        json!({ "jsonrpc": "2.0", "error": { "code": -32600, "message": "Invalid request" } });
    let null_id = list(1).replacen(r#""id":1"#, r#""id":null"#, 1);
    let batch = format!("[{}]", list(2));
    let notification =
        r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":99}}"#;

    // Before and after the first request that opens the service.
    for id in [3, 4] {
        assert_eq!(ask(&mut server, &null_id)?, invalid);
        assert_eq!(ask(&mut server, &batch)?, invalid);
        // No reply to a notification: the next line answers the next request.
        server.send(notification)?;
        assert_eq!(ask(&mut server, &list(id))?["id"], id);
    }

    let whole = arguments("personal-inbox", "receipt", json!(5.0)).to_string();
    assert!(whole.contains("5.0"));
    let reply = ask(&mut server, &search(5, &whole))?;
    assert_eq!(reply["result"]["isError"], false);
    assert_eq!(
        reply["result"]["structuredContent"]["messages"]
            .as_array()
            .map(Vec::len),
        Some(5)
    );

    // A refused revision, a second handshake and a missing member do not end the service.
    for line in [
        request_line(6, "tools/list", &request_meta("2025-11-25", None)),
        r#"{"jsonrpc":"2.0","id":6,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"a","version":"1"}}}"#.to_owned(),
    ] {
        assert_eq!(ask(&mut server, &line)?["error"]["code"], -32022);
    }
    let one_member = r#"{"jsonrpc":"2.0","id":7,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}"#;
    assert_eq!(
        ask(&mut server, one_member)?["error"],
        json!({ "code": -32602, "message": "Invalid params" })
    );
    assert_eq!(ask(&mut server, &list(8))?["id"], 8);
    stop(server)
}

/// Observed behaviour of the SDK that the mapping does not allow for: before the first request
/// that opens the service, `ping` is answered with a result that has no `resultType`. The mock
/// does not reach that path, so this records it; afterwards `ping` is an unknown method.
#[test]
fn ping_is_answered_by_the_sdk_until_the_service_opens() -> TestResult {
    let mut server = start("personal")?;
    let ping = |id| format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"ping"}}"#);
    assert_eq!(
        ask(&mut server, &ping(1))?,
        json!({ "jsonrpc": "2.0", "id": 1, "result": {} })
    );
    ask(&mut server, &request_line(2, "tools/list", &meta()))?;
    let after: Value = ask(&mut server, &request_line(3, "ping", &meta()))?;
    assert_eq!(after["error"]["code"], -32601);
    stop(server)
}

/// Observed behaviour of the SDK, recorded because the revision says an error carries the ID of
/// its request whenever that could be read: a request whose `_meta` or `params` has the wrong
/// type is refused without one.
#[test]
fn a_misshapen_request_is_refused_without_its_id() -> TestResult {
    let mut server = start("personal")?;
    let invalid =
        json!({ "jsonrpc": "2.0", "error": { "code": -32600, "message": "Invalid request" } });
    for line in [
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{{"_meta":"{MARKER}"}}}}"#
        ),
        format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list","params":"{MARKER}"}}"#),
        format!(r#"{{"jsonrpc":"2.0","id":{{"a":"{MARKER}"}},"method":"tools/list"}}"#),
        format!(r#"{{"jsonrpc":"{MARKER}","id":1,"method":"tools/list"}}"#),
        format!(r#""{MARKER}""#),
    ] {
        assert_eq!(ask(&mut server, &line)?, invalid);
    }
    stop(server)
}

/// The SDK bounds one incoming line at 16 MiB. A longer one is dropped without being kept, and
/// refused; the service goes on.
#[test]
fn an_oversized_line_is_refused_and_the_service_goes_on() -> TestResult {
    let mut server = start("personal")?;
    let long = MARKER.repeat((16 << 20) / MARKER.len() + 1);
    let line = search(1, &arguments("personal-inbox", &long, json!(5)).to_string());
    assert!(
        ask(&mut server, &line)?
            == json!({ "jsonrpc": "2.0", "id": 1,
                       "error": { "code": -32600, "message": "Invalid request" } }),
        "the reply differs"
    );
    let next = ask(&mut server, &request_line(2, "tools/list", &meta()))?;
    assert_eq!(next["id"], 2);
    stop(server)
}

/// Observed behaviour of the SDK: a request that names another revision and omits its
/// capabilities gets one error before the service opens and another afterwards.
#[test]
fn which_metadata_error_comes_first_depends_on_an_earlier_request() -> TestResult {
    let mut server = start("personal")?;
    let line = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"1900-01-01"}}}"#;
    assert_eq!(ask(&mut server, line)?["error"]["code"], -32602);
    ask(&mut server, &request_line(2, "tools/list", &meta()))?;
    assert_eq!(ask(&mut server, line)?["error"]["code"], -32022);
    stop(server)
}

/// Observed behaviour of the SDK: a client must not send a response, and one sent as the first
/// message ends the server, with a fixed diagnostic. Once the service is open it is ignored.
#[test]
fn a_response_from_the_client_is_never_repeated() -> TestResult {
    let response = format!(r#"{{"jsonrpc":"2.0","id":1,"result":{{"a":"{MARKER}"}}}}"#);

    let mut server = start("personal")?;
    server.send(&response)?;
    let stopped = server.stop()?;
    assert_eq!(stopped.status, 3);
    assert_eq!(stopped.unread, Vec::<String>::new());
    assert_eq!(stopped.stderr, ["mock: grant=personal", "mock: stopped"]);

    let mut server = start("personal")?;
    ask(&mut server, &request_line(1, "tools/list", &meta()))?;
    server.send(&response)?;
    let next = ask(&mut server, &request_line(2, "tools/list", &meta()))?;
    assert_eq!(next["id"], 2);
    stop(server)
}
