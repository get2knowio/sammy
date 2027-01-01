//! The Apple Mail provider over a stand-in for Mail (spec 007, scenario-matrix.md §3: the
//! A-rows that are not unit tests). Nothing here contacts Mail.

mod harness;
mod support;

// The rows of the contract are run by tests/provider_contract.rs; only its store is used here.
#[allow(unused_macros)]
#[path = "support/provider_contract.rs"]
mod provider_contract;

#[path = "support/apple_stand_in.rs"]
mod apple_stand_in;

use std::path::Path;
use std::sync::Barrier;
use std::thread;

use apple_stand_in::{
    Ascending, Descending, Recorded, StandIn, error_answer, line, ok_answer, provider, providing,
};
use harness::{
    HostWith, Rig, Sink, WAIT_MS, default_read, default_request, json, send, tool_error,
};
use provider_contract::{ContractStore, message};
use sammy::provider::AppleMailHost;
use sammy::service::Host;
use sammy_core::{
    Decision, Engine, MailError, MailProvider, MarkerKind, MarkerSupport, OsPermission, Outcome,
    Policy, ProviderSupport, RawArguments, RawValue, SearchResult,
};
use sammy_mail_apple::{AppleMailProvider, FixedScript, IdSource, TransportError};

fn arguments(mailbox: &str, needle: &str, limit: f64) -> RawArguments {
    support::arguments(&[
        ("mailbox", RawValue::Text(mailbox.to_owned())),
        ("subject_contains", RawValue::Text(needle.to_owned())),
        ("limit", RawValue::Number(limit)),
    ])
}

/// One search of the personal or the work inbox, which the policy allows.
fn outcome<I: IdSource>(
    provider: &AppleMailProvider<StandIn, I>,
    mailbox: &str,
    needle: &str,
    limit: f64,
) -> Outcome {
    let engine = support::engine("all-bound");
    let mut call = support::CallData::search();
    call.arguments = arguments(mailbox, needle, limit);
    let Decision::Allow(permit) = engine.decide(call.call()) else {
        panic!("the policy allows it");
    };
    engine.execute(permit, provider)
}

fn served<I: IdSource>(
    provider: &AppleMailProvider<StandIn, I>,
    mailbox: &str,
    needle: &str,
    limit: f64,
) -> SearchResult {
    match outcome(provider, mailbox, needle, limit) {
        Outcome::Served(result) => result,
        other => panic!("not served: {other:?}"),
    }
}

/// The failure of the default search.
fn failure(provider: &AppleMailProvider<StandIn>) -> MailError {
    match outcome(provider, "personal-inbox", "receipt", 5.0) {
        Outcome::Failed(error) => error,
        other => panic!("not a failure: {other:?}"),
    }
}

/// An identifier source that gives every message one number.
struct Constant;

impl IdSource for Constant {
    fn digest(&self, _account: &str, _mailbox: &str, _native: &str) -> u64 {
        7
    }
}

#[test]
fn a23_a_repeated_identifier_gives_nothing() {
    let one = |native: &str, subject: &str| line(native, 0, Some(subject), None);
    let (provider, _) = providing(StandIn::answering(Ok(ok_answer(&[
        one("5", "receipt a"),
        one("5", "receipt b"),
    ]))));
    assert_eq!(failure(&provider), MailError::ProviderFailure);

    // Two messages under one digest, though only one of them matches.
    let stand_in = StandIn::answering(Ok(ok_answer(&[one("5", "receipt"), one("6", "other")])));
    let provider = AppleMailProvider::new(stand_in, Constant);
    assert!(matches!(
        outcome(&provider, "personal-inbox", "receipt", 5.0),
        Outcome::Failed(MailError::ProviderFailure)
    ));
}

