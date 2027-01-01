//! **Verification only; not part of the product.** The comparison tool of
//! `specs/007-macos-mail-search/contracts/native-checklist.md` §5, for a person on a prepared
//! Mac whose Mail holds **only** the synthetic messages of `fixtures/mail/store.json`. It has
//! never been run against Mail.
//!
//! ```text
//! apple_mail_native_check cases <personal-account-id> <work-account-id>
//! apple_mail_native_check once <account-id> <mailbox>
//! apple_mail_native_check ids <account-id> <mailbox>
//! apple_mail_native_check scoped <account-id> <mailbox>
//! ```
//!
//! `scoped` is spec 015's (contracts/native-providers.md §3): the search of `once` under an owner
//! scope whose marker is the mailbox itself, and the count the provider gives. Like the other
//! modes it only searches: it sets, moves, flags and deletes nothing.
//!
//! It reaches Mail only through `Engine` and `AppleMailProvider<SystemTransport>`, so every
//! query is one the product would make. It prints fixture labels and codes, never message
//! text, and stops at the first message that is not a fixture message. Off macOS nothing is
//! started and it exits with status 69.

use std::collections::BTreeSet;
use std::io::Write;
use std::process::ExitCode;

use sammy::provider::AppleMailHost;
use sammy::service::Host;
use sammy_core::{
    BindingDraft, Call, Caller, ClaimedMetadata, Decision, DeviceId, Engine, MailError,
    MailProvider, MarkerKind, MessageSummary, Outcome, OwnerScopeDraft, Policy, PolicyDraft,
    RawArguments, RawValue, RuleDraft, VerifiedCaller,
};
use sammy_mail_apple::{AppleMailProvider, ProcessKey, SystemTransport};
use serde_json::Value;

const STORE: &str = include_str!("../fixtures/mail/store.json");
const CASES: &str = include_str!("../fixtures/mail/cases.json");

const USAGE: &str = "usage: apple_mail_native_check cases <personal-id> <work-id> \
                     | once <account-id> <mailbox> | ids <account-id> <mailbox> \
                     | scoped <account-id> <mailbox>";

const EXIT_DIFFERS: u8 = 1;
const EXIT_NOT_FIXTURE: u8 = 2;
const EXIT_USAGE: u8 = 64;
const EXIT_UNSUPPORTED: u8 = 69;

type Provider = AppleMailProvider<SystemTransport, ProcessKey>;

/// Why a run ended early. It holds no message text.
enum Stop {
    NotFixture,
    Output,
    Setup,
}

impl From<std::io::Error> for Stop {
    fn from(_: std::io::Error) -> Self {
        Self::Output
    }
}

fn json(text: &str) -> Result<Value, Stop> {
    serde_json::from_str(text).map_err(|_| Stop::Setup)
}

/// The `all-bound` policy over the bindings: search is allowed on each of them. With a
/// `marker`, the policy has an owner scope of that mailbox.
fn policy(bindings: &[(&str, &str, &str)], marker: Option<&str>) -> Result<Policy, Stop> {
    Policy::new(PolicyDraft {
        revision: 1,
        profile: "local".to_owned(),
        bindings: bindings
            .iter()
            .map(|(alias, account, mailbox)| BindingDraft {
                alias: (*alias).to_owned(),
                account: (*account).to_owned(),
                mailbox: (*mailbox).to_owned(),
            })
            .collect(),
        rules: vec![RuleDraft {
            id: "search-the-bound".to_owned(),
            operation: "mail.search".to_owned(),
            effect: "allow".to_owned(),
            mailboxes: Some(
                bindings
                    .iter()
                    .map(|(alias, _, _)| (*alias).to_owned())
                    .collect(),
            ),
            note: None,
        }],
        remote_rules: Vec::new(),
        owner_scope: marker.map(|marker| OwnerScopeDraft {
            kind: MarkerKind::Container.code().to_owned(),
            marker: marker.to_owned(),
        }),
    })
    .map_err(|_| Stop::Setup)
}

fn arguments(mailbox: &str, needle: &str, limit: u8) -> RawArguments {
    let mut arguments = RawArguments::new();
    arguments.insert("mailbox".to_owned(), RawValue::Text(mailbox.to_owned()));
    arguments.insert(
        "subject_contains".to_owned(),
        RawValue::Text(needle.to_owned()),
    );
    arguments.insert("limit".to_owned(), RawValue::Number(f64::from(limit)));
    arguments
}

/// The request of a recorded case, by JSON type.
fn recorded(request: &Value) -> RawArguments {
    let mut arguments = RawArguments::new();
    for (key, value) in request.as_object().into_iter().flatten() {
        let value = match value {
            Value::String(text) => RawValue::Text(text.clone()),
            Value::Number(number) => number.as_f64().map_or(RawValue::Other, RawValue::Number),
            _ => RawValue::Other,
        };
        arguments.insert(key.clone(), value);
    }
    arguments
}

fn code(error: MailError) -> &'static str {
    match error {
        MailError::UnknownMailbox => "unknown_mailbox",
        MailError::Unsupported => "unsupported",
        MailError::PermissionRequired => "permission_required",
        MailError::Unavailable => "unavailable",
        MailError::ProviderFailure => "provider_failure",
        MailError::UnknownMessage => "unknown_message",
    }
}

