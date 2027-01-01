//! The provider contract of decision 02, written once against [`MailProvider`] (spec 007,
//! scenario-matrix.md §2: P01 to P14). **Test only.** A provider is reached only through
//! `Engine::decide` and `Engine::execute`. Results are compared by message: a returned message
//! is mapped to its fixture label by its subject, so that a provider with identifiers of its own
//! can be held to the same rows.

// Each test binary uses a different part of this module.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use sammy_core::{
    Decision, Disclosure, Engine, MailError, MailProvider, MarkerKind, MarkerSupport, MessageId,
    MessageSummary, Moment, Outcome, OwnerScopeDraft, Policy, PolicyDraft, PreviewError,
    ProviderSupport, RawArguments, RawValue, ReceivedAt, SearchResult, Sender,
};
use serde_json::Value;

use crate::support;

/// One message of a contract store.
#[derive(Clone, Debug)]
pub struct ContractMessage {
    pub label: String,
    pub account: String,
    pub mailbox: String,
    pub name: Option<String>,
    pub address: Option<String>,
    pub subject: String,
    /// `YYYY-MM-DDTHH:MM:SSZ`.
    pub received_at: String,
    /// The fraction of that second the mail store would hold.
    pub extra_ms: u16,
    /// What is attached to the message: the synthetic store's marks (spec 015).
    pub marks: Vec<String>,
}

impl ContractMessage {
    /// The received instant in milliseconds since 1970.
    pub fn received_ms(&self) -> i64 {
        let number =
            |from: usize, to: usize| -> i64 { self.received_at[from..to].parse().expect("digits") };
        let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
        // Days before the year, counted from 1970, then before the month.
        let leap = |year: i64| year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let mut days: i64 = (1970..year).map(|y| if leap(y) { 366 } else { 365 }).sum();
        let lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        days += lengths[..usize::try_from(month - 1).expect("a month")]
            .iter()
            .sum::<i64>();
        days += i64::from(month > 2 && leap(year)) + day - 1;
        let seconds = days * 86_400 + number(11, 13) * 3_600 + number(14, 16) * 60 + number(17, 19);
        seconds * 1_000 + i64::from(self.extra_ms)
    }
}

/// Accounts, mailboxes and messages, from which each provider's store is built.
#[derive(Clone, Debug, Default)]
pub struct ContractStore {
    pub accounts: Vec<String>,
    pub mailboxes: Vec<(String, String)>,
    pub messages: Vec<ContractMessage>,
}

fn text(value: &Value) -> String {
    value.as_str().expect("fixture text").to_owned()
}

impl ContractStore {
    /// `fixtures/mail/store.json`.
    pub fn fixtures() -> Self {
        let store = support::json(support::STORE);
        let list = |value: &Value| value.as_array().expect("a list").clone();
        let mut built = Self::default();
        for account in list(&store["accounts"]) {
            let key = text(&account["key"]);
            for mailbox in list(&account["mailboxes"]) {
                built.mailboxes.push((key.clone(), text(&mailbox)));
            }
            built.accounts.push(key);
        }
        for message in list(&store["messages"]) {
            built.messages.push(ContractMessage {
                label: text(&message["id"]),
                account: text(&message["account"]),
                mailbox: text(&message["mailbox"]),
                name: message["sender"]["name"].as_str().map(str::to_owned),
                address: message["sender"]["address"].as_str().map(str::to_owned),
                subject: text(&message["subject"]),
                received_at: text(&message["received_at"]),
                extra_ms: 0,
                marks: Vec::new(),
            });
        }
        built
    }

    /// The fixtures' two accounts and three mailboxes, holding these messages.
    pub fn holding(messages: Vec<ContractMessage>) -> Self {
        Self {
            messages,
            ..Self::fixtures()
        }
    }

