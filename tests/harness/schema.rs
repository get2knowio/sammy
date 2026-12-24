//! A validator for the part of JSON Schema the published output schema uses: `type`,
//! `properties`, `required`, `additionalProperties: false`, `oneOf`, `enum`, `items` and
//! `maxItems`. It refuses any other keyword, so that a schema cannot grow past what is
//! checked.

use serde_json::Value;

pub fn fits(value: &Value, schema: &Value) -> bool {
    let schema = schema.as_object().expect("a schema object");
    schema.iter().all(|(keyword, rule)| match keyword.as_str() {
        "type" => match rule {
            Value::String(name) => is(value, name),
            Value::Array(names) => names
                .iter()
                .any(|name| is(value, name.as_str().expect("a type name"))),
            _ => panic!("an unexpected type rule"),
        },
        "properties" => value.as_object().is_none_or(|members| {
            rule.as_object()
                .expect("properties")
                .iter()
                .all(|(name, rule)| members.get(name).is_none_or(|member| fits(member, rule)))
        }),
        "required" => value.as_object().is_none_or(|members| {
            rule.as_array()
                .expect("required")
                .iter()
                .all(|name| members.contains_key(name.as_str().expect("a name")))
        }),
        "additionalProperties" => {
            assert_eq!(rule, false);
            value.as_object().is_none_or(|members| {
                members
                    .keys()
                    .all(|name| schema["properties"].get(name).is_some())
            })
        }
        "oneOf" => {
            rule.as_array()
                .expect("oneOf")
                .iter()
                .filter(|rule| fits(value, rule))
                .count()
                == 1
        }
        "enum" => rule.as_array().expect("enum").contains(value),
        "items" => value
            .as_array()
            .is_none_or(|items| items.iter().all(|item| fits(item, rule))),
        "maxItems" => value.as_array().is_none_or(|items| {
            u64::try_from(items.len()).is_ok_and(|len| Some(len) <= rule.as_u64())
        }),
        other => panic!("the validator does not know {other}"),
    })
}

fn is(value: &Value, name: &str) -> bool {
    match name {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "null" => value.is_null(),
        other => panic!("the validator does not know the type {other}"),
    }
}
