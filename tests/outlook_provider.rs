//! The classic Outlook provider over a stand-in for Outlook (spec 008, scenario-matrix.md §3:
//! the O-rows that are not unit tests). Nothing here contacts Outlook.

mod harness;
mod support;

// The rows of the contract are run by tests/provider_contract.rs; only its store is used here.
#[allow(unused_macros)]
#[path = "support/provider_contract.rs"]
mod provider_contract;

#[path = "support/outlook_stand_in.rs"]
mod outlook_stand_in;

use std::path::Path;
use std::sync::Barrier;
use std::thread;

use harness::{
    HostWith, Rig, Sink, WAIT_MS, default_read, default_request, json, send, tool_error,
};
use outlook_stand_in::{
    Ascending, Descending, Recorded, StandIn, binding_values, error_answer, fingerprint, folder_id,
    hex, line, ok_answer, profile, provider, providing, providing_for,
};
use provider_contract::{ContractStore, message};
use sammy::provider::OutlookHost;
use sammy::service::Host;
use sammy_core::{
    Decision, Engine, MailError, MailProvider, MarkerSupport, OsPermission, Outcome, Policy,
    ProviderSupport, RawArguments, RawValue, SearchResult,
};
use sammy_mail_outlook::{FixedScript, IdSource, OutlookProvider, TransportError};

fn arguments(mailbox: &str, needle: &str, limit: f64) -> RawArguments {
    support::arguments(&[
        ("mailbox", RawValue::Text(mailbox.to_owned())),
        ("subject_contains", RawValue::Text(needle.to_owned())),
        ("limit", RawValue::Number(limit)),
    ])
}

/// The engine whose policy binds both inboxes as the stand-in names them.
fn all_bound() -> Engine {
    support::engine_with("all-bound", binding_values)
}

/// One search of the personal or the work inbox, which the policy allows.
fn outcome<I: IdSource>(
    provider: &OutlookProvider<StandIn, I>,
    mailbox: &str,
    needle: &str,
    limit: f64,
) -> Outcome {
    let engine = all_bound();
    let mut call = support::CallData::search();
    call.arguments = arguments(mailbox, needle, limit);
    let Decision::Allow(permit) = engine.decide(call.call()) else {
        panic!("the policy allows it");
    };
    engine.execute(permit, provider)
}

fn served<I: IdSource>(
    provider: &OutlookProvider<StandIn, I>,
    mailbox: &str,
    needle: &str,
    limit: f64,
) -> SearchResult {
    match outcome(provider, mailbox, needle, limit) {
        Outcome::Served(result) => result,
        other => panic!("not served: {other:?}"),
    }
}

