//! The one place a decision meets a provider. It knows the policy core, a provider, the
//! waiting requests and the audit log, and no wire format.
//!
//! **Two ports.** [`Service::caller_port`] offers `visible` and `call`, and is all the MCP layer
//! holds. [`Service::owner_port`] answers, revokes and reloads, and is reached only from
//! [`crate::control`]. Nothing a caller sends reaches the second.
//!
//! **Locks, in order: engine, registry, audit.** The engine is held to decide, to register a
//! waiting request and to redeem a grant. It is released before the call waits for the owner and
//! before the provider is called, for a preview as for a search or a read, so that the owner can
//! revoke meanwhile. A change of policy holds it until the requests decided before are closed.
//! The preview is one lookup made before any answer: it shows the owner the message's account,
//! sender and subject, and never its body. It is counted apart from a read.
//!
//! **The last recheck** of the policy is inside `run`, after the provider returns and before the
//! result leaves the core; that a remote caller's client is still registered is looked at once
//! more just after it. A reply made from a result that `run` had already released is not
//! recalled, and neither is one already written.
//!
//! **A client's token** is looked at as often: at the endpoint after the header and after the
//! body, and here before the decision, before the owner is asked, at every step of the wait,
//! after an approval and before release. A client revoked or expired at any of them gets
//! nothing.
//!
//! **A caller that leaves** (spec 011). A call the policy asks about asks [`Presence`] before
//! the owner is asked, on every step of the wait, and once more after an approval and before the
//! grant is redeemed. **That is the last check for a departed caller.** A caller that leaves
//! after it, while the message is read or the reply written, gets the message read once, and the
//! record says `served`, which means released towards the connection, not delivered.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard};

use sammy_core::{
    Call, Caller, ClaimedMetadata, Decision, Denial, Disclosure, Engine, Field, HostState,
    ItemCount, MailError, MailProvider, Moment, Operation, OsPermission, Outcome, OwnerScope,
    PendingApproval, Policy, PolicyRevision, PreviewError, ProviderCapabilities, ProviderSupport,
    RawArguments, ReadResult, Reason, Replacement, Request, RuleId, SearchResult,
};

use crate::approvals::{ApprovalId, Closed, Event as OwnerEvent, Registry, Shown};
use crate::audit::{
    Actor, AnyWriter, AuditLog, DecisionCode, Event, OutcomeCode, ReasonCode, Record, Tool,
    timestamp,
};
use crate::clients::{
    ClientName, ClientRef, ClientRefusal, Clients, ExpiryDays, MAX_CLIENTS, Now, Standing,
};
use crate::clock::Clock;
use crate::diag;
use crate::limits::{Bound, Counted, Limits};

/// How long after the owner asks for the scope a new count may still be started
/// (spec 015, contracts/owner-view.md §3).
const COUNT_BUDGET_MS: u64 = 30_000;

/// What the owner is shown for the word `scope`. It goes only to the owner's port.
pub struct ScopeView {
    /// The revision in force; `None` with no policy.
    pub revision: Option<PolicyRevision>,
    /// The owner scope in force; `None` if the policy has none.
    pub scope: Option<OwnerScope>,
    /// One for each binding of the policy, in its order, when a scope is in force.
    pub mailboxes: Vec<MailboxCount>,
}

/// What one bound mailbox holds under the scope.
pub struct MailboxCount {
    /// The alias.
    pub alias: String,
    /// The account the alias is bound to.
    pub account: String,
    /// The mailbox the alias is bound to.
    pub mailbox: String,
    /// The number of items in scope, as the mail source counted them.
    pub count: Result<u64, Uncounted>,
}

impl fmt::Debug for ScopeView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScopeView(<redacted>)")
    }
}

impl fmt::Debug for MailboxCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MailboxCount(<redacted>)")
    }
}

/// Why there is no number. Nothing of what a provider said is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uncounted {
    /// The provider cannot apply this kind of marker, or cannot count.
    Unsupported,
    /// The provider failed, the mailbox is missing, or it is larger than the provider's bound.
    Unavailable,
    /// The budget ran out before this mailbox.
    NotCounted,
}

impl Uncounted {
    /// The fixed word of the owner's endpoint.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::Unavailable => "unavailable",
            Self::NotCounted => "not_counted",
        }
    }
}

/// What the operating system currently permits and the provider supports.
pub trait Host {
    /// The state at the time of one call.
    fn state(&self) -> HostState;
}

/// The host of the in-memory provider: it needs no permission of the operating system and
/// supports search, and reading where the store has bodies.
#[derive(Clone, Copy, Debug)]
pub struct MemoryHost {
    read: ProviderSupport,
}

impl MemoryHost {
    /// A host that reads if `bodies` were given to the store.
    #[must_use]
    pub fn new(bodies: bool) -> Self {
        Self {
            read: if bodies {
                ProviderSupport::Supported
            } else {
                ProviderSupport::Unsupported
            },
        }
    }
}

impl Host for MemoryHost {
    fn state(&self) -> HostState {
        HostState {
            os_permission: OsPermission::Granted,
            capabilities: ProviderCapabilities::new(ProviderSupport::Supported)
                .with_read(self.read)
                .with_markers(sammy_mail_memory::MARKERS),
        }
    }
}

/// What a caller may be told about one call. It carries no reason, rule or revision.
#[derive(Debug)]
pub enum CallReply {
    /// The provider's answer to a search.
    Served(SearchResult),
    /// The provider's answer to a read.
    Read(ReadResult),
    /// As for an operation that does not exist.
    NoSuchOperation,
    /// The arguments fail the contract at this field.
    Invalid(Field),
    /// Denied.
    Denied,
    /// The provider cannot perform the operation.
    Unsupported,
    /// A permission of the operating system is missing.
    PermissionRequired,
    /// The provider was called and failed.
    Failed(MailError),
}

