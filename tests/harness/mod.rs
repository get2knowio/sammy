//! Shared by the tests of the served path (spec 005): request lines, provider and host
//! doubles, reply readers, forbidden text and processes. **Test only**.

// Each test binary uses a different part of this module.
#![allow(dead_code)]

pub mod clock;
pub mod leaving;
pub mod matrix;
pub mod owner;
pub mod process;
#[cfg(unix)]
pub mod remote;
pub mod schema;
pub mod scope;

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use sammy::audit::{AnyWriter, AuditLog};
use sammy::mcp::{Reply, Server};
use sammy::service::{CallerTag, Host, Service, Setup};
use sammy::{bodies_file, store_file};
use sammy_core::{
    Authorized, Caller, CountRequest, Engine, ForOwner, HostState, ItemCount, MailError,
    MailProvider, MessageBody, MessageId, MessageSummary, OsPermission, ProviderSupport,
    ReadRequest, ReadResult, ReceivedAt, SearchRequest, SearchResult, Sender, VerifiedCaller,
};
use sammy_mail_memory::{MemoryProvider, MemoryStore};
use serde_json::Value;

use crate::support;

/// A line of JSON.
pub fn support_json(line: &str) -> Value {
    crate::support::json(line)
}

/// The marker the earlier specs use.
pub const MARKER: &str = "synthetic-marker-7f3a";

/// The arguments of the default request.
pub const ARGUMENTS: &str =
    r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}"#;

/// The arguments of the default read.
pub const READ_ARGUMENTS: &str = r#"{"mailbox":"personal-inbox","id":"p-receipt-06"}"#;

/// Only a guard against a hang.
pub const PATIENCE: Duration = Duration::from_secs(60);

/// The wait of the tests' services, in milliseconds.
pub const WAIT_MS: u64 = 45_000;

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

/// A read with these arguments.
pub fn read(id: &str, arguments: &str) -> String {
    call(id, "mail.read", arguments)
}

/// Arguments of a read.
pub fn read_of(mailbox: &str, message: &str) -> String {
    format!(
        r#"{{"mailbox":{},"id":{}}}"#,
        Value::from(mailbox),
        Value::from(message)
    )
}

/// The default read `DR` with this `id`.
pub fn default_read(id: &str) -> String {
    read(id, READ_ARGUMENTS)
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

/// Counts calls on its own, apart from the product's counters.
pub struct Spy<P> {
    pub inner: P,
    searches: AtomicU64,
    reads: AtomicU64,
    previews: AtomicU64,
    counts: AtomicU64,
}

impl<P> Spy<P> {
    pub fn new(inner: P) -> Self {
        Self {
            inner,
            searches: AtomicU64::new(0),
            reads: AtomicU64::new(0),
            previews: AtomicU64::new(0),
            counts: AtomicU64::new(0),
        }
    }

    /// Searches and reads.
    pub fn calls(&self) -> u64 {
        self.searches.load(Ordering::SeqCst) + self.reads()
    }

    pub fn reads(&self) -> u64 {
        self.reads.load(Ordering::SeqCst)
    }

    pub fn previews(&self) -> u64 {
        self.previews.load(Ordering::SeqCst)
    }

    /// Counts asked for the owner (spec 015).
    pub fn counts(&self) -> u64 {
        self.counts.load(Ordering::SeqCst)
    }
}

impl<P: MailProvider> MailProvider for Spy<P> {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.searches.fetch_add(1, Ordering::SeqCst);
        self.inner.search(request)
    }

    fn read(&self, request: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.inner.read(request)
    }

    fn preview(&self, request: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.previews.fetch_add(1, Ordering::SeqCst);
        self.inner.preview(request)
    }

    fn count(&self, request: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        self.counts.fetch_add(1, Ordering::SeqCst);
        self.inner.count(request)
    }
}

/// Answers every search the same way.
pub struct Scripted(pub Result<SearchResult, MailError>);

