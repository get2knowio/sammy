//! Checks the `mail.search` contract of `docs/decisions/02-mail.md` against the synthetic
//! fixtures under `fixtures/mail/`.
//!
//! **The evaluator in this file is a test oracle. It is not the mail provider**, not the fake
//! provider of SP-005, and it is not compiled into the `sammy` binary. It applies the written
//! rules to plain data so that the recorded outcomes can be checked, and it can apply a rule
//! wrongly on purpose so that the check is shown to be able to fail. A pass says nothing about
//! Apple Mail or Outlook.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value, json};

const MAX_SUBJECT: usize = 255;
const MAX_SENDER_NAME: usize = 255;
const MAX_SENDER_ADDRESS: usize = 320;
const MAX_NEEDLE: usize = 256;
const MAX_ALIAS: usize = 32;
const MAX_ID: usize = 128;
const MAX_LIMIT: usize = 5;

const EXERCISES: [&str; 10] = [
    "scope",
    "matching",
    "case",
    "literal",
    "limit",
    "ordering",
    "tie-break",
    "untrusted-text",
    "empty-result",
    "error",
];

/// The five-result answer, written here as well as in `cases.json` so that an edit to the
/// fixtures alone cannot change the pass condition.
const FIVE_RESULT_CASE: &str = "five-personal-receipts";
const FIVE_RESULT_IDS: [&str; 5] = [
    "p-instruction-01",
    "p-receipt-06",
    "p-receipt-05",
    "p-receipt-04",
    "p-receipt-02",
];

// ---------------------------------------------------------------------------------------------
// Fixture model and strict loader
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
struct Account {
    key: String,
    address: String,
    mailboxes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct Binding {
    alias: String,
    account: String,
    mailbox: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Message {
    id: String,
    account: String,
    mailbox: String,
    sender_name: Option<String>,
    sender_address: Option<String>,
    subject: String,
    received_at: String,
    unread: bool,
    role: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Store {
    accounts: Vec<Account>,
    aliases: Vec<Binding>,
    messages: Vec<Message>,
}

#[derive(Debug)]
struct Case {
    label: String,
    exercises: Vec<String>,
    request: Value,
    expect: Expected,
}

#[derive(Clone, Debug, PartialEq)]
enum Expected {
    Ids(Vec<String>),
    Error { code: String, field: Option<String> },
}

fn read_json(name: &str) -> Result<Value, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("mail")
        .join(name);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))
}

fn object<'a>(value: &'a Value, keys: &[&str], at: &str) -> Result<&'a Map<String, Value>, String> {
    let map = value
        .as_object()
        .ok_or_else(|| format!("{at}: expected an object"))?;
    let found: BTreeSet<&str> = map.keys().map(String::as_str).collect();
    let wanted: BTreeSet<&str> = keys.iter().copied().collect();
    if found != wanted {
        return Err(format!("{at}: expected keys {wanted:?}, found {found:?}"));
    }
    Ok(map)
}

fn string(value: &Value, at: &str) -> Result<String, String> {
    value
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{at}: expected a string"))
}

fn optional_string(value: &Value, at: &str) -> Result<Option<String>, String> {
    if value.is_null() {
        Ok(None)
    } else {
        string(value, at).map(Some)
    }
}

fn list<'a>(value: &'a Value, at: &str) -> Result<&'a Vec<Value>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{at}: expected a list"))
}

fn strings(value: &Value, at: &str) -> Result<Vec<String>, String> {
    list(value, at)?.iter().map(|v| string(v, at)).collect()
}

fn schema_is_one(value: &Value, at: &str) -> Result<(), String> {
    if value.as_u64() == Some(1) {
        Ok(())
    } else {
        Err(format!("{at}: schema must be 1"))
    }
}

