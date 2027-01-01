//! The owner scope (spec 015): its fixtures, the test doubles of
//! `contracts/synthetic-store.md` §5 and the search for hidden strings. **Test only**: none of
//! this is compiled into `sammy`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use sammy::{bodies_file, policy_file, store_file};
use sammy_core::{
    Authorized, CountRequest, Engine, ForOwner, ItemCount, MailError, MailProvider, MarkerKind,
    MessageBody, MessageSummary, OwnerScope, ReadRequest, ReadResult, SearchRequest, SearchResult,
};
use sammy_mail_memory::{MARKERS, MemoryProvider, MemoryStore, StoredMessage};
use serde_json::Value;

use super::{HostWith, Rig, Sink, WAIT_MS};
use crate::support;

pub const STORE: &str = include_str!("../../fixtures/scope/store.json");
pub const BODIES: &str = include_str!("../../fixtures/scope/bodies.json");
pub const CASES: &str = include_str!("../../fixtures/scope/cases.json");
pub const READ_CASES: &str = include_str!("../../fixtures/scope/read-cases.json");

/// What every hidden string of the store contains.
pub const HIDDEN: &str = "QX4-";

/// A policy document of `fixtures/scope/` by its file name.
pub fn document(name: &str) -> &'static str {
    macro_rules! documents {
        ($($name:literal),+) => {
            match name {
                $($name => include_str!(concat!("../../fixtures/scope/", $name)),)+
                other => panic!("no fixture {other}"),
            }
        };
    }
    documents!(
        "policy-mark.json",
        "policy-mark-ask.json",
        "policy-container.json",
        "policy-none.json",
        "policy-mark-next.json",
        "policy-mark-same-revision.json"
    )
}

/// The document without its `owner_scope` member, at the same revision.
pub fn without_scope(document: &str) -> String {
    let mut value = support::json(document);
    let members = value.as_object_mut().expect("an object");
    assert!(members.remove("owner_scope").is_some(), "there was a scope");
    value.to_string()
}

pub fn store() -> MemoryStore {
    let store = store_file::load(STORE).expect("the store loads");
    bodies_file::load(BODIES, &store).expect("the bodies load")
}

/// A host that says the synthetic store's marker support.
pub fn host() -> HostWith {
    let mut host = HostWith::ready();
    host.0.capabilities = host.0.capabilities.with_markers(MARKERS);
    host
}

pub fn engine(document: &str) -> Engine {
    Engine::new(
        support::device(),
        policy_file::load(document).expect("the policy loads"),
    )
}

/// A service over `provider` under the policy of this document.
pub fn rig_with<P: MailProvider>(document: &str, provider: P) -> Rig<P> {
    Rig::new(engine(document), provider, host(), Sink::default(), WAIT_MS)
}

/// A service over the store under the named policy.
pub fn rig(policy: &str) -> Rig<MemoryProvider> {
    rig_with(document(policy), MemoryProvider::new(store()))
}

/// Every byte one test collects that Sammy wrote: MCP replies and lines of the owner's
/// endpoint are pushed; the audit log and the diagnostics are taken from the service.
#[derive(Default)]
pub struct Written(Vec<String>);

impl Written {
    pub fn push(&mut self, text: impl Into<String>) {
        self.0.push(text.into());
    }

    pub fn owner_lines(&mut self, lines: &[Value]) {
        self.0.extend(lines.iter().map(Value::to_string));
    }

    /// Adds the audit log and the diagnostics of the rig.
    pub fn of<P: MailProvider>(&mut self, rig: &Rig<P>) {
        self.push(rig.audit.text());
        self.0.extend(rig.diagnostics());
    }

    /// Fails if any of the strings is in anything collected.
    pub fn holds_none_of(&self, strings: &[&str]) {
        assert!(!self.0.is_empty(), "nothing was collected");
        for text in &self.0 {
            for string in strings {
                assert!(!text.contains(string), "{string} was written: {text}");
            }
        }
    }

    pub fn holds_nothing_hidden(&self) {
        self.holds_none_of(&[HIDDEN]);
    }
}