#[test]
fn a27_an_absent_subject_and_a_long_one() {
    let long = format!("receipt {}", "x".repeat(504));
    assert_eq!(long.len(), 512);
    let (provider, stand_in) = providing(StandIn::answering(Ok(ok_answer(&[
        line("1", 0, None, None),
        line("2", 0, Some(""), None),
        line("3", 0, Some(&long), None),
    ]))));
    let result = served(&provider, "personal-inbox", "receipt", 5.0);
    let subjects: Vec<&str> = result.messages().iter().map(|m| m.subject()).collect();
    assert_eq!(subjects, [&long[..255]]);
    assert_eq!(stand_in.calls().len(), 1);
    // The two without a subject have the empty text, which no needle is found in.
    let (provider, _) = providing(StandIn::answering(Ok(ok_answer(&[
        line("1", 0, None, None),
        line("2", 0, Some(""), None),
    ]))));
    assert!(
        served(&provider, "personal-inbox", " ", 5.0)
            .messages()
            .is_empty()
    );
}

fn ids_of<I: IdSource>(provider: &AppleMailProvider<StandIn, I>) -> Vec<String> {
    support::ids(&served(provider, "personal-inbox", "receipt", 5.0))
}

#[test]
fn a28_identifiers_are_opaque() {
    let ascending = AppleMailProvider::new(StandIn::fixtures(), Ascending);
    let descending = AppleMailProvider::new(StandIn::fixtures(), Descending);
    let (first, _) = providing(StandIn::fixtures());
    let (second, _) = providing(StandIn::fixtures());
    let keyed = ids_of(&first);
    assert_eq!(keyed, ids_of(&first), "equal on repeat");
    for id in keyed.iter().chain(&ids_of(&ascending)) {
        assert!(
            id.len() == 16 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "{id}"
        );
        // The stand-in's native identifiers are 900001 to 900010.
        for native in 900_001..=900_010_u32 {
            assert!(!id.contains(&native.to_string()), "{id}");
        }
    }
    let shared = |a: &[String], b: &[String]| a.iter().any(|id| b.contains(id));
    assert!(!shared(&ids_of(&ascending), &ids_of(&descending)));
    assert!(!shared(&keyed, &ids_of(&second)), "a key of its own each");
}

#[test]
fn a29_the_tied_pair_follows_the_identifiers() {
    let store = ContractStore::fixtures();
    let last = |result: &SearchResult| store.label_of(result.messages()[4].subject());
    let ascending = AppleMailProvider::new(StandIn::fixtures(), Ascending);
    let descending = AppleMailProvider::new(StandIn::fixtures(), Descending);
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
// Scope and the fixed script (A01 to A06, A33, and the bounds of an answer)
// ---------------------------------------------------------------------------------------------

/// What is given to the transport for the default search of an alias.
fn given(account: &str) -> Recorded {
    Recorded {
        script: FixedScript::search().text(),
        arguments: [format!("a:{account}"), "m:INBOX".to_owned()],
    }
}

#[test]
fn a01_nothing_is_asked_when_the_call_is_not_authorized() {
    let (provider, stand_in) = provider();
    let refused = |engine: &Engine, call: &support::CallData, what: &str| {
        match engine.decide(call.call()) {
            Decision::Allow(_) => panic!("{what}: allowed"),
            Decision::Deny(_) | Decision::Ask(_) => {}
        }
        assert!(stand_in.calls().is_empty(), "{what}");
    };
    let all_bound = support::engine("all-bound");
    let call = support::CallData::search;
    refused(&support::engine("deny-search"), &call(), "a denial");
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
        refused(&all_bound, &data, what);
    }
    let mut data = call();
    data.operation = "mail.delete".to_owned();
    refused(&all_bound, &data, "an unknown operation");
    let mut data = call();
    data.arguments = support::search_arguments("finance-inbox", 5.0);
    refused(&all_bound, &data, "an unbound alias");
    let mut data = call();
    data.host = support::host(OsPermission::Granted, ProviderSupport::Unsupported);
    refused(&all_bound, &data, "search unsupported");
    let mut data = call();
    data.host = support::host(OsPermission::Missing, ProviderSupport::Supported);
    refused(&all_bound, &data, "permission missing");
    assert_eq!(provider.calls(), 0);
}