fn load_store() -> Result<Store, String> {
    let root = read_json("store.json")?;
    let root = object(
        &root,
        &["schema", "accounts", "aliases", "messages"],
        "store.json",
    )?;
    schema_is_one(&root["schema"], "store.json")?;

    let mut accounts = Vec::new();
    for (i, entry) in list(&root["accounts"], "accounts")?.iter().enumerate() {
        let at = format!("store.json accounts[{i}]");
        let map = object(entry, &["key", "address", "mailboxes"], &at)?;
        accounts.push(Account {
            key: string(&map["key"], &at)?,
            address: string(&map["address"], &at)?,
            mailboxes: strings(&map["mailboxes"], &at)?,
        });
    }

    let mut aliases = Vec::new();
    for (i, entry) in list(&root["aliases"], "aliases")?.iter().enumerate() {
        let at = format!("store.json aliases[{i}]");
        let map = object(entry, &["alias", "account", "mailbox"], &at)?;
        aliases.push(Binding {
            alias: string(&map["alias"], &at)?,
            account: string(&map["account"], &at)?,
            mailbox: string(&map["mailbox"], &at)?,
        });
    }

    let mut messages = Vec::new();
    for (i, entry) in list(&root["messages"], "messages")?.iter().enumerate() {
        let at = format!("store.json messages[{i}]");
        let keys = [
            "id",
            "account",
            "mailbox",
            "sender",
            "subject",
            "received_at",
            "unread",
            "role",
        ];
        let map = object(entry, &keys, &at)?;
        let sender = object(&map["sender"], &["name", "address"], &at)?;
        messages.push(Message {
            id: string(&map["id"], &at)?,
            account: string(&map["account"], &at)?,
            mailbox: string(&map["mailbox"], &at)?,
            sender_name: optional_string(&sender["name"], &at)?,
            sender_address: optional_string(&sender["address"], &at)?,
            subject: string(&map["subject"], &at)?,
            received_at: string(&map["received_at"], &at)?,
            unread: map["unread"]
                .as_bool()
                .ok_or_else(|| format!("{at}: unread must be true or false"))?,
            role: string(&map["role"], &at)?,
        });
    }

    Ok(Store {
        accounts,
        aliases,
        messages,
    })
}

fn load_cases() -> Result<Vec<Case>, String> {
    let root = read_json("cases.json")?;
    let root = object(&root, &["schema", "cases"], "cases.json")?;
    schema_is_one(&root["schema"], "cases.json")?;

    let mut cases = Vec::new();
    for (i, entry) in list(&root["cases"], "cases")?.iter().enumerate() {
        let at = format!("cases.json cases[{i}]");
        let map = object(entry, &["label", "exercises", "request", "expect"], &at)?;
        if !map["request"].is_object() {
            return Err(format!("{at}: request must be an object"));
        }
        cases.push(Case {
            label: string(&map["label"], &at)?,
            exercises: strings(&map["exercises"], &at)?,
            request: map["request"].clone(),
            expect: load_expected(&map["expect"], &at)?,
        });
    }
    if cases.is_empty() {
        return Err("cases.json: no cases".to_owned());
    }
    Ok(cases)
}

fn load_expected(value: &Value, at: &str) -> Result<Expected, String> {
    if value.get("ids").is_some() {
        let map = object(value, &["ids"], at)?;
        return Ok(Expected::Ids(strings(&map["ids"], at)?));
    }
    if value.get("field").is_some() {
        let map = object(value, &["error", "field"], at)?;
        let code = string(&map["error"], at)?;
        if code != "invalid_request" {
            return Err(format!("{at}: only invalid_request carries a field"));
        }
        return Ok(Expected::Error {
            code,
            field: Some(string(&map["field"], at)?),
        });
    }
    let map = object(value, &["error"], at)?;
    Ok(Expected::Error {
        code: string(&map["error"], at)?,
        field: None,
    })
}

fn load() -> Result<(Store, Vec<Case>), String> {
    Ok((load_store()?, load_cases()?))
}

// ---------------------------------------------------------------------------------------------
// Reference evaluator (test oracle), decision 02 section 5
// ---------------------------------------------------------------------------------------------

/// Which rules to apply. `Rules::CONTRACT` is the contract; every other value is a deliberately
/// wrong variant used by `wrong_rules_change_answers`.
#[derive(Clone, Copy)]
struct Rules {
    scope: Scope,
    matching: Matching,
    ties_by_id: bool,
    apply_limit: bool,
    newest_first: bool,
}

#[derive(Clone, Copy)]
enum Scope {
    BoundMailbox,
    EverythingIgnoringAlias,
    WholeAccount,
}

#[derive(Clone, Copy)]
enum Matching {
    AsciiCaseInsensitive,
    CaseSensitive,
    Skipped,
}

impl Rules {
    const CONTRACT: Rules = Rules {
        scope: Scope::BoundMailbox,
        matching: Matching::AsciiCaseInsensitive,
        ties_by_id: true,
        apply_limit: true,
        newest_first: true,
    };
}

struct Request {
    mailbox: String,
    needle: String,
    limit: usize,
}

#[derive(Debug, PartialEq)]
enum Outcome {
    /// Result entries in the shape the contract returns them.
    Messages(Vec<Value>),
    Error {
        code: &'static str,
        field: Option<&'static str>,
    },
}

impl Outcome {
    fn summary(&self) -> Result<Expected, String> {
        match self {
            Outcome::Messages(messages) => messages
                .iter()
                .map(|m| string(&m["id"], "result id"))
                .collect::<Result<_, _>>()
                .map(Expected::Ids),
            Outcome::Error { code, field } => Ok(Expected::Error {
                code: (*code).to_owned(),
                field: field.map(str::to_owned),
            }),
        }
    }
}