impl From<Disclosure> for CallReply {
    fn from(disclosure: Disclosure) -> Self {
        match disclosure {
            Disclosure::NoSuchOperation => Self::NoSuchOperation,
            Disclosure::InvalidRequest(field) => Self::Invalid(field),
            Disclosure::Denied => Self::Denied,
            Disclosure::Unsupported => Self::Unsupported,
            Disclosure::PermissionRequired => Self::PermissionRequired,
        }
    }
}

/// Whether the caller of one call is still there. Only the code that holds the connection can
/// know; the service only asks (spec 011, contracts/abandoned-requests.md §1).
pub trait Presence {
    /// True once the caller's input has ended or its connection has failed. It never becomes
    /// false again. Asking does no more than one bounded, non-blocking look.
    fn gone(&mut self) -> bool;

    /// The call was refused by a bound of its client and not by the policy (spec 012). Only the
    /// remote endpoint answers its caller differently for it.
    fn refused_by_limit(&mut self, _bound: Bound) {}
}

/// A caller that is always there: one that has no connection, as in process.
#[derive(Clone, Copy, Debug, Default)]
pub struct Present;

impl Presence for Present {
    fn gone(&mut self) -> bool {
        false
    }
}

/// The connection a call arrived on: which it is, and whether its caller is still there.
struct Asker<'a> {
    tag: CallerTag,
    presence: &'a mut dyn Presence,
}

/// Which connection a call arrived on: the service's own count, from 1, and for the remote
/// endpoint the client whose token it carried. Nothing else a client sends is in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallerTag {
    ordinal: u64,
    client: Option<ClientRef>,
}

impl CallerTag {
    /// The tag of the local connection with this ordinal.
    #[must_use]
    pub fn new(ordinal: u64) -> Self {
        Self {
            ordinal,
            client: None,
        }
    }

    /// Who a record of this caller is about.
    fn actor(self) -> Actor {
        match self.client {
            Some(client) => Actor::Remote(client.name),
            None => Actor::Local(self.ordinal),
        }
    }
}

/// The arguments of one call, as the caller wrote them.
#[derive(Clone, Copy)]
pub enum Arguments<'a> {
    /// Each key once.
    Written(&'a RawArguments),
    /// A key was repeated, so none is used; the field is what the refusal names.
    Repeated(Field),
}

impl fmt::Debug for Arguments<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Arguments(..)")
    }
}

/// What [`Service::new`] is given besides the engine, the provider and the host.
pub struct Setup {
    /// The clock of deadlines, expiries and records.
    pub clock: Arc<dyn Clock>,
    /// Where records are appended.
    pub audit: AuditLog<AnyWriter>,
    /// How long a request waits for the owner, in milliseconds.
    pub approval_wait_ms: u64,
}

impl fmt::Debug for Setup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Setup(..)")
    }
}

/// Where a diagnostic of the service goes.
type Report = Box<dyn Fn(&diag::Line) + Send + Sync>;

/// What a service started with the remote endpoint also holds (spec 012).
struct Remote {
    clients: Mutex<Clients>,
    limits: Mutex<Limits>,
    bad_frames: AtomicU64,
}

/// A thread that panicked while holding one of these left it whole: each change is one
/// assignment or one counter.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A request of a client that is waiting for the owner, until this is dropped.
struct Asking<'s> {
    remote: &'s Remote,
    client: ClientRef,
}

impl Drop for Asking<'_> {
    fn drop(&mut self) {
        held(&self.remote.limits).answered(self.client);
    }
}

/// One client of the list the owner is shown.
#[derive(Debug)]
pub struct ListedClient {
    /// Its name.
    pub name: ClientName,
    /// When it was registered.
    pub registered_at: String,
    /// When its token ends; `None` if it does not.
    pub expires_at: Option<String>,
    /// When a request with its token was last accepted; `None` if none was since the service
    /// started.
    pub last_used: Option<String>,
}

/// An engine, a provider, a host, the waiting requests and the audit log.
pub struct Service<P, H> {
    engine: RwLock<Engine>,
    provider: P,
    host: H,
    registry: Registry,
    clock: Arc<dyn Clock>,
    audit: AuditLog<AnyWriter>,
    approval_wait_ms: u64,
    report: Report,
    remote: Option<Remote>,
}

/// What a call's record says, gathered as the call goes on.
struct Note(Record, bool);

impl Note {
    fn decided(
        &mut self,
        decision: DecisionCode,
        rule: Option<&RuleId>,
        revision: Option<PolicyRevision>,
    ) {
        self.0.decision = Some(decision);
        self.0.rule = rule.cloned();
        self.0.revision = revision;
    }

    fn refused(&mut self, reason: impl Into<ReasonCode>) {
        self.0.reason = reason.into();
        self.0.outcome = Some(OutcomeCode::Refused);
    }

    /// The caller has gone: the reason and the outcome are set together, so that neither is
    /// written without the other.
    fn abandoned(&mut self) {
        self.0.reason = ReasonCode::CallerGone;
        self.0.outcome = Some(OutcomeCode::Abandoned);
    }

    /// The client was revoked, or its token expired, while its call was on the way: as a
    /// caller that has gone.
    fn client_ended(&mut self, why: ReasonCode) {
        self.0.reason = why;
        self.0.outcome = Some(OutcomeCode::Abandoned);
    }

    /// Refused by a bound of its client: it is counted, and has no record of its own.
    fn limited(&mut self) {
        self.1 = true;
    }

    /// A denial of the core: its reason, rule and revision.
    fn denied(&mut self, denial: &Denial) {
        let provenance = denial.provenance();
        self.decided(DecisionCode::Deny, provenance.rule(), provenance.revision());
        self.refused(denial.reason());
    }
}