impl MailProvider for Scripted {
    fn search(&self, _request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.0.clone()
    }
}

/// Previews and reads as told; `None` answers with the message of the default read.
pub struct ScriptedRead {
    pub preview: Option<MailError>,
    pub read: Result<ReadResult, MailError>,
}

impl ScriptedRead {
    pub fn failing(error: MailError) -> Self {
        Self {
            preview: None,
            read: Err(error),
        }
    }
}

impl MailProvider for ScriptedRead {
    fn search(&self, _request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        Err(MailError::Unsupported)
    }

    fn read(&self, _request: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.read.clone()
    }

    fn preview(&self, _request: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        match self.preview {
            Some(error) => Err(error),
            None => Ok(summary("p-receipt-06")),
        }
    }
}

/// A synthetic summary with this identifier.
pub fn summary(id: &str) -> MessageSummary {
    MessageSummary::new(
        MessageId::parse(id).expect("an identifier"),
        Sender::new(Some("Scripted".to_owned()), None),
        "Scripted receipt".to_owned(),
        ReceivedAt::parse("2026-11-05T18:30:00Z").expect("a time"),
    )
}

/// A synthetic read result.
pub fn scripted_result(id: &str, body: &str) -> ReadResult {
    ReadResult::new(summary(id), MessageBody::new(body.to_owned()))
}

/// The gate's two flags: a call is inside, and the calls may go on.
#[derive(Default)]
struct GateState {
    entered: bool,
    open: bool,
}

/// Blocks a read, a search or a preview of its provider until the test opens it. Cloning shares it.
#[derive(Clone, Default)]
pub struct Gate(Arc<(Mutex<GateState>, Condvar)>);

impl Gate {
    fn state(&self) -> MutexGuard<'_, GateState> {
        self.0.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn until(&self, what: &str, done: impl Fn(&GateState) -> bool) {
        let (state, timed_out) = self
            .0
            .1
            .wait_timeout_while(self.state(), PATIENCE, |state| !done(state))
            .unwrap_or_else(PoisonError::into_inner);
        drop(state);
        assert!(!timed_out.timed_out(), "the gate: {what}");
    }

    /// Waits until a call is inside the provider.
    pub fn await_entered(&self) {
        self.until("nothing entered", |state| state.entered);
    }

    pub fn open(&self) {
        self.state().open = true;
        self.0.1.notify_all();
    }

    fn pass(&self) {
        self.state().entered = true;
        self.0.1.notify_all();
        self.until("never opened", |state| state.open);
    }
}

/// The in-memory provider behind a gate, for the operation named.
pub struct Gated {
    pub inner: MemoryProvider,
    pub gate: Gate,
    pub reads: bool,
    pub searches: bool,
    pub previews: bool,
}