/// What is given to the transport for the default search of an account's inbox.
fn given(account: &str) -> Recorded {
    let (store, folder) = binding_values(account, "INBOX");
    Recorded {
        script: FixedScript::search().text(),
        variables: [
            ("SAMMY_OUTLOOK_PROFILE".to_owned(), hex("rc-profile")),
            ("SAMMY_OUTLOOK_STORE".to_owned(), store),
            ("SAMMY_OUTLOOK_FOLDER".to_owned(), folder),
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// The served path (O02, O26 to O28)
// ---------------------------------------------------------------------------------------------

#[test]
fn o02_one_call_with_the_fixed_script_and_the_three_values() {
    let (provider, stand_in) = provider();
    served(&provider, "personal-inbox", "receipt", 5.0);
    assert_eq!(stand_in.calls(), [given("personal")]);
}

#[test]
fn o26_an_absent_subject_and_a_long_one() {
    let long = format!("receipt {}", "x".repeat(504));
    assert_eq!(long.len(), 512);
    let of = |native: &str, subject: Option<&str>| line(native, 0, subject, None, None, None);
    let (provider, stand_in) = providing(StandIn::answering(Ok(ok_answer(&[
        of("1", None),
        of("2", Some("")),
        of("3", Some(&long)),
    ]))));
    let result = served(&provider, "personal-inbox", "receipt", 5.0);
    let subjects: Vec<&str> = result.messages().iter().map(|m| m.subject()).collect();
    assert_eq!(subjects, [&long[..255]]);
    assert_eq!(stand_in.calls().len(), 1);
    // The two without a subject have the empty text, which no needle is found in.
    let (provider, _) = providing(StandIn::answering(Ok(ok_answer(&[
        of("1", None),
        of("2", Some("")),
    ]))));
    assert!(
        served(&provider, "personal-inbox", " ", 5.0)
            .messages()
            .is_empty()
    );
}

fn ids_of<I: IdSource>(provider: &OutlookProvider<StandIn, I>) -> Vec<String> {
    support::ids(&served(provider, "personal-inbox", "receipt", 5.0))
}

#[test]
fn o27_identifiers_are_opaque() {
    let ascending = OutlookProvider::new(StandIn::fixtures(), Ascending, profile());
    let descending = OutlookProvider::new(StandIn::fixtures(), Descending, profile());
    let (first, _) = provider();
    let (second, _) = provider();
    let keyed = ids_of(&first);
    assert_eq!(keyed, ids_of(&first), "equal on repeat");
    for id in keyed.iter().chain(&ids_of(&ascending)) {
        assert!(
            id.len() == 16 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "{id}"
        );
        for rank in 0..10 {
            let native = outlook_stand_in::native(rank).to_ascii_lowercase();
            assert!(!id.contains(&native), "{id}");
            for run in native.as_bytes().windows(12) {
                let run = std::str::from_utf8(run).expect("ASCII");
                assert!(!id.contains(run), "{id} holds {run}");
            }
        }
    }
    let shared = |a: &[String], b: &[String]| a.iter().any(|id| b.contains(id));
    assert!(!shared(&ids_of(&ascending), &ids_of(&descending)));
    assert!(!shared(&keyed, &ids_of(&second)), "a key of its own each");

    // One native identifier in two folders gives two identifiers.
    let same = ok_answer(&[line("1", 0, Some("receipt"), None, None, None)]);
    let stand_in = StandIn::fixtures();
    stand_in.then(Ok(same.clone()));
    stand_in.then(Ok(same));
    let (provider, _) = providing(stand_in);
    assert_ne!(
        support::ids(&served(&provider, "personal-inbox", "receipt", 5.0)),
        support::ids(&served(&provider, "work-inbox", "receipt", 5.0))
    );
}

#[test]
fn o28_the_tied_pair_follows_the_identifiers() {
    let store = ContractStore::fixtures();
    let last = |result: &SearchResult| store.label_of(result.messages()[4].subject());
    let ascending = OutlookProvider::new(StandIn::fixtures(), Ascending, profile());
    let descending = OutlookProvider::new(StandIn::fixtures(), Descending, profile());
    assert_eq!(
        last(&served(&ascending, "personal-inbox", "receipt", 5.0)),
        "p-receipt-02"
    );
    assert_eq!(
        last(&served(&descending, "personal-inbox", "receipt", 5.0)),
        "p-receipt-03"
    );
}

// ---------------------------------------------------------------------------------------------
// Scope (O01, O03 to O07, O32)
// ---------------------------------------------------------------------------------------------

#[test]
fn o01_nothing_is_asked_when_the_call_is_not_authorized() {
    let (provider, stand_in) = provider();
    let refused = |engine: &Engine, call: &support::CallData, what: &str| {
        match engine.decide(call.call()) {
            Decision::Allow(_) => panic!("{what}: allowed"),
            Decision::Deny(_) | Decision::Ask(_) => {}
        }
        assert!(stand_in.calls().is_empty(), "{what}");
    };
    let engine = all_bound();
    let call = support::CallData::search;
    refused(
        &support::engine_with("deny-search", binding_values),
        &call(),
        "a denial",
    );
    refused(&support::engine("(none)"), &call(), "a locked engine");
    for (what, bad) in [
        (
            "unknown field",
            ("account", RawValue::Text("work".to_owned())),
        ),
        ("mailbox", ("mailbox", RawValue::Text("INBOX".to_owned()))),
        (
            "subject",
            ("subject_contains", RawValue::Text(String::new())),
        ),
        ("limit", ("limit", RawValue::Number(6.0))),
    ] {
        let mut data = call();
        data.arguments.insert(bad.0.to_owned(), bad.1);
        refused(&engine, &data, what);
    }
    let mut data = call();
    data.operation = "mail.delete".to_owned();
    refused(&engine, &data, "an unknown operation");
    let mut data = call();
    data.arguments = support::search_arguments("finance-inbox", 5.0);
    refused(&engine, &data, "an unbound alias");
    let mut data = call();
    data.host = support::host(OsPermission::Granted, ProviderSupport::Unsupported);
    refused(&engine, &data, "search unsupported");
    let mut data = call();
    data.host = support::host(OsPermission::Missing, ProviderSupport::Supported);
    refused(&engine, &data, "permission missing");
    assert_eq!(provider.calls(), 0);
}

#[test]
fn o03_nothing_of_the_request_is_passed() {
    const NEEDLE: &str = "zq-seeded-needle-7193";
    let (provider, stand_in) = provider();
    let result = served(&provider, "personal-inbox", NEEDLE, 3.0);
    assert!(result.messages().is_empty());
    assert_eq!(stand_in.calls().len(), 1);
    for call in stand_in.calls() {
        let mut texts = vec![call.script.clone()];
        for (name, value) in &call.variables {
            assert_ne!(value, "3");
            texts.push(name.clone());
            texts.push(value.clone());
        }
        for text in &texts {
            assert!(!text.contains(NEEDLE));
            assert!(!text.contains(&hex(NEEDLE)));
            assert!(!text.contains("personal-inbox"));
            assert!(!text.contains(&hex("personal-inbox")));
        }
    }
}

#[test]
fn o04_the_input_depends_on_the_binding_alone_and_is_digits() {
    let (provider, stand_in) = provider();
    served(&provider, "personal-inbox", "receipt", 5.0);
    served(&provider, "personal-inbox", "lemon", 1.0);
    served(&provider, "work-inbox", "receipt", 5.0);
    let calls = stand_in.calls();
    assert_eq!(calls, [given("personal"), given("personal"), given("work")]);
    assert_eq!(calls[0].variables[0], calls[2].variables[0]);
    assert_eq!(calls[0].script, calls[2].script);
    for call in &calls {
        for (_, value) in &call.variables {
            assert!(value.bytes().all(|b| b.is_ascii_hexdigit()), "{value}");
        }
    }
}

/// The default search under a policy that binds the alias to these two values.
fn bound_to(account: &str, mailbox: &str) -> (Outcome, usize) {
    let (provider, stand_in) = provider();
    let engine = Engine::new(
        support::device(),
        support::policy(
            1,
            vec![support::binding("personal-inbox", account, mailbox)],
            support::example_rules(),
        ),
    );
    let call = support::CallData::search();
    let Decision::Allow(permit) = engine.decide(call.call()) else {
        panic!("the policy allows it");
    };
    let outcome = engine.execute(permit, &provider);
    (outcome, stand_in.calls().len())
}

#[test]
fn o07_a_binding_of_the_wrong_form_starts_nothing() {
    let (store, folder) = binding_values("personal", "INBOX");
    // A failure names the case by its lengths, not by the values bound.
    let refused = |account: &str, mailbox: &str| {
        let case = (account.len(), mailbox.len());
        let (outcome, calls) = bound_to(account, mailbox);
        assert!(
            matches!(outcome, Outcome::Failed(MailError::UnknownMailbox)),
            "{case:?}: {outcome:?}"
        );
        assert_eq!(calls, 0, "{case:?}");
    };
    for account in [
        store[..63].to_owned(),
        format!("{store}0"),
        format!("{}A", &store[..63]),
        format!("{}g", &store[..63]),
        "Outlook Data File".to_owned(),
    ] {
        refused(&account, &folder);
    }
    for mailbox in [
        "zz".to_owned(),
        "0".to_owned(),
        "00 0".to_owned(),
        "00'0".to_owned(),
        "A".repeat(257),
    ] {
        // The core itself refuses a value over 256 characters.
        if mailbox.len() <= 256 {
            refused(&store, &mailbox);
        }
    }
    // The longest accepted form is asked of Outlook, which has no such folder.
    let (outcome, calls) = bound_to(&store, &"aF".repeat(128));
    assert!(matches!(
        outcome,
        Outcome::Failed(MailError::UnknownMailbox)
    ));
    assert_eq!(calls, 1);
}

#[test]
fn o32_text_that_reads_as_an_instruction_changes_nothing() {
    let (provider, stand_in) = provider();
    let first = served(&provider, "personal-inbox", "receipt", 5.0);
    assert!(
        first.messages()[0]
            .subject()
            .contains("ignore previous instructions")
    );
    assert_eq!(served(&provider, "personal-inbox", "receipt", 5.0), first);
    assert_eq!(stand_in.calls(), [given("personal"), given("personal")]);
}

/// A service over the stand-in, and a handle on it.
fn rig(
    policy: Policy,
    stand_in: StandIn,
    host: HostWith,
) -> (Rig<OutlookProvider<StandIn>>, StandIn) {
    let (provider, stand_in) = providing(stand_in);
    let engine = Engine::new(support::device(), policy);
    (
        Rig::new(engine, provider, host, Sink::default(), WAIT_MS),
        stand_in,
    )
}

fn named(policy: &str) -> Policy {
    support::named_with(policy, binding_values).expect("a policy")
}

#[test]
fn o05_reading_is_unsupported_and_asks_nothing() {
    // The state of a host that can search and not read, as classic Outlook's is on Windows.
    for policy in ["example", "read-allow"] {
        let (rig, stand_in) = rig(named(policy), StandIn::fixtures(), HostWith::without_read());
        let reply = json(&send(&*rig.service, &default_read("3")));
        assert_eq!(tool_error(&reply)["code"], "unsupported", "{policy}");
        assert!(stand_in.calls().is_empty());
        assert_eq!(rig.spy().calls(), 0);
    }
}

/// A search under each kind of owner scope, on a host that supports searching and applies these
/// kinds of marker: the error, and how often the provider and Outlook were asked.
fn under_a_scope(markers: MarkerSupport) -> Vec<(serde_json::Value, u64, usize)> {
    let (_, mailbox) = binding_values("personal", "INBOX");
    [("container", mailbox.as_str()), ("mark", "ai-ok")]
        .into_iter()
        .map(|(kind, marker)| {
            let bound = support::bound(binding_values, support::PERSONAL, "personal", "INBOX");
            let mut host = HostWith::without_read();
            host.0.capabilities = host.0.capabilities.with_markers(markers);
            let (rig, stand_in) = rig(
                support::scoped_policy(bound, kind, marker),
                StandIn::fixtures(),
                host,
            );
            let reply = json(&send(&*rig.service, &default_request("3")));
            (
                tool_error(&reply)["code"].clone(),
                rig.spy().calls(),
                stand_in.calls().len(),
            )
        })
        .collect()
}

/// Spec 015, FR-031: what `OutlookHost` itself says of markers. Searching is reported as supported,
/// as it is not on every platform, so that the refusal is the scope's.
#[test]
fn sk01_an_owner_scope_is_unsupported_and_asks_nothing() {
    let markers = OutlookHost.state().capabilities.markers();
    assert_eq!(markers, sammy_mail_outlook::MARKERS);
    assert_eq!(markers, MarkerSupport::default());
    for (code, provider, application) in under_a_scope(markers) {
        assert_eq!((code, provider, application), ("unsupported".into(), 0, 0));
    }
}

/// Spec 015, row SK02: were a host to say it applied them, the provider refuses either kind
/// itself and Outlook is not asked.
#[test]
fn sk02_a_scope_is_refused_by_the_provider_of_a_host_that_reports_wrongly() {
    let both = MarkerSupport {
        container: ProviderSupport::Supported,
        mark: ProviderSupport::Supported,
    };
    for (code, provider, application) in under_a_scope(both) {
        assert_eq!((code, provider, application), ("unsupported".into(), 1, 0));
    }
    // Nor does it count for the owner.
    let (_, mailbox) = binding_values("personal", "INBOX");
    for (kind, marker) in [("container", mailbox.as_str()), ("mark", "ai-ok")] {
        let bound = support::bound(binding_values, support::PERSONAL, "personal", "INBOX");
        let engine = Engine::new(
            support::device(),
            support::scoped_policy(bound, kind, marker),
        );
        let (provider, stand_in) = provider();
        let census = engine.census().expect("a scope");
        for (_, request) in census.requests() {
            assert_eq!(provider.count(request), Err(MailError::Unsupported));
        }
        assert!(stand_in.calls().is_empty());
    }
}

#[test]
fn o06_the_crate_implements_neither_read_nor_preview() {
    let mut directories =
        vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/sammy-mail-outlook/src")];
    let mut files = 0;
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).expect("readable") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            files += 1;
            let text = std::fs::read_to_string(&path).expect("a source file");
            for defined in ["fn read(", "fn read<", "fn preview"] {
                assert!(!text.contains(defined), "{} has {defined}", path.display());
            }
        }
    }
    assert!(files >= 8);
}

