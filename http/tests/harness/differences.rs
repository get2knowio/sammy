//! The listed differences between the two paths (plan.md, "Listed differences"; FR-067). These
//! are all of them. A case that differs in any other way fails. Tracked by issue #124.

use serde_json::Value;

/// The number and what it permits.
pub const DIFFERENCES: [(&str, &str); 6] = [
    (
        "D1",
        "unreadable or empty input: stdio is silent, HTTP answers 400 -32700 with no id",
    ),
    (
        "D2",
        "a notification or a response: stdio is silent, HTTP answers 202 with no body",
    ),
    (
        "D3",
        "an id that is no string and no plain integer within ±(2^63-1): refused over HTTP with \
         -32600 and no id",
    ),
    ("D4", "HTTP has status codes"),
    (
        "D5",
        "member order, which is no difference between two `Value`s",
    ),
    (
        "D6",
        "refusals only HTTP has: credential, Origin, Host, headers, limits",
    ),
];

/// D4: the status that goes with what stdio answers.
pub fn status(reply: &Value) -> u16 {
    match reply["error"]["code"].as_i64() {
        Some(-32601) => 404,
        Some(-32600 | -32700 | -32022) => 400,
        // `Invalid params` on the envelope is the transport's; `Unknown tool` and a tool's own
        // refusal of its arguments reached a tool.
        Some(-32602) if reply["error"]["message"] == "Invalid params" => 400,
        _ => 200,
    }
}