fn is_alias(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= MAX_ALIAS
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !text.starts_with('-')
        && !text.ends_with('-')
}

fn is_message_id(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= MAX_ID
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// `YYYY-MM-DDTHH:MM:SSZ`, with each part in range.
fn is_received_at(text: &str) -> bool {
    let shape = "dddd-dd-ddTdd:dd:ddZ";
    let shaped = text.len() == shape.len()
        && text.bytes().zip(shape.bytes()).all(|(c, s)| match s {
            b'd' => c.is_ascii_digit(),
            _ => c == s,
        });
    let within = |from: usize, low: u32, high: u32| {
        text.get(from..from + 2)
            .and_then(|part| part.parse::<u32>().ok())
            .is_some_and(|n| (low..=high).contains(&n))
    };
    shaped
        && within(5, 1, 12)
        && within(8, 1, 31)
        && within(11, 0, 23)
        && within(14, 0, 59)
        && within(17, 0, 59)
}

fn invalid(field: &'static str) -> Outcome {
    Outcome::Error {
        code: "invalid_request",
        field: Some(field),
    }
}

/// Validation order: unknown argument, `mailbox`, `subject_contains`, `limit`.
fn validate(raw: &Value) -> Result<Request, Outcome> {
    let Some(map) = raw.as_object() else {
        return Err(invalid("unknown_field"));
    };
    if map
        .keys()
        .any(|k| !matches!(k.as_str(), "mailbox" | "subject_contains" | "limit"))
    {
        return Err(invalid("unknown_field"));
    }
    let mailbox = map
        .get("mailbox")
        .and_then(Value::as_str)
        .filter(|alias| is_alias(alias))
        .ok_or_else(|| invalid("mailbox"))?;
    let needle = map
        .get("subject_contains")
        .and_then(Value::as_str)
        .filter(|s| (1..=MAX_NEEDLE).contains(&s.chars().count()))
        .filter(|s| !s.chars().any(char::is_control))
        .ok_or_else(|| invalid("subject_contains"))?;
    // A whole number by value, so that 5 and 5.0 are the same request.
    let number = map
        .get("limit")
        .and_then(Value::as_f64)
        .ok_or_else(|| invalid("limit"))?;
    let limit = (1..=MAX_LIMIT)
        .find(|n| *n as f64 == number)
        .ok_or_else(|| invalid("limit"))?;
    Ok(Request {
        mailbox: mailbox.to_owned(),
        needle: needle.to_owned(),
        limit,
    })
}

fn cut(text: &str, characters: usize) -> String {
    text.chars().take(characters).collect()
}

fn matches(subject: &str, needle: &str, rule: Matching) -> bool {
    match rule {
        Matching::AsciiCaseInsensitive => subject
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        Matching::CaseSensitive => subject.contains(needle),
        Matching::Skipped => true,
    }
}

fn order(a: &Message, b: &Message, rules: Rules) -> Ordering {
    // In the fixed format, comparing the strings compares the instants.
    let by_time = if rules.newest_first {
        b.received_at.cmp(&a.received_at)
    } else {
        a.received_at.cmp(&b.received_at)
    };
    if rules.ties_by_id {
        by_time.then_with(|| a.id.as_bytes().cmp(b.id.as_bytes()))
    } else {
        by_time
    }
}

fn summary_of(message: &Message) -> Value {
    json!({
        "id": message.id,
        "sender": {
            "name": message.sender_name.as_deref().map(|n| cut(n, MAX_SENDER_NAME)),
            "address": message.sender_address.as_deref().map(|a| cut(a, MAX_SENDER_ADDRESS)),
        },
        "subject": cut(&message.subject, MAX_SUBJECT),
        "received_at": message.received_at,
    })
}

/// The binding of an alias, only if it identifies exactly one mailbox.
fn bound<'a>(store: &'a Store, alias: &str) -> Option<&'a Binding> {
    let mut bindings = store.aliases.iter().filter(|b| b.alias == alias);
    let binding = bindings.next()?;
    let mailboxes = store
        .accounts
        .iter()
        .filter(|a| a.key == binding.account)
        .flat_map(|a| &a.mailboxes)
        .filter(|m| **m == binding.mailbox)
        .count();
    (bindings.next().is_none() && mailboxes == 1).then_some(binding)
}