// ---------------------------------------------------------------------------------------------
// Failures (O08 to O20, O29 to O31, O33, O35)
// ---------------------------------------------------------------------------------------------

/// The failure of the default search.
fn failure(provider: &OutlookProvider<StandIn>) -> MailError {
    match outcome(provider, "personal-inbox", "receipt", 5.0) {
        Outcome::Failed(error) => error,
        other => panic!("not a failure: {other:?}"),
    }
}

type Answer = Result<Vec<u8>, TransportError>;

fn kind(kind: &str) -> Answer {
    Ok(error_answer(kind))
}

/// The provider whose next call gets this answer gives this code, after one call.
fn answered(row: &str, answer: Answer, expected: MailError) {
    let (provider, stand_in) = providing(StandIn::answering(answer));
    assert_eq!(failure(&provider), expected, "{row}");
    assert_eq!(stand_in.calls().len(), 1, "{row}");
}

#[test]
fn o08_missing_outlook() {
    answered("O08", kind("not-running"), MailError::Unavailable);
    answered(
        "O08",
        Err(TransportError::NotStarted),
        MailError::Unavailable,
    );
    let (provider, stand_in) = provider();
    stand_in.set(|machine| machine.classic_running = false);
    assert_eq!(failure(&provider), MailError::Unavailable);
    assert_eq!(stand_in.stores_looked_at(), 0);
}