// ---------------------------------------------------------------------------------------------
// Test doubles
// ---------------------------------------------------------------------------------------------

/// Two stores and a switch: "the owner changed a marker in the mail application between two
/// calls". Nothing in Sammy changes a marker, so this is how a test does.
pub struct Swapping {
    before: MemoryProvider,
    after: MemoryProvider,
    switched: Arc<AtomicBool>,
}

impl Swapping {
    /// `after` is the store the calls after the switch see.
    pub fn new(after: MemoryStore) -> (Self, Arc<AtomicBool>) {
        let switched = Arc::new(AtomicBool::new(false));
        let provider = Self {
            before: MemoryProvider::new(store()),
            after: MemoryProvider::new(after),
            switched: Arc::clone(&switched),
        };
        (provider, switched)
    }

    fn now(&self) -> &MemoryProvider {
        if self.switched.load(Ordering::SeqCst) {
            &self.after
        } else {
            &self.before
        }
    }
}

impl MailProvider for Swapping {
    fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.now().search(given)
    }

    fn read(&self, given: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.now().read(given)
    }

    fn preview(&self, given: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.now().preview(given)
    }

    fn count(&self, given: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        self.now().count(given)
    }
}

/// The scope fixtures' store with every `marks` list of the message with this identifier
/// emptied: the owner removed the marker.
pub fn store_without_marks_on(id: &str) -> MemoryStore {
    let mut document = support::json(STORE);
    let messages = document["messages"].as_array_mut().expect("messages");
    let message = messages
        .iter_mut()
        .find(|message| message["id"] == id)
        .expect("a message of the store");
    message["marks"] = Value::Array(Vec::new());
    let store = store_file::load(&document.to_string()).expect("loads");
    bodies_file::load(BODIES, &store).expect("the bodies load")
}

/// How a [`Faulty`] provider misbehaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Answers as if there were no scope, and stamps nothing.
    Ignores,
    /// Filters correctly and stamps nothing.
    Unstamped,
    /// Filters correctly and stamps another marker.
    WrongMarker,
    /// Filters correctly and stamps the other kind.
    WrongKind,
    /// Stamps all but the first item of an answer.
    OneUnstamped,
    /// Fails when asked under a scope: the markers cannot be read.
    FailsReading,
    /// Returns out-of-scope items stamped with the authorized scope.
    Lies,
}

/// A provider with its own handling of the scope, wrong in one chosen way.
pub struct Faulty {
    store: MemoryStore,
    mode: Mode,
    /// How many searches, reads and previews were asked of it.
    pub asked: Arc<AtomicU64>,
}

impl Faulty {
    pub fn new(mode: Mode) -> Self {
        Self {
            store: store(),
            mode,
            asked: Arc::default(),
        }
    }

    /// Whether the message carries the scope's marker.
    fn in_scope(message: &StoredMessage, scope: &OwnerScope) -> bool {
        match scope.kind() {
            MarkerKind::Container => message.mailbox() == scope.marker().as_str(),
            MarkerKind::Mark => message.marks().iter().any(|m| m == scope.marker().as_str()),
        }
    }