impl MailProvider for Gated {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        if self.searches {
            self.gate.pass();
        }
        self.inner.search(request)
    }

    fn read(&self, request: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        if self.reads {
            self.gate.pass();
        }
        self.inner.read(request)
    }

    fn preview(&self, request: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        if self.previews {
            self.gate.pass();
        }
        self.inner.preview(request)
    }

    fn count(&self, request: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        self.inner.count(request)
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

    /// The state of a search, with reading supported.
    pub fn new(os: OsPermission, search: ProviderSupport) -> Self {
        let mut host = support::host(os, search);
        host.capabilities = host.capabilities.with_read(ProviderSupport::Supported);
        Self(host)
    }

    pub fn without_read() -> Self {
        Self(support::host(
            OsPermission::Granted,
            ProviderSupport::Supported,
        ))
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
    let store = store_file::load(support::STORE).expect("the fixture store loads");
    bodies_file::load(BODIES, &store).expect("the fixture bodies load")
}

pub const BODIES: &str = include_str!("../../fixtures/mail/bodies.json");

pub fn engine(policy: &str) -> Engine {
    support::engine(policy)
}

/// An in-memory audit writer that can be told to fail. Cloning shares it.
#[derive(Clone, Default)]
pub struct Sink {
    bytes: Arc<Mutex<Vec<u8>>>,
    failing: Arc<AtomicBool>,
}

impl Sink {
    pub fn holding(bytes: &[u8]) -> Self {
        let sink = Self::default();
        sink.bytes().extend_from_slice(bytes);
        sink
    }

    fn bytes(&self) -> MutexGuard<'_, Vec<u8>> {
        self.bytes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether writes were made to fail.
    pub fn failed(&self) -> bool {
        self.failing.load(Ordering::SeqCst)
    }

    pub fn fail(&self) {
        self.failing.store(true, Ordering::SeqCst);
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.bytes().clone()).expect("the log is UTF-8")
    }

    pub fn records(&self) -> Vec<Value> {
        self.text().lines().map(support::json).collect()
    }

    /// The records of one event.
    pub fn of(&self, event: &str) -> Vec<Value> {
        let mut records = self.records();
        records.retain(|record| record["event"] == event);
        records
    }
}

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.failing.load(Ordering::SeqCst) {
            return Err(io::Error::other("told to fail"));
        }
        self.bytes().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A service with the handles a test needs.
pub struct Rig<P: MailProvider> {
    pub service: Arc<Service<Spy<P>, HostWith>>,
    pub clock: Arc<clock::ManualClock>,
    pub audit: Sink,
    diagnostics: Arc<Mutex<Vec<String>>>,
}

impl<P: MailProvider> Rig<P> {
    pub fn new(
        engine: Engine,
        provider: P,
        host: HostWith,
        audit: Sink,
        approval_wait_ms: u64,
    ) -> Self {
        Self::with_clients(engine, provider, host, audit, approval_wait_ms, None)
    }

    /// As [`Rig::new`], with a table of remote clients if one is given (spec 012).
    pub fn with_clients(
        engine: Engine,
        provider: P,
        host: HostWith,
        audit: Sink,
        approval_wait_ms: u64,
        clients: Option<sammy::clients::Clients>,
    ) -> Self {
        let clock = Arc::new(clock::ManualClock::new());
        let diagnostics = Arc::new(Mutex::new(Vec::new()));
        let said = Arc::clone(&diagnostics);
        let service = Service::new(
            engine,
            Spy::new(provider),
            host,
            Setup {
                clock: Arc::clone(&clock) as _,
                audit: AuditLog::new(Box::new(audit.clone()) as AnyWriter),
                approval_wait_ms,
            },
        )
        .reporting(move |line| {
            said.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(line.to_string());
        });
        let service = match clients {
            Some(clients) => service.with_clients(clients),
            None => service,
        };
        Self {
            service: Arc::new(service),
            clock,
            audit,
            diagnostics,
        }
    }

    pub fn diagnostics(&self) -> Vec<String> {
        self.diagnostics
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn spy(&self) -> &Spy<P> {
        self.service.provider()
    }
}

/// Spec 011: `abandoned` and `caller_gone` occur together, and only on a `call` record. Spec
/// 012 adds two other ways to be abandoned: the caller's client was revoked, or (issue #116)
/// its token expired, on a `call` record of a remote caller.
pub fn abandoned_means_caller_gone(audit: &str) {
    for line in audit
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        let abandoned = line["outcome"] == "abandoned";
        let ended_client = line["event"] == "call"
            && (line["reason"] == "client_revoked" || line["reason"] == "credential_expired");
        let suppressed = line["reason"] == "credential_expired" && line["outcome"] == "suppressed";
        assert_eq!(
            abandoned,
            line["reason"] == "caller_gone" || (ended_client && !suppressed),
            "{line}"
        );
        assert!(
            !ended_client
                || line["caller"]
                    .as_str()
                    .is_some_and(|c| c.starts_with("remote-")),
            "{line}"
        );
        assert!(!abandoned || line["event"] == "call", "{line}");
    }
}

