//! Messages that are not well-formed requests (scenario-matrix.md §2, P01 to P20). After
//! every row the default request is sent on the same server and must be answered as W03.

mod harness;
mod support;

use harness::matrix::{self, ProtocolRan, protocol_rows, run_protocol};
use harness::{MARKER, default_request, five, ids, protocol_error, request, send, service};
use sammy::mcp::{Finding, MAX_LINE_BYTES, preflight};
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

/// The finding a line is given, as contracts/http-surface.md §3 of spec 012 names them.
fn finding(line: &[u8]) -> Finding {
    preflight(line)
}

/// The refusal a finding holds: its code and the reply line.
fn refused(line: &str) -> (i64, Value) {
    match finding(line.as_bytes()) {
        Finding::Refused { code, line } => (code, support::json(&line)),
        other => panic!("not refused: {other:?}"),
    }
}

/// `preflight` is the part of `handle_line` that asks no provider: for every protocol row it
/// says what the server then does.
#[test]
fn preflight_agrees_with_the_server_on_every_protocol_row() {
    for (label, lines) in protocol_rows() {
        let service = service("example");
        let server = harness::server(&service);
        for line in lines {
            let answered = server.handle_line(&harness::verified(), &line).line;
            match (finding(&line), answered) {
                (Finding::Unreadable | Finding::NoAnswer, None) => {}
                (Finding::Refused { code, line }, Some(answered)) => {
                    assert_eq!(line, answered, "{label}");
                    assert_eq!(
                        support::json(&line)["error"]["code"],
                        json!(code),
                        "{label}"
                    );
                }
                (other, answered) => panic!("{label}: {other:?} {answered:?}"),
            }
        }
        assert_eq!(service.provider().calls(), 0, "{label}");
    }
}

#[test]
fn preflight_gives_each_parity_row_its_finding() {
    // P1.
    let long = vec![b' '; MAX_LINE_BYTES + 1];
    assert!(matches!(
        finding(&long),
        Finding::Refused { code: -32600, .. }
    ));
    // P2, and an empty line.
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for line in [
        &b"not json"[..],
        &[b'{', 0xff, b'}'],
        b"{} {}",
        deep.as_bytes(),
        br#"{"jsonrpc":"2.0","id":1,"method":"tools/list","x":1e999}"#,
        b"",
    ] {
        assert!(matches!(finding(line), Finding::Unreadable), "{line:?}");
    }
    // P3 to P7.
    for line in [
        "[]",
        r#""text""#,
        r#"{"id":1,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":1}"#,
        r#"{"jsonrpc":"2.0","id":null,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":1.5,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":1,"id":1,"method":"tools/list"}"#,
    ] {
        assert_eq!(refused(line).0, -32600, "{line}");
    }
    // P8 to P12.
    let older = r#"{"jsonrpc":"2.0","id":8,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#;
    assert_eq!(refused(older).0, -32022);
    assert_eq!(
        refused(r#"{"jsonrpc":"2.0","id":8,"method":"initialize"}"#).0,
        -32602
    );
    assert_eq!(
        refused(&request("9", "ping", r#"{}"#)).0,
        -32601,
        "ping is not served"
    );
    assert_eq!(
        refused(r#"{"jsonrpc":"2.0","id":10,"method":"tools/list"}"#).0,
        -32602
    );
    assert_eq!(
        refused(r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{}}"#).0,
        -32602
    );
    let other = default_request("12").replace("2026-07-28", "2025-11-25");
    let (code, line) = refused(&other);
    assert_eq!(code, -32022);
    assert_eq!(line["error"]["data"]["requested"], "2025-11-25");
    // P13.
    for line in [
        r#"{"jsonrpc":"2.0","method":"notifications/cancelled"}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":{}}"#,
    ] {
        assert!(matches!(finding(line.as_bytes()), Finding::NoAnswer));
    }
}

/// What passes names the id, the method and, for a call, the tool, and nothing is decided:
/// a tool that does not exist and arguments that break the contract both pass.
#[test]
fn preflight_passes_what_the_service_decides() {
    let Finding::Request { id, method, tool } = finding(default_request("5").as_bytes()) else {
        panic!("not a request");
    };
    assert_eq!((id, method), (json!(5), "tools/call"));
    assert_eq!(tool.as_deref(), Some("mail.search"));
    for method in ["server/discover", "tools/list"] {
        let line = request(r#""a""#, method, &harness::default_meta());
        let Finding::Request {
            id,
            method: found,
            tool,
        } = finding(line.as_bytes())
        else {
            panic!("not a request: {method}");
        };
        assert_eq!((id, found, tool), (json!("a"), method, None));
    }
    let unknown = default_request("6").replace("mail.search", "mail.send");
    assert!(matches!(
        finding(unknown.as_bytes()),
        Finding::Request { .. }
    ));
}

/// What a finding prints holds nothing that was sent.
#[test]
fn a_finding_prints_nothing_of_the_request() {
    let line = default_request(&format!(r#""{MARKER}""#)).replace("mail.search", MARKER);
    let printed = format!("{:?}", finding(line.as_bytes()));
    assert!(!printed.contains(MARKER), "{printed}");
    let printed = format!(
        "{:?}",
        finding(format!(r#"{{"jsonrpc":"2.0","id":"{MARKER}","method":"x"}}"#).as_bytes())
    );
    assert!(!printed.contains(MARKER), "{printed}");
}