    /// The messages of the bound mailbox this mode considers.
    fn considered<'a>(
        &'a self,
        account: &'a str,
        mailbox: &'a str,
        scope: Option<&'a OwnerScope>,
    ) -> impl Iterator<Item = &'a StoredMessage> {
        let ignores = matches!(self.mode, Mode::Ignores | Mode::Lies);
        self.store
            .messages()
            .iter()
            .filter(move |m| m.account() == account && m.mailbox() == mailbox)
            .filter(move |m| ignores || scope.is_none_or(|scope| Self::in_scope(m, scope)))
    }

    /// The summary of the item at this place of an answer, stamped as the mode stamps.
    fn stamped(
        &self,
        message: &StoredMessage,
        place: usize,
        scope: Option<&OwnerScope>,
    ) -> MessageSummary {
        let summary = message.summary().clone();
        let Some(scope) = scope else {
            return summary;
        };
        let (kind, marker) = (scope.kind(), scope.marker().as_str().to_owned());
        let other_kind = match kind {
            MarkerKind::Container => MarkerKind::Mark,
            MarkerKind::Mark => MarkerKind::Container,
        };
        match self.mode {
            Mode::Ignores | Mode::Unstamped => summary,
            Mode::OneUnstamped if place == 0 => summary,
            Mode::WrongMarker => summary.observed(kind, format!("{marker}-another")),
            Mode::WrongKind => summary.observed(other_kind, marker),
            Mode::OneUnstamped | Mode::FailsReading | Mode::Lies => summary.observed(kind, marker),
        }
    }

    fn fails(&self, scope: Option<&OwnerScope>) -> Result<(), MailError> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        if self.mode == Mode::FailsReading && scope.is_some() {
            return Err(MailError::ProviderFailure);
        }
        Ok(())
    }

    fn found<'a>(
        &'a self,
        binding: &'a sammy_core::Binding,
        id: &sammy_core::MessageId,
        scope: Option<&'a OwnerScope>,
    ) -> Result<&'a StoredMessage, MailError> {
        self.considered(binding.account(), binding.mailbox(), scope)
            .find(|m| m.summary().id() == id)
            .ok_or(MailError::UnknownMessage)
    }
}

impl MailProvider for Faulty {
    fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        let (binding, scope, request) = (given.binding(), given.scope(), given.request());
        self.fails(scope)?;
        let needle = request.subject_contains().as_str().to_ascii_lowercase();
        let mut found: Vec<&StoredMessage> = self
            .considered(binding.account(), binding.mailbox(), scope)
            .filter(|m| m.summary().subject().to_ascii_lowercase().contains(&needle))
            .collect();
        found.sort_by(|a, b| {
            let at = |m: &StoredMessage| m.summary().received_at().as_str().to_owned();
            at(b).cmp(&at(a))
        });
        let limit = usize::from(request.limit().get());
        Ok(SearchResult::new(
            (found.into_iter().take(limit).enumerate())
                .map(|(place, m)| self.stamped(m, place, scope))
                .collect(),
        ))
    }

    fn read(&self, given: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.fails(given.scope())?;
        let message = self.found(given.binding(), given.request().id(), given.scope())?;
        let id = message.summary().id().as_str();
        let bodies = support::json(BODIES);
        let body = bodies["bodies"]
            .as_array()
            .and_then(|bodies| bodies.iter().find(|body| body["id"] == id))
            .and_then(|body| body["body"].as_str())
            .expect("every message has a body")
            .to_owned();
        Ok(ReadResult::new(
            self.stamped(message, 0, given.scope()),
            MessageBody::new(body),
        ))
    }

    fn preview(&self, given: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.fails(given.scope())?;
        let message = self.found(given.binding(), given.request().id(), given.scope())?;
        Ok(self.stamped(message, 0, given.scope()))
    }

    /// It never counts: contracts/synthetic-store.md §5, for row SV04.
    fn count(&self, _: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        Err(MailError::ProviderFailure)
    }
}

/// Keeps, for every item a provider returned, whether it reported a marker.
pub struct Watching<P> {
    inner: P,
    pub stamped: Arc<AtomicU64>,
    pub returned: Arc<AtomicU64>,
}

impl<P> Watching<P> {
    pub fn new(inner: P) -> Self {
        Self {
            inner,
            stamped: Arc::default(),
            returned: Arc::default(),
        }
    }

    fn saw(&self, message: &MessageSummary) {
        self.returned.fetch_add(1, Ordering::SeqCst);
        if message.observation().is_some() {
            self.stamped.fetch_add(1, Ordering::SeqCst);
        }
    }
}

impl<P: MailProvider> MailProvider for Watching<P> {
    fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        let result = self.inner.search(given)?;
        result.messages().iter().for_each(|m| self.saw(m));
        Ok(result)
    }

    fn read(&self, given: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        let result = self.inner.read(given)?;
        self.saw(result.message());
        Ok(result)
    }

    fn preview(&self, given: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        let summary = self.inner.preview(given)?;
        self.saw(&summary);
        Ok(summary)
    }

    fn count(&self, given: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        self.inner.count(given)
    }
}