/// The invariants of contracts/scenario-matrix.md §12 that hold of every rig whatever its
/// test asserts, checked when it ends: J2, that neither the log nor a diagnostic holds the
/// marker or forbidden text, and J5, that no more bodies were read than were approved or
/// allowed outright. A rig whose log was made to fail has no complete count for J5.
impl<P: MailProvider> Drop for Rig<P> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        abandoned_means_caller_gone(&self.audit.text());
        let mut written = self.audit.text();
        for line in self
            .diagnostics
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
        {
            written.push_str(line);
        }
        assert!(!written.contains(MARKER), "J2: the marker was written");
        for value in forbidden_text() {
            assert!(!written.contains(&value), "J2: forbidden text was written");
        }
        // A rule's identifier is the owner's and may contain an alias, but no value is one.
        for alias in ["personal-inbox", "work-inbox"] {
            let value = format!("\"{alias}\"");
            assert!(!written.contains(&value), "J2: a mailbox alias was written");
        }
        if !self.audit.failed() {
            // A log that a test seeded may hold lines that are no record.
            let allowed = self
                .audit
                .text()
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter(|r| {
                    (r["event"] == "approval_answered" && r["reason"] == "approved")
                        || (r["event"] == "call"
                            && r["tool"] == "mail.read"
                            && r["decision"] == "allow")
                })
                .count();
            let reads = self.service.provider().reads();
            assert!(
                reads <= allowed as u64,
                "J5: {reads} reads for {allowed} permissions"
            );
        }
    }
}

pub fn rig_of<P: MailProvider>(policy: &str, provider: P) -> Rig<P> {
    Rig::new(
        engine(policy),
        provider,
        HostWith::ready(),
        Sink::default(),
        WAIT_MS,
    )
}

/// The rig over the in-memory provider with bodies.
pub fn rig(policy: &str) -> Rig<MemoryProvider> {
    rig_of(policy, MemoryProvider::new(store()))
}

pub type Memory = Service<Spy<MemoryProvider>, HostWith>;

/// A service whose clock and log no test looks at.
fn plain<P: MailProvider>(
    engine: Engine,
    provider: P,
    host: HostWith,
) -> Service<Spy<P>, HostWith> {
    Service::new(
        engine,
        Spy::new(provider),
        host,
        Setup {
            clock: Arc::new(clock::ManualClock::new()),
            audit: AuditLog::new(Box::new(Sink::default()) as AnyWriter),
            approval_wait_ms: WAIT_MS,
        },
    )
}

pub fn service(policy: &str) -> Memory {
    with_host(policy, HostWith::ready())
}

pub fn with_host(policy: &str, host: HostWith) -> Memory {
    plain(engine(policy), MemoryProvider::new(store()), host)
}

pub fn scripted(answer: Result<SearchResult, MailError>) -> Service<Spy<Scripted>, HostWith> {
    plain(engine("example"), Scripted(answer), HostWith::ready())
}

pub fn verified() -> Caller {
    Caller::Verified(VerifiedCaller::local_endpoint())
}

/// The server of the first connection to `service`.
pub fn server<P: MailProvider, H: Host>(service: &Service<P, H>) -> Server<'_, P, H> {
    Server::new(service.caller_port(), CallerTag::new(1))
}

/// One line to a new server over `service`, from a verified local caller.
pub fn send<P: MailProvider, H: Host>(service: &Service<P, H>, line: &str) -> Reply {
    server(service).handle_line(&verified(), line.as_bytes())
}

/// One line from the verified local caller of connection `tag`.
pub fn send_as<P: MailProvider, H: Host>(service: &Service<P, H>, tag: u64, line: &str) -> Reply {
    Server::new(service.caller_port(), CallerTag::new(tag))
        .handle_line(&verified(), line.as_bytes())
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
