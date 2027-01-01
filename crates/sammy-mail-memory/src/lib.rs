//! Sammy's deterministic in-memory mail provider, over synthetic data.
//!
//! It is the fake provider of the local interface: it holds a [`MemoryStore`] built from
//! typed values, answers `mail.search` as decision 02 defines it and `mail.read` for one
//! message of the authorized mailbox, and looks up a waiting read's four fields for the owner. It reads no file and no
//! text format, opens nothing, holds no policy and decides nothing. It can be reached only
//! through `Engine::execute`, which alone builds the [`Authorized`] value that
//! [`MailProvider::search`] takes, after an allow decision.
//!
//! A search is made in five steps, in this order:
//!
//! 1. **Mailbox.** Take the account and mailbox from the authorized binding. A pair the store
//!    does not have is [`MailError::UnknownMailbox`]; the alias text is not consulted.
//! 2. **Owner scope.** Under one (spec 015), keep only that pair's messages that carry the
//!    marker, and stamp each with what the store holds. [`MARKERS`] says which kinds of marker
//!    the store applies. The store has no function that changes a mark.
//! 3. **Filter.** Keep those whose subject contains the given text, comparing ASCII letters
//!    without regard to case.
//! 4. **Order.** Newest first, then identifier ascending by bytes.
//! 5. **Limit.** Keep the first `limit`.
//!
//! Filtering comes before ordering and limiting: a provider that cut to the newest `limit`
//! messages first and filtered afterwards would return too few, or the wrong ones.
//!
//! Message identifiers are the store's own (the fixture labels). How a native provider mints
//! identifiers is issue #17.
//!
//! ```
//! use sammy_core::{
//!     BindingDraft, Call, Caller, ClaimedMetadata, Decision, DeviceId, Engine, HostState,
//!     MessageId, MessageSummary, OsPermission, Outcome, Policy, PolicyDraft,
//!     ProviderCapabilities, ProviderSupport, RawArguments, RawValue, ReceivedAt, RuleDraft,
//!     Sender, VerifiedCaller,
//! };
//! use sammy_mail_memory::{MemoryProvider, MemoryStore, StoredMessage};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let message = MessageSummary::new(
//!     MessageId::parse("m-1").ok_or("id")?,
//!     Sender::new(None, Some("shop@shop.example".to_owned())),
//!     "Your receipt".to_owned(),
//!     ReceivedAt::parse("2026-11-05T18:30:00Z").ok_or("time")?,
//! );
//! let store = MemoryStore::new(
//!     vec![("me".to_owned(), "INBOX".to_owned())],
//!     vec![StoredMessage::new("me".to_owned(), "INBOX".to_owned(), message)],
//! )?;
//! let provider = MemoryProvider::new(store);
//!
//! let policy = Policy::new(PolicyDraft {
//!     revision: 1,
//!     profile: "local".to_owned(),
//!     bindings: vec![BindingDraft {
//!         alias: "inbox".to_owned(),
//!         account: "me".to_owned(),
//!         mailbox: "INBOX".to_owned(),
//!     }],
//!     rules: vec![RuleDraft {
//!         id: "search".to_owned(),
//!         operation: "mail.search".to_owned(),
//!         effect: "allow".to_owned(),
//!         mailboxes: Some(vec!["inbox".to_owned()]),
//!         note: None,
//!     }],
//!     remote_rules: Vec::new(),
//!     owner_scope: None,
//! })?;
//! let engine = Engine::new(DeviceId::parse("device").ok_or("device")?, policy);
//!
//! let mut arguments = RawArguments::new();
//! arguments.insert("mailbox".to_owned(), RawValue::Text("inbox".to_owned()));
//! arguments.insert("subject_contains".to_owned(), RawValue::Text("RECEIPT".to_owned()));
//! arguments.insert("limit".to_owned(), RawValue::Number(5.0));
//!
//! let decision = engine.decide(Call {
//!     caller: &Caller::Verified(VerifiedCaller::local_endpoint()),
//!     claimed: &ClaimedMetadata::none(),
//!     operation: "mail.search",
//!     arguments: &arguments,
//!     host: &HostState {
//!         os_permission: OsPermission::Granted,
//!         capabilities: ProviderCapabilities::new(ProviderSupport::Supported),
//!     },
//! });
//! let Decision::Allow(permit) = decision else {
//!     return Err("expected an allow".into());
//! };
//! let Outcome::Served(result) = engine.execute(permit, &provider) else {
//!     return Err("expected a result".into());
//! };
//! assert_eq!(result.messages().len(), 1);
//! assert_eq!(provider.calls(), 1);
//! # Ok(())
//! # }
//! ```

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use sammy_core::{
    Authorized, Binding, CountRequest, ForOwner, ItemCount, MailError, MailProvider, MarkerKind,
    MarkerSupport, MessageBody, MessageId, MessageSummary, OwnerScope, ProviderSupport,
    ReadRequest, ReadResult, SearchRequest, SearchResult,
};

