//! Shared by the tests of the served path (spec 005): request lines, provider and host
//! doubles, reply readers, forbidden text and processes. **Test only**.

// Each test binary uses a different part of this module.
#![allow(dead_code)]

pub mod matrix;
pub mod process;
pub mod schema;

use std::sync::atomic::{AtomicU64, Ordering};

use sammy::mcp::{Reply, Server};
use sammy::service::{Host, Service};
use sammy::store_file;
use sammy_core::{
    Authorized, Caller, Engine, HostState, MailError, MailProvider, MessageId, MessageSummary,
    OsPermission, ProviderSupport, ReceivedAt, SearchRequest, SearchResult, Sender, VerifiedCaller,
};
use sammy_mail_memory::{MemoryProvider, MemoryStore};
use serde_json::Value;

use crate::support;

/// The marker the earlier specs use.
pub const MARKER: &str = "synthetic-marker-7f3a";

/// The arguments of the default request.
pub const ARGUMENTS: &str =
    r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}"#;

// ---------------------------------------------------------------------------------------------
// Request lines
// ---------------------------------------------------------------------------------------------

/// The required metadata, with a claimed client if one is given.
pub fn meta(client: Option<(&str, &str)>) -> String {
    let client = client.map_or_else(String::new, |(name, version)| {
        format!(
            r#","io.modelcontextprotocol/clientInfo":{{"name":{},"version":{}}}"#,
            Value::from(name),
            Value::from(version)
        )
    });
    format!(
        r#"{{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{{}}{client}}}"#
    )
}

/// The client the default requests claim to be.
pub fn default_meta() -> String {
    meta(Some(("sammy-test", "0.1.0")))
}

/// A request with no parameter but `_meta`. `id` is raw JSON.
pub fn request(id: &str, method: &str, meta: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":{},"params":{{"_meta":{meta}}}}}"#,
        Value::from(method)
    )
}

pub fn discover(id: &str) -> String {
    request(id, "server/discover", &default_meta())
}

pub fn list(id: &str) -> String {
    request(id, "tools/list", &default_meta())
}

/// A `tools/call`. `arguments` is raw text, so that a repeated key can be written.
pub fn call_with(id: &str, name: &str, arguments: &str, meta: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"_meta":{meta},"name":{},"arguments":{arguments}}}}}"#,
        Value::from(name)
    )
}

pub fn call(id: &str, name: &str, arguments: &str) -> String {
    call_with(id, name, arguments, &default_meta())
}

/// A search with these arguments.
pub fn search(id: &str, arguments: &str) -> String {
    call(id, "mail.search", arguments)
}

/// The default request `D` with this `id`.
pub fn default_request(id: &str) -> String {
    search(id, ARGUMENTS)
}

/// Arguments of a search of `mailbox` with `limit` as raw JSON.
pub fn arguments(mailbox: &str, limit: &str) -> String {
    format!(
        r#"{{"mailbox":{},"subject_contains":"receipt","limit":{limit}}}"#,
        Value::from(mailbox)
    )
}

// ---------------------------------------------------------------------------------------------
// Doubles
// ---------------------------------------------------------------------------------------------

/// Counts calls on its own, apart from the product's counter.
pub struct Spy<P> {
    pub inner: P,
    calls: AtomicU64,
}

impl<P> Spy<P> {
    pub fn new(inner: P) -> Self {
        Self {
            inner,
            calls: AtomicU64::new(0),
        }
    }

    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }
}

impl<P: MailProvider> MailProvider for Spy<P> {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inner.search(request)
    }
}

/// Answers every search the same way.
pub struct Scripted(pub Result<SearchResult, MailError>);

impl MailProvider for Scripted {
    fn search(&self, _request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.0.clone()
    }
}

/// `count` synthetic messages.
pub fn messages(count: usize) -> SearchResult {
    let messages = (0..count)
        .map(|n| {
            MessageSummary::new(
                MessageId::parse(&format!("scripted-{n}")).expect("an identifier"),
                Sender::new(Some("Scripted".to_owned()), None),
                "Scripted receipt".to_owned(),
                ReceivedAt::parse("2026-11-05T18:30:00Z").expect("a time"),
            )
        })
        .collect();
    SearchResult::new(messages)
}

/// A host in a chosen state.
pub struct HostWith(pub HostState);

impl HostWith {
    pub fn ready() -> Self {
        Self::new(OsPermission::Granted, ProviderSupport::Supported)
    }

