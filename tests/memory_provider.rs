//! The in-memory provider held to decision 02 (scenario-matrix.md §3), only through
//! `Engine::decide` and `Engine::execute`: an authorization is never constructed.

mod support;

use sammy::store_file;
use sammy_core::{
    Decision, Engine, MailError, MessageId, MessageSummary, OsPermission, Outcome, ProviderSupport,
    RawArguments, RawValue, ReceivedAt, SearchResult, Sender, VerifiedCaller,
};
use sammy_mail_memory::{MemoryProvider, MemoryStore, StoredMessage};
use serde_json::Value;

fn provider() -> MemoryProvider {
    MemoryProvider::new(store_file::load(support::STORE).expect("the fixture store loads"))
}

/// Decides and, if allowed, executes. `Err` carries the decision that was not an allow.
fn search(
    engine: &Engine,
    provider: &MemoryProvider,
    arguments: &RawArguments,
) -> Result<Outcome, Box<Decision>> {
    let caller = sammy_core::Caller::Verified(VerifiedCaller::local_endpoint());
    let claimed = sammy_core::ClaimedMetadata::none();
    let host = support::host(OsPermission::Granted, ProviderSupport::Supported);
    match engine.decide(sammy_core::Call {
        caller: &caller,
        claimed: &claimed,
        operation: "mail.search",
        arguments,
        host: &host,
    }) {
        Decision::Allow(permit) => Ok(engine.execute(permit, provider)),
        other => Err(Box::new(other)),
    }
}

fn arguments(mailbox: &str, subject: &str, limit: f64) -> RawArguments {
    support::arguments(&[
        ("mailbox", RawValue::Text(mailbox.to_owned())),
        ("subject_contains", RawValue::Text(subject.to_owned())),
        ("limit", RawValue::Number(limit)),
    ])
}

fn served(outcome: Result<Outcome, Box<Decision>>) -> SearchResult {
    match outcome {
        Ok(Outcome::Served(result)) => result,
        other => panic!("not served: {other:?}"),
    }
}

/// The request of a recorded case, by JSON type.
fn recorded_arguments(case: &Value) -> RawArguments {
    let mut arguments = RawArguments::new();
    for (key, value) in case["request"].as_object().expect("a request") {
        let value = match value {
            Value::String(text) => RawValue::Text(text.clone()),
            Value::Number(number) => RawValue::Number(number.as_f64().expect("a number")),
            _ => RawValue::Other,
        };
        arguments.insert(key.clone(), value);
    }
    arguments
}

