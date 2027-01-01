//! Test doubles and policies shared by the policy tests. **Test only**: nothing here is
//! shipped, and the fixture provider is not the fake provider of SP-005.
//!
//! The fixture provider is written from decision 02 and `fixtures/mail/README.md`. It shares no
//! code with `tests/mail_contract.rs` or the prototype under `experiments/mcp/`.

// Each test binary uses a different part of this module.
#![allow(dead_code)]

pub mod conformance;
pub mod scenarios;

use std::cell::Cell;

use sammy_core::{
    Authorized, BindingDraft, Call, Caller, ClaimedMetadata, DeviceId, Engine, HostState,
    MailError, MailProvider, MessageId, MessageSummary, OsPermission, OwnerScopeDraft, Policy,
    PolicyDraft, ProviderCapabilities, ProviderSupport, RawArguments, RawValue, ReceivedAt,
    RuleDraft, SearchRequest, SearchResult, Sender, VerifiedCaller,
};
use serde_json::Value;

pub const STORE: &str = include_str!("../../fixtures/mail/store.json");
pub const CASES: &str = include_str!("../../fixtures/mail/cases.json");

pub const PERSONAL: &str = "personal-inbox";
pub const WORK: &str = "work-inbox";

pub fn json(text: &str) -> Value {
    serde_json::from_str(text).expect("a committed fixture is JSON")
}

/// The IDs recorded for one case of `cases.json`, read at test time.
pub fn recorded_ids(label: &str) -> Vec<String> {
    let cases = json(CASES);
    cases["cases"]
        .as_array()
        .and_then(|cases| cases.iter().find(|case| case["label"] == label))
        .and_then(|case| case["expect"]["ids"].as_array())
        .expect("the case records IDs")
        .iter()
        .map(|id| id.as_str().expect("an ID is text").to_owned())
        .collect()
}

pub fn ids(result: &SearchResult) -> Vec<String> {
    result
        .messages()
        .iter()
        .map(|message| message.id().as_str().to_owned())
        .collect()
}

/// Counts calls and returns nothing.
#[derive(Default)]
pub struct Spy {
    calls: Cell<usize>,
}

impl Spy {
    pub fn calls(&self) -> usize {
        self.calls.get()
    }
}

impl MailProvider for Spy {
    fn search(&self, _request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.calls.set(self.calls.get() + 1);
        Ok(SearchResult::new(Vec::new()))
    }
}

/// Counts calls and answers from `fixtures/mail/store.json`, searching the mailbox the engine
/// authorized.
pub struct FixtureProvider {
    store: Value,
    calls: Cell<usize>,
}

impl FixtureProvider {
    pub fn new() -> Self {
        Self {
            store: json(STORE),
            calls: Cell::new(0),
        }
    }

    pub fn calls(&self) -> usize {
        self.calls.get()
    }

    fn has_mailbox(&self, account: &str, mailbox: &str) -> bool {
        self.store["accounts"].as_array().is_some_and(|accounts| {
            accounts.iter().any(|a| {
                a["key"] == account
                    && a["mailboxes"]
                        .as_array()
                        .is_some_and(|m| m.iter().any(|m| m == mailbox))
            })
        })
    }
}

fn text(value: &Value) -> String {
    value.as_str().expect("fixture text").to_owned()
}

fn summary(message: &Value) -> MessageSummary {
    let sender = &message["sender"];
    MessageSummary::new(
        MessageId::parse(&text(&message["id"])).expect("a fixture ID"),
        Sender::new(
            sender["name"].as_str().map(str::to_owned),
            sender["address"].as_str().map(str::to_owned),
        ),
        text(&message["subject"]),
        ReceivedAt::parse(&text(&message["received_at"])).expect("a fixture time"),
    )
}

impl MailProvider for FixtureProvider {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.calls.set(self.calls.get() + 1);
        let (account, mailbox) = (request.binding().account(), request.binding().mailbox());
        if !self.has_mailbox(account, mailbox) {
            return Err(MailError::UnknownMailbox);
        }
        let request = request.request();
        // Decision 02: only the ASCII letters are compared without regard to case, and the
        // subject is matched as it is returned.
        let needle = request.subject_contains().as_str().to_ascii_lowercase();
        let mut found: Vec<MessageSummary> = self.store["messages"]
            .as_array()
            .expect("the store has messages")
            .iter()
            .filter(|m| m["account"] == account && m["mailbox"] == mailbox)
            .map(summary)
            .filter(|m| m.subject().to_ascii_lowercase().contains(&needle))
            .collect();
        // Newest first, then ID ascending. In the fixed format, text order is time order.
        found.sort_by(|a, b| {
            b.received_at()
                .as_str()
                .cmp(a.received_at().as_str())
                .then_with(|| a.id().as_str().cmp(b.id().as_str()))
        });
        found.truncate(usize::from(request.limit().get()));
        Ok(SearchResult::new(found))
    }
}

