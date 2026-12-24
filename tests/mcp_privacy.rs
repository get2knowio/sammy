//! Nothing a caller sends comes back, and no work data leaves (scenario-matrix.md §2, I2 and
//! I5).

mod harness;
mod support;

use harness::matrix;
use harness::{
    ARGUMENTS, MARKER, call, call_with, forbidden_text, meta, request, search, send, service,
};
use serde_json::{Value, json};

/// The default arguments with one value or key replaced.
fn arguments(mailbox: &str, subject: &str, extra: &str) -> String {
    format!(
        r#"{{"mailbox":{},"subject_contains":{},"limit":5{extra}}}"#,
        Value::from(mailbox),
        Value::from(subject)
    )
}

#[test]
fn i2_what_is_sent_does_not_come_back() {
    let claims_name = meta(Some((MARKER, "1")));
    let claims_version = meta(Some(("client", MARKER)));
    let lines = [
        search("1", &arguments(MARKER, "receipt", "")),
        search("1", &arguments("personal-inbox", MARKER, "")),
        search(
            "1",
            &arguments("personal-inbox", "receipt", &format!(r#","{MARKER}":1"#)),
        ),
        search(
            "1",
            &arguments(
                "personal-inbox",
                "receipt",
                &format!(r#","account":"{MARKER}""#),
            ),
        ),
        search(
            "1",
            &format!(
                r#"{{"mailbox":"personal-inbox","subject_contains":"receipt","limit":"{MARKER}"}}"#
            ),
        ),
        call("1", MARKER, ARGUMENTS),
        request("1", MARKER, &meta(None)),
        call_with("1", "mail.search", ARGUMENTS, &claims_name),
        call_with("1", "mail.search", ARGUMENTS, &claims_version),
    ];
    let service = service("example");
    for line in &lines {
        assert!(line.contains(MARKER));
        let reply = send(&service, line).line.expect("a reply");
        assert!(!reply.contains(MARKER), "{reply}");
    }

    // As the `id`, it is the `id` and appears nowhere else.
    let id = Value::from(MARKER).to_string();
    let reply = send(&service, &search(&id, ARGUMENTS))
        .line
        .expect("a reply");
    let mut reply = support::json(&reply);
    assert_eq!(reply["id"], json!(MARKER));
    reply["id"] = Value::Null;
    assert!(!reply.to_string().contains(MARKER));
}

#[test]
fn i5_no_reply_holds_forbidden_text() {
    let forbidden = forbidden_text();
    let mut replies: Vec<(&str, String)> = Vec::new();
    for (label, row) in matrix::CALLS {
        // W16 serves the work inbox on purpose.
        if label != "W16" {
            replies.extend(row().replies.into_iter().flatten().map(|r| (label, r)));
        }
    }
    for (label, lines) in matrix::protocol_rows() {
        let ran = matrix::run_protocol(&lines);
        replies.extend(ran.replies.into_iter().flatten().map(|r| (label, r)));
    }
    assert!(replies.len() > 40);
    for (label, reply) in &replies {
        for text in &forbidden {
            assert!(!reply.contains(text), "{label}: a reply holds work data");
        }
    }
    // The search would see it if it were there.
    let served = matrix::w16().reply(0).to_owned();
    assert!(forbidden.iter().any(|text| served.contains(text)));
}