impl<P: MailProvider, H: Host> Service<P, H> {
    /// A service deciding with `engine` and asking `provider`.
    #[must_use]
    pub fn new(engine: Engine, provider: P, host: H, setup: Setup) -> Self {
        Self {
            engine: RwLock::new(engine),
            provider,
            host,
            registry: Registry::new(),
            clock: setup.clock,
            audit: setup.audit,
            approval_wait_ms: setup.approval_wait_ms,
            report: Box::new(diag::emit),
            remote: None,
        }
    }

    /// The same service with a table of remote clients, for the remote endpoint.
    #[must_use]
    pub fn with_clients(self, mut clients: Clients) -> Self {
        clients.table.start(self.time());
        Self {
            remote: Some(Remote {
                clients: Mutex::new(clients),
                limits: Mutex::new(Limits::default()),
                bad_frames: AtomicU64::new(0),
            }),
            ..self
        }
    }

    /// What the remote endpoint may do besides calling.
    pub fn remote_port(&self) -> RemotePort<'_, P, H> {
        RemotePort { service: self }
    }

    /// The same service, with its diagnostics given to `report` instead of standard error.
    #[must_use]
    pub fn reporting(self, report: impl Fn(&diag::Line) + Send + Sync + 'static) -> Self {
        Self {
            report: Box::new(report),
            ..self
        }
    }

    /// What a caller may do: see the operations, and call.
    pub fn caller_port(&self) -> CallerPort<'_, P, H> {
        CallerPort { service: self }
    }

    /// What the owner may do. Only [`crate::control`] is given one.
    pub fn owner_port(&self) -> OwnerPort<'_, P, H> {
        OwnerPort { service: self }
    }

    /// The provider.
    pub fn provider(&self) -> &P {
        &self.provider
    }

    /// Records the start. False if it could not be written.
    pub fn started(&self) -> bool {
        let mut record = Record::new(Event::ServiceStarted, Actor::Service, ReasonCode::Started);
        record.revision = self.engine.read().ok().and_then(|engine| engine.revision());
        self.write(&record)
    }

    /// Records an orderly stop.
    pub fn stopped(&self) {
        self.flush_counted(true);
        self.write(&Record::new(
            Event::ServiceStopped,
            Actor::Service,
            ReasonCode::Stopped,
        ));
    }

    /// Writes a record. False if it could not be.
    fn write(&self, record: &Record) -> bool {
        match self.audit.write(record, self.clock.as_ref()) {
            Ok(()) => true,
            Err(error) => {
                self.report_failure(error.first);
                false
            }
        }
    }

    fn now(&self) -> u64 {
        self.clock.now().as_millis()
    }

    /// The time by both clocks, for whether a token has expired.
    fn time(&self) -> Now {
        Now {
            unix: self.clock.unix_seconds(),
            elapsed: self.now(),
        }
    }

    /// Records the counts of the minutes that are over, or of all of them.
    fn flush_counted(&self, all: bool) {
        let Some(remote) = &self.remote else {
            return;
        };
        let now = self.now();
        let over = held(&remote.limits).ended(now, all);
        for (what, count) in over {
            self.write(&counted(what, count));
        }
    }

    /// Counts one refusal of the remote endpoint; the first of a minute is recorded at once.
    fn count(&self, what: Counted) {
        let Some(remote) = &self.remote else {
            return;
        };
        self.flush_counted(false);
        let now = self.now();
        let first = held(&remote.limits).refused(what, now);
        if let Some(count) = first {
            self.write(&counted(what, count));
        }
    }

    /// Why the client of this caller, if it has one, may get nothing more: it was revoked or
    /// its token has expired.
    fn ended(&self, tag: CallerTag) -> Option<ReasonCode> {
        let client = tag.client?;
        let Some(remote) = &self.remote else {
            return Some(ReasonCode::ClientRevoked);
        };
        let now = self.time();
        match held(&remote.clients).table.standing(client, now) {
            Standing::Good => None,
            Standing::Revoked => Some(ReasonCode::ClientRevoked),
            Standing::Expired => Some(ReasonCode::CredentialExpired),
        }
    }

    fn report_failure(&self, first: bool) {
        if first {
            (self.report)(&diag::Line::AuditWriteFailed);
        }
    }

    /// `None` if a thread panicked while changing the policy: every call is then denied.
    fn engine(&self) -> Option<RwLockReadGuard<'_, Engine>> {
        self.engine.read().ok()
    }

    /// One call, and its one record. A reply whose record cannot be written is `Denied`, and
    /// what it held is dropped. After such a failure nothing is decided and no provider is
    /// called.
    fn call(
        &self,
        tag: CallerTag,
        caller: &Caller,
        claimed: &ClaimedMetadata,
        tool: &str,
        arguments: Arguments<'_>,
        presence: &mut dyn Presence,
    ) -> CallReply {
        if self.audit.failed() {
            return CallReply::Denied;
        }
        let mut note = Note(
            Record::new(Event::Call, tag.actor(), ReasonCode::PolicyUnavailable),
            false,
        );
        note.0.tool = Some(Tool::of(tool));
        let reply = match arguments {
            Arguments::Written(arguments) => {
                let asker = Asker { tag, presence };
                self.decide(&mut note, asker, caller, claimed, tool, arguments)
            }
            Arguments::Repeated(field) => {
                self.repeated(&mut note, tag, caller, claimed, tool, field)
            }
        };
        if note.1 || self.write(&note.0) {
            reply
        } else {
            CallReply::Denied
        }
    }

    /// A call with a repeated key. Neither occurrence is used; the core is asked with no
    /// argument at all, which allows nothing, so that an operation the caller cannot call is
    /// still answered as one that does not exist.
    fn repeated(
        &self,
        note: &mut Note,
        tag: CallerTag,
        caller: &Caller,
        claimed: &ClaimedMetadata,
        tool: &str,
        field: Field,
    ) -> CallReply {
        let Some(engine) = self.engine() else {
            note.decided(DecisionCode::Deny, None, None);
            note.refused(ReasonCode::PolicyUnavailable);
            return CallReply::Denied;
        };
        // The answer below tells whether the operation is granted.
        if let Some(why) = self.ended(tag) {
            note.decided(DecisionCode::Deny, None, engine.revision());
            note.client_ended(why);
            return CallReply::Denied;
        }
        let decision = engine.decide(Call {
            caller,
            claimed,
            operation: tool,
            arguments: &RawArguments::new(),
            host: &self.host.state(),
        });
        match decision {
            Decision::Deny(denial) if denial.disclosure() == Disclosure::NoSuchOperation => {
                note.denied(&denial);
                CallReply::NoSuchOperation
            }
            _ => {
                note.decided(DecisionCode::Deny, None, engine.revision());
                note.refused(ReasonCode::InvalidRequest);
                CallReply::Invalid(field)
            }
        }
    }

    fn decide(
        &self,
        note: &mut Note,
        asker: Asker<'_>,
        caller: &Caller,
        claimed: &ClaimedMetadata,
        tool: &str,
        arguments: &RawArguments,
    ) -> CallReply {
        let tag = asker.tag;
        let host = self.host.state();
        let call = Call {
            caller,
            claimed,
            operation: tool,
            arguments,
            host: &host,
        };
        let Some(engine) = self.engine() else {
            note.decided(DecisionCode::Deny, None, None);
            note.refused(ReasonCode::PolicyUnavailable);
            return CallReply::Denied;
        };
        // Seen with the engine held, which a revocation of the client takes too.
        if let Some(why) = self.ended(asker.tag) {
            note.decided(DecisionCode::Deny, None, engine.revision());
            note.client_ended(why);
            return CallReply::Denied;
        }
        match engine.decide(Call { ..call }) {
            Decision::Deny(denial) => {
                note.denied(&denial);
                denial.disclosure().into()
            }
            Decision::Allow(permit) => {
                let provenance = permit.provenance();
                note.decided(
                    DecisionCode::Allow,
                    provenance.rule(),
                    provenance.revision(),
                );
                note.0.reason = ReasonCode::AllowedByRule;
                let dispatch = engine.begin(permit);
                drop(engine);
                match dispatch {
                    Ok(dispatch) => self.released(note, tag, dispatch.run(&self.provider)),
                    Err(denial) => {
                        note.refused(denial.reason());
                        denial.disclosure().into()
                    }
                }
            }
            Decision::Ask(pending) => {
                drop(engine);
                self.ask(note, asker, call, pending)
            }
        }
    }

    /// The asked call: preview, wait for the owner, redeem, run.
    fn ask(
        &self,
        note: &mut Note,
        asker: Asker<'_>,
        call: Call<'_>,
        pending: PendingApproval,
    ) -> CallReply {
        let tag = asker.tag;
        let provenance = pending.provenance();
        note.decided(DecisionCode::Ask, provenance.rule(), provenance.revision());
        if !self.registry.attached() {
            note.refused(ReasonCode::ApprovalUnavailable);
            return CallReply::Denied;
        }
        // Nobody is asked, and nothing looked up, for a caller that has already gone.
        if asker.presence.gone() {
            note.abandoned();
            return CallReply::Denied;
        }
        // Before anything is looked up: a call a bound refuses asks no provider.
        let place = match (asker.tag.client, &self.remote) {
            (Some(client), Some(remote)) => {
                let now = self.now();
                let taken = held(&remote.limits).ask(client, now);
                match taken {
                    Ok(()) => Some(Asking { remote, client }),
                    Err(bound) => {
                        self.count(match bound {
                            Bound::Waiting => Counted::Waiting(client.name),
                            Bound::Calls | Bound::Asked => Counted::Rate(client.name),
                        });
                        note.limited();
                        asker.presence.refused_by_limit(bound);
                        return CallReply::Denied;
                    }
                }
            }
            _ => None,
        };
        let shown = match self.shown(asker.tag, &pending) {
            Ok(shown) => shown,
            // What the lookup failed with tells of the mailbox, as a result does.
            Err(PreviewError::Failed(error)) => {
                if let Some(why) = self.ended(asker.tag) {
                    note.client_ended(why);
                    return CallReply::Denied;
                }
                note.0.error = Some(error);
                note.refused(ReasonCode::PreviewFailed);
                return CallReply::Failed(error);
            }
            Err(PreviewError::Refused(denial)) => {
                note.refused(denial.reason());
                return denial.disclosure().into();
            }
            Err(PreviewError::NotARead) => {
                note.refused(ReasonCode::ApprovalUnavailable);
                return CallReply::Denied;
            }
        };
        // From here to the registration the engine is held: a policy change either came before
        // and is seen here, or comes after and closes this request.
        let Some(engine) = self.engine() else {
            note.refused(ReasonCode::PolicyUnavailable);
            return CallReply::Denied;
        };
        if !engine.is_current(&pending) {
            note.refused(Reason::PolicyChanged);
            return CallReply::Denied;
        }
        if let Some(why) = self.ended(asker.tag) {
            note.client_ended(why);
            return CallReply::Denied;
        }
        let Some(id) = self.registry.reserve() else {
            note.refused(ReasonCode::ApprovalUnavailable);
            return CallReply::Denied;
        };
        // The request is recorded before the owner can see it, so that no answer precedes it.
        let mut requested = note.0.clone();
        requested.event = Event::ApprovalRequested;
        requested.reason = ReasonCode::AwaitingOwner;
        requested.approval = Some(id);
        if !self.write(&requested) {
            return CallReply::Denied;
        }
        note.0.approval = Some(id);
        let deadline = self
            .clock
            .now()
            .as_millis()
            .saturating_add(self.approval_wait_ms);
        if let Err(closed) = self.registry.register(id, pending, shown, deadline) {
            note.refused(reason_of(closed));
            return CallReply::Denied;
        }
        drop(engine);
        let expired = || self.ended(tag) == Some(ReasonCode::CredentialExpired);
        let waited = self
            .registry
            .wait_while(id, self.clock.as_ref(), asker.presence, &expired);
        drop(place);
        let grant = match waited {
            Ok(grant) => grant,
            Err(Closed::CallerGone) => {
                note.abandoned();
                return CallReply::Denied;
            }
            Err(Closed::ClientRevoked) => {
                note.client_ended(ReasonCode::ClientRevoked);
                return CallReply::Denied;
            }
            Err(Closed::ClientExpired) => {
                note.client_ended(ReasonCode::CredentialExpired);
                return CallReply::Denied;
            }
            Err(closed) => {
                note.refused(reason_of(closed));
                return CallReply::Denied;
            }
        };
        note.0.reason = ReasonCode::Approved;
        // An answer that could not be recorded, or any failure since the request, authorizes
        // nothing. The call cannot be recorded either.
        if self.audit.failed() {
            return CallReply::Denied;
        }
        // The owner may have answered a moment before the departure was noticed. The grant is
        // then not redeemed.
        if asker.presence.gone() {
            note.abandoned();
            return CallReply::Denied;
        }
        let Some(engine) = self.engine() else {
            note.refused(ReasonCode::PolicyUnavailable);
            return CallReply::Denied;
        };
        // An approval does not outlive the client it was given for, or its token.
        if let Some(why) = self.ended(asker.tag) {
            note.client_ended(why);
            return CallReply::Denied;
        }
        // The state of the host may have changed while the owner decided.
        let host = self.host.state();
        let call = Call {
            host: &host,
            ..call
        };
        let now: Moment = self.clock.now();
        let dispatch = engine.redeem(grant, call, now);
        drop(engine);
        match dispatch {
            Ok(dispatch) => self.released(note, tag, dispatch.run(&self.provider)),
            Err(denial) => {
                note.refused(denial.reason());
                denial.disclosure().into()
            }
        }
    }

    /// Notes what a dispatch came to and gives the reply. What the provider answered for a
    /// client revoked or expired meanwhile is dropped, as the core drops it when the policy
    /// has changed; what it failed with is dropped too, since "no such message" tells of the
    /// mailbox.
    fn released(&self, note: &mut Note, tag: CallerTag, outcome: Outcome) -> CallReply {
        // The revocation holds the clients until it is recorded, so its record comes first.
        // Nothing records that a token expired, so the call's own record says it.
        let ended = match outcome {
            Outcome::Served(_) | Outcome::Read(_) | Outcome::Failed(_) => self.ended(tag),
            Outcome::Refused(_) | Outcome::Suppressed(_) => None,
        };
        let Some(why) = ended else {
            return ran(note, outcome);
        };
        note.0.outcome = Some(OutcomeCode::Suppressed);
        if why == ReasonCode::CredentialExpired {
            note.0.reason = why;
        }
        CallReply::Denied
    }

    /// What the owner is to be shown: for a read, with the preview the core allows.
    fn shown(&self, tag: CallerTag, pending: &PendingApproval) -> Result<Shown, PreviewError> {
        let (message, search) = match pending.request() {
            Request::Read(_) => (
                Some(pending.preview(&self.provider)?.message().clone()),
                None,
            ),
            Request::Search(request) => (
                None,
                Some((
                    request.subject_contains().as_str().to_owned(),
                    request.limit().get(),
                )),
            ),
        };
        // Counted only after the preview succeeded, so that a read of an item that is out of
        // scope or unknown causes no count; never without a scope. A count that fails changes
        // nothing for the caller: the owner is asked all the same.
        let scope = pending.scope();
        let scope_count = scope
            .and_then(|_| pending.count(&self.provider).ok())
            .map(ItemCount::get);
        let provenance = pending.provenance();
        // An ask always has a rule and a revision.
        let (Some(rule), Some(revision)) = (provenance.rule(), provenance.revision()) else {
            return Err(PreviewError::NotARead);
        };
        Ok(Shown {
            operation: pending.operation(),
            caller: tag.ordinal,
            client: tag.client,
            claimed_name: pending.claimed().unverified_name().map(str::to_owned),
            claimed_version: pending.claimed().unverified_version().map(str::to_owned),
            device: provenance.device().as_str().to_owned(),
            alias: pending.request().mailbox().as_str().to_owned(),
            account: pending.binding().account().to_owned(),
            mailbox: pending.binding().mailbox().to_owned(),
            rule: rule.clone(),
            revision,
            message,
            search,
            scope_kind: scope.map(OwnerScope::kind),
            scope_marker: scope.map(|scope| scope.marker().as_str().to_owned()),
            scope_count,
        })
    }
}