    /// The label of the message with this subject as returned.
    pub fn label_of(&self, subject: &str) -> String {
        let found: Vec<&ContractMessage> = self
            .messages
            .iter()
            .filter(|m| m.subject.chars().take(255).eq(subject.chars()))
            .collect();
        assert_eq!(found.len(), 1, "one message has the subject");
        found[0].label.clone()
    }

    pub fn message(&self, label: &str) -> &ContractMessage {
        self.messages
            .iter()
            .find(|m| m.label == label)
            .expect("a message of the store")
    }
}

/// A synthetic message of the mailbox, received on the given day of 2026-01.
pub fn message(
    account: &str,
    mailbox: &str,
    label: &str,
    subject: &str,
    day: u8,
) -> ContractMessage {
    ContractMessage {
        label: label.to_owned(),
        account: account.to_owned(),
        mailbox: mailbox.to_owned(),
        name: None,
        address: Some("sender@invented.example".to_owned()),
        subject: subject.to_owned(),
        received_at: format!("2026-01-{day:02}T00:00:00Z"),
        extra_ms: 0,
        marks: Vec::new(),
    }
}

/// A provider the rows are run against.
pub trait ProviderUnderTest {
    type Provider: MailProvider;
    /// Whether identifiers are the provider's own rather than the store's labels.
    const OWN_IDS: bool;
    fn build(&self, store: &ContractStore) -> Self::Provider;
    fn calls(provider: &Self::Provider) -> u64;
    /// The values a policy binds for this account and mailbox of a store (spec 008, P00).
    fn binding(account: &str, mailbox: &str) -> (String, String) {
        support::names(account, mailbox)
    }
}

/// The store's identifiers are the labels.
pub struct Memory;

impl ProviderUnderTest for Memory {
    type Provider = sammy_mail_memory::MemoryProvider;
    const OWN_IDS: bool = false;

    fn build(&self, store: &ContractStore) -> Self::Provider {
        use sammy_mail_memory::{MemoryProvider, MemoryStore, StoredMessage};
        let messages = store
            .messages
            .iter()
            .map(|m| {
                let stored = StoredMessage::new(
                    m.account.clone(),
                    m.mailbox.clone(),
                    MessageSummary::new(
                        MessageId::parse(&m.label).expect("a label"),
                        Sender::new(m.name.clone(), m.address.clone()),
                        m.subject.clone(),
                        ReceivedAt::parse(&m.received_at).expect("a time"),
                    ),
                );
                stored.marked(m.marks.clone())
            })
            .collect();
        MemoryProvider::new(MemoryStore::new(store.mailboxes.clone(), messages).expect("a store"))
    }

    fn calls(provider: &Self::Provider) -> u64 {
        provider.calls()
    }
}

fn arguments(mailbox: &str, subject: &str, limit: u8) -> RawArguments {
    support::arguments(&[
        ("mailbox", RawValue::Text(mailbox.to_owned())),
        ("subject_contains", RawValue::Text(subject.to_owned())),
        ("limit", RawValue::Number(f64::from(limit))),
    ])
}

/// Decides and, if allowed, executes. `Err` carries a decision that was not an allow.
fn decided<P: MailProvider>(
    engine: &Engine,
    provider: &P,
    arguments: &RawArguments,
) -> Result<Outcome, Box<Decision>> {
    let mut call = support::CallData::search();
    call.arguments = arguments.clone();
    match engine.decide(call.call()) {
        Decision::Allow(permit) => Ok(engine.execute(permit, provider)),
        other => Err(Box::new(other)),
    }
}

/// A provider built from one store, and that store.
pub struct Held<P: ProviderUnderTest> {
    pub store: ContractStore,
    pub provider: P::Provider,
}

impl<P: ProviderUnderTest> Held<P> {
    pub fn new(subject: &P, store: ContractStore) -> Self {
        let provider = subject.build(&store);
        Self { store, provider }
    }

    /// An engine with the named policy, bound as this provider binds.
    fn engine(policy: &str) -> Engine {
        support::engine_with(policy, P::binding)
    }

