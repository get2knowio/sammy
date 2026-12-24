//! The probe's own copy of the listed schemas, and a validator for exactly the keywords the
//! output schema uses. Any other keyword is an error, so that nothing is silently unchecked.

use serde_json::{Value, json};

pub fn expected_input_schema() -> Value {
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

pub fn expected_output_schema() -> Value {
    output_schema(json!(["invalid_request", "unknown_mailbox", "denied"]))
}

/// The output schema of the product (spec 005): the same shape with every code it can return.
pub fn expected_sammy_output_schema() -> Value {
    output_schema(json!([
        "invalid_request",
        "denied",
        "unsupported",
        "permission_required",
        "unknown_mailbox",
        "unavailable",
        "provider_failure"
    ]))
}

/// The input schema of the product's `mail.read` (spec 006).
pub fn expected_read_input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "mailbox": {
                "type": "string",
                "minLength": 1,
                "maxLength": 32,
                "pattern": "^[a-z0-9]([a-z0-9-]*[a-z0-9])?$"
            },
            "id": {
                "type": "string",
                "minLength": 1,
                "maxLength": 128,
                "pattern": "^[A-Za-z0-9_-]+$"
            }
        },
        "required": ["mailbox", "id"],
        "additionalProperties": false
    })
}

/// The output schema of the product's `mail.read` (spec 006).
pub fn expected_read_output_schema() -> Value {
    let message = json!({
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
            "received_at": { "type": "string" },
            "body": { "type": "string" },
            "body_truncated": { "type": "boolean" }
        },
        "required": ["id", "sender", "subject", "received_at", "body", "body_truncated"],
        "additionalProperties": false
    });
    let error = json!({
        "type": "object",
        "properties": {
            "code": { "enum": [
                "invalid_request",
                "denied",
                "unsupported",
                "permission_required",
                "unknown_mailbox",
                "unknown_message",
                "unavailable",
                "provider_failure"
            ] },
            "field": { "enum": ["mailbox", "id", "unknown_field"] }
        },
        "required": ["code"],
        "additionalProperties": false
    });
    json!({
        "type": "object",
        "oneOf": [
            {
                "properties": { "message": message },
                "required": ["message"],
                "additionalProperties": false
            },
            {
                "properties": { "error": error },
                "required": ["error"],
                "additionalProperties": false
            }
        ]
    })
}

fn output_schema(codes: Value) -> Value {
    let message = json!({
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
    });
    let error = json!({
        "type": "object",
        "properties": {
            "code": { "enum": codes },
            "field": { "enum": ["mailbox", "subject_contains", "limit", "unknown_field"] }
        },
        "required": ["code"],
        "additionalProperties": false
    });
    json!({
        "type": "object",
        "oneOf": [
            {
                "properties": {
                    "messages": { "type": "array", "maxItems": 5, "items": message }
                },
                "required": ["messages"],
                "additionalProperties": false
            },
            {
                "properties": { "error": error },
                "required": ["error"],
                "additionalProperties": false
            }
        ]
    })
}

fn is_type(value: &Value, name: &str) -> Result<bool, String> {
    Ok(match name {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "null" => value.is_null(),
        _ => return Err("the schema names a type the probe does not check".to_owned()),
    })
}

/// `Ok(())` if the value fits the schema.
pub fn validate(value: &Value, schema: &Value) -> Result<(), String> {
    let schema = schema.as_object().ok_or("a schema is not an object")?;
    for (keyword, rule) in schema {
        let fits = match keyword.as_str() {
            "type" => match rule {
                Value::String(name) => is_type(value, name)?,
                Value::Array(names) => {
                    let mut any = false;
                    for name in names {
                        any |= is_type(value, name.as_str().ok_or("a type is not a name")?)?;
                    }
                    any
                }
                _ => return Err("a type is not a name".to_owned()),
            },
            "properties" => {
                let properties = rule.as_object().ok_or("properties is not an object")?;
                for (name, subschema) in properties {
                    if let Some(member) = value.get(name) {
                        validate(member, subschema)?;
                    }
                }
                true
            }
            "required" => {
                let names = rule.as_array().ok_or("required is not a list")?;
                !value.is_object()
                    || names
                        .iter()
                        .all(|n| n.as_str().is_some_and(|n| value.get(n).is_some()))
            }
            "additionalProperties" => {
                if rule != &Value::Bool(false) {
                    return Err("the probe checks only additionalProperties false".to_owned());
                }
                value.as_object().is_none_or(|members| {
                    members
                        .keys()
                        .all(|name| schema.get("properties").and_then(|p| p.get(name)).is_some())
                })
            }
            "enum" => rule.as_array().ok_or("enum is not a list")?.contains(value),
            "items" => {
                for item in value.as_array().into_iter().flatten() {
                    validate(item, rule)?;
                }
                true
            }
            "maxItems" => {
                let most = rule.as_u64().ok_or("maxItems is not a number")?;
                value
                    .as_array()
                    .is_none_or(|items| u64::try_from(items.len()).is_ok_and(|n| n <= most))
            }
            "oneOf" => {
                let choices = rule.as_array().ok_or("oneOf is not a list")?;
                choices
                    .iter()
                    .filter(|c| validate(value, c).is_ok())
                    .count()
                    == 1
            }
            _ => return Err("the schema uses a keyword the probe does not check".to_owned()),
        };
        if !fits {
            return Err(format!(
                "the value does not fit the schema keyword {keyword}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{expected_output_schema, validate};

    #[test]
    fn the_validator_can_fail() {
        let schema = expected_output_schema();
        let message = json!({
            "id": "a", "sender": { "name": "n", "address": "a" },
            "subject": "s", "received_at": "t"
        });
        let mut nameless = message.clone();
        nameless["sender"] = json!({ "name": null, "address": null });
        for good in [
            json!({ "messages": [] }),
            json!({ "messages": [message.clone()] }),
            json!({ "messages": [nameless] }),
            json!({ "error": { "code": "denied" } }),
        ] {
            assert_eq!(validate(&good, &schema), Ok(()), "{good}");
        }
        let mut extra = message.clone();
        extra["body"] = json!("b");
        let mut numbered = message.clone();
        numbered["sender"] = json!({ "name": 1, "address": "a" });
        let mut short = message.clone();
        short["sender"] = json!({ "name": "n" });
        for bad in [
            json!({}),
            json!([]),
            json!({ "messages": [extra] }),
            json!({ "messages": [short] }),
            json!({ "messages": [numbered] }),
            json!({ "messages": [1] }),
            json!({ "messages": [null, null, null, null, null, null] }),
            json!({ "messages": [], "error": { "code": "denied" } }),
            json!({ "error": { "code": "other" } }),
            json!({ "error": { "code": "denied", "reason": "r" } }),
        ] {
            assert!(validate(&bad, &schema).is_err(), "{bad}");
        }
        assert!(validate(&json!(1), &json!({ "minimum": 2 })).is_err());
    }
}