/// The stored document's message with this identifier.
fn document(id: &str) -> Value {
    support::json(support::STORE)["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .find(|message| message["id"] == id)
        .expect("a stored message")
        .clone()
}

/// G0 and G7: every recorded case has its recorded outcome, and a served message has the
/// document's four values.
#[test]
fn g0_every_recorded_case_has_its_recorded_outcome() {
    let engine = support::engine("all-bound");
    let provider = provider();
    let cases = support::json(support::CASES);
    let cases = cases["cases"].as_array().expect("cases");
    assert_eq!(cases.len(), 23);
    let (mut matched, mut invalid, mut denied) = (0, 0, Vec::new());
    for case in cases {
        let label = case["label"].as_str().expect("a label");
        let before = provider.calls();
        let outcome = search(&engine, &provider, &recorded_arguments(case));
        let expect = &case["expect"];
        match outcome {
            Ok(Outcome::Served(result)) => {
                let recorded: Vec<&str> = expect["ids"]
                    .as_array()
                    .unwrap_or_else(|| panic!("{label}: a result was not recorded"))
                    .iter()
                    .map(|id| id.as_str().expect("text"))
                    .collect();
                assert_eq!(support::ids(&result), recorded, "{label}");
                for summary in result.messages() {
                    let stored = document(summary.id().as_str());
                    assert_eq!(summary.sender().name(), stored["sender"]["name"].as_str());
                    assert_eq!(
                        summary.sender().address(),
                        stored["sender"]["address"].as_str()
                    );
                    assert_eq!(Some(summary.subject()), stored["subject"].as_str());
                    assert_eq!(
                        Some(summary.received_at().as_str()),
                        stored["received_at"].as_str()
                    );
                }
                matched += 1;
            }
            Ok(other) => panic!("{label}: {other:?}"),
            Err(decision) => {
                let Decision::Deny(denial) = *decision else {
                    panic!("{label}: not a denial");
                };
                assert_eq!(provider.calls(), before, "{label}");
                match denial.disclosure() {
                    sammy_core::Disclosure::InvalidRequest(field) => {
                        assert_eq!(expect["error"], "invalid_request", "{label}");
                        assert_eq!(expect["field"], field.name(), "{label}");
                        invalid += 1;
                    }
                    sammy_core::Disclosure::Denied => {
                        assert_eq!(denial.reason().code(), "no_matching_rule", "{label}");
                        denied.push(label.to_owned());
                    }
                    other => panic!("{label}: {other:?}"),
                }
            }
        }
    }
    denied.sort();
    assert_eq!((matched, invalid), (12, 9));
    assert_eq!(denied, ["alias-for-unbound-mailbox", "alias-not-bound"]);
}

fn message(account: &str, mailbox: &str, id: &str, subject: &str, time: &str) -> StoredMessage {
    StoredMessage::new(
        account.to_owned(),
        mailbox.to_owned(),
        MessageSummary::new(
            MessageId::parse(id).expect("an identifier"),
            Sender::new(None, Some("sender@invented.example".to_owned())),
            subject.to_owned(),
            ReceivedAt::parse(time).expect("a time"),
        ),
    )
}

/// The identifiers a search of the example policy's personal inbox gives over these messages.
fn over(messages: Vec<StoredMessage>, subject: &str, limit: f64) -> Vec<String> {
    let mut mailboxes = vec![
        ("personal".to_owned(), "INBOX".to_owned()),
        ("personal".to_owned(), "Archive".to_owned()),
        ("work".to_owned(), "INBOX".to_owned()),
    ];
    mailboxes.dedup();
    let store = MemoryStore::new(mailboxes, messages).expect("a store");
    let provider = MemoryProvider::new(store);
    let result = served(search(
        &support::engine("example"),
        &provider,
        &arguments("personal-inbox", subject, limit),
    ));
    support::ids(&result)
}

#[test]
fn g1_filter_before_limit() {
    let mut messages: Vec<StoredMessage> = (1..=3)
        .map(|n| {
            let time = format!("2026-01-0{n}T00:00:00Z");
            message(
                "personal",
                "INBOX",
                &format!("match-{n}"),
                "A receipt",
                &time,
            )
        })
        .collect();
    messages.extend((1..=5).map(|n| {
        let time = format!("2026-02-0{n}T00:00:00Z");
        message(
            "personal",
            "INBOX",
            &format!("other-{n}"),
            "Newsletter",
            &time,
        )
    }));
    assert_eq!(over(messages, "receipt", 2.0), ["match-3", "match-2"]);
}

#[test]
fn g2_scope_before_limit() {
    let messages = vec![
        message(
            "personal",
            "INBOX",
            "bound-1",
            "A receipt",
            "2026-01-01T00:00:00Z",
        ),
        message(
            "personal",
            "INBOX",
            "bound-2",
            "A receipt",
            "2026-01-02T00:00:00Z",
        ),
        message(
            "work",
            "INBOX",
            "account-1",
            "A receipt",
            "2026-03-01T00:00:00Z",
        ),
        message(
            "work",
            "INBOX",
            "account-2",
            "A receipt",
            "2026-03-02T00:00:00Z",
        ),
        message(
            "personal",
            "Archive",
            "mailbox-1",
            "A receipt",
            "2026-04-01T00:00:00Z",
        ),
        message(
            "personal",
            "Archive",
            "mailbox-2",
            "A receipt",
            "2026-04-02T00:00:00Z",
        ),
    ];
    assert_eq!(over(messages, "receipt", 2.0), ["bound-2", "bound-1"]);
}

#[test]
fn g3_ties_at_the_cut_are_broken_by_identifier_bytes() {
    let messages = ["b", "B", "a-2", "a-10"]
        .iter()
        .map(|id| message("personal", "INBOX", id, "A receipt", "2026-01-01T00:00:00Z"))
        .collect();
    assert_eq!(over(messages, "receipt", 2.0), ["B", "a-10"]);
}

#[test]
fn g4_a_binding_the_store_does_not_have() {
    let provider = provider();
    let outcome = search(
        &support::engine("ghost"),
        &provider,
        &arguments("ghost-inbox", "receipt", 5.0),
    );
    assert!(matches!(
        outcome,
        Ok(Outcome::Failed(MailError::UnknownMailbox))
    ));
    assert_eq!(provider.calls(), 1);
}

#[test]
fn g5_the_same_every_time_and_nothing_changes() {
    let engine = support::engine("all-bound");
    let provider = provider();
    let before = provider.store().clone();
    let cases = support::json(support::CASES);
    let request = recorded_arguments(&cases["cases"][0]);
    let results: Vec<SearchResult> = (0..3)
        .map(|_| served(search(&engine, &provider, &request)))
        .collect();
    assert_eq!(results[0], results[1]);
    assert_eq!(results[1], results[2]);
    assert!(*provider.store() == before);
    assert_eq!(provider.calls(), 3);
}

#[test]
fn g6_only_ascii_letters_ignore_case() {
    let messages = || {
        vec![
            message(
                "personal",
                "INBOX",
                "lower",
                "Résumé receipt",
                "2026-01-01T00:00:00Z",
            ),
            message(
                "personal",
                "INBOX",
                "upper",
                "RECEIPT É",
                "2026-01-02T00:00:00Z",
            ),
        ]
    };
    assert!(over(messages(), "RÉSUMÉ", 5.0).is_empty());
    assert!(over(messages(), "receipt é", 5.0).is_empty());
    assert!(over(messages(), "rÉsumé", 5.0).is_empty());
    // With the letter outside ASCII as written, the ASCII letters ignore case.
    assert_eq!(over(messages(), "résumé RECEIPT", 5.0), ["lower"]);
    assert_eq!(over(messages(), "receipt É", 5.0), ["upper"]);
}