/// One message as the store holds it: where it lies, and the four fields a search may return.
/// It has no read state. A body, if the store has one for it, is held by the [`MemoryStore`].
#[derive(Clone, PartialEq, Eq)]
pub struct StoredMessage {
    account: String,
    mailbox: String,
    summary: MessageSummary,
    marks: Vec<String>,
}

impl StoredMessage {
    /// A message of the mailbox `mailbox` of the account `account`.
    #[must_use]
    pub fn new(account: String, mailbox: String, summary: MessageSummary) -> Self {
        Self {
            account,
            mailbox,
            summary,
            marks: Vec::new(),
        }
    }

    /// The same, carrying these marks. A mark is what the owner attaches to a message to say
    /// it is for AI under a `mark` owner scope. Nothing changes a mark after this.
    #[must_use]
    pub fn marked(self, marks: Vec<String>) -> Self {
        Self { marks, ..self }
    }

    /// The marks the message carries.
    pub fn marks(&self) -> &[String] {
        &self.marks
    }

    /// What the message is seen to carry of the scope's marker: its mark of that text, or the
    /// mailbox it is stored in. `None` if it is out of scope.
    fn seen(&self, scope: &OwnerScope) -> Option<String> {
        let marker = scope.marker().as_str();
        match scope.kind() {
            MarkerKind::Container => (self.mailbox == marker).then(|| self.mailbox.clone()),
            MarkerKind::Mark => self.marks.iter().find(|mark| *mark == marker).cloned(),
        }
    }

    /// The summary to return under the scope, stamped with what the store holds; `None` if the
    /// message is out of scope. With no scope every message is returned, unstamped.
    fn under(&self, scope: Option<&OwnerScope>) -> Option<MessageSummary> {
        match scope {
            None => Some(self.summary.clone()),
            Some(scope) => {
                (self.seen(scope)).map(|seen| self.summary.clone().observed(scope.kind(), seen))
            }
        }
    }

    /// The account key.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The mailbox name.
    pub fn mailbox(&self) -> &str {
        &self.mailbox
    }

    /// The four fields.
    pub fn summary(&self) -> &MessageSummary {
        &self.summary
    }
}

impl fmt::Debug for StoredMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StoredMessage(<redacted>)")
    }
}

/// Which kinds of owner-scope marker the synthetic store applies: both.
pub const MARKERS: MarkerSupport = MarkerSupport {
    container: ProviderSupport::Supported,
    mark: ProviderSupport::Supported,
};

/// A container scope is where items are kept, and a binding names one mailbox. A provider
/// handed a container other than its binding's mailbox has nothing it may search; a loaded
/// policy cannot ask this.
fn container_is_the_binding(
    binding: &Binding,
    scope: Option<&OwnerScope>,
) -> Result<(), MailError> {
    match scope {
        Some(scope)
            if scope.kind() == MarkerKind::Container
                && scope.marker().as_str() != binding.mailbox() =>
        {
            Err(MailError::UnknownMailbox)
        }
        _ => Ok(()),
    }
}

/// A synthetic mail store: the mailboxes that exist, and their messages.
#[derive(Clone, PartialEq, Eq)]
pub struct MemoryStore {
    mailboxes: Vec<(String, String)>,
    messages: Vec<StoredMessage>,
    /// By message identifier. A message with no entry has an empty body.
    bodies: HashMap<String, String>,
}