/// Notes what a dispatch came to and gives the reply.
fn ran(note: &mut Note, outcome: Outcome) -> CallReply {
    match outcome {
        Outcome::Served(result) => {
            note.0.outcome = Some(OutcomeCode::Served);
            CallReply::Served(result)
        }
        Outcome::Read(result) => {
            note.0.outcome = Some(OutcomeCode::Served);
            CallReply::Read(result)
        }
        Outcome::Refused(denial) => {
            note.refused(denial.reason());
            denial.disclosure().into()
        }
        Outcome::Failed(error) => {
            note.0.outcome = Some(OutcomeCode::Failed);
            note.0.error = Some(error);
            // A search names no message, so none can be unknown, and its tool's schema has
            // no such code.
            if error == MailError::UnknownMessage && note.0.tool == Some(Tool::Search) {
                CallReply::Failed(MailError::ProviderFailure)
            } else {
                CallReply::Failed(error)
            }
        }
        // The record keeps the reason that authorized the dispatch: what suppressed it is the
        // owner's record before this one.
        Outcome::Suppressed(_) => {
            note.0.outcome = Some(OutcomeCode::Suppressed);
            CallReply::Denied
        }
    }
}

fn reason_of(closed: Closed) -> ReasonCode {
    match closed {
        Closed::DeniedByOwner => ReasonCode::DeniedByOwner,
        Closed::Timeout => ReasonCode::ApprovalTimeout,
        Closed::Unavailable => ReasonCode::ApprovalUnavailable,
        Closed::Revoked => ReasonCode::Revoked,
        Closed::PolicyChanged => Reason::PolicyChanged.into(),
        Closed::CallerGone => ReasonCode::CallerGone,
        Closed::ClientRevoked => ReasonCode::ClientRevoked,
        Closed::ClientExpired => ReasonCode::CredentialExpired,
    }
}

