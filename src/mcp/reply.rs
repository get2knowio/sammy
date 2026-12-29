//! Result and error lines (contracts/mcp-surface.md §4 to §6). Every message text is a
//! constant: the only values taken from a request are its `id` and, for another revision, the
//! revision it asked for.

use sammy_core::{MailError, MessageSummary, ReadResult};
use serde_json::{Value, json};

use super::{CallClass, PROTOCOL_VERSION};
use crate::service::CallReply;

/// A protocol error's code and its fixed message.
#[derive(Clone, Copy)]
pub(crate) struct Error {
    code: i32,
    message: &'static str,
}

impl Error {
    pub(crate) fn code(self) -> i32 {
        self.code
    }
}

/// E1.
const UNKNOWN_TOOL: Error = Error {
    code: -32602,
    message: "Unknown tool",
};
/// E2.
pub(crate) const INVALID_PARAMS: Error = Error {
    code: -32602,
    message: "Invalid params",
};
/// E3.
pub(crate) const METHOD_NOT_FOUND: Error = Error {
    code: -32601,
    message: "Method not found",
};
/// E4 and E5.
pub(crate) const INVALID_REQUEST: Error = Error {
    code: -32600,
    message: "Invalid request",
};
/// E6.
pub(crate) const UNSUPPORTED_VERSION: Error = Error {
    code: -32022,
    message: "Unsupported protocol version",
};

fn error_value(id: Option<&Value>, error: Error) -> Value {
    let mut reply = json!({
        "jsonrpc": "2.0",
        "error": { "code": error.code, "message": error.message }
    });
    if let Some(id) = id {
        reply["id"] = id.clone();
    }
    reply
}

/// A protocol error line; without an `id` member if there is none to echo.
pub(crate) fn error(id: Option<&Value>, error: Error) -> String {
    error_value(id, error).to_string()
}

/// E6.
pub(crate) fn unsupported_version(id: &Value, requested: &str) -> String {
    let mut reply = error_value(Some(id), UNSUPPORTED_VERSION);
    reply["error"]["data"] = json!({ "requested": requested, "supported": [PROTOCOL_VERSION] });
    reply.to_string()
}

fn result(id: &Value, result: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

/// The result of `server/discover`. It says nothing about the policy.
pub(crate) fn discover(id: &Value) -> String {
    result(
        id,
        json!({
            "resultType": "complete",
            "supportedVersions": [PROTOCOL_VERSION],
            "capabilities": { "tools": {} },
            "ttlMs": 0,
            "cacheScope": "private",
            "_meta": { "io.modelcontextprotocol/serverInfo":
                { "name": "sammy", "version": env!("CARGO_PKG_VERSION") } }
        }),
    )
}

/// The result of `tools/list`.
pub(crate) fn tool_list(id: &Value, tools: Vec<Value>) -> String {
    result(
        id,
        json!({
            "resultType": "complete",
            "tools": tools,
            "ttlMs": 0,
            "cacheScope": "private"
        }),
    )
}

fn message(summary: &MessageSummary) -> Value {
    json!({
        "id": summary.id().as_str(),
        "sender": {
            "name": summary.sender().name(),
            "address": summary.sender().address()
        },
        "subject": summary.subject(),
        "received_at": summary.received_at().as_str()
    })
}

/// The four fields a search gives for the message, and its body.
fn read_message(found: &ReadResult) -> Value {
    let mut value = message(found.message());
    value["body"] = Value::from(found.body().text());
    value["body_truncated"] = Value::from(found.body().truncated());
    value
}

fn tool_result(id: &Value, is_error: bool, structured: Value) -> String {
    let text = structured.to_string();
    result(
        id,
        json!({
            "resultType": "complete",
            "isError": is_error,
            "structuredContent": structured,
            "content": [{ "type": "text", "text": text }]
        }),
    )
}

fn failure(error: MailError) -> (&'static str, CallClass) {
    match error {
        MailError::UnknownMailbox => ("unknown_mailbox", CallClass::UnknownMailbox),
        MailError::Unsupported => ("unsupported", CallClass::Unsupported),
        MailError::PermissionRequired => ("permission_required", CallClass::PermissionRequired),
        MailError::Unavailable => ("unavailable", CallClass::Unavailable),
        MailError::UnknownMessage => ("unknown_message", CallClass::UnknownMessage),
        MailError::ProviderFailure => ("provider_failure", CallClass::ProviderFailure),
    }
}

/// The reply to one call, and what to note about it (T1 to T9).
pub(crate) fn call(id: &Value, reply: &CallReply) -> (String, CallClass) {
    let (code, field, class) = match reply {
        CallReply::Served(found) => {
            let messages: Vec<Value> = found.messages().iter().map(message).collect();
            let line = tool_result(id, false, json!({ "messages": messages }));
            return (line, CallClass::Served);
        }
        CallReply::Read(found) => {
            let line = tool_result(id, false, json!({ "message": read_message(found) }));
            return (line, CallClass::Served);
        }
        CallReply::NoSuchOperation => {
            return (error(Some(id), UNKNOWN_TOOL), CallClass::UnknownTool);
        }
        CallReply::Invalid(field) => (
            "invalid_request",
            Some(field.name()),
            CallClass::InvalidRequest,
        ),
        CallReply::Denied => ("denied", None, CallClass::Denied),
        CallReply::Unsupported => ("unsupported", None, CallClass::Unsupported),
        CallReply::PermissionRequired => {
            ("permission_required", None, CallClass::PermissionRequired)
        }
        CallReply::Failed(error) => {
            let (code, class) = failure(*error);
            (code, None, class)
        }
    };
    let mut content = json!({ "error": { "code": code } });
    if let Some(field) = field {
        content["error"]["field"] = Value::from(field);
    }
    (tool_result(id, true, content), class)
}