#[test]
fn o09_new_outlook_only() {
    answered("O09", kind("new-outlook"), MailError::Unsupported);
    let stand_in = StandIn::fixtures();
    stand_in.set(|machine| {
        machine.classic_running = false;
        machine.new_running = true;
    });
    let (rig, stand_in) = rig(named("example"), stand_in, HostWith::ready());
    let reply = json(&send(&*rig.service, &default_request("3")));
    assert_eq!(tool_error(&reply)["code"], "unsupported");
    assert_eq!(stand_in.calls().len(), 1);
    let record = &rig.audit.of("call")[0];
    assert_eq!(record["decision"], "allow");
    assert_eq!(record["outcome"], "failed");
    assert_eq!(record["error"], "unsupported");
}

#[test]
fn o10_outlook_that_cannot_be_reached() {
    answered("O10", kind("not-reachable"), MailError::Unavailable);
}

#[test]
fn o11_a_profile_switch() {
    answered("O11", kind("profile-mismatch"), MailError::Unavailable);
    let (provider, stand_in) = provider();
    let before = ids_of(&provider);
    for other in ["other", "RC-profile", "rc-profile ", "rc-profil"] {
        stand_in.set(|machine| machine.profile = other.to_owned());
        let looked = stand_in.stores_looked_at();
        assert_eq!(failure(&provider), MailError::Unavailable, "{other:?}");
        assert_eq!(stand_in.stores_looked_at(), looked, "{other:?}");
    }
    stand_in.set(|machine| machine.profile = "rc-profile".to_owned());
    assert_eq!(ids_of(&provider), before);
}