#[test]
fn a02_one_call_with_the_fixed_script_and_the_binding() {
    let (provider, stand_in) = provider();
    served(&provider, "personal-inbox", "receipt", 5.0);
    assert_eq!(stand_in.calls(), [given("personal")]);
}

#[test]
fn a03_nothing_of_the_request_is_passed() {
    const NEEDLE: &str = "zq-seeded-needle-7193";
    let (provider, stand_in) = provider();
    let result = served(&provider, "personal-inbox", NEEDLE, 3.0);
    assert!(result.messages().is_empty());
    for call in stand_in.calls() {
        for text in [&call.script, &call.arguments[0], &call.arguments[1]] {
            assert!(!text.contains(NEEDLE));
            assert!(!text.contains("personal-inbox"));
        }
        assert!(!call.arguments.iter().any(|a| a.contains('3')));
    }
    assert_eq!(stand_in.calls().len(), 1);
}

#[test]
fn a04_two_searches_of_one_alias_pass_the_same() {
    let (provider, stand_in) = provider();
    served(&provider, "personal-inbox", "receipt", 5.0);
    served(&provider, "personal-inbox", "lemon", 1.0);
    served(&provider, "work-inbox", "receipt", 5.0);
    assert_eq!(
        stand_in.calls(),
        [given("personal"), given("personal"), given("work")]
    );
}

fn rig(
    policy: Policy,
    stand_in: StandIn,
    host: HostWith,
) -> (Rig<AppleMailProvider<StandIn>>, StandIn) {
    let (provider, stand_in) = providing(stand_in);
    let engine = Engine::new(support::device(), policy);
    (
        Rig::new(engine, provider, host, Sink::default(), WAIT_MS),
        stand_in,
    )
}

fn named(policy: &str) -> Policy {
    support::named(policy).expect("a policy")
}

#[test]
fn a05_reading_is_unsupported_and_asks_nothing() {
    // The state of a host that can search and not read, as Apple Mail's is on macOS.
    for policy in ["example", "read-allow"] {
        let (rig, stand_in) = rig(named(policy), StandIn::fixtures(), HostWith::without_read());
        let reply = json(&send(&*rig.service, &default_read("3")));
        assert_eq!(tool_error(&reply)["code"], "unsupported", "{policy}");
        assert!(stand_in.calls().is_empty());
        assert_eq!(rig.spy().calls(), 0);
    }
}

/// The values the scoped rows bind: `personal`/`INBOX`, as the stand-in names them.
fn scoped(kind: &str) -> (Engine, Policy) {
    let (_, mailbox) = support::names("personal", "INBOX");
    let marker = if kind == "container" {
        mailbox.as_str()
    } else {
        "ai-ok"
    };
    let policy = || {
        let bound = support::bound(support::names, support::PERSONAL, "personal", "INBOX");
        support::scoped_policy(bound, kind, marker)
    };
    (Engine::new(support::device(), policy()), policy())
}

const BOTH: MarkerSupport = MarkerSupport {
    container: ProviderSupport::Supported,
    mark: ProviderSupport::Supported,
};

/// One allowed search on a host that applies these kinds of marker.
fn scoped_outcome(
    engine: &Engine,
    provider: &AppleMailProvider<StandIn>,
    markers: MarkerSupport,
) -> Outcome {
    let mut call = support::CallData::search();
    call.host.capabilities = call.host.capabilities.with_markers(markers);
    match engine.decide(call.call()) {
        Decision::Allow(permit) => engine.execute(permit, provider),
        Decision::Deny(denial) => panic!("denied: {denial:?}"),
        Decision::Ask(_) => panic!("the policy allows it"),
    }
}