/// The record of a counted event.
fn counted(what: Counted, count: u64) -> Record {
    let remote = |name: ClientName| Actor::Remote(name);
    let (event, caller, reason) = match what {
        Counted::Credentials => (
            Event::CredentialsRefused,
            Actor::Service,
            ReasonCode::UnknownCredential,
        ),
        Counted::Expired(name) => (
            Event::CredentialsRefused,
            remote(name),
            ReasonCode::CredentialExpired,
        ),
        Counted::Connections => (
            Event::LimitReached,
            Actor::Service,
            ReasonCode::ConnectionLimit,
        ),
        Counted::Rate(name) => (Event::LimitReached, remote(name), ReasonCode::RateLimit),
        Counted::Waiting(name) => (Event::LimitReached, remote(name), ReasonCode::WaitingLimit),
    };
    let mut record = Record::new(event, caller, reason);
    record.count = Some(count);
    record
}

/// What a remote request's token and its client's bounds come to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    /// The token is this client's, and the call is counted.
    Client(CallerTag),
    /// The token is no client's.
    Unknown,
    /// The client has reached a bound.
    Limited(Bound),
}

/// What the remote endpoint may do besides calling: check a token, and count what it refuses.
pub struct RemotePort<'s, P, H> {
    service: &'s Service<P, H>,
}