    pub fn search_with(
        &self,
        engine: &Engine,
        mailbox: &str,
        needle: &str,
        limit: u8,
    ) -> SearchResult {
        match decided(engine, &self.provider, &arguments(mailbox, needle, limit)) {
            Ok(Outcome::Served(result)) => result,
            other => panic!("not served: {other:?}"),
        }
    }

    pub fn search(&self, mailbox: &str, needle: &str, limit: u8) -> SearchResult {
        self.search_with(&Self::engine("all-bound"), mailbox, needle, limit)
    }

    pub fn labels_of(&self, result: &SearchResult) -> Vec<String> {
        result
            .messages()
            .iter()
            .map(|m| self.store.label_of(m.subject()))
            .collect()
    }

    pub fn labels(&self, mailbox: &str, needle: &str, limit: u8) -> Vec<String> {
        self.labels_of(&self.search(mailbox, needle, limit))
    }

    /// The fixtures' tied pair in the order this provider gives it: by its own identifiers,
    /// which for a provider that uses the labels is the label order.
    pub fn tied(&self) -> [String; 2] {
        let result = self.search("personal-inbox", "fixture cafe", 5);
        let mut pair: Vec<(String, String)> = result
            .messages()
            .iter()
            .map(|m| (m.id().as_str().to_owned(), self.store.label_of(m.subject())))
            .collect();
        pair.sort();
        assert_eq!(pair.len(), 2);
        [pair[0].1.clone(), pair[1].1.clone()]
    }

    /// The recorded labels with the tied pair as decision 02 §7 orders it for this provider.
    fn expected(&self, recorded: &[String]) -> Vec<String> {
        let mut expected = recorded.to_vec();
        if !P::OWN_IDS {
            return expected;
        }
        let is_tied = |label: &str| label == "p-receipt-02" || label == "p-receipt-03";
        let at: Vec<usize> = (0..expected.len())
            .filter(|i| is_tied(&expected[*i]))
            .collect();
        if !at.is_empty() {
            let tied = self.tied();
            for (i, place) in at.into_iter().enumerate() {
                expected[place] = tied[i].clone();
            }
        }
        expected
    }
}

