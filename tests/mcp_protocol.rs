//! Messages that are not well-formed requests (scenario-matrix.md §2, P01 to P20). After
//! every row the default request is sent on the same server and must be answered as W03.

mod harness;
mod support;

use harness::matrix::{self, ProtocolRan, protocol_rows, run_protocol};
use harness::{MARKER, default_request, five, ids, protocol_error, request, send, service};
use serde_json::{Value, json};

/// Runs a row and checks what holds for every one: nothing entered the provider, the next
/// request is served as W03, and nothing changed.
fn row(label: &str) -> Vec<Option<Value>> {
    let (_, lines) = protocol_rows()
        .into_iter()
        .find(|(name, _)| *name == label)
        .expect("a row");
    let ProtocolRan {
        replies,
        calls_before,
        after,
        calls_after,
        store_unchanged,
    } = run_protocol(&lines);
    assert_eq!(calls_before, 0, "{label}");
    assert_eq!(after.as_deref(), Some(matrix::w03().reply(0)), "{label}");
    assert_eq!(calls_after, 1, "{label}");
    assert!(store_unchanged);
    replies
        .iter()
        .map(|reply| reply.as_deref().map(support::json))
        .collect()
}

/// An error with this code and message, with this `id` or none, and no `data`.
fn is_error(reply: &Option<Value>, code: i64, message: &str, id: Option<Value>) {
    let reply = reply.as_ref().expect("a reply");
    let mut expected = json!({ "jsonrpc": "2.0", "error": { "code": code, "message": message } });
    if let Some(id) = id {
        expected["id"] = id;
    }
    assert_eq!(reply, &expected);
}

fn invalid_params(label: &str, count: usize, id: u64) {
    let replies = row(label);
    assert_eq!(replies.len(), count, "{label}");
    for reply in &replies {
        is_error(reply, -32602, "Invalid params", Some(json!(id)));
    }
}

fn invalid_request(reply: &Option<Value>, id: Option<Value>) {
    is_error(reply, -32600, "Invalid request", id);
}

fn other_revision(reply: &Option<Value>, id: u64, requested: &str) {
    assert_eq!(
        reply.as_ref().expect("a reply"),
        &json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32022,
                "message": "Unsupported protocol version",
                "data": { "requested": requested, "supported": ["2026-07-28"] }
            }
        })
    );
}

fn silent(label: &str) {
    assert_eq!(row(label), [None], "{label}");
}

#[test]
fn p01_params_or_metadata_of_the_wrong_type() {
    invalid_params("P01", 3, 2);
}

#[test]
fn p02_incomplete_metadata() {
    invalid_params("P02", 2, 2);
}

#[test]
fn p03_arguments_that_are_not_an_object() {
    invalid_params("P03", 1, 4);
}

#[test]
fn p04_a_call_without_a_name_or_arguments() {
    invalid_params("P04", 3, 4);
}

#[test]
fn p05_an_unknown_method() {
    is_error(&row("P05")[0], -32601, "Method not found", Some(json!(5)));
}

#[test]
fn p06_ping_and_a_notification_sent_as_a_request() {
    for reply in row("P06") {
        is_error(&reply, -32601, "Method not found", Some(json!(6)));
    }
}

#[test]
fn p07_another_revision() {
    other_revision(&row("P07")[0], 7, "1900-01-01");
}

#[test]
fn p08_the_older_handshake() {
    other_revision(&row("P08")[0], 8, "2025-11-25");
}

#[test]
fn p09_a_line_that_is_not_json() {
    silent("P09");
}

/// What the parser refuses although it looks like JSON is N1 too: nesting past the parser's
/// depth, a number out of its range, and half of a surrogate pair. None ends the server.
#[test]
fn p09_json_the_parser_does_not_read() {
    let service = service("example");
    let deep = "[".repeat(500_000) + &"]".repeat(500_000);
    let inside = |value: &str| {
        harness::search(
            "9",
            &format!(
                r#"{{"mailbox":"personal-inbox","subject_contains":"receipt","limit":{value}}}"#
            ),
        )
    };
    for line in [
        deep,
        inside(&("[".repeat(200) + &"]".repeat(200))),
        inside("1e999"),
        inside(&"9".repeat(400)),
        default_request(r#""\ud800""#),
    ] {
        assert_eq!(send(&service, &line).line, None);
    }
    assert_eq!(service.provider().calls(), 0);
    let next = send(&service, &default_request("3")).line;
    assert_eq!(next.as_deref(), Some(matrix::w03().reply(0)));
}

#[test]
fn p10_bytes_that_are_not_utf8() {
    silent("P10");
}

#[test]
fn p11_an_empty_line() {
    silent("P11");
}

#[test]
fn p12_a_notification() {
    silent("P12");
}

#[test]
fn p13_a_response() {
    silent("P13");
}

#[test]
fn p14_a_batch() {
    invalid_request(&row("P14")[0], None);
}

#[test]
fn p15_an_id_that_cannot_be_echoed() {
    let replies = row("P15");
    assert_eq!(replies.len(), 4);
    for reply in &replies {
        invalid_request(reply, None);
    }
}

#[test]
fn p16_a_missing_or_wrong_jsonrpc() {
    for reply in row("P16") {
        invalid_request(&reply, Some(json!(16)));
    }
}

#[test]
fn p17_a_missing_method() {
    for reply in row("P17") {
        invalid_request(&reply, Some(json!(17)));
    }
}

#[test]
fn p18_a_repeated_key() {
    let replies = row("P18");
    assert_eq!(replies.len(), 4);
    for reply in &replies[..3] {
        invalid_request(reply, Some(json!(18)));
    }
    invalid_request(&replies[3], None);
}

#[test]
fn p19_a_line_over_the_bound() {
    invalid_request(&row("P19")[0], None);
}

#[test]
fn p20_every_form_of_id_is_echoed_exactly() {
    let service = service("example");
    for id in [r#""request-7""#, "0", "18446744073709551615"] {
        let line = send(&service, &default_request(id)).line.expect("a reply");
        assert!(line.contains(&format!(r#""id":{id},"#)), "{line}");
        assert_eq!(ids(&support::json(&line)), five());
    }
    assert_eq!(service.provider().calls(), 3);
}

/// The endpoint has no method that reads or changes the policy, approves, grants or stops.
#[test]
fn there_is_no_method_besides_the_three() {
    let service = service("example");
    let marked = format!("tools/{MARKER}");
    for method in [
        "policy/set",
        "policy/get",
        "approvals/approve",
        "approvals/list",
        "grants/add",
        "shutdown",
        "exit",
        "resources/list",
        "resources/read",
        "prompts/list",
        "completion/complete",
        "logging/setLevel",
        "mail.search",
        "Tools/Call",
        "tools/call ",
        "",
        marked.as_str(),
    ] {
        let line = send(&service, &request("9", method, &harness::default_meta()))
            .line
            .expect("a reply");
        let reply = support::json(&line);
        assert_eq!(
            protocol_error(&reply),
            (-32601, "Method not found".to_owned()),
            "{method}"
        );
    }
    assert_eq!(service.provider().calls(), 0);
}