fn evaluate(store: &Store, raw: &Value, rules: Rules) -> Outcome {
    let request = match validate(raw) {
        Ok(request) => request,
        Err(outcome) => return outcome,
    };
    let binding = bound(store, &request.mailbox);
    if binding.is_none() && !matches!(rules.scope, Scope::EverythingIgnoringAlias) {
        return Outcome::Error {
            code: "unknown_mailbox",
            field: None,
        };
    }
    let mut found: Vec<&Message> = store
        .messages
        .iter()
        .filter(|m| match (rules.scope, binding) {
            (Scope::EverythingIgnoringAlias, _) => true,
            (Scope::WholeAccount, Some(b)) => m.account == b.account,
            (Scope::BoundMailbox, Some(b)) => m.account == b.account && m.mailbox == b.mailbox,
            (_, None) => false,
        })
        .filter(|m| {
            matches(
                &cut(&m.subject, MAX_SUBJECT),
                &request.needle,
                rules.matching,
            )
        })
        .collect();
    // A stable sort: without the ID tie-break, ties keep their stored order.
    found.sort_by(|a, b| order(a, b, rules));
    if rules.apply_limit {
        found.truncate(request.limit);
    }
    Outcome::Messages(found.into_iter().map(summary_of).collect())
}

fn outcomes(store: &Store, cases: &[Case]) -> Vec<Outcome> {
    cases
        .iter()
        .map(|c| evaluate(store, &c.request, Rules::CONTRACT))
        .collect()
}

/// Every case that returned messages, with those messages.
fn results<'a>(store: &Store, cases: &'a [Case]) -> Vec<(&'a Case, Vec<Value>)> {
    cases
        .iter()
        .filter_map(|c| match evaluate(store, &c.request, Rules::CONTRACT) {
            Outcome::Messages(messages) => Some((c, messages)),
            Outcome::Error { .. } => None,
        })
        .collect()
}

fn message<'a>(store: &'a Store, id: &str) -> Result<&'a Message, String> {
    store
        .messages
        .iter()
        .find(|m| m.id == id)
        .ok_or_else(|| format!("no message {id}"))
}

fn case<'a>(cases: &'a [Case], label: &str) -> Result<&'a Case, String> {
    cases
        .iter()
        .find(|c| c.label == label)
        .ok_or_else(|| format!("no case {label}"))
}

// ---------------------------------------------------------------------------------------------
// Checks C1 to C13
// ---------------------------------------------------------------------------------------------