/// The request of a recorded case, by JSON type.
pub fn recorded_arguments(case: &Value) -> RawArguments {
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

/// Every recorded case against a provider holding this store.
fn every_case<P: ProviderUnderTest>(held: &Held<P>) {
    let engine = Held::<P>::engine("all-bound");
    let cases = support::json(support::CASES);
    let cases = cases["cases"].as_array().expect("cases");
    assert_eq!(cases.len(), 23);
    let (mut served, mut invalid, mut unbound) = (0, 0, 0);
    for case in cases {
        let label = case["label"].as_str().expect("a label");
        let expect = &case["expect"];
        // Before the call count is read: ordering a tie asks the provider once.
        let expected = expect["ids"].as_array().map(|ids| {
            let recorded: Vec<String> = ids.iter().map(text).collect();
            held.expected(&recorded)
        });
        let before = P::calls(&held.provider);
        match decided(&engine, &held.provider, &recorded_arguments(case)) {
            Ok(Outcome::Served(result)) => {
                assert_eq!(Some(held.labels_of(&result)), expected, "{label}");
                served += 1;
            }
            Ok(other) => panic!("{label}: {other:?}"),
            Err(decision) => {
                let Decision::Deny(denial) = *decision else {
                    panic!("{label}: not a denial");
                };
                assert_eq!(P::calls(&held.provider), before, "{label}");
                match denial.disclosure() {
                    Disclosure::InvalidRequest(field) => {
                        assert_eq!(expect["error"], "invalid_request", "{label}");
                        assert_eq!(expect["field"], field.name(), "{label}");
                        invalid += 1;
                    }
                    // No rule covers an alias nothing binds: refused by the core.
                    Disclosure::Denied => {
                        assert_eq!(expect["error"], "unknown_mailbox", "{label}");
                        unbound += 1;
                    }
                    other => panic!("{label}: {other:?}"),
                }
            }
        }
    }
    assert_eq!((served, invalid, unbound), (12, 9, 2));
}

pub fn p01_every_recorded_case<P: ProviderUnderTest>(subject: &P) {
    every_case(&Held::new(subject, ContractStore::fixtures()));
}

pub fn p02_the_five_result_search<P: ProviderUnderTest>(subject: &P) {
    let held = Held::new(subject, ContractStore::fixtures());
    let [first, _] = held.tied();
    assert_eq!(
        held.labels("personal-inbox", "receipt", 5),
        [
            "p-instruction-01",
            "p-receipt-06",
            "p-receipt-05",
            "p-receipt-04",
            first.as_str()
        ]
    );
}

pub fn p03_the_stores_order_does_not_matter<P: ProviderUnderTest>(subject: &P) {
    let fixtures = ContractStore::fixtures();
    let mut reversed = fixtures.clone();
    reversed.messages.reverse();
    let mut sorted = fixtures.clone();
    sorted.messages.sort_by(|a, b| a.label.cmp(&b.label));
    let mut rotated = fixtures;
    rotated.messages.rotate_left(3);
    for store in [reversed, sorted, rotated] {
        every_case(&Held::new(subject, store));
    }
}

pub fn p04_the_same_on_every_call<P: ProviderUnderTest>(subject: &P) {
    let held = Held::new(subject, ContractStore::fixtures());
    let first = held.search("personal-inbox", "receipt", 5);
    assert_eq!(first, held.search("personal-inbox", "receipt", 5));
    assert_eq!(first, held.search("personal-inbox", "receipt", 5));
    assert_eq!(P::calls(&held.provider), 3);
}

pub fn p05_nothing_outside_the_bound_mailbox<P: ProviderUnderTest>(subject: &P) {
    let held = Held::new(subject, ContractStore::fixtures());
    for needle in ["receipt", "r", "e"] {
        for label in held.labels("personal-inbox", needle, 5) {
            let message = held.store.message(&label);
            assert_eq!(
                (message.account.as_str(), message.mailbox.as_str()),
                ("personal", "INBOX"),
                "{label}"
            );
        }
    }
    // The same mailbox name in the other account.
    let engine = Engine::new(
        support::device(),
        support::policy(
            1,
            vec![support::bound(
                P::binding,
                "personal-inbox",
                "work",
                "INBOX",
            )],
            support::example_rules(),
        ),
    );
    let result = held.search_with(&engine, "personal-inbox", "receipt", 5);
    assert_eq!(held.labels_of(&result), ["w-receipt-01"]);
}

pub fn p06_filter_before_limit<P: ProviderUnderTest>(subject: &P) {
    let mut messages: Vec<ContractMessage> = (1..=3)
        .map(|n| {
            message(
                "personal",
                "INBOX",
                &format!("match-{n}"),
                &format!("A receipt {n}"),
                n,
            )
        })
        .collect();
    messages.extend((1..=5).map(|n| {
        let label = format!("other-{n}");
        message(
            "personal",
            "INBOX",
            &label,
            &format!("Newsletter {n}"),
            10 + n,
        )
    }));
    let held = Held::new(subject, ContractStore::holding(messages));
    assert_eq!(
        held.labels("personal-inbox", "receipt", 2),
        ["match-3", "match-2"]
    );
}

pub fn p07_scope_before_limit<P: ProviderUnderTest>(subject: &P) {
    let mut messages = vec![
        message("personal", "INBOX", "bound-1", "receipt bound 1", 1),
        message("personal", "INBOX", "bound-2", "receipt bound 2", 2),
    ];
    for n in 1..=5 {
        for (account, mailbox) in [("work", "INBOX"), ("personal", "Archive")] {
            let label = format!("{account}-{mailbox}-{n}");
            let subject = format!("receipt {label}");
            messages.push(message(account, mailbox, &label, &subject, 10 + n));
        }
    }
    let held = Held::new(subject, ContractStore::holding(messages));
    assert_eq!(
        held.labels("personal-inbox", "receipt", 2),
        ["bound-2", "bound-1"]
    );
}

pub fn p08_a_tie_at_the_cut_is_broken_by_identifier_bytes<P: ProviderUnderTest>(subject: &P) {
    let messages = ["b", "B", "a-2", "a-10"]
        .iter()
        .map(|label| message("personal", "INBOX", label, &format!("receipt {label}"), 1))
        .collect();
    let held = Held::new(subject, ContractStore::holding(messages));
    let ids = |limit| support::ids(&held.search("personal-inbox", "receipt", limit));
    let all = ids(5);
    let mut sorted = all.clone();
    sorted.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    assert_eq!((all.len(), &all), (4, &sorted));
    assert_eq!(ids(2), sorted[..2]);
    if !P::OWN_IDS {
        assert_eq!(ids(2), ["B", "a-10"]);
    }
}

pub fn p09_a_binding_the_store_does_not_have<P: ProviderUnderTest>(subject: &P) {
    let held = Held::new(subject, ContractStore::fixtures());
    let engine = Held::<P>::engine("ghost");
    let mut call = support::CallData::search();
    call.arguments = arguments("ghost-inbox", "receipt", 5);
    let Decision::Allow(permit) = engine.decide(call.call()) else {
        panic!("the policy allows it");
    };
    assert!(matches!(
        engine.execute(permit, &held.provider),
        Outcome::Failed(MailError::UnknownMailbox)
    ));
    assert_eq!(P::calls(&held.provider), 1);
}

pub fn p10_only_ascii_letters_ignore_case<P: ProviderUnderTest>(subject: &P) {
    let messages = vec![
        message("personal", "INBOX", "lower", "Résumé receipt", 1),
        message("personal", "INBOX", "upper", "RECEIPT É", 2),
    ];
    let held = Held::new(subject, ContractStore::holding(messages));
    let found = |needle: &str| held.labels("personal-inbox", needle, 5);
    assert!(found("RÉSUMÉ").is_empty());
    assert!(found("receipt é").is_empty());
    assert!(found("rÉsumé").is_empty());
    assert_eq!(found("résumé RECEIPT"), ["lower"]);
    assert_eq!(found("receipt É"), ["upper"]);
    assert_eq!(found("RECEIPT"), ["upper", "lower"]);
}

pub fn p11_the_four_fields_and_their_bounds<P: ProviderUnderTest>(subject: &P) {
    let held = Held::new(subject, ContractStore::fixtures());
    let mut seen = BTreeSet::new();
    for (mailbox, needle) in [
        ("personal-inbox", "receipt"),
        ("personal-inbox", "order"),
        ("personal-inbox", "fixture cafe"),
        ("personal-inbox", "recipe"),
        ("work-inbox", "receipt"),
    ] {
        for summary in held.search(mailbox, needle, 5).messages() {
            let message = held.store.message(&held.store.label_of(summary.subject()));
            assert_eq!(summary.sender().name(), message.name.as_deref());
            assert_eq!(summary.sender().address(), message.address.as_deref());
            assert_eq!(summary.subject(), message.subject);
            assert_eq!(summary.received_at().as_str(), message.received_at);
            seen.insert(message.label.clone());
        }
    }
    // Every message of the two bound mailboxes.
    assert_eq!(seen.len(), 9);

    let mut long = message("personal", "INBOX", "long", "", 3);
    long.subject = format!("receipt {}BEYOND", "é".repeat(292));
    long.name = Some("n".repeat(300));
    long.address = Some(format!("{}@long.example", "a".repeat(387)));
    long.extra_ms = 999;
    let held = Held::new(subject, ContractStore::holding(vec![long.clone()]));
    let result = held.search("personal-inbox", "receipt", 5);
    let summary = &result.messages()[0];
    assert_eq!(
        summary.subject(),
        long.subject.chars().take(255).collect::<String>()
    );
    assert_eq!(summary.sender().name(), Some("n".repeat(255).as_str()));
    assert_eq!(
        summary.sender().address().map(|a| a.chars().count()),
        Some(320)
    );
    assert_eq!(summary.received_at().as_str(), "2026-01-03T00:00:00Z");
    assert!(held.labels("personal-inbox", "BEYOND", 5).is_empty());
}

pub fn p12_identifiers<P: ProviderUnderTest>(subject: &P) {
    let held = Held::new(subject, ContractStore::fixtures());
    let mut by_label = BTreeMap::new();
    for mailbox in ["personal-inbox", "work-inbox"] {
        let result = held.search(mailbox, "e", 5);
        let ids = support::ids(&result);
        let distinct: BTreeSet<&String> = ids.iter().collect();
        assert_eq!(distinct.len(), ids.len());
        for (id, label) in ids.iter().zip(held.labels_of(&result)) {
            assert!(MessageId::parse(id).is_some(), "{id}");
            by_label.insert(label, id.clone());
        }
    }
    assert!(by_label.len() >= 6);
}

pub fn p13_an_empty_mailbox_and_an_empty_subject<P: ProviderUnderTest>(subject: &P) {
    let messages = vec![
        message("personal", "INBOX", "blank", "", 2),
        message("personal", "INBOX", "kept", "receipt", 1),
    ];
    let held = Held::new(subject, ContractStore::holding(messages));
    assert!(
        held.search("work-inbox", "receipt", 5)
            .messages()
            .is_empty()
    );
    for needle in ["receipt", "e", " "] {
        let found = held.labels("personal-inbox", needle, 5);
        assert!(!found.contains(&"blank".to_owned()), "{needle:?}");
    }
}

pub fn p14_a_smaller_limit_gives_a_prefix<P: ProviderUnderTest>(subject: &P) {
    let held = Held::new(subject, ContractStore::fixtures());
    let five = support::ids(&held.search("personal-inbox", "receipt", 5));
    assert_eq!(five.len(), 5);
    for limit in 1..=4_u8 {
        let fewer = support::ids(&held.search("personal-inbox", "receipt", limit));
        assert_eq!(fewer, five[..usize::from(limit)]);
    }
}

/// One `#[test]` for every row, against one provider.
macro_rules! contract {
    ($module:ident, $subject:expr) => {
        mod $module {
            use crate::provider_contract as rows;

            macro_rules! row {
                ($name:ident) => {
                    #[test]
                    fn $name() {
                        rows::$name(&$subject);
                    }
                };
            }

            row!(p01_every_recorded_case);
            row!(p02_the_five_result_search);
            row!(p03_the_stores_order_does_not_matter);
            row!(p04_the_same_on_every_call);
            row!(p05_nothing_outside_the_bound_mailbox);
            row!(p06_filter_before_limit);
            row!(p07_scope_before_limit);
            row!(p08_a_tie_at_the_cut_is_broken_by_identifier_bytes);
            row!(p09_a_binding_the_store_does_not_have);
            row!(p10_only_ascii_letters_ignore_case);
            row!(p11_the_four_fields_and_their_bounds);
            row!(p12_identifiers);
            row!(p13_an_empty_mailbox_and_an_empty_subject);
            row!(p14_a_smaller_limit_gives_a_prefix);
        }
    };
}

// ---------------------------------------------------------------------------------------------
// Under an owner scope (spec 015, contracts/enforcement.md §6). Every provider that supports a
// kind of marker runs these for that kind.
// ---------------------------------------------------------------------------------------------

/// What every string of a hidden message of these rows contains.
const HIDDEN: &str = "QX4-";

/// The marker of the rows with a mark.
const MARK: &str = "for-ai";

/// The store of the rows: in `personal`/`INBOX` five messages in scope, three hidden ones that
/// are newer, and one with a mark that only looks alike; and one hidden message in each of the
/// other mailboxes. For a container, everything of `INBOX` is in scope and what is hidden lies
/// elsewhere.
fn scoped_store(kind: MarkerKind) -> ContractStore {
    let mut messages = Vec::new();
    for n in 1..=5_u8 {
        let mut kept = message(
            "personal",
            "INBOX",
            &format!("kept-{n}"),
            &format!("receipt {n}"),
            n,
        );
        kept.marks = vec!["other".to_owned(), MARK.to_owned()];
        messages.push(kept);
    }
    let mut hide = |account: &str, mailbox: &str, label: &str, day: u8, marks: Vec<String>| {
        let subject = format!("receipt {HIDDEN}subject-{label}");
        let mut hidden = message(account, mailbox, label, &subject, day);
        hidden.name = Some(format!("{HIDDEN}name-{label}"));
        hidden.address = Some(format!("{HIDDEN}address-{label}@hidden.example"));
        hidden.marks = marks;
        messages.push(hidden);
    };
    if kind == MarkerKind::Mark {
        for n in 1..=3_u8 {
            hide("personal", "INBOX", &format!("hidden-{n}"), 20 + n, vec![]);
        }
        hide(
            "personal",
            "INBOX",
            "alike",
            25,
            vec![MARK.to_uppercase(), format!("{MARK}-later")],
        );
    }
    hide("personal", "Archive", "archived", 26, vec![MARK.to_owned()]);
    hide("work", "INBOX", "at-work", 27, vec![MARK.to_owned()]);
    ContractStore::holding(messages)
}

/// An engine whose scope is of this kind over `personal`/`INBOX`, and the marker.
fn scoped_engine<P: ProviderUnderTest>(kind: MarkerKind) -> (Engine, String) {
    let (account, mailbox) = P::binding("personal", "INBOX");
    let marker = match kind {
        MarkerKind::Container => mailbox.clone(),
        MarkerKind::Mark => MARK.to_owned(),
    };
    let policy = Policy::new(PolicyDraft {
        revision: 1,
        profile: "local".to_owned(),
        bindings: vec![support::binding("personal-inbox", &account, &mailbox)],
        rules: support::example_rules(),
        remote_rules: Vec::new(),
        owner_scope: Some(OwnerScopeDraft {
            kind: kind.code().to_owned(),
            marker: marker.clone(),
        }),
    })
    .expect("a valid policy");
    (Engine::new(support::device(), policy), marker)
}

/// A call on a host that reads and applies both kinds.
fn scoped_call(operation: &str, arguments: RawArguments) -> support::CallData {
    let mut call = support::CallData::search();
    call.operation = operation.to_owned();
    call.arguments = arguments;
    call.host.capabilities = call
        .host
        .capabilities
        .with_read(ProviderSupport::Supported)
        .with_markers(MarkerSupport {
            container: ProviderSupport::Supported,
            mark: ProviderSupport::Supported,
        });
    call
}

fn scoped_search<P: ProviderUnderTest>(
    held: &Held<P>,
    kind: MarkerKind,
    needle: &str,
    limit: u8,
) -> SearchResult {
    let (engine, _) = scoped_engine::<P>(kind);
    let call = scoped_call("mail.search", arguments("personal-inbox", needle, limit));
    let Decision::Allow(permit) = engine.decide(call.call()) else {
        panic!("allowed");
    };
    match engine.execute(permit, &held.provider) {
        Outcome::Served(result) => result,
        other => panic!("not served: {other:?}"),
    }
}

/// Every string of a summary.
fn written(summary: &MessageSummary) -> String {
    [
        summary.id().as_str(),
        summary.sender().name().unwrap_or_default(),
        summary.sender().address().unwrap_or_default(),
        summary.subject(),
    ]
    .join(" ")
}

pub fn q01_a_search_returns_only_what_is_in_scope_and_limits_after<P: ProviderUnderTest>(
    subject: &P,
    kind: MarkerKind,
) {
    let held = Held::new(subject, scoped_store(kind));
    let labels = |needle, limit| held.labels_of(&scoped_search(&held, kind, needle, limit));
    assert_eq!(labels("receipt", 3), ["kept-5", "kept-4", "kept-3"]);
    assert_eq!(
        labels("receipt", 5),
        ["kept-5", "kept-4", "kept-3", "kept-2", "kept-1"]
    );
    assert!(labels(HIDDEN, 5).is_empty());
}

pub fn q02_every_returned_item_reports_the_scope<P: ProviderUnderTest>(
    subject: &P,
    kind: MarkerKind,
) {
    let held = Held::new(subject, scoped_store(kind));
    let (_, marker) = scoped_engine::<P>(kind);
    let result = scoped_search(&held, kind, "receipt", 5);
    assert_eq!(result.messages().len(), 5);
    for summary in result.messages() {
        let seen = summary.observation().expect("stamped");
        assert_eq!((seen.kind(), seen.text()), (kind, marker.as_str()));
    }
}

pub fn q03_no_seeded_string_is_in_an_answer<P: ProviderUnderTest>(subject: &P, kind: MarkerKind) {
    let held = Held::new(subject, scoped_store(kind));
    for needle in ["receipt", "e", "i", HIDDEN] {
        for summary in scoped_search(&held, kind, needle, 5).messages() {
            let text = written(summary);
            assert!(!text.contains(HIDDEN), "{needle}: {text}");
        }
    }
}

/// A read and a preview of an identifier out of scope answer as one of no message. Only for a
/// provider whose identifiers are the store's labels: another's are not known to a test.
pub fn q04_a_hidden_identifier_reads_and_previews_as_unknown<P: ProviderUnderTest>(
    subject: &P,
    kind: MarkerKind,
) {
    assert!(!P::OWN_IDS, "the row needs the store's identifiers");
    let held = Held::new(subject, scoped_store(kind));
    let (engine, _) = scoped_engine::<P>(kind);
    let read_of = |id: &str| {
        support::arguments(&[
            ("mailbox", RawValue::Text("personal-inbox".to_owned())),
            ("id", RawValue::Text(id.to_owned())),
        ])
    };
    let hidden = [
        "hidden-1",
        "alike",
        "archived",
        "at-work",
        "no-such-message",
    ];
    for id in hidden {
        let call = scoped_call("mail.read", read_of(id));
        let Decision::Ask(pending) = engine.decide(call.call()) else {
            panic!("asked");
        };
        let error = engine
            .preview(&pending, &held.provider)
            .expect_err("nothing to show");
        assert!(
            matches!(error, PreviewError::Failed(MailError::UnknownMessage)),
            "{id}: {error:?}"
        );
        let grant = engine
            .approve(pending, Moment::from_millis(1))
            .expect("current");
        let dispatch = engine
            .redeem(grant, call.call(), Moment::from_millis(2))
            .expect("redeemed");
        let outcome = dispatch.run(&held.provider);
        assert!(
            matches!(outcome, Outcome::Failed(MailError::UnknownMessage)),
            "{id}: {outcome:?}"
        );
    }
}

/// The rows under a scope, against one provider and one kind.
macro_rules! scoped_contract {
    ($module:ident, $subject:expr, $kind:expr) => {
        mod $module {
            use crate::provider_contract as rows;

            macro_rules! row {
                ($name:ident) => {
                    #[test]
                    fn $name() {
                        rows::$name(&$subject, $kind);
                    }
                };
            }

            row!(q01_a_search_returns_only_what_is_in_scope_and_limits_after);
            row!(q02_every_returned_item_reports_the_scope);
            row!(q03_no_seeded_string_is_in_an_answer);
        }
    };
}