impl MemoryStore {
    /// `mailboxes` are (account, mailbox) pairs. Refuses a repeated pair, a message in a pair
    /// that is not listed, and two messages with one identifier.
    pub fn new(
        mailboxes: Vec<(String, String)>,
        messages: Vec<StoredMessage>,
    ) -> Result<Self, StoreError> {
        let mut pairs = HashSet::new();
        for (index, (account, mailbox)) in mailboxes.iter().enumerate() {
            if !pairs.insert((account.as_str(), mailbox.as_str())) {
                return Err(StoreError::RepeatedMailbox { index });
            }
        }
        let mut ids = HashSet::new();
        for (index, message) in messages.iter().enumerate() {
            if !pairs.contains(&(message.account(), message.mailbox())) {
                return Err(StoreError::MessageOutsideMailboxes { index });
            }
            if !ids.insert(message.summary.id().as_str()) {
                return Err(StoreError::RepeatedMessageId { index });
            }
        }
        Ok(Self {
            mailboxes,
            messages,
            bodies: HashMap::new(),
        })
    }

    /// Attaches bodies, replacing any the store had. Refuses a body for a message the store
    /// lacks, and two for one message.
    pub fn with_bodies(self, bodies: Vec<(MessageId, String)>) -> Result<Self, StoreError> {
        let ids: HashSet<&str> = self
            .messages
            .iter()
            .map(|message| message.summary.id().as_str())
            .collect();
        let mut attached = HashMap::new();
        for (index, (id, body)) in bodies.into_iter().enumerate() {
            if !ids.contains(id.as_str()) {
                return Err(StoreError::BodyWithoutMessage { index });
            }
            if attached.insert(id.as_str().to_owned(), body).is_some() {
                return Err(StoreError::RepeatedBody { index });
            }
        }
        Ok(Self {
            bodies: attached,
            ..self
        })
    }

    /// Whether any bodies were attached.
    pub fn has_bodies(&self) -> bool {
        !self.bodies.is_empty()
    }

    fn has_mailbox(&self, account: &str, mailbox: &str) -> bool {
        self.mailboxes
            .iter()
            .any(|(a, m)| a == account && m == mailbox)
    }

    /// The message with this identifier among those of the bound pair that are in scope, and
    /// no other, stamped. The scope is applied before the identifier is looked at, so a
    /// message out of scope is answered as one that does not exist.
    fn within(
        &self,
        binding: &Binding,
        scope: Option<&OwnerScope>,
        id: &MessageId,
    ) -> Result<MessageSummary, MailError> {
        let (account, mailbox) = (binding.account(), binding.mailbox());
        if !self.has_mailbox(account, mailbox) {
            return Err(MailError::UnknownMailbox);
        }
        container_is_the_binding(binding, scope)?;
        self.messages
            .iter()
            .filter(|message| message.account == account && message.mailbox == mailbox)
            .filter_map(|message| message.under(scope))
            .find(|summary| summary.id() == id)
            .ok_or(MailError::UnknownMessage)
    }

    /// The (account, mailbox) pairs.
    pub fn mailboxes(&self) -> &[(String, String)] {
        &self.mailboxes
    }

    /// The messages, in the order given.
    pub fn messages(&self) -> &[StoredMessage] {
        &self.messages
    }
}

impl fmt::Debug for MemoryStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "MemoryStore({} mailboxes, {} messages)",
            self.mailboxes.len(),
            self.messages.len()
        )
    }
}

/// Why a store was refused, and the index of the offending entry. Holds no text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreError {
    /// The (account, mailbox) pair at this index of `mailboxes` repeats an earlier one.
    RepeatedMailbox {
        /// Index into `mailboxes`.
        index: usize,
    },
    /// The message at this index lies in a pair that is not listed.
    MessageOutsideMailboxes {
        /// Index into `messages`.
        index: usize,
    },
    /// The message at this index has the identifier of an earlier one.
    RepeatedMessageId {
        /// Index into `messages`.
        index: usize,
    },
    /// The body at this index is for a message the store lacks.
    BodyWithoutMessage {
        /// Index into the bodies.
        index: usize,
    },
    /// The body at this index is for the message of an earlier one.
    RepeatedBody {
        /// Index into the bodies.
        index: usize,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RepeatedMailbox { index } => write!(f, "repeated mailbox at {index}"),
            Self::MessageOutsideMailboxes { index } => {
                write!(f, "message outside the mailboxes at {index}")
            }
            Self::RepeatedMessageId { index } => write!(f, "repeated message id at {index}"),
            Self::BodyWithoutMessage { index } => write!(f, "body without a message at {index}"),
            Self::RepeatedBody { index } => write!(f, "repeated body at {index}"),
        }
    }
}