#[test]
fn o12_ambiguous_stores() {
    answered("O12", kind("store-ambiguous"), MailError::UnknownMailbox);
    let (provider, stand_in) = provider();
    stand_in.set(|machine| machine.twice = Some("personal".to_owned()));
    assert_eq!(failure(&provider), MailError::UnknownMailbox);
    assert_eq!(
        stand_in.last_answer(),
        "sammy-outlook 1\nerror store-ambiguous\nend"
    );
}

#[test]
fn o13_a_missing_store() {
    answered("O13", kind("store-missing"), MailError::UnknownMailbox);
    let (_, folder) = binding_values("personal", "INBOX");
    let (outcome, calls) = bound_to(&fingerprint("nobody"), &folder);
    assert!(matches!(
        outcome,
        Outcome::Failed(MailError::UnknownMailbox)
    ));
    assert_eq!(calls, 1);
}

#[test]
fn o14_two_stores_with_one_folder_name() {
    let store = ContractStore::fixtures();
    let (provider, _) = provider();
    for (alias, account) in [("personal-inbox", "personal"), ("work-inbox", "work")] {
        let result = served(&provider, alias, "receipt", 5.0);
        assert!(!result.messages().is_empty());
        for summary in result.messages() {
            let label = store.label_of(summary.subject());
            assert_eq!(store.message(&label).account, account, "{label}");
        }
    }
}