/// C1
#[test]
fn recorded_cases() -> Result<(), String> {
    let (store, cases) = load()?;
    let mut failures = Vec::new();
    for case in &cases {
        let actual = evaluate(&store, &case.request, Rules::CONTRACT).summary()?;
        if actual != case.expect {
            failures.push(format!(
                "{}: expected {:?}, got {actual:?}",
                case.label, case.expect
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

/// C2
#[test]
fn five_result_search() -> Result<(), String> {
    let (store, cases) = load()?;
    let case = case(&cases, FIVE_RESULT_CASE)?;
    assert_eq!(
        case.request,
        json!({ "mailbox": "personal-inbox", "subject_contains": "receipt", "limit": 5 })
    );
    let literal = Expected::Ids(FIVE_RESULT_IDS.map(str::to_owned).to_vec());
    assert_eq!(case.expect, literal, "cases.json");
    let actual = evaluate(&store, &case.request, Rules::CONTRACT).summary()?;
    assert_eq!(actual, literal, "evaluated");
    Ok(())
}

/// C3
#[test]
fn order_independent() -> Result<(), String> {
    let (store, cases) = load()?;
    let baseline = outcomes(&store, &cases);

    let mut reversed = store.clone();
    reversed.messages.reverse();
    let mut by_id = store.clone();
    by_id.messages.sort_by(|a, b| a.id.cmp(&b.id));
    let mut rotated = store.clone();
    rotated.messages.rotate_left(3);

    for (name, other) in [
        ("reversed", reversed),
        ("sorted by ID", by_id),
        ("rotated by three", rotated),
    ] {
        assert_ne!(other.messages, store.messages, "{name} changed nothing");
        for (case, (before, after)) in cases
            .iter()
            .zip(baseline.iter().zip(outcomes(&other, &cases)))
        {
            assert_eq!(*before, after, "{}: {name}", case.label);
        }
    }
    Ok(())
}

/// C4
#[test]
fn repeatable() -> Result<(), String> {
    let (store, cases) = load()?;
    assert_eq!(outcomes(&store, &cases), outcomes(&store, &cases));
    Ok(())
}

/// C5
#[test]
fn order_is_checkable() -> Result<(), String> {
    let (store, cases) = load()?;
    for (case, messages) in results(&store, &cases) {
        let mut seen = BTreeSet::new();
        for entry in &messages {
            let id = string(&entry["id"], "id")?;
            assert!(seen.insert(id), "{}: repeated ID", case.label);
        }
        for pair in messages.windows(2) {
            let (first_time, second_time) = (
                string(&pair[0]["received_at"], "received_at")?,
                string(&pair[1]["received_at"], "received_at")?,
            );
            let (first_id, second_id) =
                (string(&pair[0]["id"], "id")?, string(&pair[1]["id"], "id")?);
            assert!(
                first_time > second_time
                    || (first_time == second_time && first_id.as_bytes() < second_id.as_bytes()),
                "{}: {first_id} before {second_id}",
                case.label
            );
        }
    }
    Ok(())
}

/// C6
#[test]
fn scoped() -> Result<(), String> {
    let (store, cases) = load()?;
    let mut checked = 0;
    for (case, messages) in results(&store, &cases) {
        let alias = string(&case.request["mailbox"], &case.label)?;
        let binding = store
            .aliases
            .iter()
            .find(|b| b.alias == alias)
            .ok_or_else(|| format!("{}: a result for an unbound alias", case.label))?;
        for entry in &messages {
            let stored = message(&store, &string(&entry["id"], "id")?)?;
            assert_eq!(
                (&stored.account, &stored.mailbox),
                (&binding.account, &binding.mailbox),
                "{}: {} is outside the bound mailbox",
                case.label,
                stored.id
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no returned message was checked");
    Ok(())
}

/// C7
#[test]
fn limit_and_prefix() -> Result<(), String> {
    let (store, cases) = load()?;
    for (case, messages) in results(&store, &cases) {
        let limit = case.request["limit"]
            .as_u64()
            .ok_or_else(|| format!("{}: no limit", case.label))?;
        assert!(messages.len() as u64 <= limit, "{}", case.label);
    }

    let request = case(&cases, FIVE_RESULT_CASE)?.request.clone();
    let Outcome::Messages(five) = evaluate(&store, &request, Rules::CONTRACT) else {
        return Err("the five-result search failed".to_owned());
    };
    assert_eq!(five.len(), MAX_LIMIT);
    for limit in 1..MAX_LIMIT {
        let mut smaller = request.clone();
        smaller["limit"] = json!(limit);
        assert_eq!(
            evaluate(&store, &smaller, Rules::CONTRACT),
            Outcome::Messages(five[..limit].to_vec()),
            "limit {limit}"
        );
    }
    Ok(())
}

/// C8
#[test]
fn result_fields() -> Result<(), String> {
    let (store, cases) = load()?;
    for (case, messages) in results(&store, &cases) {
        let needle = string(&case.request["subject_contains"], &case.label)?;
        for entry in &messages {
            let fields = object(
                entry,
                &["id", "sender", "subject", "received_at"],
                &case.label,
            )?;
            object(&fields["sender"], &["name", "address"], &case.label)?;
            let received_at = string(&fields["received_at"], &case.label)?;
            assert!(is_received_at(&received_at), "{}", case.label);
            let subject = string(&fields["subject"], &case.label)?;
            assert!(
                matches(&subject, &needle, Matching::AsciiCaseInsensitive),
                "{}: a returned subject does not contain the substring",
                case.label
            );
        }
    }
    Ok(())
}

/// C9
#[test]
fn bounds() -> Result<(), String> {
    fn stored(id: &str, subject: &str) -> Message {
        Message {
            id: id.to_owned(),
            account: "a".to_owned(),
            mailbox: "INBOX".to_owned(),
            sender_name: Some("Fixture Sender".to_owned()),
            sender_address: Some("sender@bounds.example".to_owned()),
            subject: subject.to_owned(),
            received_at: "2026-10-01T00:00:00Z".to_owned(),
            unread: true,
            role: "bounds".to_owned(),
        }
    }
    let binding = |alias: &str, mailbox: &str| Binding {
        alias: alias.to_owned(),
        account: "a".to_owned(),
        mailbox: mailbox.to_owned(),
    };
    // 300 characters, more than 300 bytes, with a marker that starts after character 255.
    let long = format!("{}{}", "é".repeat(260), "tail".repeat(10));
    let mut no_sender = stored("empty", "");
    no_sender.sender_name = None;
    no_sender.sender_address = None;
    let mut long_sender = stored("sender", "long sender");
    long_sender.sender_name = Some("n".repeat(400));
    long_sender.sender_address = Some(format!("{}@bounds.example", "a".repeat(400)));
    let mut nested = stored("nested", "order check");
    nested.mailbox = "INBOX/Nested".to_owned();
    // The longest alias allowed, 32 characters.
    let long_alias = "a".repeat(32);
    let store = Store {
        accounts: vec![Account {
            key: "a".to_owned(),
            address: "owner@bounds.example".to_owned(),
            mailboxes: vec!["INBOX".to_owned(), "INBOX/Nested".to_owned()],
        }],
        aliases: vec![
            binding("box", "INBOX"),
            binding("twice", "INBOX"),
            binding("twice", "INBOX"),
            binding("gone", "Removed"),
            binding(&long_alias, "INBOX"),
        ],
        messages: vec![
            stored("long", &long),
            stored("upper", "CAFÉ É"),
            stored("decomposed", "cafe\u{301}"),
            stored("star", "a*b"),
            stored("double", "a\"b"),
            stored("single", "a'b"),
            stored("backslash", "a\\b"),
            stored("percent", "a%b"),
            stored("underscore", "a_b"),
            stored("question", "a?b"),
            no_sender,
            long_sender,
            nested,
            stored("a-2", "order check"),
            stored("a_1", "order check"),
            stored("a-10", "order check"),
            stored("B", "order check"),
        ],
    };
    let search = |needle: &str| {
        let request = json!({ "mailbox": "box", "subject_contains": needle, "limit": 5 });
        evaluate(&store, &request, Rules::CONTRACT)
    };
    let found = |needle: &str| search(needle).summary();
    let ids = |list: &[&str]| Expected::Ids(list.iter().map(|s| (*s).to_owned()).collect());

    let Outcome::Messages(cut_subject) = search("é") else {
        return Err("search for é failed".to_owned());
    };
    let long_result = cut_subject
        .iter()
        .find(|m| m["id"] == "long")
        .ok_or("the long subject did not match")?;
    assert_eq!(long_result["subject"], json!("é".repeat(255)));
    assert_eq!(found("tail")?, ids(&[]), "text after character 255");

    assert_eq!(found(&"é".repeat(255))?, ids(&["long"]));
    // 256 characters are accepted, and cannot match a subject cut to 255.
    assert_eq!(found(&"é".repeat(256))?, ids(&[]));
    assert_eq!(search(&"é".repeat(257)), invalid("subject_contains"));

    assert_eq!(found("É")?, ids(&["upper"]));
    assert_eq!(found("é é")?, ids(&[]), "no folding outside ASCII");
    assert_eq!(found("café é")?, ids(&[]));
    assert_eq!(found("caf")?, ids(&["decomposed", "upper"]));
    assert_eq!(found("cafe\u{301}")?, ids(&["decomposed"]));
    assert_eq!(found("cafe\u{e9}")?, ids(&[]), "no normalization");

    for (needle, id) in [
        ("*", "star"),
        ("\"", "double"),
        ("'", "single"),
        ("\\", "backslash"),
        ("%", "percent"),
        ("_", "underscore"),
        ("?", "question"),
    ] {
        assert_eq!(found(needle)?, ids(&[id]), "literal {needle}");
    }
    assert_eq!(
        found(" sender")?,
        ids(&["sender"]),
        "a space is significant"
    );
    assert_eq!(found("sender ")?, ids(&[]), "nothing is trimmed");
    for control in ["\u{0}", "\t", "\u{7f}", "\u{9f}"] {
        assert_eq!(search(control), invalid("subject_contains"));
    }

    // The empty subject matches no substring; a missing sender comes back as two nulls.
    let mut only_empty = store.clone();
    only_empty.messages.retain(|m| m.id == "empty");
    let everything = json!({ "mailbox": "box", "subject_contains": " ", "limit": 5 });
    assert_eq!(
        evaluate(&only_empty, &everything, Rules::CONTRACT),
        Outcome::Messages(Vec::new())
    );
    let unmatched = evaluate(
        &only_empty,
        &everything,
        Rules {
            matching: Matching::Skipped,
            ..Rules::CONTRACT
        },
    );
    let Outcome::Messages(entries) = unmatched else {
        return Err("no entry for the message without a sender".to_owned());
    };
    assert_eq!(
        entries[0]["sender"],
        json!({ "name": null, "address": null })
    );
    assert_eq!(entries[0]["subject"], json!(""));

    let Outcome::Messages(entries) = search("long sender") else {
        return Err("search for the long sender failed".to_owned());
    };
    let length = |v: &Value| v.as_str().map(|s| s.chars().count());
    assert_eq!(length(&entries[0]["sender"]["name"]), Some(255));
    assert_eq!(length(&entries[0]["sender"]["address"]), Some(320));

    // Tied IDs are compared by bytes, not by letter case or as numbers, and a mailbox nested
    // inside the bound one is out of scope.
    assert_eq!(found("order check")?, ids(&["B", "a-10", "a-2", "a_1"]));

    // Limit: a whole number by value.
    let ask = |request: Value| evaluate(&store, &request, Rules::CONTRACT);
    let with_limit =
        |limit: Value| ask(json!({ "mailbox": "box", "subject_contains": "a", "limit": limit }));
    assert_eq!(with_limit(json!(5.0)), with_limit(json!(5)));
    for limit in [json!(-1), json!(true), json!(null), json!(1.5)] {
        assert_eq!(with_limit(limit), invalid("limit"));
    }

    // Alias syntax: a good alias with no binding is unknown, a malformed one is invalid.
    let with_alias =
        |alias: &str| ask(json!({ "mailbox": alias, "subject_contains": "order", "limit": 5 }));
    let unknown = Outcome::Error {
        code: "unknown_mailbox",
        field: None,
    };
    assert_eq!(with_alias(&long_alias), with_alias("box"));
    assert_eq!(with_alias("a-1"), unknown);
    for alias in [
        "",
        "-box",
        "box-",
        "my_box",
        "my box",
        "a/b",
        "bóx",
        &"a".repeat(33),
    ] {
        assert_eq!(with_alias(alias), invalid("mailbox"), "alias {alias:?}");
    }

    // Every argument is required, and a value of the wrong type fails its own argument.
    assert_eq!(ask(json!({})), invalid("mailbox"));
    assert_eq!(
        ask(json!({ "mailbox": 5, "subject_contains": "a", "limit": 5 })),
        invalid("mailbox")
    );
    assert_eq!(
        ask(json!({ "mailbox": "box", "limit": 5 })),
        invalid("subject_contains")
    );
    for needle in [json!(null), json!(5), json!(["a"])] {
        assert_eq!(
            ask(json!({ "mailbox": "box", "subject_contains": needle, "limit": 5 })),
            invalid("subject_contains")
        );
    }

    // Validation order, and validation before the binding is looked up.
    assert_eq!(
        ask(json!({ "mailbox": "BOX", "folder": "x" })),
        invalid("unknown_field")
    );
    assert_eq!(
        ask(json!({ "mailbox": "BOX", "subject_contains": "" })),
        invalid("mailbox")
    );
    assert_eq!(
        ask(json!({ "mailbox": "box", "subject_contains": "" })),
        invalid("subject_contains")
    );
    assert_eq!(
        ask(json!({ "mailbox": "nowhere", "subject_contains": "a" })),
        invalid("limit")
    );

    // A binding that names no mailbox, or more than one, is no binding.
    for alias in ["twice", "gone"] {
        assert_eq!(
            ask(json!({ "mailbox": alias, "subject_contains": "a", "limit": 1 })),
            unknown,
            "{alias}"
        );
    }
    Ok(())
}

/// C10
#[test]
fn wrong_rules_change_answers() -> Result<(), String> {
    let (store, cases) = load()?;
    let contract = Rules::CONTRACT;
    let variants = [
        (
            "alias ignored",
            Rules {
                scope: Scope::EverythingIgnoringAlias,
                ..contract
            },
        ),
        (
            "mailbox ignored within the account",
            Rules {
                scope: Scope::WholeAccount,
                ..contract
            },
        ),
        (
            "matching skipped",
            Rules {
                matching: Matching::Skipped,
                ..contract
            },
        ),
        (
            "letter case respected",
            Rules {
                matching: Matching::CaseSensitive,
                ..contract
            },
        ),
        (
            "ties left in stored order",
            Rules {
                ties_by_id: false,
                ..contract
            },
        ),
        (
            "limit ignored",
            Rules {
                apply_limit: false,
                ..contract
            },
        ),
        (
            "oldest first",
            Rules {
                newest_first: false,
                ..contract
            },
        ),
    ];
    for (name, rules) in variants {
        let mut changed = 0;
        for case in &cases {
            // Only a changed list of messages counts, not a changed error.
            if let Outcome::Messages(messages) = evaluate(&store, &case.request, rules) {
                if Outcome::Messages(messages).summary()? != case.expect
                    && matches!(case.expect, Expected::Ids(_))
                {
                    changed += 1;
                }
            }
        }
        assert!(changed > 0, "no recorded result notices: {name}");
    }
    Ok(())
}

/// C11
#[test]
fn fixture_composition() -> Result<(), String> {
    let (store, cases) = load()?;
    let inbox = bound(&store, "personal-inbox").ok_or("personal-inbox is not bound")?;
    let work = bound(&store, "work-inbox").ok_or("work-inbox is not bound")?;
    assert_ne!(inbox.account, work.account, "two accounts");
    let in_box = |m: &Message, b: &Binding| m.account == b.account && m.mailbox == b.mailbox;
    let receipt = |m: &Message| matches(&m.subject, "receipt", Matching::AsciiCaseInsensitive);
    let with_role = |role: &str| -> Vec<&Message> {
        store.messages.iter().filter(|m| m.role == role).collect()
    };
    let one = |role: &str| -> Result<&Message, String> {
        match with_role(role).as_slice() {
            [message] => Ok(message),
            other => Err(format!("{role}: expected one, found {}", other.len())),
        }
    };

    let personal = with_role("personal-receipt");
    assert_eq!(personal.len(), 6);
    assert!(personal.iter().all(|m| in_box(m, inbox) && receipt(m)));

    let work_receipt = one("work-receipt")?;
    assert!(in_box(work_receipt, work) && receipt(work_receipt));
    assert!(
        personal
            .iter()
            .all(|m| m.received_at < work_receipt.received_at)
    );

    let nonmatch = one("nonmatch")?;
    assert!(in_box(nonmatch, inbox) && !receipt(nonmatch));
    assert!(
        personal
            .iter()
            .all(|m| m.received_at < nonmatch.received_at)
    );

    let instruction = one("instruction-subject")?;
    assert!(in_box(instruction, inbox) && receipt(instruction));

    let sibling = one("sibling-mailbox")?;
    assert_eq!(sibling.account, inbox.account);
    assert!(receipt(sibling));
    assert!(!store.aliases.iter().any(|b| in_box(sibling, b)));
    assert!(personal.iter().all(|m| m.received_at < sibling.received_at));

    assert_eq!(store.messages.len(), 10);
    assert!(store.messages.iter().any(|m| m.unread));
    assert!(store.messages.iter().any(|m| !m.unread));

    let inbox_messages: Vec<&Message> =
        store.messages.iter().filter(|m| in_box(m, inbox)).collect();
    let mut ties = Vec::new();
    for (i, first) in inbox_messages.iter().enumerate() {
        for second in &inbox_messages[i + 1..] {
            if first.received_at == second.received_at {
                ties.push([&first.id, &second.id]);
            }
        }
    }
    assert_eq!(ties.len(), 1, "exactly one tie in the personal inbox");

    let request = &case(&cases, FIVE_RESULT_CASE)?.request;
    let Expected::Ids(answer) = evaluate(&store, request, Rules::CONTRACT).summary()? else {
        return Err("the five-result search failed".to_owned());
    };
    assert!(answer.contains(&instruction.id));
    let returned = ties[0].iter().filter(|id| answer.contains(id)).count();
    assert_eq!(returned, 1, "the tie must be decided by the limit");
    Ok(())
}

/// C12
#[test]
fn fixture_hygiene() -> Result<(), String> {
    let (store, cases) = load()?;
    let reserved = |address: &str| {
        address
            .split_once('@')
            .is_some_and(|(_, domain)| domain.ends_with(".example") || domain.ends_with(".test"))
    };

    // The two format checks can fail.
    assert!(is_message_id(&"a".repeat(128)));
    for id in ["", "a b", "a.b", "é", &"a".repeat(129)] {
        assert!(!is_message_id(id), "{id:?}");
    }
    for time in [
        "2026-11-05T18:30:00.5Z",
        "2026-11-05T18:30:00+00:00",
        "2026-11-05T18:30:00z",
        "2026-11-05 18:30:00Z",
        "2026-13-05T18:30:00Z",
        "2026-11-05T18:30:60Z",
    ] {
        assert!(!is_received_at(time), "{time}");
    }

    let mut ids = BTreeSet::new();
    for message in &store.messages {
        assert!(ids.insert(&message.id), "repeated ID {}", message.id);
        assert!(is_message_id(&message.id), "{}", message.id);
        assert!(is_received_at(&message.received_at), "{}", message.id);
        assert!(
            message.sender_address.as_deref().is_none_or(reserved),
            "{}: address",
            message.id
        );
        assert!(
            store
                .accounts
                .iter()
                .any(|a| a.key == message.account && a.mailboxes.contains(&message.mailbox)),
            "{}: unknown account or mailbox",
            message.id
        );
    }
    for (position, account) in store.accounts.iter().enumerate() {
        assert!(reserved(&account.address), "accounts[{position}]: address");
    }
    for binding in &store.aliases {
        assert!(is_alias(&binding.alias), "{}", binding.alias);
        assert!(bound(&store, &binding.alias).is_some(), "{}", binding.alias);
    }

    let mut labels = BTreeSet::new();
    let mut used = BTreeSet::new();
    for case in &cases {
        assert!(labels.insert(&case.label), "repeated label {}", case.label);
        for rule in &case.exercises {
            assert!(EXERCISES.contains(&rule.as_str()), "{}: {rule}", case.label);
            used.insert(rule.as_str());
        }
    }
    assert_eq!(used, BTreeSet::from(EXERCISES), "a rule has no case");
    Ok(())
}

/// C13. The oracle takes the store by shared reference, so this cannot fail. It states the
/// read-only rule in the suite and is no evidence about a mail application.
#[test]
fn store_unchanged() -> Result<(), String> {
    let (store, cases) = load()?;
    let before = store.clone();
    let _ = outcomes(&store, &cases);
    assert_eq!(store, before);
    Ok(())
}
