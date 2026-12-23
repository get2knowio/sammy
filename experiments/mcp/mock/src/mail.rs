//! A **mock** of `mail.search` over the synthetic fixtures of decision 02.
//!
//! This is not a mail provider and not the fake provider of SP-005. It reads no mail
//! application, account, network or file: the fixture store is compiled in. It exists so that
//! the protocol can be tried with realistic shapes, and it changes nothing.

use serde_json::{Map, Value, json};

use crate::grant::Grant;
use crate::schema::TOOL_NAME;

const STORE_JSON: &str = include_str!("../../../../fixtures/mail/store.json");

const MAX_ALIAS: usize = 32;
const MAX_NEEDLE: usize = 256;
const MAX_LIMIT: u8 = 5;
const MAX_SUBJECT: usize = 255;
const MAX_SENDER_NAME: usize = 255;
const MAX_SENDER_ADDRESS: usize = 320;

/// The field named by an `invalid_request` outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Mailbox,
    SubjectContains,
    Limit,
    UnknownArgument,
}

impl Field {
    fn name(self) -> &'static str {
        match self {
            Self::Mailbox => "mailbox",
            Self::SubjectContains => "subject_contains",
            Self::Limit => "limit",
            Self::UnknownArgument => "unknown_field",
        }
    }
}

/// What one `tools/call` resolved to.
#[derive(Debug, PartialEq)]
pub enum CallOutcome {
    UnknownTool,
    InvalidRequest(Field),
    Denied,
    UnknownMailbox,
    /// The `{"messages": [...]}` result.
    Served(Value),
}

impl CallOutcome {
    /// The outcome class, the only thing about a call that a diagnostic line may say.
    pub fn name(&self) -> &'static str {
        match self {
            Self::UnknownTool => "unknown_tool",
            Self::InvalidRequest(_) => "invalid_request",
            Self::Denied => "denied",
            Self::UnknownMailbox => "unknown_mailbox",
            Self::Served(_) => "served",
        }
    }

    /// The structured content of a tool result. `None` for a call that gets a protocol error
    /// instead of a tool result.
    pub fn structured_content(self) -> Option<Value> {
        let error = |code: &str| Some(json!({ "error": { "code": code } }));
        match self {
            Self::UnknownTool => None,
            Self::InvalidRequest(field) => {
                Some(json!({ "error": { "code": "invalid_request", "field": field.name() } }))
            }
            Self::Denied => error("denied"),
            Self::UnknownMailbox => error("unknown_mailbox"),
            Self::Served(result) => Some(result),
        }
    }
}

struct Account {
    key: String,
    mailboxes: Vec<String>,
}

struct Binding {
    alias: String,
    account: String,
    mailbox: String,
}

struct Message {
    id: String,
    account: String,
    mailbox: String,
    sender_name: Option<String>,
    sender_address: Option<String>,
    subject: String,
    received_at: String,
}

/// The compiled-in fixture store.
pub struct Store {
    accounts: Vec<Account>,
    aliases: Vec<Binding>,
    messages: Vec<Message>,
}

struct Request<'a> {
    mailbox: &'a str,
    needle: &'a str,
    limit: u8,
}

// Loading is strict: every object has exactly the expected keys and types. `None` means the
// compiled-in file is not the fixture format, and the mock does not serve.

fn object<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Map<String, Value>> {
    let map = value.as_object()?;
    (map.len() == keys.len() && keys.iter().all(|key| map.contains_key(*key))).then_some(map)
}

