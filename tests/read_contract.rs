//! The fixtures of `mail.read` held to their formats, and every recorded case run through the
//! engine and the provider (contracts/mail-read.md §8).

mod support;

use std::collections::BTreeSet;

use sammy::{bodies_file, store_file};
use sammy_core::{
    Call, ClaimedMetadata, Decision, Disclosure, Engine, Outcome, RawArguments, RawValue,
};
use sammy_mail_memory::MemoryProvider;
use serde_json::Value;

const BODIES: &str = include_str!("../fixtures/mail/bodies.json");
const CASES: &str = include_str!("../fixtures/mail/read-cases.json");
const MARKER: &str = "synthetic-marker-7f3a";

fn keys(value: &Value) -> BTreeSet<&str> {
    value
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect()
}

fn set<const N: usize>(names: [&str; N]) -> BTreeSet<&str> {
    names.into_iter().collect()
}

fn items<'a>(document: &'a Value, name: &str) -> &'a [Value] {
    assert_eq!(keys(document), set(["schema", name]));
    assert_eq!(document["schema"], 1);
    document[name].as_array().expect("a list")
}

fn provider() -> MemoryProvider {
    let store = store_file::load(support::STORE).expect("the fixture store loads");
    MemoryProvider::new(bodies_file::load(BODIES, &store).expect("the fixture bodies load"))
}

#[test]
fn the_bodies_file_has_one_synthetic_body_for_each_message() {
    let document = support::json(BODIES);
    let bodies = items(&document, "bodies");
    let store = support::json(support::STORE);
    let mut expected: Vec<&str> = store["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .map(|message| message["id"].as_str().expect("an id"))
        .collect();
    let mut found = Vec::new();
    for body in bodies {
        assert_eq!(keys(body), set(["id", "body"]));
        let id = body["id"].as_str().expect("an id");
        let text = body["body"].as_str().expect("a body");
        found.push(id);
        assert_eq!(text.is_empty(), id == "p-receipt-01", "{id}");
        if !text.is_empty() {
            let first = text.lines().next().expect("a line");
            assert!(first.contains("synthetic"), "{id}: {first}");
        }
        assert_eq!(text.contains(MARKER), id == "p-receipt-06", "{id}");
        assert_eq!(text.chars().count() > 16_384, id == "p-receipt-05", "{id}");
    }
    expected.sort_unstable();
    found.sort_unstable();
    assert_eq!(found.len(), 10);
    assert_eq!(found, expected);
}

fn raw(request: &Value) -> RawArguments {
    let mut arguments = RawArguments::new();
    for (key, value) in request.as_object().expect("a request") {
        let value = match value {
            Value::String(text) => RawValue::Text(text.clone()),
            Value::Number(number) => RawValue::Number(number.as_f64().expect("a number")),
            _ => RawValue::Other,
        };
        arguments.insert(key.clone(), value);
    }
    arguments
}

/// What a case came to, in the shape of `expect`, or the reason the engine denied it with.
fn observe(engine: &Engine, provider: &MemoryProvider, request: &Value) -> Result<Value, String> {
    let caller = support::verified();
    let claimed = ClaimedMetadata::none();
    let host = support::read_host();
    let arguments = raw(request);
    let decision = engine.decide(Call {
        caller: &caller,
        claimed: &claimed,
        operation: "mail.read",
        arguments: &arguments,
        host: &host,
    });
    match decision {
        Decision::Allow(permit) => Ok(match engine.execute(permit, provider) {
            Outcome::Read(result) => serde_json::json!({
                "id": result.message().id().as_str(),
                "body_truncated": result.body().truncated(),
            }),
            Outcome::Failed(error) => serde_json::json!({
                "error": match error {
                    sammy_core::MailError::UnknownMessage => "unknown_message",
                    sammy_core::MailError::UnknownMailbox => "unknown_mailbox",
                    other => panic!("{other:?}"),
                }
            }),
            other => panic!("{other:?}"),
        }),
        Decision::Deny(denial) => match denial.disclosure() {
            Disclosure::InvalidRequest(field) => Ok(serde_json::json!({
                "error": "invalid_request",
                "field": field.name(),
            })),
            _ => Err(denial.reason().code().to_owned()),
        },
        Decision::Ask(_) => Err("ask".to_owned()),
    }
}

#[test]
fn every_recorded_case_has_its_recorded_outcome() {
    let document = support::json(CASES);
    let cases = items(&document, "cases");
    assert_eq!(cases.len(), 15);
    let engine = support::engine("read-both");
    let provider = provider();
    for case in cases {
        assert_eq!(keys(case), set(["label", "exercises", "request", "expect"]));
        let label = case["label"].as_str().expect("a label");
        let observed = observe(&engine, &provider, &case["request"]);
        // Through any policy the engine denies an alias it does not bind, as for search; the
        // case records what a provider answers.
        if label == "alias-not-bound" {
            assert_eq!(observed, Err("no_matching_rule".to_owned()), "{label}");
        } else {
            assert_eq!(observed, Ok(case["expect"].clone()), "{label}");
        }
    }
}

#[test]
fn the_cases_the_example_policy_denies() {
    let document = support::json(CASES);
    let engine = support::engine("example");
    let provider = provider();
    let mut denied = Vec::new();
    for case in items(&document, "cases") {
        let label = case["label"].as_str().expect("a label");
        match observe(&engine, &provider, &case["request"]) {
            Err(reason) if reason != "ask" => denied.push(format!("{label}: {reason}")),
            _ => {}
        }
    }
    assert_eq!(
        denied,
        [
            "work-alias: no_matching_rule",
            "alias-not-bound: no_matching_rule",
        ]
    );
    assert_eq!(provider.calls(), 0);
}