// ---------------------------------------------------------------------------------------------
// Policies (decision-matrix.md §4)
// ---------------------------------------------------------------------------------------------

pub fn rule(id: &str, operation: &str, effect: &str, scope: &[&str]) -> RuleDraft {
    RuleDraft {
        id: id.to_owned(),
        operation: operation.to_owned(),
        effect: effect.to_owned(),
        mailboxes: (!scope.is_empty()).then(|| scope.iter().map(|a| (*a).to_owned()).collect()),
        note: None,
    }
}

pub fn binding(alias: &str, account: &str, mailbox: &str) -> BindingDraft {
    BindingDraft {
        alias: alias.to_owned(),
        account: account.to_owned(),
        mailbox: mailbox.to_owned(),
    }
}

/// How a store's account and mailbox names become the values a policy binds (spec 008, P00).
pub type Bind = fn(&str, &str) -> (String, String);

/// The names themselves.
pub fn names(account: &str, mailbox: &str) -> (String, String) {
    (account.to_owned(), mailbox.to_owned())
}

/// A binding of the values `bind` gives for a store's names.
pub fn bound(bind: Bind, alias: &str, account: &str, mailbox: &str) -> BindingDraft {
    let (account, mailbox) = bind(account, mailbox);
    binding(alias, &account, &mailbox)
}

pub fn policy(revision: u64, bindings: Vec<BindingDraft>, rules: Vec<RuleDraft>) -> Policy {
    Policy::new(PolicyDraft {
        revision,
        profile: "local".to_owned(),
        bindings,
        rules,
        remote_rules: Vec::new(),
        owner_scope: None,
    })
    .expect("a test policy is valid")
}

/// The example's rules over this one binding, under an owner scope (spec 015).
pub fn scoped_policy(bound: BindingDraft, kind: &str, marker: &str) -> Policy {
    Policy::new(PolicyDraft {
        revision: 1,
        profile: "local".to_owned(),
        bindings: vec![bound],
        rules: example_rules(),
        remote_rules: Vec::new(),
        owner_scope: Some(OwnerScopeDraft {
            kind: kind.to_owned(),
            marker: marker.to_owned(),
        }),
    })
    .expect("a test policy is valid")
}

pub fn example_rules() -> Vec<RuleDraft> {
    vec![
        rule("search-personal-inbox", "mail.search", "allow", &[PERSONAL]),
        rule("read-asks-each-time", "mail.read", "ask", &[]),
        rule("never-send", "mail.send", "deny", &[]),
    ]
}

pub const EXAMPLE: &str = include_str!("../../fixtures/policy/example-owner-policy.json");

/// The example owner policy, loaded from the committed file.
pub fn example() -> Policy {
    sammy::policy_file::load(EXAMPLE).expect("the example is valid")
}

/// The policies of the decision matrix. `(none)` is a locked engine, not a policy.
pub const POLICIES: [&str; 10] = [
    "example",
    "work-bound",
    "conflict",
    "conflict-reversed",
    "ask-work",
    "ask-over-allow",
    "deny-search",
    "empty",
    "ghost",
    "(none)",
];

pub fn named(name: &str) -> Option<Policy> {
    named_with(name, names)
}