fn list<T>(value: &Value, item: impl Fn(&Value) -> Option<T>) -> Option<Vec<T>> {
    value.as_array()?.iter().map(item).collect()
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn optional_text(value: &Value) -> Option<Option<String>> {
    match value {
        Value::Null => Some(None),
        other => text(other).map(Some),
    }
}

fn account(value: &Value) -> Option<Account> {
    let map = object(value, &["key", "address", "mailboxes"])?;
    text(&map["address"])?;
    Some(Account {
        key: text(&map["key"])?,
        mailboxes: list(&map["mailboxes"], text)?,
    })
}

fn binding(value: &Value) -> Option<Binding> {
    let map = object(value, &["alias", "account", "mailbox"])?;
    Some(Binding {
        alias: text(&map["alias"])?,
        account: text(&map["account"])?,
        mailbox: text(&map["mailbox"])?,
    })
}

fn message(value: &Value) -> Option<Message> {
    let map = object(
        value,
        &[
            "id",
            "account",
            "mailbox",
            "sender",
            "subject",
            "received_at",
            "unread",
            "role",
        ],
    )?;
    let sender = object(&map["sender"], &["name", "address"])?;
    map["unread"].as_bool()?;
    text(&map["role"])?;
    Some(Message {
        id: text(&map["id"])?,
        account: text(&map["account"])?,
        mailbox: text(&map["mailbox"])?,
        sender_name: optional_text(&sender["name"])?,
        sender_address: optional_text(&sender["address"])?,
        subject: text(&map["subject"])?,
        received_at: text(&map["received_at"])?,
    })
}

impl Store {
    pub fn load() -> Option<Self> {
        Self::parse(STORE_JSON)
    }

    fn parse(source: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(source).ok()?;
        let map = object(&value, &["schema", "accounts", "aliases", "messages"])?;
        (map["schema"] == 1).then_some(())?;
        Some(Self {
            accounts: list(&map["accounts"], account)?,
            aliases: list(&map["aliases"], binding)?,
            messages: list(&map["messages"], message)?,
        })
    }

    /// The binding of an alias, only if it identifies exactly one mailbox.
    fn bound(&self, alias: &str) -> Option<&Binding> {
        let mut bindings = self.aliases.iter().filter(|b| b.alias == alias);
        let binding = bindings.next()?;
        let mailboxes = self
            .accounts
            .iter()
            .filter(|a| a.key == binding.account)
            .flat_map(|a| &a.mailboxes)
            .filter(|m| **m == binding.mailbox)
            .count();
        (bindings.next().is_none() && mailboxes == 1).then_some(binding)
    }
}

#[cfg(test)]
thread_local! {
    /// The spy: how often this test thread entered the provider.
    static PROVIDER_ENTRIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The one way into the mock provider.
fn provider(store: &Store, request: &Request<'_>) -> CallOutcome {
    #[cfg(test)]
    PROVIDER_ENTRIES.with(|entries| entries.set(entries.get() + 1));

    let Some(binding) = store.bound(request.mailbox) else {
        return CallOutcome::UnknownMailbox;
    };
    let needle = request.needle.to_ascii_lowercase();
    let mut found: Vec<&Message> = store
        .messages
        .iter()
        .filter(|m| m.account == binding.account && m.mailbox == binding.mailbox)
        .filter(|m| {
            cut(&m.subject, MAX_SUBJECT)
                .to_ascii_lowercase()
                .contains(&needle)
        })
        .collect();
    // Newest first, then ID. In the fixed format, comparing the strings compares the instants.
    found.sort_by(|a, b| {
        b.received_at
            .cmp(&a.received_at)
            .then_with(|| a.id.as_bytes().cmp(b.id.as_bytes()))
    });
    found.truncate(usize::from(request.limit));
    CallOutcome::Served(json!({
        "messages": found.into_iter().map(summary).collect::<Vec<_>>()
    }))
}

fn cut(text: &str, characters: usize) -> String {
    text.chars().take(characters).collect()
}

fn summary(message: &Message) -> Value {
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

fn is_alias(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= MAX_ALIAS
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !text.starts_with('-')
        && !text.ends_with('-')
}

/// Decision 02's order: unknown argument, `mailbox`, `subject_contains`, `limit`.
fn validate(arguments: &Map<String, Value>) -> Result<Request<'_>, Field> {
    if arguments
        .keys()
        .any(|k| !matches!(k.as_str(), "mailbox" | "subject_contains" | "limit"))
    {
        return Err(Field::UnknownArgument);
    }
    let mailbox = arguments
        .get("mailbox")
        .and_then(Value::as_str)
        .filter(|alias| is_alias(alias))
        .ok_or(Field::Mailbox)?;
    let needle = arguments
        .get("subject_contains")
        .and_then(Value::as_str)
        .filter(|s| (1..=MAX_NEEDLE).contains(&s.chars().count()))
        .filter(|s| !s.chars().any(char::is_control))
        .ok_or(Field::SubjectContains)?;
    // A whole number judged by value, so that 5 and 5.0 are the same request.
    let number = arguments
        .get("limit")
        .and_then(Value::as_f64)
        .ok_or(Field::Limit)?;
    let limit = (1..=MAX_LIMIT)
        .find(|n| f64::from(*n) == number)
        .ok_or(Field::Limit)?;
    Ok(Request {
        mailbox,
        needle,
        limit,
    })
}

/// Decides one `tools/call`. The first check that applies is the outcome: is the tool granted,
/// are the arguments valid, is the mailbox within the grant, and only then the provider.
pub fn evaluate(
    store: &Store,
    grant: Grant,
    name: &str,
    arguments: &Map<String, Value>,
) -> CallOutcome {
    if name != TOOL_NAME || !grant.lists_search() {
        return CallOutcome::UnknownTool;
    }
    let request = match validate(arguments) {
        Ok(request) => request,
        Err(field) => return CallOutcome::InvalidRequest(field),
    };
    // Before the alias is looked up, so that `denied` does not say whether it is bound.
    if !grant.allows(request.mailbox) {
        return CallOutcome::Denied;
    }
    provider(store, &request)
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::{CallOutcome, Field, PROVIDER_ENTRIES, Store, evaluate};
    use crate::grant::Grant;

    fn search(mailbox: &str, limit: Value) -> Map<String, Value> {
        let value = json!({ "mailbox": mailbox, "subject_contains": "receipt", "limit": limit });
        value.as_object().cloned().unwrap_or_default()
    }

    /// The outcome of one call and how often it entered the provider.
    fn run(grant: Grant, name: &str, arguments: &Map<String, Value>) -> (CallOutcome, usize) {
        let store = Store::load().unwrap_or_else(|| panic!("the fixture store does not load"));
        PROVIDER_ENTRIES.with(|entries| entries.set(0));
        let outcome = evaluate(&store, grant, name, arguments);
        (outcome, PROVIDER_ENTRIES.with(std::cell::Cell::get))
    }

    #[test]
    fn refused_calls_never_enter_the_provider() {
        let valid = search("personal-inbox", json!(5));
        for (grant, name) in [
            (Grant::None, "mail.search"),
            (Grant::Personal, "mail.send"),
            (Grant::All, "MAIL.SEARCH"),
        ] {
            assert_eq!(run(grant, name, &valid), (CallOutcome::UnknownTool, 0));
        }
        // An ungranted tool is refused before its arguments are looked at.
        assert_eq!(
            run(Grant::None, "mail.search", &Map::new()),
            (CallOutcome::UnknownTool, 0)
        );
        for limit in [json!(0), json!(6), json!("5"), json!(2.5), json!(null)] {
            assert_eq!(
                run(
                    Grant::Personal,
                    "mail.search",
                    &search("personal-inbox", limit)
                ),
                (CallOutcome::InvalidRequest(Field::Limit), 0)
            );
        }
        // Validation comes before the grant's mailboxes.
        assert_eq!(
            run(
                Grant::Personal,
                "mail.search",
                &search("work-inbox", json!(6))
            ),
            (CallOutcome::InvalidRequest(Field::Limit), 0)
        );
        for alias in ["work-inbox", "finance-inbox"] {
            assert_eq!(
                run(Grant::Personal, "mail.search", &search(alias, json!(5))),
                (CallOutcome::Denied, 0),
                "{alias}"
            );
        }
    }

    #[test]
    fn allowed_calls_enter_the_provider_once() {
        let (outcome, entries) = run(
            Grant::All,
            "mail.search",
            &search("finance-inbox", json!(5)),
        );
        assert_eq!((outcome, entries), (CallOutcome::UnknownMailbox, 1));
        for limit in [json!(5), json!(5.0)] {
            let (outcome, entries) = run(
                Grant::Personal,
                "mail.search",
                &search("personal-inbox", limit),
            );
            assert_eq!(entries, 1);
            let served = outcome.structured_content().unwrap_or_default();
            assert_eq!(served["messages"].as_array().map(Vec::len), Some(5));
        }
    }

    #[test]
    fn the_store_loads_strictly() {
        let source = super::STORE_JSON;
        assert!(Store::parse(source).is_some());
        let extra_key = source.replacen("\"schema\": 1,", "\"schema\": 1, \"note\": 1,", 1);
        assert_ne!(extra_key, source);
        assert!(Store::parse(&extra_key).is_none());
        let wrong_schema = source.replacen("\"schema\": 1", "\"schema\": 2", 1);
        assert!(Store::parse(&wrong_schema).is_none());
    }
}
