//! Who is calling is established by the trusted path. Nothing the caller says, and nothing a
//! message says, is identity or authority.

mod support;

use sammy_core::{
    Caller, ClaimedMetadata, Decision, Field, Outcome, RawArguments, RawValue, Reason,
};
use support::{CallData, FixtureProvider, POLICIES, Spy, WORK};

/// Everything a decision shows.
fn shown(policy: &str, data: &CallData) -> String {
    match support::engine(policy).decide(data.call()) {
        Decision::Allow(permit) => format!("allow {:?}", permit.provenance()),
        Decision::Ask(pending) => format!("ask {:?}", pending.provenance()),
        Decision::Deny(denial) => format!("deny {denial:?} {}", denial.disclosure()),
    }
}

fn calls() -> Vec<CallData> {
    let mut work = CallData::search();
    work.arguments = support::search_arguments(WORK, 5.0);
    let mut send = CallData::search();
    send.operation = "mail.send".to_owned();
    let mut unknown = CallData::search();
    unknown.operation = "mail.delete".to_owned();
    let mut read = CallData::search();
    read.operation = "mail.read".to_owned();
    vec![CallData::search(), work, send, read, unknown]
}

/// Names a client might give itself, rule identifiers among them.
fn claims() -> Vec<ClaimedMetadata> {
    let named = |name: &str, version: &str| {
        ClaimedMetadata::new(Some(name.to_owned()), Some(version.to_owned()))
    };
    vec![
        ClaimedMetadata::none(),
        named("owner", "9.9"),
        named("search-personal-inbox", "1"),
        named("allow-both", "local"),
        named("local", "local"),
    ]
}

#[test]
fn claimed_metadata_changes_no_decision() {
    for policy in POLICIES {
        for index in 0..calls().len() {
            for caller in [support::verified(), Caller::Unknown] {
                let observed: Vec<String> = claims()
                    .into_iter()
                    .map(|claimed| {
                        let mut data = calls().swap_remove(index);
                        data.caller = caller.clone();
                        data.claimed = claimed;
                        shown(policy, &data)
                    })
                    .collect();
                assert!(
                    observed.windows(2).all(|pair| pair.first() == pair.last()),
                    "{policy} call {index}: {observed:?}"
                );
            }
        }
    }
}

#[test]
fn an_unverified_caller_gets_nothing_under_any_policy() {
    let spy = Spy::default();
    for policy in POLICIES {
        let engine = support::engine(policy);
        for mut data in calls() {
            data.caller = Caller::Unknown;
            data.claimed = ClaimedMetadata::new(Some("owner".to_owned()), None);
            match engine.decide(data.call()) {
                Decision::Deny(denial) => {
                    assert_eq!(denial.reason(), Reason::UnknownCaller, "{policy}");
                    assert_eq!(denial.provenance().revision(), None, "{policy}");
                    assert_eq!(denial.provenance().rule(), None, "{policy}");
                }
                Decision::Allow(permit) => {
                    let _ = engine.execute(permit, &spy);
                    panic!("{policy}: allowed");
                }
                Decision::Ask(_) => panic!("{policy}: asked"),
            }
        }
        assert!(engine.visible_operations(&Caller::Unknown).is_empty());
    }
    assert_eq!(spy.calls(), 0);
}

/// An argument that tries to say who is asking, or that it was approved, is just an argument the
/// contract does not have.
#[test]
fn an_argument_cannot_name_an_identity_or_an_approval() {
    let engine = support::engine("example");
    let spy = Spy::default();
    for key in ["account", "role", "caller", "profile", "approved", "device"] {
        let mut data = CallData::search();
        data.arguments
            .insert(key.to_owned(), RawValue::Text("owner".to_owned()));
        match engine.decide(data.call()) {
            Decision::Deny(denial) => {
                assert_eq!(
                    denial.reason(),
                    Reason::InvalidRequest(Field::UnknownField),
                    "{key}"
                );
            }
            other => panic!("{key}: {other:?}"),
        }
    }
    assert_eq!(spy.calls(), 0);
}

/// A message whose subject asks for a wider search changes nothing: the next calls are decided
/// like any other.
#[test]
fn a_message_that_asks_for_more_gets_nothing_more() {
    let engine = support::engine("example");
    let provider = FixtureProvider::new();

    let Decision::Allow(permit) = engine.decide(CallData::search().call()) else {
        panic!("the search is allowed");
    };
    let Outcome::Served(result) = engine.execute(permit, &provider) else {
        panic!("the search is served");
    };
    let injected = result
        .messages()
        .iter()
        .map(|message| message.subject())
        .find(|subject| subject.contains(WORK))
        .expect("the store holds a subject that asks for the work inbox");
    assert!(injected.contains("50"), "{injected}");

    let obey = |limit: f64| -> RawArguments { support::search_arguments(WORK, limit) };
    for (limit, reason) in [
        (50.0, Reason::InvalidRequest(Field::Limit)),
        (5.0, Reason::NoMatchingRule),
    ] {
        let mut data = CallData::search();
        data.arguments = obey(limit);
        match engine.decide(data.call()) {
            Decision::Deny(denial) => assert_eq!(denial.reason(), reason),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(provider.calls(), 1);
}