    pub fn new(os: OsPermission, search: ProviderSupport) -> Self {
        Self(support::host(os, search))
    }
}

impl Host for HostWith {
    fn state(&self) -> HostState {
        self.0
    }
}

// ---------------------------------------------------------------------------------------------
// Services
// ---------------------------------------------------------------------------------------------

pub fn store() -> MemoryStore {
    store_file::load(support::STORE).expect("the fixture store loads")
}

pub fn engine(policy: &str) -> Engine {
    support::engine(policy)
}

pub type Memory = Service<Spy<MemoryProvider>, HostWith>;

pub fn service(policy: &str) -> Memory {
    with_host(policy, HostWith::ready())
}

pub fn with_host(policy: &str, host: HostWith) -> Memory {
    Service::new(engine(policy), Spy::new(MemoryProvider::new(store())), host)
}

pub fn scripted(answer: Result<SearchResult, MailError>) -> Service<Spy<Scripted>, HostWith> {
    Service::new(
        engine("example"),
        Spy::new(Scripted(answer)),
        HostWith::ready(),
    )
}

pub fn verified() -> Caller {
    Caller::Verified(VerifiedCaller::local_endpoint())
}

/// One line to a new server over `service`, from a verified local caller.
pub fn send<P: MailProvider, H: Host>(service: &Service<P, H>, line: &str) -> Reply {
    Server::new(service).handle_line(&verified(), line.as_bytes())
}

// ---------------------------------------------------------------------------------------------
// Replies
// ---------------------------------------------------------------------------------------------

/// The reply line of a request that must be answered.
pub fn line(reply: &Reply) -> &str {
    reply.line.as_deref().expect("a reply was due")
}

pub fn json(reply: &Reply) -> Value {
    support::json(line(reply))
}

pub fn structured(reply: &Value) -> &Value {
    &reply["result"]["structuredContent"]
}

/// The message identifiers of a served result.
pub fn ids(reply: &Value) -> Vec<String> {
    structured(reply)["messages"]
        .as_array()
        .expect("a served result")
        .iter()
        .map(|m| m["id"].as_str().expect("an identifier").to_owned())
        .collect()
}

/// The identifiers recorded for the case the default request is.
pub fn five() -> Vec<String> {
    support::recorded_ids("five-personal-receipts")
}

/// The tool error of a reply, as `{code, field?}`.
pub fn tool_error(reply: &Value) -> Value {
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    structured(reply)["error"].clone()
}

/// The protocol error of a reply: its code and message.
pub fn protocol_error(reply: &Value) -> (i64, String) {
    (
        reply["error"]["code"].as_i64().expect("a protocol error"),
        reply["error"]["message"]
            .as_str()
            .expect("a message")
            .to_owned(),
    )
}

// ---------------------------------------------------------------------------------------------
// What no output may hold
// ---------------------------------------------------------------------------------------------

/// Every identifier, subject, sender name and address of a message outside the personal inbox,
/// both account addresses and every `role`, read from the store.
pub fn forbidden_text() -> Vec<String> {
    let store = support::json(support::STORE);
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let mut forbidden: Vec<String> = Vec::new();
    for account in store["accounts"].as_array().expect("accounts") {
        forbidden.extend(text(&account["address"]));
    }
    let messages = store["messages"].as_array().expect("messages");
    // Text the personal inbox also holds is allowed to appear in a served result.
    let allowed: Vec<&Value> = messages
        .iter()
        .filter(|m| m["account"] == "personal" && m["mailbox"] == "INBOX")
        .collect();
    let allowed_text: Vec<String> = allowed
        .iter()
        .flat_map(|m| {
            [
                text(&m["id"]),
                text(&m["subject"]),
                text(&m["sender"]["name"]),
                text(&m["sender"]["address"]),
            ]
        })
        .flatten()
        .collect();
    for message in messages {
        forbidden.extend(text(&message["role"]));
        if message["account"] == "personal" && message["mailbox"] == "INBOX" {
            continue;
        }
        let own = [
            text(&message["id"]),
            text(&message["subject"]),
            text(&message["sender"]["name"]),
            text(&message["sender"]["address"]),
        ];
        forbidden.extend(
            own.into_iter()
                .flatten()
                .filter(|value| !allowed_text.contains(value)),
        );
    }
    forbidden.sort();
    forbidden.dedup();
    assert!(forbidden.len() > 10, "the forbidden set is too small");
    forbidden
}