/// The named policy with its bindings' values mapped by `bind`.
pub fn named_with(name: &str, bind: Bind) -> Option<Policy> {
    let personal = || bound(bind, PERSONAL, "personal", "INBOX");
    let both = || vec![personal(), bound(bind, WORK, "work", "INBOX")];
    let allow_personal = || rule("allow-personal", "mail.search", "allow", &[PERSONAL]);
    let deny_personal = || rule("deny-personal", "mail.search", "deny", &[PERSONAL]);
    let ask_work = || rule("ask-work", "mail.search", "ask", &[WORK]);
    Some(match name {
        // The committed file binds the names themselves; mapped values are bound by the same
        // binding and rules.
        "example" if bind("personal", "INBOX") == names("personal", "INBOX") => example(),
        "example" => policy(1, vec![personal()], example_rules()),
        "work-bound" => policy(1, both(), example_rules()),
        "conflict" => policy(1, vec![personal()], vec![allow_personal(), deny_personal()]),
        "conflict-reversed" => policy(1, vec![personal()], vec![deny_personal(), allow_personal()]),
        "ask-work" => policy(1, both(), vec![allow_personal(), ask_work()]),
        "ask-over-allow" => policy(
            1,
            both(),
            vec![
                rule("allow-both", "mail.search", "allow", &[PERSONAL, WORK]),
                ask_work(),
            ],
        ),
        "deny-search" => policy(
            1,
            vec![personal()],
            vec![
                allow_personal(),
                rule("deny-all-search", "mail.search", "deny", &[]),
            ],
        ),
        "empty" => policy(1, vec![], vec![]),
        "ghost" => policy(
            1,
            vec![bound(bind, "ghost-inbox", "personal", "Missing")],
            vec![rule(
                "allow-ghost",
                "mail.search",
                "allow",
                &["ghost-inbox"],
            )],
        ),
        "all-bound" => policy(
            1,
            both(),
            vec![rule(
                "allow-both",
                "mail.search",
                "allow",
                &[PERSONAL, WORK],
            )],
        ),
        // The policies of spec 006 (scenario-matrix.md §1). A read rule names no mailboxes:
        // it covers every alias the policy binds.
        "read-allow" => policy(
            1,
            vec![personal()],
            vec![
                allow_personal(),
                rule("allow-read", "mail.read", "allow", &[]),
            ],
        ),
        "read-both" => policy(
            1,
            both(),
            vec![
                rule("allow-both", "mail.search", "allow", &[PERSONAL, WORK]),
                rule("allow-read", "mail.read", "allow", &[]),
            ],
        ),
        "no-read" => policy(1, vec![personal()], vec![allow_personal()]),
        "example-r2" => policy(
            2,
            vec![personal()],
            example_rules()
                .into_iter()
                .filter(|rule| rule.operation != "mail.read")
                .collect(),
        ),
        // The example at the next revision: it still asks.
        "read-asks-r2" => policy(2, vec![personal()], example_rules()),
        "(none)" => return None,
        other => panic!("no policy named {other}"),
    })
}

pub fn device() -> DeviceId {
    DeviceId::parse("test-device").expect("a valid identifier")
}

/// An engine with the named policy in force.
pub fn engine(name: &str) -> Engine {
    engine_with(name, names)
}

/// An engine with the named policy in force, its bindings' values mapped by `bind`.
pub fn engine_with(name: &str, bind: Bind) -> Engine {
    match named_with(name, bind) {
        Some(policy) => Engine::new(device(), policy),
        None => Engine::locked(device()),
    }
}

// ---------------------------------------------------------------------------------------------
// Calls
// ---------------------------------------------------------------------------------------------

/// Everything a `Call` borrows. The default is a search of the personal inbox for `receipt`
/// with limit 5 by a verified local caller on a device that permits and supports it.
pub struct CallData {
    pub caller: Caller,
    pub claimed: ClaimedMetadata,
    pub operation: String,
    pub arguments: RawArguments,
    pub host: HostState,
}

pub fn arguments(entries: &[(&str, RawValue)]) -> RawArguments {
    let mut arguments = RawArguments::new();
    for (key, value) in entries {
        arguments.insert((*key).to_owned(), value.clone());
    }
    arguments
}

pub fn search_arguments(mailbox: &str, limit: f64) -> RawArguments {
    arguments(&[
        ("mailbox", RawValue::Text(mailbox.to_owned())),
        ("subject_contains", RawValue::Text("receipt".to_owned())),
        ("limit", RawValue::Number(limit)),
    ])
}

pub fn host(os: OsPermission, search: ProviderSupport) -> HostState {
    HostState {
        os_permission: os,
        capabilities: ProviderCapabilities::new(search),
    }
}

/// A device that permits, searches and reads.
pub fn read_host() -> HostState {
    let mut host = host(OsPermission::Granted, ProviderSupport::Supported);
    host.capabilities = host.capabilities.with_read(ProviderSupport::Supported);
    host
}

pub fn read_arguments(mailbox: &str, id: &str) -> RawArguments {
    arguments(&[
        ("mailbox", RawValue::Text(mailbox.to_owned())),
        ("id", RawValue::Text(id.to_owned())),
    ])
}

pub fn verified() -> Caller {
    Caller::Verified(VerifiedCaller::local_endpoint())
}

impl CallData {
    pub fn search() -> Self {
        Self {
            caller: verified(),
            claimed: ClaimedMetadata::none(),
            operation: "mail.search".to_owned(),
            arguments: search_arguments(PERSONAL, 5.0),
            host: host(OsPermission::Granted, ProviderSupport::Supported),
        }
    }

    pub fn call(&self) -> Call<'_> {
        Call {
            caller: &self.caller,
            claimed: &self.claimed,
            operation: &self.operation,
            arguments: &self.arguments,
            host: &self.host,
        }
    }
}