/// One search, decided and executed as the service does it. `Err` is what a caller would be
/// told instead of messages.
fn search(
    engine: &Engine,
    provider: &Provider,
    arguments: &RawArguments,
) -> Result<Vec<MessageSummary>, String> {
    let caller = Caller::Verified(VerifiedCaller::local_endpoint());
    let claimed = ClaimedMetadata::none();
    let host = AppleMailHost.state();
    let decision = engine.decide(Call {
        caller: &caller,
        claimed: &claimed,
        operation: "mail.search",
        arguments,
        host: &host,
    });
    match decision {
        Decision::Allow(permit) => match engine.execute(permit, provider) {
            Outcome::Served(result) => Ok(result.messages().to_vec()),
            Outcome::Failed(error) => Err(code(error).to_owned()),
            _ => Err("not served".to_owned()),
        },
        Decision::Deny(denial) => Err(denial.disclosure().to_string()),
        Decision::Ask(_) => Err("asked".to_owned()),
    }
}

/// A fixture's message by its subject as returned. Any other subject ends the run.
fn fixture<'a>(store: &'a Value, message: &MessageSummary) -> Result<&'a Value, Stop> {
    store["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|fixture| fixture["subject"].as_str() == Some(message.subject()))
        .ok_or(Stop::NotFixture)
}

fn labels(store: &Value, messages: &[MessageSummary]) -> Result<Vec<String>, Stop> {
    messages
        .iter()
        .map(|message| {
            fixture(store, message)?["id"]
                .as_str()
                .map(str::to_owned)
                .ok_or(Stop::Setup)
        })
        .collect()
}

fn listed(labels: &[String]) -> String {
    format!("[{}]", labels.join(", "))
}

/// Says, once for each fixture message returned, which header fields equal the fixture's.
fn compare_headers(
    out: &mut impl Write,
    store: &Value,
    messages: &[MessageSummary],
    seen: &mut BTreeSet<String>,
) -> Result<(), Stop> {
    let same = |equal: bool| if equal { "ok" } else { "differs" };
    for message in messages {
        let expected = fixture(store, message)?;
        let label = expected["id"].as_str().ok_or(Stop::Setup)?;
        if !seen.insert(label.to_owned()) {
            continue;
        }
        writeln!(
            out,
            "{label}: sender-name {}, sender-address {}, subject ok, received {}",
            same(message.sender().name() == expected["sender"]["name"].as_str()),
            same(message.sender().address() == expected["sender"]["address"].as_str()),
            same(expected["received_at"].as_str() == Some(message.received_at().as_str())),
        )?;
    }
    Ok(())
}

/// The two tied fixture messages in the order this run's identifiers give them
/// (decision 02 §7). `None` if the pair was not returned.
fn tied(engine: &Engine, provider: &Provider, store: &Value) -> Result<Option<[String; 2]>, Stop> {
    let request = arguments("personal-inbox", "fixture cafe", 5);
    let Ok(messages) = search(engine, provider, &request) else {
        return Ok(None);
    };
    let mut pair: Vec<(String, String)> = messages
        .iter()
        .map(|message| message.id().as_str().to_owned())
        .zip(labels(store, &messages)?)
        .collect();
    pair.sort();
    Ok(match pair.as_slice() {
        [(_, first), (_, second)] => Some([first.clone(), second.clone()]),
        _ => None,
    })
}

/// Every recorded case. Status 0 only if all match.
fn cases(out: &mut impl Write, personal: &str, work: &str) -> Result<u8, Stop> {
    let store = json(STORE)?;
    let cases = json(CASES)?;
    let cases = cases["cases"].as_array().ok_or(Stop::Setup)?;
    let engine = Engine::new(
        DeviceId::parse("native-check").ok_or(Stop::Setup)?,
        policy(
            &[
                ("personal-inbox", personal, "INBOX"),
                ("work-inbox", work, "INBOX"),
            ],
            None,
        )?,
    );
    let provider = AppleMailProvider::new(SystemTransport::new(), ProcessKey::new());
    let tied = tied(&engine, &provider, &store)?;
    let is_tied = |label: &str| label == "p-receipt-02" || label == "p-receipt-03";

    let (mut matching, mut seen) = (0, BTreeSet::new());
    for case in cases {
        let name = case["label"].as_str().ok_or(Stop::Setup)?;
        let expect = &case["expect"];
        let result = search(&engine, &provider, &recorded(&case["request"]));
        let returned = match &result {
            Ok(messages) => listed(&labels(&store, messages)?),
            Err(code) => code.clone(),
        };
        let (expected, matches) = if let Some(ids) = expect["ids"].as_array() {
            let mut ids: Vec<String> = ids
                .iter()
                .filter_map(|id| id.as_str().map(str::to_owned))
                .collect();
            if let Some(tied) = &tied {
                let places: Vec<usize> = (0..ids.len()).filter(|i| is_tied(&ids[*i])).collect();
                for (label, place) in tied.iter().zip(places) {
                    ids[place].clone_from(label);
                }
            }
            let expected = listed(&ids);
            let matches = result.is_ok() && expected == returned;
            (expected, matches)
        } else {
            let error = expect["error"].as_str().ok_or(Stop::Setup)?;
            let expected = match expect["field"].as_str() {
                Some(field) => format!("{error}({field})"),
                None => error.to_owned(),
            };
            // No rule covers an alias that nothing binds, so the core denies it before any
            // provider is asked: that is the recorded `unknown_mailbox` as a caller sees it.
            let matches =
                expected == returned || (error == "unknown_mailbox" && returned == "denied");
            (expected, matches)
        };
        matching += usize::from(matches);
        let verdict = if matches { "match" } else { "differ" };
        writeln!(
            out,
            "case {name}: expected {expected}; returned {returned}; {verdict}"
        )?;
        if let Ok(messages) = &result {
            compare_headers(out, &store, messages, &mut seen)?;
        }
    }
    writeln!(out, "{matching} of {} match", cases.len())?;
    Ok(if matching == cases.len() {
        0
    } else {
        EXIT_DIFFERS
    })
}