impl<P, H> fmt::Debug for RemotePort<'_, P, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemotePort(..)")
    }
}

impl<P: MailProvider, H: Host> RemotePort<'_, P, H> {
    /// Whether the service has no table of clients, so that no token is anyone's.
    pub fn off(&self) -> bool {
        self.service.remote.is_none()
    }

    /// Whether the token is a registered client's and has not expired; one that is not is
    /// counted. It is asked as soon as the token is there, so that nothing more is read for a
    /// caller without one. It admits nothing: [`RemotePort::admit`] checks again.
    pub fn recognizes(&self, token: &str) -> bool {
        self.client_of(token).is_some()
    }

    /// The client whose token this is now. One that is nobody's, or has expired, is counted:
    /// the caller is answered alike, and only the record tells the two apart.
    fn client_of(&self, token: &str) -> Option<ClientRef> {
        let remote = self.service.remote.as_ref()?;
        let now = self.service.time();
        let verified = held(&remote.clients).table.verify(token, now);
        if verified.client.is_none() {
            self.service.count(match verified.expired {
                Some(client) => Counted::Expired(client.name),
                None => Counted::Credentials,
            });
        }
        verified.client
    }

    /// Checks the token of the request on the connection with this ordinal and counts the call.
    pub fn admit(&self, ordinal: u64, token: &str) -> Admission {
        let Some(remote) = &self.service.remote else {
            return Admission::Unknown;
        };
        let Some(client) = self.client_of(token) else {
            return Admission::Unknown;
        };
        let now = self.service.now();
        let taken = held(&remote.limits).call(client, now);
        match taken {
            Ok(()) => {
                let unix = self.service.clock.unix_seconds();
                held(&remote.limits).used(client, unix);
                Admission::Client(CallerTag {
                    ordinal,
                    client: Some(client),
                })
            }
            Err(bound) => {
                self.service.count(Counted::Rate(client.name));
                Admission::Limited(bound)
            }
        }
    }

    /// A connection was turned away because every place was taken.
    pub fn busy(&self) {
        self.service.count(Counted::Connections);
    }

    /// A connection sent no request: it is counted in memory and has no record.
    pub fn bad_frame(&self) {
        if let Some(remote) = &self.service.remote {
            remote.bad_frames.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// How many connections sent no request.
    pub fn bad_frames(&self) -> u64 {
        self.service
            .remote
            .as_ref()
            .map_or(0, |remote| remote.bad_frames.load(Ordering::SeqCst))
    }

    /// Records the counts of the minutes that are over. To be called now and then.
    pub fn tick(&self) {
        self.service.flush_counted(false);
    }
}

/// What a caller's connection may do, and nothing more.
pub struct CallerPort<'s, P, H> {
    service: &'s Service<P, H>,
}

impl<P, H> fmt::Debug for CallerPort<'_, P, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CallerPort(..)")
    }
}

impl<P, H> Clone for CallerPort<'_, P, H> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P, H> Copy for CallerPort<'_, P, H> {}