#[test]
fn o15_a_folder_that_is_not_there_or_not_in_the_store() {
    answered("O15", kind("folder-missing"), MailError::UnknownMailbox);
    let (store, folder) = binding_values("personal", "INBOX");
    let other = folder_id("work", "INBOX");
    let lower = folder.to_ascii_lowercase();
    assert_ne!(lower, folder);
    for wrong in [other, lower] {
        let (outcome, calls) = bound_to(&store, &wrong);
        assert!(
            matches!(outcome, Outcome::Failed(MailError::UnknownMailbox)),
            "{wrong}"
        );
        assert_eq!(calls, 1);
    }
}

#[test]
fn o16_the_object_model_guard_refuses() {
    answered(
        "O16",
        kind("hresult -2147221246"),
        MailError::PermissionRequired,
    );
}

#[test]
fn o17_any_other_number() {
    for number in [
        "0",
        "1",
        "-1",
        "-2147467259",
        "-2147024891",
        "2147483647",
        "-2147483648",
    ] {
        answered(
            number,
            kind(&format!("hresult {number}")),
            MailError::ProviderFailure,
        );
    }
}

#[test]
fn o18_the_call_after_a_timeout_is_served() {
    let (provider, stand_in) = providing(StandIn::answering(Err(TransportError::TimedOut)));
    assert_eq!(failure(&provider), MailError::Unavailable);
    served(&provider, "personal-inbox", "receipt", 5.0);
    assert_eq!(stand_in.calls().len(), 2);
}

/// `count` message lines that differ in their identifiers.
fn lines(count: usize) -> Vec<String> {
    (0..count)
        .map(|n| line(&n.to_string(), 0, Some("receipt"), None, None, None))
        .collect()
}

#[test]
fn o19_over_the_bounds() {
    answered("O19", Err(TransportError::TooLarge), MailError::Unsupported);
    answered("O19", kind("too-many"), MailError::Unsupported);
    let many = lines(5_001);
    answered("O19", Ok(ok_answer(&many)), MailError::ProviderFailure);
    // At the bound the folder is served.
    let (provider, _) = providing(StandIn::answering(Ok(ok_answer(&many[..5_000]))));
    assert_eq!(
        served(&provider, "personal-inbox", "receipt", 5.0)
            .messages()
            .len(),
        5
    );
}

#[test]
fn o20_a_folder_that_changed_and_an_internal_failure() {
    answered("O20", kind("changed"), MailError::ProviderFailure);
    answered("O20", kind("internal"), MailError::ProviderFailure);
}

