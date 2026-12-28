//! The audit checker: `specs/006-approvals-revocation-audit/contracts/audit-log.md` (AUD) §3
//! to §6, written from the contract.

use serde_json::Value;

/// AUD §3: "exactly these members in this order".
pub const MEMBERS: [&str; 13] = [
    "v", "seq", "time", "event", "caller", "tool", "decision", "reason", "outcome", "error",
    "rule", "revision", "approval",
];
/// AUD §4.
const EVENTS: [&str; 10] = [
    "service_started",
    "service_stopped",
    "call",
    "approval_requested",
    "approval_answered",
    "revoked",
    "policy_reloaded",
    "owner_attached",
    "owner_detached",
    "owner_rejected",
];
/// AUD §3.
const TOOLS: [&str; 4] = ["mail.search", "mail.read", "mail.send", "other"];
const DECISIONS: [&str; 3] = ["allow", "ask", "deny"];
const OUTCOMES: [&str; 5] = ["served", "refused", "failed", "suppressed", "abandoned"];
const ERRORS: [&str; 6] = [
    "unknown_mailbox",
    "unknown_message",
    "unsupported",
    "permission_required",
    "unavailable",
    "provider_failure",
];
/// AUD §4 and §6, with the core's codes as §6 lists them.
const REASONS: [&str; 31] = [
    "started",
    "stopped",
    "awaiting_owner",
    "approved",
    "denied_by_owner",
    "revoked",
    "installed",
    "unchanged",
    "locked",
    "attached",
    "detached",
    "bad_greeting",
    "allowed_by_rule",
    "policy_changed",
    "grant_expired",
    "grant_mismatch",
    "unsupported",
    "permission_required",
    "approval_timeout",
    "approval_unavailable",
    "preview_failed",
    "unknown_caller",
    "policy_unavailable",
    "unknown_operation",
    "operation_not_granted",
    "operation_denied",
    "operation_unavailable",
    "invalid_request",
    "denied_by_rule",
    "no_matching_rule",
    "caller_gone",
];
/// AUD §3: "A record is at most 512 bytes".
pub const MAX_RECORD_BYTES: usize = 512;

/// The names of the top-level members of one JSON object, in the order they are written.
fn member_names(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let (mut names, mut depth, mut index, mut expect_name) = (Vec::new(), 0, 0, false);
    while index < bytes.len() {
        match bytes[index] {
            b'{' | b'[' => {
                depth += 1;
                expect_name = depth == 1;
            }
            b'}' | b']' => depth -= 1,
            b',' => expect_name = depth == 1,
            b'"' => {
                let start = index + 1;
                index = start;
                while index < bytes.len() && bytes[index] != b'"' {
                    index += if bytes[index] == b'\\' { 2 } else { 1 };
                }
                if expect_name {
                    names.push(String::from_utf8_lossy(&bytes[start..index]).into_owned());
                    expect_name = false;
                }
            }
            _ => {}
        }
        index += 1;
    }
    names
}

fn in_set(record: &Value, member: &str, set: &[&str], nullable: bool) -> Result<(), String> {
    match &record[member] {
        Value::Null if nullable => Ok(()),
        Value::String(value) if set.contains(&value.as_str()) => Ok(()),
        other => Err(format!("`{member}` is not in its closed set: {other}")),
    }
}

fn numbered(value: &str, prefix: &str) -> bool {
    value.strip_prefix(prefix).is_some_and(|digits| {
        !digits.is_empty() && !digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit())
    })
}

fn time_form(value: &str) -> bool {
    let form = "0000-00-00T00:00:00Z";
    value.len() == form.len()
        && value.bytes().zip(form.bytes()).all(|(got, want)| {
            if want == b'0' {
                got.is_ascii_digit()
            } else {
                got == want
            }
        })
}

/// One record, without its line feed; `rules` are the rule identifiers of the policy in force.
fn record(line: &str, seq: u64, rules: &[&str]) -> Result<Value, String> {
    // The line feed is a byte of the line the file grows by.
    if line.len() + 1 > MAX_RECORD_BYTES {
        return Err(format!("{} bytes, more than 512", line.len() + 1));
    }
    if !line.is_ascii() {
        return Err("not ASCII".into());
    }
    let value: Value = serde_json::from_str(line).map_err(|e| format!("not JSON: {e}"))?;
    let names = member_names(line);
    if names != MEMBERS {
        return Err(format!("members are {names:?}"));
    }
    if value["v"] != 1 {
        return Err("`v` is not 1".into());
    }
    if value["seq"].as_u64() != Some(seq) {
        return Err(format!("`seq` is {} where {seq} is due", value["seq"]));
    }
    if !value["time"].as_str().is_some_and(time_form) {
        return Err(format!("`time` has another form: {}", value["time"]));
    }
    in_set(&value, "event", &EVENTS, false)?;
    in_set(&value, "tool", &TOOLS, true)?;
    in_set(&value, "decision", &DECISIONS, true)?;
    in_set(&value, "reason", &REASONS, false)?;
    in_set(&value, "outcome", &OUTCOMES, true)?;
    in_set(&value, "error", &ERRORS, true)?;
    let caller = value["caller"].as_str().unwrap_or_default();
    if !(caller == "service" || caller == "owner" || numbered(caller, "local-")) {
        return Err(format!("`caller` is {}", value["caller"]));
    }
    match &value["rule"] {
        Value::Null => {}
        Value::String(rule) if rules.contains(&rule.as_str()) => {}
        other => return Err(format!("`rule` is not a rule of the policy: {other}")),
    }
    if !(value["revision"].is_null() || value["revision"].is_u64()) {
        return Err("`revision` is not a number".into());
    }
    match &value["approval"] {
        Value::Null => {}
        Value::String(id) if numbered(id, "a-") => {}
        other => return Err(format!("`approval` is {other}")),
    }
    Ok(value)
}

/// Every line of an audit file of one run of the service.
pub fn check(bytes: &[u8], rules: &[&str]) -> Result<Vec<Value>, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "not UTF-8".to_string())?;
    if !text.is_empty() && !text.ends_with('\n') {
        return Err("the last line has no line feed".into());
    }
    text.lines()
        .zip(1..)
        .map(|(line, seq)| {
            record(line, seq, rules).map_err(|why| format!("record {seq}: {why}: {line}"))
        })
        .collect()
}
