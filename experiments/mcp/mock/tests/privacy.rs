//! No reply and no diagnostic repeats what a caller sent or holds work data, and standard output
//! carries protocol messages only.

mod common;

use common::{STORE, TestResult, arguments, meta, search, start};
use sammy_mcp_probe::{MARKER, call_line, request_line, request_meta};
use serde_json::{Value, json};

/// One request of each refused or malformed kind, the marker in a different place each time,
/// with whether a reply is due.
fn refused() -> Vec<(&'static str, String, bool)> {
    let ok = |value: Value| value.to_string();
    let valid = arguments("personal-inbox", "receipt", json!(5));
    let mut extra_key = valid.clone();
    extra_key[MARKER] = json!(1);
    let mut extra_value = valid.clone();
    extra_value["account"] = json!(MARKER);
    let client = request_meta("2026-07-28", Some((MARKER, MARKER)));
    vec![
        (
            "tool name",
            call_line(2, MARKER, &ok(valid.clone()), &meta()),
            true,
        ),
        (
            "mailbox",
            search(3, &ok(arguments(MARKER, "receipt", json!(5)))),
            true,
        ),
        (
            "mailbox outside the grant",
            search(4, &ok(arguments("work-inbox", MARKER, json!(5)))),
            true,
        ),
        (
            "subject",
            search(
                5,
                &ok(arguments(
                    "personal-inbox",
                    &format!("{MARKER}\n"),
                    json!(5),
                )),
            ),
            true,
        ),
        (
            "limit",
            search(
                6,
                &ok(arguments("personal-inbox", "receipt", json!(MARKER))),
            ),
            true,
        ),
        ("argument key", search(7, &ok(extra_key)), true),
        ("argument value", search(8, &ok(extra_value)), true),
        (
            "method",
            request_line(9, &format!("mail/{MARKER}"), &meta()),
            true,
        ),
        (
            "arguments as a string",
            search(10, &format!(r#""{MARKER}""#)),
            true,
        ),
        (
            "arguments as a list",
            search(11, &format!(r#"["{MARKER}"]"#)),
            true,
        ),
        ("unparseable line", format!("{MARKER} is not json"), false),
        ("not a request object", format!(r#"["{MARKER}"]"#), true),
        (
            "client name, unknown tool",
            call_line(13, "mail.send", "{}", &client),
            true,
        ),
        (
            "client name, search",
            call_line(14, "mail.search", &ok(valid), &client),
            true,
        ),
    ]
}

#[test]
fn nothing_a_caller_sends_comes_back_and_no_work_data_leaves() -> TestResult {
    let store: Value = serde_json::from_str(STORE)?;
    let work: Vec<&str> = store["messages"]
        .as_array()
        .ok_or("no messages")?
        .iter()
        .filter(|m| m["account"] == "work")
        .flat_map(|m| {
            [
                &m["id"],
                &m["subject"],
                &m["sender"]["name"],
                &m["sender"]["address"],
            ]
        })
        .filter_map(Value::as_str)
        .collect();
    assert!(!work.is_empty());

    for grant in ["personal", "none"] {
        let mut server = start(grant)?;
        let mut replies = Vec::new();
        for (what, line, replies_due) in refused() {
            server.send(&line)?;
            if replies_due {
                // `read` fails on anything but one JSON object on one line.
                replies.push((what, server.read()?.0));
            }
        }
        // Valid searches too: of the allowed alias, and of the refused one.
        for alias in ["personal-inbox", "work-inbox"] {
            server.send(&search(20, &arguments(alias, "re", json!(5)).to_string()))?;
            replies.push(("search", server.read()?.0));
        }
        let stopped = server.stop()?;
        assert_eq!(stopped.status, 0);
        assert_eq!(stopped.unread, Vec::<String>::new());

        for (what, reply) in &replies {
            assert!(!reply.contains(MARKER), "{grant}: {what}: {reply}");
            for value in &work {
                assert!(!reply.contains(value), "{grant}: {what}: work data");
            }
        }
        for line in &stopped.stderr {
            assert!(!line.contains(MARKER), "{grant}: diagnostic: {line}");
            assert!(!work.iter().any(|value| line.contains(value)));
            // Not even a mailbox name.
            assert!(!line.contains("inbox"), "{grant}: diagnostic: {line}");
        }
    }
    Ok(())
}

/// The one caller-supplied value the specification requires in an error: the requested revision.
/// The request ID also comes back, as in every reply.
#[test]
fn the_requested_revision_is_the_only_value_returned_in_an_error() -> TestResult {
    let mut server = start("personal")?;
    let line = request_line(1, "tools/list", &request_meta(MARKER, None));
    server.send(&line)?;
    let (raw, reply) = server.read()?;
    assert_eq!(
        reply["error"],
        json!({
            "code": -32022,
            "message": "Unsupported protocol version",
            "data": { "requested": MARKER, "supported": ["2026-07-28"] }
        })
    );
    assert_eq!(raw.matches(MARKER).count(), 1);
    let stopped = server.stop()?;
    assert!(stopped.stderr.iter().all(|line| !line.contains(MARKER)));
    Ok(())
}

/// The older handshake ends the server with a fixed line; nothing it carried is repeated.
#[test]
fn a_refused_handshake_repeats_nothing_but_its_revision() -> TestResult {
    // 2024-11-05 is what the reverse proxy read for the decision document registers with.
    for revision in ["2025-11-25", "2024-11-05"] {
        let mut server = start("personal")?;
        let line = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"{revision}","capabilities":{{}},"clientInfo":{{"name":"{MARKER}","version":"1"}}}}}}"#
        );
        server.send(&line)?;
        let (raw, reply) = server.read()?;
        assert!(!raw.contains(MARKER));
        assert_eq!(reply["error"]["code"], -32022);
        assert_eq!(reply["error"]["data"]["requested"], revision);
        let stopped = server.stop()?;
        assert_eq!(stopped.status, 2);
        assert_eq!(
            stopped.stderr,
            ["mock: grant=personal", "mock: stopped before serving"]
        );
    }
    Ok(())
}