/// One or two searches for `receipt` of one account and mailbox.
fn probe(out: &mut impl Write, account: &str, mailbox: &str, twice: bool) -> Result<u8, Stop> {
    let store = json(STORE)?;
    let engine = Engine::new(
        DeviceId::parse("native-check").ok_or(Stop::Setup)?,
        policy(&[("probe", account, mailbox)], None)?,
    );
    let provider = AppleMailProvider::new(SystemTransport::new(), ProcessKey::new());
    let run = || -> Result<Result<Vec<String>, String>, Stop> {
        match search(&engine, &provider, &arguments("probe", "receipt", 5)) {
            Ok(messages) => {
                // Stops on a message that is not a fixture's before anything is said of it.
                labels(&store, &messages)?;
                Ok(Ok(messages
                    .iter()
                    .map(|message| message.id().as_str().to_owned())
                    .collect()))
            }
            Err(code) => Ok(Err(code)),
        }
    };
    let first = run()?;
    let line = match (first, twice) {
        (Ok(ids), false) => format!("returned {} message(s)", ids.len()),
        (Ok(first), true) => match run()? {
            Ok(second) if second == first => "stable within run: yes".to_owned(),
            Ok(_) => "stable within run: no".to_owned(),
            Err(code) => {
                writeln!(out, "{code}")?;
                return Ok(EXIT_DIFFERS);
            }
        },
        (Err(code), _) => {
            writeln!(out, "{code}")?;
            return Ok(EXIT_DIFFERS);
        }
    };
    writeln!(out, "{line}")?;
    Ok(0)
}

/// The search of `once` under a container scope of the mailbox itself, and the count.
fn scoped(out: &mut impl Write, account: &str, mailbox: &str) -> Result<u8, Stop> {
    let store = json(STORE)?;
    let engine = Engine::new(
        DeviceId::parse("native-check").ok_or(Stop::Setup)?,
        policy(&[("probe", account, mailbox)], Some(mailbox))?,
    );
    let provider = AppleMailProvider::new(SystemTransport::new(), ProcessKey::new());
    let (outcome, returned, stamped, status) =
        match search(&engine, &provider, &arguments("probe", "receipt", 5)) {
            Ok(messages) => {
                // Stops on a message that is not a fixture's before anything is said of it.
                labels(&store, &messages)?;
                let all = messages.iter().all(|message| {
                    message.observation().is_some_and(|seen| {
                        seen.kind() == MarkerKind::Container && seen.text() == mailbox
                    })
                });
                let stamped = if all { "yes" } else { "no" };
                ("served".to_owned(), messages.len(), stamped, 0)
            }
            Err(code) => (code, 0, "-", EXIT_DIFFERS),
        };
    let census = engine.census().ok_or(Stop::Setup)?;
    let (_, request) = census.requests().next().ok_or(Stop::Setup)?;
    let count = match provider.count(request) {
        Ok(count) => count.get().to_string(),
        Err(error) => code(error).to_owned(),
    };
    writeln!(
        out,
        "scoped: {outcome}; {returned} message(s); every one stamped: {stamped}; count {count}"
    )?;
    Ok(status)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let mut out = std::io::stdout().lock();
    let ended = match words.as_slice() {
        ["cases", personal, work] => cases(&mut out, personal, work),
        ["once", account, mailbox] => probe(&mut out, account, mailbox, false),
        ["ids", account, mailbox] => probe(&mut out, account, mailbox, true),
        ["scoped", account, mailbox] => scoped(&mut out, account, mailbox),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    ExitCode::from(match ended {
        // Nothing was asked of Mail, whatever the lines above say.
        Ok(_) if !sammy_mail_apple::SUPPORTED => EXIT_UNSUPPORTED,
        Ok(status) => status,
        Err(Stop::NotFixture) => {
            eprintln!("non-fixture message: stopping");
            EXIT_NOT_FIXTURE
        }
        Err(Stop::Output | Stop::Setup) => {
            eprintln!("the check could not run");
            EXIT_DIFFERS
        }
    })
}