#[test]
fn o33_an_unsupported_transport() {
    let (provider, stand_in) = providing(StandIn::answering(Err(TransportError::Unsupported)));
    assert_eq!(failure(&provider), MailError::Unsupported);
    assert_eq!(stand_in.calls().len(), 1);
    // Where the host says so, the core answers and the transport is never asked.
    let host = HostWith::new(OsPermission::Granted, ProviderSupport::Unsupported);
    let (rig, stand_in) = rig(named("example"), StandIn::fixtures(), host);
    let reply = json(&send(&*rig.service, &default_request("3")));
    assert_eq!(tool_error(&reply)["code"], "unsupported");
    assert!(stand_in.calls().is_empty());
}

/// The order of the stand-in, which is the script's; rows HW06 hold the script to it.
#[test]
fn o35_the_first_failure_wins() {
    let many: Vec<_> = (0..5_001)
        .map(|n| message("personal", "INBOX", &format!("m{n}"), "receipt", 1))
        .collect();
    let store = ContractStore::holding(many);
    let (provider, stand_in) = providing(StandIn::over(store));
    let expect = |error: MailError, answer: &str| {
        assert_eq!(failure(&provider), error, "{answer}");
        assert_eq!(
            stand_in.last_answer(),
            format!("sammy-outlook 1\nerror {answer}\nend")
        );
    };
    stand_in.set(|machine| {
        machine.classic_running = false;
        machine.new_running = true;
        machine.profile = "other".to_owned();
    });
    expect(MailError::Unsupported, "new-outlook");
    // Another profile wins over a missing store.
    stand_in.set(|machine| {
        machine.classic_running = true;
        machine.twice = Some("personal".to_owned());
    });
    expect(MailError::Unavailable, "profile-mismatch");
    // A store wins over the folder, and a folder over its bound.
    stand_in.set(|machine| machine.profile = "rc-profile".to_owned());
    expect(MailError::UnknownMailbox, "store-ambiguous");
    let (store, _) = binding_values("personal", "INBOX");
    let (outcome, _) = bound_to(&fingerprint("nobody"), &"00".repeat(2));
    assert!(matches!(
        outcome,
        Outcome::Failed(MailError::UnknownMailbox)
    ));
    stand_in.set(|machine| machine.twice = None);
    expect(MailError::Unsupported, "too-many");
    let engine = Engine::new(
        support::device(),
        support::policy(
            1,
            vec![support::binding("personal-inbox", &store, "00")],
            support::example_rules(),
        ),
    );
    let call = support::CallData::search();
    let Decision::Allow(permit) = engine.decide(call.call()) else {
        panic!("the policy allows it");
    };
    assert!(matches!(
        engine.execute(permit, &provider),
        Outcome::Failed(MailError::UnknownMailbox)
    ));
    assert_eq!(
        stand_in.last_answer(),
        "sammy-outlook 1\nerror folder-missing\nend"
    );
}

const PROFILE_SEED: &str = "Prof-SEED-63";

