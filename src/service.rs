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
//! result leaves the core. A reply made from a result that `run` had already released is not
//! recalled, and neither is one already written.
//!
//! **A caller that leaves** (spec 011). A call the policy asks about asks [`Presence`] before
//! the owner is asked, on every step of the wait, and once more after an approval and before the
//! grant is redeemed. **That is the last check for a departed caller.** A caller that leaves
//! after it, while the message is read or the reply written, gets the message read once, and the
//! record says `served`, which means released towards the connection, not delivered.

use std::fmt;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};

use sammy_core::{
    Call, Caller, ClaimedMetadata, Decision, Denial, Disclosure, Engine, Field, HostState,
    MailError, MailProvider, Moment, Operation, OsPermission, Outcome, PendingApproval, Policy,
    PolicyRevision, PreviewError, ProviderCapabilities, ProviderSupport, RawArguments, ReadResult,
    Reason, Replacement, Request, RuleId, SearchResult,
};

use crate::approvals::{ApprovalId, Closed, Event as OwnerEvent, Registry, Shown};
use crate::audit::{
    Actor, AnyWriter, AuditLog, DecisionCode, Event, OutcomeCode, ReasonCode, Record, Tool,
};
use crate::clock::Clock;
use crate::diag;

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
                .with_read(self.read),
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

/// Which connection a call arrived on: the service's own count, from 1. Nothing a client sends
/// is in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallerTag(u64);

impl CallerTag {
    /// The tag of the connection with this ordinal.
    #[must_use]
    pub fn new(ordinal: u64) -> Self {
        Self(ordinal)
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
}

/// What a call's record says, gathered as the call goes on.
struct Note(Record);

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
        }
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
        let mut note = Note(Record::new(
            Event::Call,
            Actor::Local(tag.0),
            ReasonCode::PolicyUnavailable,
        ));
        note.0.tool = Some(Tool::of(tool));
        let reply = match arguments {
            Arguments::Written(arguments) => {
                let asker = Asker { tag, presence };
                self.decide(&mut note, asker, caller, claimed, tool, arguments)
            }
            Arguments::Repeated(field) => self.repeated(&mut note, caller, claimed, tool, field),
        };
        if self.write(&note.0) {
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
                    Ok(dispatch) => ran(note, dispatch.run(&self.provider)),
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
        let shown = match self.shown(asker.tag, &pending) {
            Ok(shown) => shown,
            Err(PreviewError::Failed(error)) => {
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
        let grant = match self.registry.wait(id, self.clock.as_ref(), asker.presence) {
            Ok(grant) => grant,
            Err(Closed::CallerGone) => {
                note.abandoned();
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
            Ok(dispatch) => ran(note, dispatch.run(&self.provider)),
            Err(denial) => {
                note.refused(denial.reason());
                denial.disclosure().into()
            }
        }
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
        let provenance = pending.provenance();
        // An ask always has a rule and a revision.
        let (Some(rule), Some(revision)) = (provenance.rule(), provenance.revision()) else {
            return Err(PreviewError::NotARead);
        };
        Ok(Shown {
            operation: pending.operation(),
            caller: tag.0,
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
    /// The operations this caller may be shown: [`Engine::visible_operations`].
    pub fn visible(&self, caller: &Caller) -> Vec<Operation> {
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