impl<P: MailProvider, H: Host> CallerPort<'_, P, H> {
    /// The operations this caller may be shown: [`Engine::visible_operations`], and none for a
    /// client revoked or expired since its request was admitted.
    pub fn visible(&self, tag: CallerTag, caller: &Caller) -> Vec<Operation> {
        if self.service.ended(tag).is_some() {
            return Vec::new();
        }
        self.service
            .engine()
            .map(|engine| engine.visible_operations(caller))
            .unwrap_or_default()
    }

    /// One call. `tool` is the name as sent. A call the policy asks about blocks until the
    /// owner answers, the wait ends or the request is closed.
    pub fn call(
        &self,
        tag: CallerTag,
        caller: &Caller,
        claimed: &ClaimedMetadata,
        tool: &str,
        arguments: Arguments<'_>,
    ) -> CallReply {
        self.call_watching(tag, caller, claimed, tool, arguments, &mut Present)
    }

    /// As [`CallerPort::call`], for a caller that may leave: a call the policy asks about is
    /// closed, and nothing is read for it, once `presence` says the caller has gone.
    pub fn call_watching(
        &self,
        tag: CallerTag,
        caller: &Caller,
        claimed: &ClaimedMetadata,
        tool: &str,
        arguments: Arguments<'_>,
        presence: &mut dyn Presence,
    ) -> CallReply {
        self.service
            .call(tag, caller, claimed, tool, arguments, presence)
    }
}

/// What the owner's interface may do.
pub struct OwnerPort<'s, P, H> {
    service: &'s Service<P, H>,
}

impl<P, H> fmt::Debug for OwnerPort<'_, P, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OwnerPort(..)")
    }
}

impl<P, H> Clone for OwnerPort<'_, P, H> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P, H> Copy for OwnerPort<'_, P, H> {}