impl Error for StoreError {}

/// The fake mail provider. Deterministic; changes nothing; counts its calls.
///
/// It can be shared between threads:
///
/// ```
/// fn shared<T: Send + Sync>() {}
/// shared::<sammy_mail_memory::MemoryProvider>();
/// ```
pub struct MemoryProvider {
    store: MemoryStore,
    searches: AtomicU64,
    reads: AtomicU64,
    previews: AtomicU64,
    counts: AtomicU64,
}

impl MemoryProvider {
    /// A provider over `store`.
    #[must_use]
    pub fn new(store: MemoryStore) -> Self {
        Self {
            store,
            searches: AtomicU64::new(0),
            reads: AtomicU64::new(0),
            previews: AtomicU64::new(0),
            counts: AtomicU64::new(0),
        }
    }

    /// How many times `search` or `read` has been entered. A preview is not counted here.
    pub fn calls(&self) -> u64 {
        self.searches.load(Ordering::SeqCst) + self.reads()
    }

    /// How many times `read` has been entered.
    pub fn reads(&self) -> u64 {
        self.reads.load(Ordering::SeqCst)
    }

    /// How many times `preview` has been entered.
    pub fn previews(&self) -> u64 {
        self.previews.load(Ordering::SeqCst)
    }

    /// How many times `count` has been entered.
    pub fn counts(&self) -> u64 {
        self.counts.load(Ordering::SeqCst)
    }

    /// The store, which nothing the provider does changes.
    pub fn store(&self) -> &MemoryStore {
        &self.store
    }
}

impl fmt::Debug for MemoryProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "MemoryProvider({:?}, {} calls)",
            self.store,
            self.calls()
        )
    }
}

impl MailProvider for MemoryProvider {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.searches.fetch_add(1, Ordering::SeqCst);

        // Scope: the pair the owner's policy binds, character for character.
        let (account, mailbox) = (request.binding().account(), request.binding().mailbox());
        if !self.store.has_mailbox(account, mailbox) {
            return Err(MailError::UnknownMailbox);
        }
        let scope = request.scope();
        container_is_the_binding(request.binding(), scope)?;

        // Filter, before ordering and limiting. Only ASCII letters are compared without
        // regard to case; nothing is trimmed or normalized.
        let request = request.request();
        let needle = request.subject_contains().as_str().to_ascii_lowercase();
        let mut found: Vec<MessageSummary> = self
            .store
            .messages
            .iter()
            .filter(|message| message.account == account && message.mailbox == mailbox)
            // The owner scope, before matching: what it leaves out takes no place.
            .filter_map(|message| message.under(scope))
            .filter(|summary| summary.subject().to_ascii_lowercase().contains(&needle))
            .collect();

        // Newest first, then identifier ascending, by bytes. In the fixed time format, text
        // order is time order.
        found.sort_by(|a, b| {
            b.received_at()
                .as_str()
                .cmp(a.received_at().as_str())
                .then_with(|| a.id().as_str().cmp(b.id().as_str()))
        });

        found.truncate(usize::from(request.limit().get()));
        Ok(SearchResult::new(found))
    }

    /// The identifier is looked up only among the messages of the authorized binding that are
    /// in scope, and no body is looked up for any other.
    fn read(&self, request: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let summary =
            self.store
                .within(request.binding(), request.scope(), request.request().id())?;
        let body = self
            .store
            .bodies
            .get(summary.id().as_str())
            .cloned()
            .unwrap_or_default();
        Ok(ReadResult::new(summary, MessageBody::new(body)))
    }

    /// The same scope as `read`, and no body.
    fn preview(&self, request: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.previews.fetch_add(1, Ordering::SeqCst);
        self.store
            .within(request.binding(), request.scope(), request.request().id())
    }

    /// The number of messages of the bound pair that are in scope. Only a number leaves.
    fn count(&self, request: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        self.counts.fetch_add(1, Ordering::SeqCst);
        let (binding, scope) = (request.binding(), request.scope());
        let (account, mailbox) = (binding.account(), binding.mailbox());
        if !self.store.has_mailbox(account, mailbox) {
            return Err(MailError::UnknownMailbox);
        }
        container_is_the_binding(binding, scope)?;
        let found = self
            .store
            .messages
            .iter()
            .filter(|message| message.account == account && message.mailbox == mailbox)
            .filter_map(|message| message.under(scope))
            .count();
        Ok(ItemCount::new(found as u64))
    }
}