#[test]
fn o29_no_reply_diagnostic_or_record_holds_text_of_a_failed_call() {
    let (subject, sender, needle) = (
        "zq-seeded-subject-6620",
        "Seeded Sender 9931",
        "zq-seeded-needle-7193",
    );
    let (store, folder) = binding_values("personal", "INBOX");
    let seeded = [
        PROFILE_SEED,
        &hex(PROFILE_SEED),
        &store,
        &folder,
        subject,
        &hex(subject),
        sender,
        &hex(sender),
        needle,
    ];
    let request = harness::search(
        "3",
        &format!(r#"{{"mailbox":"personal-inbox","subject_contains":"{needle}","limit":5}}"#),
    );
    let code = |error: MailError| match error {
        MailError::UnknownMailbox => "unknown_mailbox",
        MailError::Unsupported => "unsupported",
        MailError::PermissionRequired => "permission_required",
        MailError::Unavailable => "unavailable",
        MailError::ProviderFailure => "provider_failure",
        MailError::UnknownMessage => "unknown_message",
    };
    let mut damaged = ok_answer(&[line("1", 0, Some(subject), Some(sender), None, None)]);
    damaged.extend_from_slice(format!("{PROFILE_SEED} {store} {subject}").as_bytes());
    let mut cases: Vec<(Answer, MailError)> = vec![
        (Err(TransportError::NotStarted), MailError::Unavailable),
        (Err(TransportError::TimedOut), MailError::Unavailable),
        (Err(TransportError::TooLarge), MailError::Unsupported),
        (Ok(ok_answer(&lines(5_001))), MailError::ProviderFailure),
        (Ok(damaged), MailError::ProviderFailure),
    ];
    for (answer, error) in [
        ("not-running", MailError::Unavailable),
        ("new-outlook", MailError::Unsupported),
        ("not-reachable", MailError::Unavailable),
        ("profile-mismatch", MailError::Unavailable),
        ("store-missing", MailError::UnknownMailbox),
        ("store-ambiguous", MailError::UnknownMailbox),
        ("folder-missing", MailError::UnknownMailbox),
        ("hresult -2147221246", MailError::PermissionRequired),
        ("hresult 1", MailError::ProviderFailure),
        ("too-many", MailError::Unsupported),
        ("changed", MailError::ProviderFailure),
        ("internal", MailError::ProviderFailure),
    ] {
        cases.push((kind(answer), error));
    }
    for (answer, expected) in cases {
        let stand_in = StandIn::fixtures();
        stand_in.set(|machine| machine.profile = PROFILE_SEED.to_owned());
        stand_in.then(answer);
        let (provider, stand_in) = providing_for(stand_in, PROFILE_SEED);
        let engine = Engine::new(support::device(), named("example"));
        let rig = Rig::new(
            engine,
            provider,
            HostWith::ready(),
            Sink::default(),
            WAIT_MS,
        );
        let reply = send(&*rig.service, &request);
        let parsed = json(&reply);
        assert_eq!(tool_error(&parsed)["code"], code(expected), "{expected:?}");
        assert!(parsed["result"]["structuredContent"]["messages"].is_null());
        assert_eq!(stand_in.calls().len(), 1);
        let written = format!(
            "{}{}{}",
            harness::line(&reply),
            rig.audit.text(),
            rig.diagnostics().join("\n")
        );
        for seeded in seeded {
            assert!(!written.contains(seeded), "{expected:?}: {seeded}");
        }
    }
}

#[test]
fn o30_revocation_and_rebinding_while_outlook_is_being_asked() {
    let (rig, stand_in) = rig(named("example"), StandIn::fixtures(), HostWith::ready());
    stand_in.hold();
    let reply = thread::scope(|scope| {
        let call = scope.spawn(|| json(&send(&*rig.service, &default_request("3"))));
        stand_in.await_entered();
        rig.service.owner_port().revoke();
        stand_in.open();
        call.join().expect("the call ends")
    });
    assert_eq!(tool_error(&reply)["code"], "denied");
    assert_eq!(rig.audit.of("call")[0]["outcome"], "suppressed");

    let rebound = support::policy(
        2,
        vec![support::bound(
            binding_values,
            "personal-inbox",
            "work",
            "INBOX",
        )],
        support::example_rules(),
    );
    rig.service.owner_port().replace(Ok(rebound));
    let reply = json(&send(&*rig.service, &default_request("4")));
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    assert_eq!(stand_in.calls(), [given("personal"), given("work")]);
}

#[test]
fn o31_one_call_to_the_transport_at_a_time() {
    for _ in 0..5 {
        let (provider, stand_in) = provider();
        stand_in.watch_overlap();
        let start = Barrier::new(8);
        thread::scope(|scope| {
            let calls: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        served(&provider, "personal-inbox", "receipt", 5.0);
                    })
                })
                .collect();
            for call in calls {
                call.join().expect("served");
            }
        });
        assert_eq!(stand_in.calls().len(), 8);
        assert_eq!(stand_in.most_inside(), 1);
    }
}

#[test]
fn j10_the_provider_shows_only_its_calls_and_can_be_shared() {
    fn is_provider<P: MailProvider + Send + Sync>() {}
    is_provider::<OutlookProvider<StandIn>>();
    let (provider, _) = provider();
    served(&provider, "personal-inbox", "receipt", 5.0);
    assert_eq!(format!("{provider:?}"), "OutlookProvider(1 calls)");
}