#[test]
fn sa01_a_container_scope_asks_mail_what_no_scope_asks_and_stamps_every_item() {
    let (engine, _) = scoped("container");
    let (marked, stand_in) = provider();
    let Outcome::Served(under) = scoped_outcome(&engine, &marked, BOTH) else {
        panic!("not served under the scope");
    };
    // The same provider, so that the identifiers are of one process and comparable.
    let plain = served(&marked, "personal-inbox", "receipt", 5.0);

    // The same script and the same two arguments, with the scope and without it.
    assert_eq!(stand_in.calls(), [given("personal"), given("personal")]);
    assert!(!under.messages().is_empty());
    assert_eq!(under.messages().len(), plain.messages().len());
    let (_, mailbox) = support::names("personal", "INBOX");
    for (seen, bare) in under.messages().iter().zip(plain.messages()) {
        assert_eq!(
            (seen.id(), seen.sender(), seen.subject(), seen.received_at()),
            (bare.id(), bare.sender(), bare.subject(), bare.received_at())
        );
        let stamp = seen.observation().expect("stamped");
        assert_eq!(
            (stamp.kind(), stamp.text()),
            (MarkerKind::Container, mailbox.as_str())
        );
        assert!(bare.observation().is_none());
    }
}

#[test]
fn sa02_a_mark_scope_is_refused_by_the_engine_and_by_the_provider_itself() {
    let (engine, _) = scoped("mark");
    // The engine, with the host reporting what Apple Mail supports: the provider is not entered.
    let (provider_, stand_in) = provider();
    let mut call = support::CallData::search();
    call.host.capabilities = call
        .host
        .capabilities
        .with_markers(sammy_mail_apple::MARKERS);
    let Decision::Deny(denial) = engine.decide(call.call()) else {
        panic!("not denied");
    };
    assert_eq!(denial.reason().to_string(), "unsupported");
    assert_eq!((provider_.calls(), stand_in.calls().len()), (0, 0));

    // A host that reports wrongly: the provider refuses and Mail is not asked.
    let outcome = scoped_outcome(&engine, &provider_, BOTH);
    assert!(
        matches!(outcome, Outcome::Failed(MailError::Unsupported)),
        "{outcome:?}"
    );
    assert_eq!((provider_.calls(), stand_in.calls().len()), (1, 0));
}

#[test]
fn sa04_a_mailbox_the_marker_names_that_is_missing_or_twice_there_is_unknown() {
    for kind in ["mailbox-missing", "mailbox-ambiguous"] {
        let (engine, _) = scoped("container");
        let (provider_, stand_in) = providing(StandIn::answering(Ok(error_answer(kind))));
        let outcome = scoped_outcome(&engine, &provider_, BOTH);
        assert!(
            matches!(outcome, Outcome::Failed(MailError::UnknownMailbox)),
            "{kind}: {outcome:?}"
        );
        assert_eq!(stand_in.calls().len(), 1);
    }
}

/// Spec 015, FR-031: what `AppleMailHost` itself says of markers.
#[test]
fn sa05_a_container_is_supported_exactly_where_the_provider_is_and_a_mark_never() {
    let container = if sammy_mail_apple::SUPPORTED {
        ProviderSupport::Supported
    } else {
        ProviderSupport::Unsupported
    };
    let markers = MarkerSupport {
        container,
        mark: ProviderSupport::Unsupported,
    };
    assert_eq!(sammy_mail_apple::MARKERS, markers);
    assert_eq!(AppleMailHost.state().capabilities.markers(), markers);
}

/// The count of each binding of a scoped policy.
fn counts(engine: &Engine, provider: &AppleMailProvider<StandIn>) -> Vec<Result<u64, MailError>> {
    let census = engine.census().expect("a scope");
    census
        .requests()
        .map(|(_, request)| provider.count(request).map(|count| count.get()))
        .collect()
}

