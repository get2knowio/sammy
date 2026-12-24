//! Every recorded case of the fixture contract (decision 02) sent through the engine, and what
//! came of each.

use sammy_core::{Decision, Disclosure, Outcome, RawArguments, RawValue, Reason};
use serde_json::Value;

use super::{CASES, CallData, FixtureProvider, engine, ids, json};

#[derive(Default)]
pub struct Tally {
    pub cases: usize,
    /// Served, with the IDs the case records, in order.
    pub served: usize,
    /// Refused as `invalid_request` on the field the case records.
    pub invalid: usize,
    /// Labels of the cases that expect a provider's `unknown_mailbox` and are refused by the
    /// policy instead, without a provider call.
    pub differing: Vec<String>,
}

fn raw_arguments(request: &Value) -> RawArguments {
    let mut arguments = RawArguments::new();
    for (key, value) in request
        .as_object()
        .expect("a recorded request is an object")
    {
        let value = match value {
            Value::String(text) => RawValue::Text(text.clone()),
            Value::Number(number) => RawValue::Number(number.as_f64().expect("a finite number")),
            _ => RawValue::Other,
        };
        arguments.insert(key.clone(), value);
    }
    arguments
}

/// Runs every case under `all-bound` and panics on any outcome outside the three groups.
pub fn tally() -> Tally {
    let cases = json(CASES);
    let cases = cases["cases"].as_array().expect("cases");
    let engine = engine("all-bound");
    let mut tally = Tally {
        cases: cases.len(),
        ..Tally::default()
    };

    for case in cases {
        let label = case["label"].as_str().expect("a label");
        let expect = &case["expect"];
        let provider = FixtureProvider::new();
        let mut data = CallData::search();
        data.arguments = raw_arguments(&case["request"]);

        match engine.decide(data.call()) {
            Decision::Allow(permit) => {
                let Outcome::Served(result) = engine.execute(permit, &provider) else {
                    panic!("{label}: not served");
                };
                let ids: Vec<Value> = ids(&result).into_iter().map(Value::from).collect();
                assert_eq!(expect["ids"].as_array(), Some(&ids), "{label}");
                assert_eq!(provider.calls(), 1, "{label}");
                tally.served += 1;
            }
            Decision::Ask(_) => panic!("{label}: nothing asks under this policy"),
            Decision::Deny(denial) => {
                assert_eq!(provider.calls(), 0, "{label}");
                if expect["error"] == "invalid_request" {
                    let field = expect["field"].as_str().expect("a field");
                    let reason = denial.reason();
                    assert!(
                        matches!(reason, Reason::InvalidRequest(f) if f.name() == field),
                        "{label}: {reason:?}"
                    );
                    tally.invalid += 1;
                } else {
                    assert_eq!(expect["error"], "unknown_mailbox", "{label}");
                    assert_eq!(denial.reason(), Reason::NoMatchingRule, "{label}");
                    assert_eq!(denial.disclosure(), Disclosure::Denied, "{label}");
                    tally.differing.push(label.to_owned());
                }
            }
        }
    }
    tally
}
