//! The listed definition of `mail.search`, written by hand so that what is listed is the
//! reviewed text and not generated output.

use serde_json::{Value, json};

pub const TOOL_NAME: &str = "mail.search";

pub const DESCRIPTION: &str = "Mock mail search over synthetic fixtures. \
Returns up to 5 messages whose subject contains the given text, newest first.";

/// The shape for clients. It is not the enforcement: `mail.rs` validates every call itself.
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "mailbox": {
                "type": "string",
                "minLength": 1,
                "maxLength": 32,
                "pattern": "^[a-z0-9]([a-z0-9-]*[a-z0-9])?$"
            },
            "subject_contains": { "type": "string", "minLength": 1, "maxLength": 256 },
            "limit": { "type": "integer", "minimum": 1, "maximum": 5 }
        },
        "required": ["mailbox", "subject_contains", "limit"],
        "additionalProperties": false
    })
}

/// Describes a result and an error alike, because a client may check both against it. A
/// sender's name and address are `null` when the message has none (decision 02).
pub fn output_schema() -> Value {
    json!({
        "type": "object",
        "oneOf": [
            {
                "properties": {
                    "messages": {
                        "type": "array",
                        "maxItems": 5,
                        "items": {
                            "type": "object",
                            "properties": {
                                "id": { "type": "string" },
                                "sender": {
                                    "type": "object",
                                    "properties": {
                                        "name": { "type": ["string", "null"] },
                                        "address": { "type": ["string", "null"] }
                                    },
                                    "required": ["name", "address"],
                                    "additionalProperties": false
                                },
                                "subject": { "type": "string" },
                                "received_at": { "type": "string" }
                            },
                            "required": ["id", "sender", "subject", "received_at"],
                            "additionalProperties": false
                        }
                    }
                },
                "required": ["messages"],
                "additionalProperties": false
            },
            {
                "properties": {
                    "error": {
                        "type": "object",
                        "properties": {
                            "code": { "enum": ["invalid_request", "unknown_mailbox", "denied"] },
                            "field": {
                                "enum": ["mailbox", "subject_contains", "limit", "unknown_field"]
                            }
                        },
                        "required": ["code"],
                        "additionalProperties": false
                    }
                },
                "required": ["error"],
                "additionalProperties": false
            }
        ]
    })
}