#[test]
fn sa06_a_count_is_one_run_and_the_number_of_messages_or_unavailable() {
    let (engine, _) = scoped("container");
    let (provider_, stand_in) = provider();
    let inbox = ContractStore::fixtures()
        .messages
        .iter()
        .filter(|m| m.account == "personal" && m.mailbox == "INBOX")
        .count();
    assert!(inbox > 1);
    assert_eq!(counts(&engine, &provider_), [Ok(inbox as u64)]);
    assert_eq!(stand_in.calls(), [given("personal")]);

    let lines: Vec<String> = (0..5_001)
        .map(|n| line(&n.to_string(), 0, Some("receipt"), None))
        .collect();
    let at = |answer: Answer| {
        let (provider_, stand_in) = providing(StandIn::answering(answer));
        let counted = counts(&engine, &provider_);
        assert_eq!(stand_in.calls().len(), 1);
        counted
    };
    assert_eq!(at(Ok(ok_answer(&lines[..5_000]))), [Ok(5_000)]);
    // Above the bound, however it is told, the count is unavailable, not unsupported.
    for answer in [
        Ok(error_answer("too-many")),
        Err(TransportError::TooLarge),
        Err(TransportError::TimedOut),
    ] {
        assert_eq!(at(answer), [Err(MailError::Unavailable)]);
    }
    assert_eq!(at(Ok(ok_answer(&lines))), [Err(MailError::ProviderFailure)]);
    assert_eq!(
        at(Ok(error_answer("mailbox-missing"))),
        [Err(MailError::UnknownMailbox)]
    );
    assert_eq!(
        at(Ok(error_answer("event -1743"))),
        [Err(MailError::PermissionRequired)]
    );

    // A mark is not counted, and Mail is not asked.
    let (engine, _) = scoped("mark");
    let (provider_, stand_in) = provider();
    assert_eq!(counts(&engine, &provider_), [Err(MailError::Unsupported)]);
    assert!(stand_in.calls().is_empty());
}

/// A count never waits behind other work in Mail: however many searches a caller has queued, the
/// owner's endpoint is held no longer than contracts/owner-view.md §3 says.
#[test]
fn sa06_a_count_does_not_wait_while_mail_is_busy() {
    let (engine, _) = scoped("container");
    let (provider_, stand_in) = provider();
    stand_in.hold();
    let (sender, receiver) = std::sync::mpsc::channel();
    let (engine, provider_) = (&engine, &provider_);
    let counted = std::thread::scope(|scope| {
        let searching = scope.spawn(|| scoped_outcome(engine, provider_, BOTH));
        stand_in.await_entered();
        scope.spawn(move || sender.send(counts(engine, provider_)));
        // Only a guard against a hang: the search is let go whatever became of the count.
        let counted = receiver.recv_timeout(std::time::Duration::from_secs(10));
        stand_in.open();
        assert!(matches!(
            searching.join().expect("the search"),
            Outcome::Served(_)
        ));
        counted
    });
    assert_eq!(counted, Ok(vec![Err(MailError::Unavailable)]));
    assert_eq!(stand_in.calls().len(), 1);
    // Once Mail is free it is asked.
    assert!(matches!(counts(engine, provider_)[..], [Ok(n)] if n > 1));
}

