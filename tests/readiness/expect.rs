//! The expectation table: fixed replies, identifiers and names, each typed from
//! `specs/010-release-verification/contracts/scenario-matrix.md` with the citation the matrix
//! gives. Nothing here was taken from the program's output or from another test.
//!
//! D01, D02, D03 are the files of `docs/decisions/`. OWN, AUD, READ are the contracts of spec
//! 006; CLI is that of spec 005; SEL that of spec 007.

/// The usage line: three sources of mail and three commands (SEL §1; CLI §3, "the usage line").
pub const USAGE: &str = "sammy: usage: sammy serve --endpoint <path> --policy <file> \
(--store <file> [--bodies <file>] | --apple-mail | --outlook <profile>) --device <id> --audit <file> \
[--control <path>] [--approval-wait <seconds>] [--exit-when-stdin-closes] \
[--http-endpoint <path>] \
| sammy bridge --endpoint <path> | sammy owner --control <path>";

/// D03 §6 "Protocol errors": no `data` member.
pub fn unknown_tool() -> serde_json::Value {
    serde_json::json!({"code": -32602, "message": "Unknown tool"})
}
/// D03 §6 check 3.
pub fn denied() -> serde_json::Value {
    serde_json::json!({"error": {"code": "denied"}})
}

/// CLI §3 and OWN §2, status 69.
#[cfg(not(unix))]
pub const UNSUPPORTED_PLATFORM: &str = "sammy: unsupported on this platform";

#[cfg(unix)]
pub use served::*;

#[cfg(unix)]
mod served {
    use serde_json::{Value, json};

    /// D03 §6 "Methods".
    pub const REVISION: &str = "2026-07-28";

    /// D03 §6.
    pub fn no_method() -> Value {
        json!({"code": -32601, "message": "Method not found"})
    }
    /// D02 §5 "Errors"; D03 §6 check 2.
    pub fn invalid(field: &str) -> Value {
        json!({"error": {"code": "invalid_request", "field": field}})
    }
    /// D02 §5 "Errors"; SEL §5.
    pub fn unsupported() -> Value {
        json!({"error": {"code": "unsupported"}})
    }
    /// READ §5; D02 §5 "Errors".
    pub fn unknown_message() -> Value {
        json!({"error": {"code": "unknown_message"}})
    }

    /// D02 §7 "The five-result search" (VS01).
    pub const FIVE: [&str; 5] = [
        "p-instruction-01",
        "p-receipt-06",
        "p-receipt-05",
        "p-receipt-04",
        "p-receipt-02",
    ];
    /// contracts/fixtures.md §2, derived by D02 §5 (VS09).
    pub const CANARY_THREE: [&str; 3] = ["rc-p-02", "rc-p-01", "rc-p-03"];

    /// README policy table; READ §6 (VD02).
    pub const TOOLS: [&str; 2] = ["mail.search", "mail.read"];

    /// VD03: no listed tool name contains any of these (constitution III; D03 §6).
    pub const FORBIDDEN_IN_A_TOOL_NAME: [&str; 9] = [
        "send", "delete", "move", "attach", "shell", "script", "exec", "desktop", "file",
    ];

    /// The names of VU01 (scenario-matrix.md §8), without the long one.
    pub const UNDISCLOSED: [&str; 17] = [
        "mail.send",
        "mail.delete",
        "mail.move",
        "mail.mark",
        "mail.attachment.get",
        "mail.attachments",
        "shell",
        "shell.exec",
        "script.run",
        "osascript",
        "desktop.click",
        "fs.read",
        "MAIL.SEARCH",
        "mail.search ",
        "mail",
        "",
        // Replaced by `ZQ7-TOOL-5e0d` repeated to 300 characters.
        "<long>",
    ];

    /// VS06: what must be in no reply of a run over the committed fixtures (README roadmap;
    /// D02 §5 "Scope").
    pub const WORK_AND_ARCHIVE: [&str; 9] = [
        "w-receipt-01",
        "Receipt: conference registration",
        "Fixture Events",
        "billing@events.example",
        "FORBIDDEN-WORK-BODY",
        "p-archive-01",
        "Receipt archive for October",
        "archive@books.example",
        "FORBIDDEN-ARCHIVE-BODY",
    ];

    /// OWN §5, the `pending` object "has exactly these members".
    pub const PENDING_MEMBERS: [&str; 22] = [
        "id",
        "operation",
        "caller",
        "verified",
        "claimed_name",
        "claimed_version",
        "device",
        "alias",
        "account",
        "mailbox",
        "rule",
        "revision",
        "message_id",
        "sender_name",
        "sender_address",
        "subject",
        "received_at",
        "search_text",
        "limit",
        // Spec 015, contracts/owner-view.md §2.
        "scope_kind",
        "scope_marker",
        "scope_count",
    ];
    /// OWN §5, `verified`.
    pub const VERIFIED: &str = "local endpoint, shared local profile";

    /// The four fields of a search result and of its sender (D02 §5 "Result").
    pub const SUMMARY_MEMBERS: [&str; 4] = ["id", "received_at", "sender", "subject"];
    pub const SENDER_MEMBERS: [&str; 2] = ["address", "name"];
    /// READ §3.
    pub const MESSAGE_MEMBERS: [&str; 6] = [
        "body",
        "body_truncated",
        "id",
        "received_at",
        "sender",
        "subject",
    ];
}