impl<P: MailProvider, H: Host> OwnerPort<'_, P, H> {
    /// Attaches the one interface. False if another is attached.
    pub fn attach(&self) -> bool {
        let attached = self.service.registry.attach();
        if attached {
            self.note(Event::OwnerAttached, ReasonCode::Attached);
        }
        attached
    }

    /// The attached interface left: every waiting request is closed as unavailable.
    pub fn detach(&self) {
        // Recorded first, so that the record precedes those of the calls it ends.
        self.note(Event::OwnerDetached, ReasonCode::Detached);
        self.service.registry.detach();
    }

    /// A connection to the owner's endpoint failed the greeting.
    pub fn rejected(&self) {
        self.note(Event::OwnerRejected, ReasonCode::BadGreeting);
    }

    /// The owner scope in force and what each bound mailbox holds under it. It reads, changes
    /// nothing and records nothing. With no policy or no scope no provider is asked.
    ///
    /// The engine is not held while a provider counts. No new count is started once
    /// [`COUNT_BUDGET_MS`] have passed since this was called.
    pub fn scope(&self) -> ScopeView {
        let service = self.service;
        let started = service.clock.now().as_millis();
        let (revision, census) = match service.engine() {
            Some(engine) => (engine.revision(), engine.census()),
            None => (None, None),
        };
        let Some(census) = census else {
            return ScopeView {
                revision,
                scope: None,
                mailboxes: Vec::new(),
            };
        };
        let applies = service
            .host
            .state()
            .capabilities
            .markers()
            .support(census.scope().kind())
            == ProviderSupport::Supported;
        let mailboxes = census
            .requests()
            .map(|(binding, request)| {
                let elapsed = service.clock.now().as_millis().saturating_sub(started);
                let count = if !applies {
                    Err(Uncounted::Unsupported)
                } else if elapsed >= COUNT_BUDGET_MS {
                    Err(Uncounted::NotCounted)
                } else {
                    match service.provider.count(request) {
                        Ok(count) => Ok(count.get()),
                        Err(MailError::Unsupported) => Err(Uncounted::Unsupported),
                        Err(_) => Err(Uncounted::Unavailable),
                    }
                };
                MailboxCount {
                    alias: binding.alias().as_str().to_owned(),
                    account: binding.account().to_owned(),
                    mailbox: binding.mailbox().to_owned(),
                    count,
                }
            })
            .collect();
        ScopeView {
            revision: Some(census.revision()),
            scope: Some(census.scope().clone()),
            mailboxes,
        }
    }

    /// The requests waiting now.
    pub fn pending(&self) -> Vec<(ApprovalId, Shown)> {
        self.service.registry.waiting()
    }

    /// Approves a waiting request. False if it is not waiting.
    pub fn approve(&self, id: ApprovalId) -> bool {
        let Some(engine) = self.service.engine() else {
            return false;
        };
        self.service
            .registry
            .approve(&engine, id, self.service.clock.as_ref(), |operation| {
                self.answered(id, operation, ReasonCode::Approved);
            })
    }

    /// Denies a waiting request. False if it is not waiting.
    pub fn deny(&self, id: ApprovalId) -> bool {
        self.service
            .registry
            .deny(id, self.service.clock.as_ref(), |operation| {
                self.answered(id, operation, ReasonCode::DeniedByOwner);
            })
    }

    /// Leaves no policy in force. It takes effect whether or not it can be recorded.
    pub fn revoke(&self) {
        // A poisoned lock is recovered: revoking is how the owner makes things safe.
        let mut engine = self
            .service
            .engine
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        self.note(Event::Revoked, ReasonCode::Revoked);
        engine.lock();
        self.service.registry.close_all(Closed::Revoked);
    }

    /// Puts another policy in force, or none if it could not be loaded.
    pub fn replace(&self, candidate: Result<Policy, ()>) -> Replacement {
        // Held until the waiting requests are closed, so that none decided under the new
        // policy is closed with them.
        let mut engine = self
            .service
            .engine
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let replacement = {
            // Held across the change, so that a dispatch the change suppresses is recorded
            // after it.
            let mut log = self.service.audit.hold();
            let replacement = engine.replace(candidate);
            let reason = match replacement {
                Replacement::Installed(_) => ReasonCode::Installed,
                Replacement::Unchanged => ReasonCode::Unchanged,
                Replacement::Locked => ReasonCode::Locked,
            };
            let mut record = Record::new(Event::PolicyReloaded, Actor::Owner, reason);
            if let Replacement::Installed(revision) = replacement {
                record.revision = Some(revision);
            }
            if let Err(error) = log.write(&record, self.service.clock.as_ref()) {
                self.service.report_failure(error.first);
            }
            replacement
        };
        if replacement != Replacement::Unchanged {
            self.service.registry.close_all(Closed::PolicyChanged);
        }
        replacement
    }

    /// What has happened to waiting requests since the last call.
    pub fn events(&self) -> Vec<OwnerEvent> {
        self.service.registry.take_events()
    }

    /// Blocks until the waiting requests have changed or a short bound has passed.
    pub fn changes(&self, seen: u64) -> u64 {
        self.service.registry.changes(seen)
    }

    /// The deciding device.
    pub fn device(&self) -> String {
        self.service
            .engine()
            .map(|engine| engine.device().as_str().to_owned())
            .unwrap_or_default()
    }

    /// How long a request waits, in seconds.
    pub fn wait_s(&self) -> u64 {
        self.service.approval_wait_ms / 1_000
    }

    /// Registers a client and gives its token, which is kept nowhere and not given again. The
    /// file is written before the table, and a client that cannot be recorded is not
    /// registered. The token expires only if `expiry` says after how long.
    pub fn client_add(
        &self,
        name: &str,
        expiry: Option<ExpiryDays>,
    ) -> Result<(ClientName, String), ClientRefusal> {
        let service = self.service;
        let remote = service.remote.as_ref().ok_or(ClientRefusal::HttpOff)?;
        let name = ClientName::parse(name).ok_or(ClientRefusal::BadName)?;
        let mut clients = held(&remote.clients);
        if clients.table.named(name).is_some() {
            return Err(ClientRefusal::NameTaken);
        }
        if clients.table.len() >= MAX_CLIENTS {
            return Err(ClientRefusal::TooManyClients);
        }
        if service.audit.failed() {
            return Err(ClientRefusal::StoreFailed);
        }
        let now = service.clock.unix_seconds();
        // An end the file cannot hold is refused: the next start would refuse the file.
        let expires_at = expiry
            .map(|days| days.end(now).ok_or(ClientRefusal::StoreFailed))
            .transpose()?;
        let token = (clients.new_token)().ok_or(ClientRefusal::StoreFailed)?;
        let mut table = clients.table.clone();
        table.drop_stopped();
        table.add(name, timestamp(now), expires_at, &token);
        table.start(Now {
            unix: now,
            elapsed: service.now(),
        });
        if !(clients.save)(&table.text()) {
            return Err(ClientRefusal::StoreFailed);
        }
        let record = Record::new(
            Event::ClientRegistered,
            Actor::Remote(name),
            ReasonCode::Registered,
        );
        if !service.write(&record) {
            // Best effort: the table in memory, which decides, is left as it was.
            (clients.save)(&clients.table.text());
            return Err(ClientRefusal::StoreFailed);
        }
        clients.table = table;
        Ok((name, token))
    }

    /// The clients, by name.
    pub fn client_list(&self) -> Result<Vec<ListedClient>, ClientRefusal> {
        let remote = self.service.remote.as_ref().ok_or(ClientRefusal::HttpOff)?;
        let clients = held(&remote.clients);
        let limits = held(&remote.limits);
        Ok(clients
            .table
            .iter()
            .map(|client| ListedClient {
                name: client.id.name,
                registered_at: client.registered_at.clone(),
                expires_at: client.expires_at.map(timestamp),
                last_used: limits.last_used(client.id).map(timestamp),
            })
            .collect())
    }

    /// Takes a client's token out of use and closes its waiting requests. It gives how many
    /// those were. Like [`OwnerPort::revoke`], it takes effect whether or not it can be
    /// recorded, and at once even if the file cannot be written: the answer is then
    /// [`ClientRefusal::StoreFailed`], and the client stays in the list, because the next start
    /// would accept it again unless the owner repeats the command.
    pub fn client_revoke(&self, name: &str) -> Result<(ClientName, usize), ClientRefusal> {
        let service = self.service;
        let remote = service.remote.as_ref().ok_or(ClientRefusal::HttpOff)?;
        let name = ClientName::parse(name).ok_or(ClientRefusal::BadName)?;
        // Held so that no call of the client is between its check and its registration.
        let _engine = service
            .engine
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let mut clients = held(&remote.clients);
        let client = clients
            .table
            .named(name)
            .map(|client| client.id)
            .ok_or(ClientRefusal::NoSuchClient)?;
        clients.table.stop(client);
        let mut table = clients.table.clone();
        table.drop_stopped();
        let saved = (clients.save)(&table.text());
        if saved {
            clients.table = table;
        }
        held(&remote.limits).forget(client);
        service.write(&Record::new(
            Event::ClientRevoked,
            Actor::Remote(name),
            ReasonCode::ClientRevoked,
        ));
        let closed = service.registry.close_client(client);
        if saved {
            Ok((name, closed))
        } else {
            Err(ClientRefusal::StoreFailed)
        }
    }

    fn note(&self, event: Event, reason: ReasonCode) {
        self.service
            .write(&Record::new(event, Actor::Owner, reason));
    }

    fn answered(&self, id: ApprovalId, operation: Operation, reason: ReasonCode) {
        let mut record = Record::new(Event::ApprovalAnswered, Actor::Owner, reason);
        record.tool = Some(Tool::of(operation.name()));
        record.approval = Some(id);
        self.service.write(&record);
    }
}

impl<P, H> fmt::Debug for Service<P, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Service(..)")
    }
}