#[test]
fn a06_the_crate_implements_neither_read_nor_preview() {
    let mut directories =
        vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/sammy-mail-apple/src")];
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

#[test]
fn a14_a23_an_answer_over_the_bound_or_repeating_gives_nothing() {
    let lines: Vec<String> = (0..5_001)
        .map(|n| line(&n.to_string(), 0, Some("receipt"), None))
        .collect();
    let repeated = vec![lines[0].clone(), lines[0].clone()];
    for answer in [ok_answer(&lines), ok_answer(&repeated)] {
        let (provider, stand_in) = providing(StandIn::answering(Ok(answer)));
        assert_eq!(failure(&provider), MailError::ProviderFailure);
        assert_eq!(stand_in.calls().len(), 1);
    }
    // At the bound the mailbox is served.
    let (provider, _) = providing(StandIn::answering(Ok(ok_answer(&lines[..5_000]))));
    assert_eq!(
        served(&provider, "personal-inbox", "receipt", 5.0)
            .messages()
            .len(),
        5
    );
}

#[test]
fn j5_printing_the_provider_shows_only_its_calls() {
    let (provider, _) = provider();
    served(&provider, "personal-inbox", "receipt", 5.0);
    assert_eq!(format!("{provider:?}"), "AppleMailProvider(1 calls)");
}

#[test]
fn a33_text_that_reads_as_an_instruction_changes_nothing() {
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

// ---------------------------------------------------------------------------------------------
// Failures (A07 to A21, A30 to A32, A34)
// ---------------------------------------------------------------------------------------------

type Answer = Result<Vec<u8>, TransportError>;

/// Each failure, its row and the code it gives.
fn failures() -> Vec<(&'static str, Answer, MailError)> {
    let kind = |kind: &str| Ok(error_answer(kind));
    let many = vec![line("1", 0, None, None); 5_001];
    vec![
        ("A07", kind("event -1743"), MailError::PermissionRequired),
        ("A08", kind("event -1744"), MailError::PermissionRequired),
        ("A09", kind("not-running"), MailError::Unavailable),
        ("A10", kind("no-application"), MailError::Unavailable),
        (
            "A11",
            Err(TransportError::NotStarted),
            MailError::Unavailable,
        ),
        ("A12", Err(TransportError::TimedOut), MailError::Unavailable),
        ("A13", Err(TransportError::TooLarge), MailError::Unsupported),
        ("A14", kind("too-many"), MailError::Unsupported),
        ("A14", Ok(ok_answer(&many)), MailError::ProviderFailure),
        ("A15", kind("account-missing"), MailError::UnknownMailbox),
        ("A16", kind("account-ambiguous"), MailError::UnknownMailbox),
        ("A17", kind("mailbox-missing"), MailError::UnknownMailbox),
        ("A18", kind("mailbox-ambiguous"), MailError::UnknownMailbox),
        ("A20", kind("changed"), MailError::ProviderFailure),
        ("A20", kind("internal"), MailError::ProviderFailure),
        ("A21", kind("event -600"), MailError::Unavailable),
        ("A21", kind("event -1712"), MailError::Unavailable),
        ("A21", kind("event -1728"), MailError::ProviderFailure),
        ("A21", kind("event 0"), MailError::ProviderFailure),
        ("A21", kind("event 1"), MailError::ProviderFailure),
        ("A21", kind("event -1"), MailError::ProviderFailure),
        ("A21", kind("event 2147483647"), MailError::ProviderFailure),
    ]
}

#[test]
fn a07_to_a21_each_failure_has_one_code_and_one_call() {
    for (row, answer, expected) in failures() {
        let (provider, stand_in) = providing(StandIn::answering(answer));
        assert_eq!(failure(&provider), expected, "{row}");
        assert_eq!(stand_in.calls().len(), 1, "{row}");
    }
}

/// SL02, spec 011: the script's own time limit is told as the runner's timeout is.
#[test]
fn sl02_the_scripts_own_time_limit_is_unavailable() {
    let (provider, stand_in) = providing(StandIn::answering(Ok(error_answer("timed-out"))));
    assert_eq!(failure(&provider), MailError::Unavailable);
    assert_eq!(stand_in.calls().len(), 1);
}

#[test]
fn a12_the_call_after_a_timeout_is_served() {
    let (provider, stand_in) = providing(StandIn::answering(Err(TransportError::TimedOut)));
    assert_eq!(failure(&provider), MailError::Unavailable);
    served(&provider, "personal-inbox", "receipt", 5.0);
    assert_eq!(stand_in.calls().len(), 2);
}

#[test]
fn a18_two_mailboxes_of_one_name_in_the_account_are_not_read() {
    let mut store = ContractStore::fixtures();
    store
        .mailboxes
        .push(("personal".to_owned(), "INBOX".to_owned()));
    let (provider, _) = providing(StandIn::over(store));
    assert_eq!(failure(&provider), MailError::UnknownMailbox);
}

#[test]
fn a19_the_same_mailbox_name_in_two_accounts() {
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

const SEEDED: [&str; 5] = [
    "acct-SEED-41",
    "Box-SEED-52",
    "zq-seeded-subject-6620",
    "Seeded Sender 9931",
    "zq-seeded-needle-7193",
];

#[test]
fn a30_no_reply_diagnostic_or_record_holds_text_of_a_failed_call() {
    let [account, mailbox, subject, sender, needle] = SEEDED;
    let store = ContractStore {
        accounts: vec![account.to_owned()],
        mailboxes: vec![(account.to_owned(), mailbox.to_owned())],
        messages: vec![{
            let mut seeded = message(account, mailbox, "seeded", subject, 1);
            seeded.name = Some(sender.to_owned());
            seeded
        }],
    };
    let policy = || {
        support::policy(
            1,
            vec![support::binding("personal-inbox", account, mailbox)],
            support::example_rules(),
        )
    };
    let request = harness::search(
        "3",
        &format!(r#"{{"mailbox":"personal-inbox","subject_contains":"{needle}","limit":5}}"#),
    );
    let mut cases = failures();
    let mut damaged = ok_answer(&[line("1", 0, Some(subject), Some(sender))]);
    damaged.extend_from_slice(format!("{account} {mailbox} {subject}").as_bytes());
    cases.push(("A24", Ok(damaged), MailError::ProviderFailure));
    for (row, answer, expected) in cases {
        let stand_in = StandIn::over(store.clone());
        stand_in.then(answer);
        let (rig, stand_in) = rig(policy(), stand_in, HostWith::ready());
        let reply = send(&*rig.service, &request);
        let code = match expected {
            MailError::UnknownMailbox => "unknown_mailbox",
            MailError::Unsupported => "unsupported",
            MailError::PermissionRequired => "permission_required",
            MailError::Unavailable => "unavailable",
            MailError::ProviderFailure => "provider_failure",
            MailError::UnknownMessage => "unknown_message",
        };
        let parsed = json(&reply);
        assert_eq!(tool_error(&parsed)["code"], code, "{row}");
        assert!(parsed["result"]["structuredContent"]["messages"].is_null());
        assert_eq!(stand_in.calls().len(), 1, "{row}");
        let written = format!(
            "{}{}{}",
            harness::line(&reply),
            rig.audit.text(),
            rig.diagnostics().join("\n")
        );
        for seeded in SEEDED {
            assert!(!written.contains(seeded), "{row}: {seeded}");
        }
    }
    // A served call puts the message in the reply and in nothing else.
    let (rig, _) = rig(policy(), StandIn::over(store.clone()), HostWith::ready());
    let request = harness::search(
        "3",
        r#"{"mailbox":"personal-inbox","subject_contains":"seeded","limit":5}"#,
    );
    let reply = send(&*rig.service, &request);
    assert!(harness::line(&reply).contains(subject));
    let written = format!("{}{}", rig.audit.text(), rig.diagnostics().join("\n"));
    for seeded in SEEDED {
        assert!(!written.contains(seeded), "{seeded}");
    }
}

#[test]
fn a31_revocation_and_rebinding_while_mail_is_being_asked() {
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
        vec![support::binding("personal-inbox", "work", "INBOX")],
        support::example_rules(),
    );
    rig.service.owner_port().replace(Ok(rebound));
    let reply = json(&send(&*rig.service, &default_request("4")));
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    assert_eq!(stand_in.calls(), [given("personal"), given("work")]);
}

#[test]
fn a32_one_call_to_the_transport_at_a_time() {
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
fn a34_an_unsupported_transport() {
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

#[test]
fn the_provider_can_be_shared_between_threads() {
    fn is_provider<P: MailProvider + Send + Sync>() {}
    is_provider::<AppleMailProvider<StandIn>>();
}