#[cfg(test)]
mod tests {
    use sammy_core::{
        BindingDraft, MailError, MessageId, MessageSummary, OwnerScopeDraft, Policy, PolicyDraft,
        ReceivedAt, Sender,
    };

    use super::{MemoryStore, StoreError, StoredMessage, container_is_the_binding};

    /// A policy with one bound mailbox and, if given, a container scope.
    fn policy(mailbox: &str, container: Option<&str>) -> Option<Policy> {
        Policy::new(PolicyDraft {
            revision: 1,
            profile: "local".to_owned(),
            bindings: vec![BindingDraft {
                alias: "box".to_owned(),
                account: "personal".to_owned(),
                mailbox: mailbox.to_owned(),
            }],
            rules: Vec::new(),
            remote_rules: Vec::new(),
            owner_scope: container.map(|marker| OwnerScopeDraft {
                kind: "container".to_owned(),
                marker: marker.to_owned(),
            }),
        })
        .ok()
    }

    /// No policy binds a mailbox outside its container scope, so the binding and the scope
    /// come from two policies here.
    #[test]
    fn sf06_a_container_marker_that_is_not_the_bound_mailbox_is_an_unknown_mailbox() {
        let scoped = policy("Elsewhere", Some("Elsewhere")).expect("valid");
        let plain = policy("Inbox", None).expect("valid");
        let binding = &plain.bindings()[0];
        assert_eq!(
            container_is_the_binding(binding, scoped.owner_scope()),
            Err(MailError::UnknownMailbox)
        );
        assert_eq!(container_is_the_binding(binding, None), Ok(()));
        assert_eq!(
            container_is_the_binding(&scoped.bindings()[0], scoped.owner_scope()),
            Ok(())
        );
    }

    fn pair(account: &str, mailbox: &str) -> (String, String) {
        (account.to_owned(), mailbox.to_owned())
    }

    fn message(account: &str, mailbox: &str, id: &str) -> Option<StoredMessage> {
        let summary = MessageSummary::new(
            MessageId::parse(id)?,
            Sender::new(None, None),
            "synthetic".to_owned(),
            ReceivedAt::parse("2026-11-05T18:30:00Z")?,
        );
        Some(StoredMessage::new(
            account.to_owned(),
            mailbox.to_owned(),
            summary,
        ))
    }

    fn refusal(mailboxes: &[(&str, &str)], messages: &[(&str, &str, &str)]) -> Option<StoreError> {
        let mailboxes = mailboxes.iter().map(|(a, m)| pair(a, m)).collect();
        let messages = messages
            .iter()
            .filter_map(|(a, m, id)| message(a, m, id))
            .collect();
        MemoryStore::new(mailboxes, messages).err()
    }

    #[test]
    fn each_rule_names_the_offending_entry() {
        let one = [("a", "INBOX")];
        assert_eq!(
            refusal(&[("a", "INBOX"), ("a", "Sent"), ("a", "INBOX")], &[]),
            Some(StoreError::RepeatedMailbox { index: 2 })
        );
        assert_eq!(
            refusal(&one, &[("a", "INBOX", "m1"), ("b", "INBOX", "m2")]),
            Some(StoreError::MessageOutsideMailboxes { index: 1 })
        );
        assert_eq!(
            refusal(&one, &[("a", "INBOX", "m1"), ("a", "INBOX", "m1")]),
            Some(StoreError::RepeatedMessageId { index: 1 })
        );
        assert_eq!(refusal(&one, &[("a", "INBOX", "m1")]), None);
    }

    #[test]
    fn printing_gives_counts_only() {
        let messages = message("acct", "INBOX", "secret-id").into_iter().collect();
        let printed = MemoryStore::new(vec![pair("acct", "INBOX")], messages)
            .map(|store| format!("{store:?}"));
        assert_eq!(
            printed.as_deref(),
            Ok("MemoryStore(1 mailboxes, 1 messages)")
        );
    }
}
