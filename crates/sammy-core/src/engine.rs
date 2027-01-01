//! The decision point and the only path to a provider.
//!
//! [`Permit`], [`PendingApproval`], [`Grant`], [`Dispatch`], [`Authorized`], [`ForOwner`] and
//! [`Preview`] are defined in this file, with no child module: their private fields are what
//! seals them, and privacy is by module.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::caller::{Caller, ClaimedMetadata, Profile};
use crate::clock::Moment;
use crate::decision::{Decision, Denial, Provenance, Reason};
use crate::device::DeviceId;
use crate::host::{HostState, OsPermission, ProviderSupport};
use crate::mail::{
    COUNT, CountRequest, InvalidRequest, MailError, MailProvider, MailboxAlias, MessageSummary,
    RawArguments, ReadRequest, ReadResult, Request, SearchRequest, SearchResult,
};
use crate::operation::Operation;
use crate::policy::{Binding, Effect, Policy, PolicyRevision, Rule, RuleId};
use crate::scope::{ItemCount, OwnerScope};

/// One call to decide.
///
/// Each part of a call has its own type, so that one cannot be mistaken for another.
///
/// A mailbox alias is checked text (CF-13):
///
/// ```
/// use sammy_core::{Call, MailboxAlias};
///
/// fn fill(given: Call<'_>, text: &str, checked: MailboxAlias) {
///     let _: (Call<'_>, MailboxAlias) = (given, checked);
/// }
/// ```
///
/// Text is not one:
///
/// ```compile_fail,E0308
/// use sammy_core::{Call, MailboxAlias};
///
/// fn fill(given: Call<'_>, text: &str, checked: MailboxAlias) {
///     let _: (Call<'_>, MailboxAlias) = (given, text);
/// }
/// ```
///
/// A limit is checked (CF-14):
///
/// ```
/// use sammy_core::{Call, Limit};
///
/// fn fill(given: Call<'_>, number: u8, checked: Limit) {
///     let _: (Call<'_>, Limit) = (given, checked);
/// }
/// ```
///
/// A number is not one:
///
/// ```compile_fail,E0308
/// use sammy_core::{Call, Limit};
///
/// fn fill(given: Call<'_>, number: u8, checked: Limit) {
///     let _: (Call<'_>, Limit) = (given, number);
/// }
/// ```
///
/// The host reports both facts (CF-15):
///
/// ```
/// use sammy_core::{Call, HostState, OsPermission, ProviderCapabilities, ProviderSupport};
///
/// fn fill(given: Call<'_>, os: OsPermission, support: ProviderSupport, capabilities: ProviderCapabilities) {
///     let host = HostState { os_permission: os, capabilities };
///     let _ = Call { host: &host, ..given };
/// }
/// ```
///
/// What the provider supports is not what the system permits:
///
/// ```compile_fail,E0308
/// use sammy_core::{Call, HostState, OsPermission, ProviderCapabilities, ProviderSupport};
///
/// fn fill(given: Call<'_>, os: OsPermission, support: ProviderSupport, capabilities: ProviderCapabilities) {
///     let host = HostState { os_permission: support, capabilities };
///     let _ = Call { host: &host, ..given };
/// }
/// ```
///
/// The caller comes from the trusted path (CF-16):
///
/// ```
/// use sammy_core::{Call, Caller, DeviceId};
///
/// fn fill(given: Call<'_>, device: &DeviceId, caller: &Caller) {
///     let _ = Call { caller, ..given };
/// }
/// ```
///
/// A device is not a caller:
///
/// ```compile_fail,E0308
/// use sammy_core::{Call, Caller, DeviceId};
///
/// fn fill(given: Call<'_>, device: &DeviceId, caller: &Caller) {
///     let _ = Call { caller: device, ..given };
/// }
/// ```
pub struct Call<'a> {
    /// Who the connection says is calling.
    pub caller: &'a Caller,
    /// What the caller says about itself. Never read by a decision.
    pub claimed: &'a ClaimedMetadata,
    /// The operation name as sent.
    pub operation: &'a str,
    /// The arguments as sent.
    pub arguments: &'a RawArguments,
    /// The device's state now.
    pub host: &'a HostState,
}

impl fmt::Debug for Call<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The operation name is what the caller sent, so it is not printed either.
        f.write_str("Call(<redacted>)")
    }
}

/// Every engine in this process has its own identity, so that a permit is worth nothing to
/// any engine but the one that issued it.
static NEXT_ENGINE: AtomicU64 = AtomicU64::new(0);

/// The one place a call is decided.
///
/// An engine cannot be cloned: a copy would share the identity that binds its permits.
pub struct Engine {
    device: DeviceId,
    state: State,
    /// Advances on every change of state. Permits, pending approvals and grants record it;
    /// pending approvals and dispatches also share it, so that they can tell a change made
    /// while a provider runs.
    generation: Arc<AtomicU64>,
    instance: u64,
}

enum State {
    InForce(Policy),
    /// No policy is in force. Remembers the last one that was.
    Locked(Option<Policy>),
}

/// What [`Engine::replace`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Replacement {
    /// This revision is now in force.
    Installed(PolicyRevision),
    /// The candidate is identical to the policy in force.
    Unchanged,
    /// No policy is in force; every call is denied.
    Locked,
}

/// The result of a dispatch.
///
/// A suppressed outcome holds why, and no result (CF-25). Its denial can be read:
///
/// ```
/// use sammy_core::{Denial, Outcome};
///
/// fn look(outcome: Outcome) {
///     if let Outcome::Suppressed(denial) = outcome {
///         let _: Denial = denial;
///     }
/// }
/// ```
///
/// No message can be taken out of it:
///
/// ```compile_fail,E0308
/// use sammy_core::{Outcome, ReadResult};
///
/// fn look(outcome: Outcome) {
///     if let Outcome::Suppressed(denial) = outcome {
///         let _: ReadResult = denial;
///     }
/// }
/// ```
pub enum Outcome {
    /// The provider answered a search.
    Served(SearchResult),
    /// The provider answered a read.
    Read(ReadResult),
    /// The provider was not called.
    Refused(Denial),
    /// The provider was called and failed. Nothing is released.
    Failed(MailError),
    /// The provider was called, and the policy changed before its result could be released.
    /// The result was dropped.
    Suppressed(Denial),
}

impl fmt::Debug for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Served(result) => f.debug_tuple("Served").field(result).finish(),
            Self::Read(result) => f.debug_tuple("Read").field(result).finish(),
            Self::Refused(denial) => f.debug_tuple("Refused").field(denial).finish(),
            Self::Failed(error) => f.debug_tuple("Failed").field(error).finish(),
            Self::Suppressed(denial) => f.debug_tuple("Suppressed").field(denial).finish(),
        }
    }
}

/// What an allow decision yields: authority to dispatch one request once.
///
/// A permit can be held and given back to the engine (CF-8):
///
/// ```
/// use sammy_core::Permit;
///
/// fn handle(given: Permit) -> Permit {
///     given
/// }
/// ```
///
/// Nothing outside the engine can write one down:
///
/// ```compile_fail,E0451
/// use sammy_core::Permit;
///
/// fn handle(given: Permit) -> Permit {
///     Permit { operation: given.operation(), provenance: given.provenance().clone(), ..given }
/// }
/// ```
///
/// One permit is dispatched once (CF-9):
///
/// ```
/// use sammy_core::{Engine, MailProvider, Permit};
///
/// fn dispatch<P: MailProvider>(engine: &Engine, permit: Permit, provider: &P) {
///     let first = permit;
///     let _ = engine.execute(first, provider);
/// }
/// ```
///
/// It cannot be copied to be dispatched again:
///
/// ```compile_fail,E0599
/// use sammy_core::{Engine, MailProvider, Permit};
///
/// fn dispatch<P: MailProvider>(engine: &Engine, permit: Permit, provider: &P) {
///     let first = permit.clone();
///     let _ = engine.execute(first, provider);
/// }
/// ```
pub struct Permit {
    operation: Operation,
    request: Request,
    binding: Binding,
    rule: RuleId,
    revision: PolicyRevision,
    provenance: Provenance,
    scope: Option<OwnerScope>,
    instance: u64,
    generation: u64,
}

impl Permit {
    /// The permitted operation.
    pub fn operation(&self) -> Operation {
        self.operation
    }

    /// Where the decision came from.
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
}

impl fmt::Debug for Permit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Permit")
            .field("operation", &self.operation)
            .field("provenance", &self.provenance)
            .finish_non_exhaustive()
    }
}

/// What an ask decision yields: the exact request, waiting for the owner. It executes nothing.
///
/// Only a permit is executed (CF-10):
///
/// ```
/// use sammy_core::{Engine, MailProvider, PendingApproval, Permit};
///
/// fn run<P: MailProvider>(engine: &Engine, pending: PendingApproval, permit: Permit, provider: &P) {
///     let _ = engine.execute(permit, provider);
/// }
/// ```
///
/// A pending approval is not one:
///
/// ```compile_fail,E0308
/// use sammy_core::{Engine, MailProvider, PendingApproval, Permit};
///
/// fn run<P: MailProvider>(engine: &Engine, pending: PendingApproval, permit: Permit, provider: &P) {
///     let _ = engine.execute(pending, provider);
/// }
/// ```
pub struct PendingApproval {
    operation: Operation,
    request: Request,
    binding: Binding,
    rule: RuleId,
    revision: PolicyRevision,
    caller: Caller,
    claimed: ClaimedMetadata,
    provenance: Provenance,
    scope: Option<OwnerScope>,
    instance: u64,
    /// The generation this was decided under, and its engine's counter to compare it with.
    generation: u64,
    current: Arc<AtomicU64>,
}

impl PendingApproval {
    /// The operation asked for.
    pub fn operation(&self) -> Operation {
        self.operation
    }

    /// The exact request an approval would cover.
    pub fn request(&self) -> &Request {
        &self.request
    }

    /// The account and mailbox the request's alias was bound to when the call was decided.
    pub fn binding(&self) -> &Binding {
        &self.binding
    }

    /// The owner scope of the policy the call was decided under, for the owner's display.
    pub fn scope(&self) -> Option<&OwnerScope> {
        self.scope.as_ref()
    }

    /// Who asked.
    pub fn caller(&self) -> &Caller {
        &self.caller
    }

    /// What the caller said about itself, to be shown as unverified.
    pub fn claimed(&self) -> &ClaimedMetadata {
        &self.claimed
    }

    /// Where the decision came from.
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// As [`Engine::preview`], for a host that must not hold the engine while the provider
    /// runs: like a [`Dispatch`], it rechecks the engine's generation itself, before the
    /// provider is called and again before the preview is released.
    pub fn preview<P: MailProvider + ?Sized>(&self, provider: &P) -> Result<Preview, PreviewError> {
        self.unchanged()?;
        let Request::Read(request) = &self.request else {
            return Err(PreviewError::NotARead);
        };
        let found = provider.preview(ForOwner {
            request,
            binding: &self.binding,
            scope: self.scope.as_ref(),
        });
        self.unchanged()?;
        let message = found.map_err(PreviewError::Failed)?;
        if message.id() != request.id() || !in_scope(self.scope.as_ref(), &message) {
            return Err(PreviewError::Failed(MailError::ProviderFailure));
        }
        Ok(Preview { message })
    }

    /// How many items of the request's own binding are in scope, for the owner's display. The
    /// provider's count, which the core cannot check. As [`PendingApproval::preview`], it
    /// rechecks the generation before the provider is called and again before the number is
    /// released. Without an owner scope the provider is not asked.
    pub fn count<P: MailProvider + ?Sized>(&self, provider: &P) -> Result<ItemCount, PreviewError> {
        self.unchanged()?;
        let Some(scope) = self.scope.as_ref() else {
            return Err(PreviewError::Failed(MailError::Unsupported));
        };
        let found = provider.count(ForOwner {
            request: &COUNT,
            binding: &self.binding,
            scope: Some(scope),
        });
        self.unchanged()?;
        found.map_err(PreviewError::Failed)
    }

    fn unchanged(&self) -> Result<(), PreviewError> {
        if self.current.load(Ordering::SeqCst) == self.generation {
            return Ok(());
        }
        let denial = Denial::new(Reason::PolicyChanged, self.provenance.clone());
        Err(PreviewError::Refused(denial))
    }
}

impl fmt::Debug for PendingApproval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingApproval")
            .field("operation", &self.operation)
            .field("provenance", &self.provenance)
            .finish_non_exhaustive()
    }
}

/// What the owner's approval yields: authority to dispatch one request, once, until it expires.
/// It holds the caller, the device, the operation, the normalized arguments, the account and
/// mailbox, the rule, the policy revision and the expiry, and only [`Engine::approve`] creates
/// it. [`Engine::redeem`] takes it by value.
///
/// A grant can be held and handed on (CF-17):
///
/// ```
/// use sammy_core::Grant;
///
/// fn handle(given: Grant) -> Grant {
///     given
/// }
/// ```
///
/// Nothing outside the engine can write one down:
///
/// ```compile_fail,E0451
/// use sammy_core::Grant;
///
/// fn handle(given: Grant) -> Grant {
///     Grant { operation: given.operation(), provenance: given.provenance().clone(), ..given }
/// }
/// ```
///
/// One grant is redeemed (CF-18):
///
/// ```
/// use sammy_core::{Call, Engine, Grant, Moment};
///
/// fn redeem(engine: &Engine, grant: Grant, call: Call<'_>, now: Moment) {
///     let first = grant;
///     let _ = engine.redeem(first, call, now);
/// }
/// ```
///
/// It cannot be copied to be redeemed again:
///
/// ```compile_fail,E0599
/// use sammy_core::{Call, Engine, Grant, Moment};
///
/// fn redeem(engine: &Engine, grant: Grant, call: Call<'_>, now: Moment) {
///     let first = grant.clone();
///     let _ = engine.redeem(first, call, now);
/// }
/// ```
///
/// A grant is what is redeemed (CF-19):
///
/// ```
/// use sammy_core::{Call, Engine, Grant, Moment, PendingApproval};
///
/// fn redeem(engine: &Engine, pending: PendingApproval, grant: Grant, call: Call<'_>, now: Moment) {
///     let _ = engine.redeem(grant, call, now);
/// }
/// ```
///
/// A pending approval is not one:
///
/// ```compile_fail,E0308
/// use sammy_core::{Call, Engine, Grant, Moment, PendingApproval};
///
/// fn redeem(engine: &Engine, pending: PendingApproval, grant: Grant, call: Call<'_>, now: Moment) {
///     let _ = engine.redeem(pending, call, now);
/// }
/// ```
///
/// A grant is used once (CF-20):
///
/// ```
/// use sammy_core::{Call, Engine, Grant, Moment};
///
/// fn redeem(engine: &Engine, grant: Grant, call: Call<'_>, now: Moment) {
///     let _ = engine.redeem(grant, call, now);
/// }
/// ```
///
/// Redeeming takes it away:
///
/// ```compile_fail,E0382
/// use sammy_core::{Call, Engine, Grant, Moment};
///
/// fn redeem(engine: &Engine, grant: Grant, call: Call<'_>, now: Moment) {
///     let _ = engine.redeem(grant, call, now);
///     let _ = grant.expires_at();
/// }
/// ```
pub struct Grant {
    caller: Caller,
    operation: Operation,
    request: Request,
    binding: Binding,
    rule: RuleId,
    revision: PolicyRevision,
    provenance: Provenance,
    scope: Option<OwnerScope>,
    instance: u64,
    generation: u64,
    expires_at: Moment,
}

impl Grant {
    /// How long a grant lives. Fixed here, so that no host chooses it.
    pub const LIFETIME_MS: u64 = 30_000;

    /// The approved operation.
    pub fn operation(&self) -> Operation {
        self.operation
    }

    /// Where the decision that asked came from.
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// The first moment at which the grant is no longer good.
    pub fn expires_at(&self) -> Moment {
        self.expires_at
    }
}

impl fmt::Debug for Grant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grant")
            .field("operation", &self.operation)
            .field("provenance", &self.provenance)
            .finish_non_exhaustive()
    }
}

/// An authorized request on its way to the provider. It borrows nothing from the engine, so it
/// can be run with no lock on the engine held, and it rechecks the engine's generation itself,
/// before the provider is called and again before its result is released. Only
/// [`Engine::begin`] and [`Engine::redeem`] create it.
///
/// A dispatch can be held and handed on (CF-21):
///
/// ```
/// use sammy_core::Dispatch;
///
/// fn handle(given: Dispatch) -> Dispatch {
///     given
/// }
/// ```
///
/// Nothing outside the engine can write one down:
///
/// ```compile_fail,E0451
/// use sammy_core::Dispatch;
///
/// fn handle(given: Dispatch) -> Dispatch {
///     Dispatch { provenance: given.provenance().clone(), ..given }
/// }
/// ```
///
/// One dispatch runs once (CF-22):
///
/// ```
/// use sammy_core::{Dispatch, MailProvider};
///
/// fn run<P: MailProvider>(dispatch: Dispatch, provider: &P) {
///     let first = dispatch;
///     let _ = first.run(provider);
/// }
/// ```
///
/// It cannot be copied to run again:
///
/// ```compile_fail,E0599
/// use sammy_core::{Dispatch, MailProvider};
///
/// fn run<P: MailProvider>(dispatch: Dispatch, provider: &P) {
///     let first = dispatch.clone();
///     let _ = first.run(provider);
/// }
/// ```
pub struct Dispatch {
    request: Request,
    binding: Binding,
    rule: RuleId,
    revision: PolicyRevision,
    provenance: Provenance,
    scope: Option<OwnerScope>,
    /// The generation this was begun under, and the engine's counter to compare it with.
    generation: u64,
    current: Arc<AtomicU64>,
}

impl Dispatch {
    /// The operation being dispatched.
    pub fn operation(&self) -> Operation {
        self.request.operation()
    }

    /// Where the decision came from.
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    fn changed(&self) -> Option<Denial> {
        (self.current.load(Ordering::SeqCst) != self.generation)
            .then(|| Denial::new(Reason::PolicyChanged, self.provenance.clone()))
    }

    fn authorized<'a, R>(&'a self, request: &'a R) -> Authorized<'a, R> {
        Authorized {
            request,
            binding: &self.binding,
            rule: &self.rule,
            revision: self.revision,
            scope: self.scope.as_ref(),
        }
    }

    /// Calls the provider: the only path to it, but for a preview.
    ///
    /// A policy changed since the dispatch was begun refuses it without a call. A search
    /// result longer than the authorized limit, a read result for another message, or, under
    /// an owner scope, an answer holding any item that was not reported as carrying the
    /// authorized marker, is a provider failure and none of it is released. A policy changed
    /// while the provider ran drops whatever it answered with, unless it failed.
    pub fn run<P: MailProvider + ?Sized>(self, provider: &P) -> Outcome {
        if let Some(denial) = self.changed() {
            return Outcome::Refused(denial);
        }
        let outcome = match &self.request {
            Request::Search(request) => match provider.search(self.authorized(request)) {
                Ok(result)
                    if result.messages().len() > usize::from(request.limit().get())
                        || !(result.messages().iter())
                            .all(|message| in_scope(self.scope.as_ref(), message)) =>
                {
                    Outcome::Failed(MailError::ProviderFailure)
                }
                Ok(result) => Outcome::Served(result),
                Err(error) => Outcome::Failed(error),
            },
            Request::Read(request) => match provider.read(self.authorized(request)) {
                Ok(result)
                    if result.message().id() != request.id()
                        || !in_scope(self.scope.as_ref(), result.message()) =>
                {
                    Outcome::Failed(MailError::ProviderFailure)
                }
                Ok(result) => Outcome::Read(result),
                Err(error) => Outcome::Failed(error),
            },
        };
        match self.changed() {
            Some(denial) if !matches!(outcome, Outcome::Failed(_)) => Outcome::Suppressed(denial),
            _ => outcome,
        }
    }
}

impl fmt::Debug for Dispatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dispatch")
            .field("operation", &self.operation())
            .field("provenance", &self.provenance)
            .finish_non_exhaustive()
    }
}

/// An authority for the owner's display: to look up the four fields of the one message a
/// waiting read names, or to count the items in scope in one bound mailbox. It is not an
/// [`Authorized`] value and converts to and from nothing; only [`Engine::preview`],
/// [`PendingApproval::preview`], [`PendingApproval::count`] and a [`Census`] create it.
///
/// A provider previews with it (CF-23):
///
/// ```
/// use sammy_core::{ForOwner, MailProvider, ReadRequest};
///
/// fn call<P: MailProvider>(provider: &P, given: ForOwner<'_, ReadRequest>) {
///     let _ = provider.preview(given);
/// }
/// ```
///
/// It does not read with it:
///
/// ```compile_fail,E0308
/// use sammy_core::{ForOwner, MailProvider, ReadRequest};
///
/// fn call<P: MailProvider>(provider: &P, given: ForOwner<'_, ReadRequest>) {
///     let _ = provider.read(given);
/// }
/// ```
pub struct ForOwner<'call, R> {
    request: &'call R,
    binding: &'call Binding,
    scope: Option<&'call OwnerScope>,
}

impl<'call, R> ForOwner<'call, R> {
    /// The request waiting for the owner.
    pub fn request(&self) -> &'call R {
        self.request
    }

    /// The account and mailbox its alias was bound to. A provider looks here and nowhere else.
    pub fn binding(&self) -> &'call Binding {
        self.binding
    }

    /// The owner scope in the policy the waiting request was decided under. A provider applies
    /// it as for a read.
    pub fn scope(&self) -> Option<&'call OwnerScope> {
        self.scope
    }
}

impl<R> fmt::Debug for ForOwner<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForOwner(<redacted>)")
    }
}

/// What a preview found: one message's four fields, for the owner and no one else. It is not
/// a search result or a read result and converts to neither (CF-24).
///
/// Its message can be shown:
///
/// ```
/// use sammy_core::{MessageSummary, Preview};
///
/// fn show(preview: &Preview) -> &MessageSummary {
///     preview.message()
/// }
/// ```
///
/// It is not a read's answer:
///
/// ```compile_fail,E0277
/// use sammy_core::{Preview, ReadResult};
///
/// fn answer(preview: Preview) -> ReadResult {
///     preview.into()
/// }
/// ```
pub struct Preview {
    message: MessageSummary,
}

impl Preview {
    /// The message's four fields. Untrusted text.
    pub fn message(&self) -> &MessageSummary {
        &self.message
    }
}

impl fmt::Debug for Preview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Preview(<redacted>)")
    }
}

/// What to count for the owner: the scope in force and, for each binding of that policy, one
/// authority to count it. Only [`Engine::census`] builds one. It owns what it holds, so that a
/// host need not hold the engine while a provider counts.
///
/// A host can take one and ask a provider:
///
/// ```
/// use sammy_core::{Census, MailProvider};
///
/// fn count<P: MailProvider>(census: &Census, provider: &P) {
///     for (_, request) in census.requests() {
///         let _ = provider.count(request);
///     }
/// }
/// ```
///
/// It cannot write one down:
///
/// ```compile_fail,E0451
/// use sammy_core::{Census, OwnerScope, PolicyRevision};
///
/// fn make(revision: PolicyRevision, scope: OwnerScope) -> Census {
///     Census { revision, scope, bindings: Vec::new() }
/// }
/// ```
pub struct Census {
    revision: PolicyRevision,
    scope: OwnerScope,
    bindings: Vec<Binding>,
}

impl Census {
    /// The revision of the policy it was taken from.
    pub fn revision(&self) -> PolicyRevision {
        self.revision
    }

    /// That policy's owner scope.
    pub fn scope(&self) -> &OwnerScope {
        &self.scope
    }

    /// Each binding, in the policy's order, with the authority to count it under the scope.
    pub fn requests(&self) -> impl Iterator<Item = (&Binding, ForOwner<'_, CountRequest>)> {
        self.bindings.iter().map(|binding| {
            let request = ForOwner {
                request: &COUNT,
                binding,
                scope: Some(&self.scope),
            };
            (binding, request)
        })
    }
}

impl fmt::Debug for Census {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Census")
            .field("revision", &self.revision)
            .finish_non_exhaustive()
    }
}

/// Why there is no preview.
#[derive(Debug)]
pub enum PreviewError {
    /// The pending request is no longer current.
    Refused(Denial),
    /// The pending request is not a read. No provider was called.
    NotARead,
    /// The provider failed, or answered with another message.
    Failed(MailError),
}

/// The only thing a provider searches or reads for. It borrows from the dispatch that created
/// it, and only [`Dispatch::run`] creates it. It has no `Clone`, `Default`, `From` or public
/// field.
///
/// A provider can read it and hand it on (CF-1):
///
/// ```
/// use sammy_core::{Authorized, SearchRequest};
///
/// fn handle<'a>(given: Authorized<'a, SearchRequest>) -> Authorized<'a, SearchRequest> {
///     given
/// }
/// ```
///
/// Nothing outside the engine can write one down:
///
/// ```compile_fail,E0451
/// use sammy_core::{Authorized, SearchRequest};
///
/// fn handle<'a>(given: Authorized<'a, SearchRequest>) -> Authorized<'a, SearchRequest> {
///     Authorized {
///         request: given.request(),
///         binding: given.binding(),
///         rule: given.rule(),
///         revision: given.revision(),
///         scope: given.scope(),
///     }
/// }
/// ```
///
/// The same program (CF-2):
///
/// ```
/// use sammy_core::{Authorized, SearchRequest};
///
/// fn handle<'a>(given: Authorized<'a, SearchRequest>) -> Authorized<'a, SearchRequest> {
///     given
/// }
/// ```
///
/// There is no default one:
///
/// ```compile_fail,E0277
/// use sammy_core::{Authorized, SearchRequest};
///
/// fn handle<'a>(given: Authorized<'a, SearchRequest>) -> Authorized<'a, SearchRequest> {
///     Default::default()
/// }
/// ```
///
/// With a validated request at hand (CF-3):
///
/// ```
/// use sammy_core::{Authorized, SearchRequest};
///
/// fn handle<'a>(
///     request: &'a SearchRequest,
///     given: Authorized<'a, SearchRequest>,
/// ) -> Authorized<'a, SearchRequest> {
///     given
/// }
/// ```
///
/// A valid request is not an authorized one, and does not convert into one:
///
/// ```compile_fail,E0277
/// use sammy_core::{Authorized, SearchRequest};
///
/// fn handle<'a>(
///     request: &'a SearchRequest,
///     given: Authorized<'a, SearchRequest>,
/// ) -> Authorized<'a, SearchRequest> {
///     request.into()
/// }
/// ```
///
/// A provider uses what it was given (CF-4):
///
/// ```
/// use sammy_core::{Authorized, MailError, MailProvider, SearchRequest, SearchResult};
///
/// struct Provider;
///
/// impl MailProvider for Provider {
///     fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
///         let kept = given;
///         let _ = kept.request();
///         Ok(SearchResult::new(Vec::new()))
///     }
/// }
/// ```
///
/// It cannot copy the authority:
///
/// ```compile_fail,E0599
/// use sammy_core::{Authorized, MailError, MailProvider, SearchRequest, SearchResult};
///
/// struct Provider;
///
/// impl MailProvider for Provider {
///     fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
///         let kept = given.clone();
///         let _ = kept.request();
///         Ok(SearchResult::new(Vec::new()))
///     }
/// }
/// ```
///
/// A provider with a place to keep things (CF-5):
///
/// ```
/// use std::cell::RefCell;
///
/// use sammy_core::{Authorized, MailError, MailProvider, SearchRequest, SearchResult};
///
/// struct Provider {
///     kept: RefCell<Option<Authorized<'static, SearchRequest>>>,
/// }
///
/// impl MailProvider for Provider {
///     fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
///         *self.kept.borrow_mut() = None;
///         Ok(SearchResult::new(Vec::new()))
///     }
/// }
/// ```
///
/// The authority cannot outlive the call:
///
/// ```compile_fail,E0521
/// use std::cell::RefCell;
///
/// use sammy_core::{Authorized, MailError, MailProvider, SearchRequest, SearchResult};
///
/// struct Provider {
///     kept: RefCell<Option<Authorized<'static, SearchRequest>>>,
/// }
///
/// impl MailProvider for Provider {
///     fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
///         *self.kept.borrow_mut() = Some(given);
///         Ok(SearchResult::new(Vec::new()))
///     }
/// }
/// ```
pub struct Authorized<'call, R> {
    request: &'call R,
    binding: &'call Binding,
    rule: &'call RuleId,
    revision: PolicyRevision,
    scope: Option<&'call OwnerScope>,
}

impl<'call, R> Authorized<'call, R> {
    /// The request that was allowed.
    pub fn request(&self) -> &'call R {
        self.request
    }

    /// The account and mailbox the request's alias is bound to, in the policy that allowed it.
    ///
    /// A provider searches this and nothing else. One that kept its own copy of the bindings
    /// could search the old mailbox after the owner binds the alias to another.
    pub fn binding(&self) -> &'call Binding {
        self.binding
    }

    /// The rule that allowed it.
    pub fn rule(&self) -> &'call RuleId {
        self.rule
    }

    /// The policy revision it was allowed under.
    pub fn revision(&self) -> PolicyRevision {
        self.revision
    }

    /// The owner scope of that policy. A provider given one considers only items that carry
    /// its marker now, and reports on each item it returns what it saw
    /// ([`MessageSummary::observed`]). The authorization is the only place it comes from.
    pub fn scope(&self) -> Option<&'call OwnerScope> {
        self.scope
    }
}

impl<R> fmt::Debug for Authorized<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Authorized")
            .field("rule", &self.rule)
            .field("revision", &self.revision)
            .finish_non_exhaustive()
    }
}

/// Whether the provider of this call can apply the kind of marker of the scope. With no
/// scope there is nothing to apply.
fn applies(host: &HostState, scope: Option<&OwnerScope>) -> bool {
    scope.is_none_or(|scope| {
        host.capabilities.markers().support(scope.kind()) == ProviderSupport::Supported
    })
}

/// Whether the item may be released under the scope: there is none, or the provider reported
/// that the item carries exactly the authorized marker. The report is compared and not
/// verified: a provider that reports what it did not look at passes.
fn in_scope(scope: Option<&OwnerScope>, message: &MessageSummary) -> bool {
    scope.is_none_or(|scope| scope.is_reported_by(message.observation()))
}

impl Engine {
    /// An engine with `policy` in force on `device`.
    #[must_use]
    pub fn new(device: DeviceId, policy: Policy) -> Self {
        Self::with_state(device, State::InForce(policy))
    }

    /// An engine with no policy in force: it denies every call.
    #[must_use]
    pub fn locked(device: DeviceId) -> Self {
        Self::with_state(device, State::Locked(None))
    }

    fn with_state(device: DeviceId, state: State) -> Self {
        Self {
            device,
            state,
            generation: Arc::new(AtomicU64::new(0)),
            instance: NEXT_ENGINE.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// The deciding device.
    pub fn device(&self) -> &DeviceId {
        &self.device
    }

    fn in_force(&self) -> Option<&Policy> {
        match &self.state {
            State::InForce(policy) => Some(policy),
            State::Locked(_) => None,
        }
    }

    /// The revision in force; `None` while locked.
    pub fn revision(&self) -> Option<PolicyRevision> {
        self.in_force().map(Policy::revision)
    }

    /// The owner's alias bindings; empty while locked. For checking a configuration: a provider
    /// takes the mailbox to search from [`Authorized::binding`], never from a copy of these.
    pub fn bindings(&self) -> &[Binding] {
        self.in_force().map_or(&[], Policy::bindings)
    }

    /// Leaves no policy in force, remembering the last one: what a failed load does, as an
    /// act of the owner. Every earlier permit, pending approval, grant and dispatch is void.
    pub fn lock(&mut self) -> Replacement {
        self.replace(Err::<Policy, ()>(()))
    }

    /// Replaces the policy. Takes the *result* of loading one, so that a failed load cannot be
    /// forgotten.
    ///
    /// A valid policy with a higher revision is installed. A policy identical to the one in
    /// force changes nothing. A refused load, or different content at the same or a lower
    /// revision, leaves no policy in force until a higher revision, or the last policy that
    /// was in force, arrives. Every outcome but [`Replacement::Unchanged`] voids all earlier
    /// permits, pending approvals, grants and dispatches.
    pub fn replace<E>(&mut self, candidate: Result<Policy, E>) -> Replacement {
        let accepted = match (&self.state, candidate) {
            (State::InForce(current), Ok(policy)) if policy == *current => {
                return Replacement::Unchanged;
            }
            (State::InForce(last), Ok(policy)) => {
                (policy.revision() > last.revision()).then_some(policy)
            }
            (State::Locked(Some(last)), Ok(policy)) => {
                (policy == *last || policy.revision() > last.revision()).then_some(policy)
            }
            (State::Locked(None), Ok(policy)) => Some(policy),
            (_, Err(_)) => None,
        };
        // With `&mut self` no decision runs beside this; a dispatch that is running sees it.
        self.generation.fetch_add(1, Ordering::SeqCst);
        match accepted {
            Some(policy) => {
                let revision = policy.revision();
                self.state = State::InForce(policy);
                Replacement::Installed(revision)
            }
            None => {
                let last = match std::mem::replace(&mut self.state, State::Locked(None)) {
                    State::InForce(policy) => Some(policy),
                    State::Locked(last) => last,
                };
                self.state = State::Locked(last);
                Replacement::Locked
            }
        }
    }

    /// The operations this caller may be shown, in the order of [`Operation::ALL`]: exactly
    /// those a call would not be refused as "no such operation". Being shown grants nothing.
    pub fn visible_operations(&self, caller: &Caller) -> Vec<Operation> {
        let (Caller::Verified(caller), Some(policy)) = (caller, self.in_force()) else {
            return Vec::new();
        };
        Operation::ALL
            .into_iter()
            .filter(|operation| granted(rules_of(policy, caller.profile()), *operation).is_ok())
            .collect()
    }

    /// Decides one call. It calls no provider and never reads what the caller claims.
    ///
    /// The checks are made in this order and the first that fails is the outcome: the caller is
    /// verified; a policy is in force; the operation is known; it is granted at all; the
    /// arguments are valid; the rules matching them allow or ask; the provider supports it
    /// and can apply the kind of marker of the policy's owner scope, if it has one; the
    /// operating system permits it.
    pub fn decide(&self, call: Call<'_>) -> Decision {
        let deny = |reason, revision, rule: Option<&RuleId>| {
            Decision::Deny(self.denial(reason, revision, rule.cloned()))
        };

        let Caller::Verified(verified) = call.caller else {
            return deny(Reason::UnknownCaller, None, None);
        };
        let Some(policy) = self.in_force() else {
            return deny(Reason::PolicyUnavailable, None, None);
        };
        let revision = policy.revision();
        let Some(operation) = Operation::parse(call.operation) else {
            return deny(Reason::UnknownOperation, Some(revision), None);
        };
        let rules = rules_of(policy, verified.profile());
        if let Err((reason, rule)) = granted(rules, operation) {
            return deny(reason, Some(revision), rule);
        }
        // No contract, so never allowed: `granted` has refused it already.
        let Some(request) = request_of(operation, call.arguments) else {
            return deny(Reason::OperationUnavailable, Some(revision), None);
        };
        let request = match request {
            Ok(request) => request,
            Err(invalid) => {
                return deny(Reason::InvalidRequest(invalid.field), Some(revision), None);
            }
        };
        let (effect, rule) = match resolve(rules, operation, request.mailbox()) {
            Some(rule) if rule.effect() == Effect::Deny => {
                return deny(Reason::DeniedByRule, Some(revision), Some(rule.id()));
            }
            Some(rule) => (rule.effect(), rule.id()),
            None => return deny(Reason::NoMatchingRule, Some(revision), None),
        };
        if call.host.capabilities.support(operation) == ProviderSupport::Unsupported
            || !applies(call.host, policy.owner_scope())
        {
            return deny(Reason::Unsupported, Some(revision), Some(rule));
        }
        if call.host.os_permission != OsPermission::Granted {
            return deny(Reason::PermissionRequired, Some(revision), Some(rule));
        }

        // A search rule names only declared aliases, but a read rule names none and so matches
        // any alias: one the owner has not bound is denied here.
        let mut bindings = policy.bindings().iter();
        let Some(binding) = bindings.find(|b| b.alias() == request.mailbox()) else {
            return deny(Reason::NoMatchingRule, Some(revision), None);
        };

        let provenance = Provenance::new(self.device.clone(), Some(revision), Some(rule.clone()));
        if effect == Effect::Allow {
            Decision::Allow(Permit {
                operation,
                request,
                binding: binding.clone(),
                rule: rule.clone(),
                revision,
                provenance,
                scope: policy.owner_scope().cloned(),
                instance: self.instance,
                generation: self.current(),
            })
        } else {
            Decision::Ask(PendingApproval {
                operation,
                request,
                binding: binding.clone(),
                rule: rule.clone(),
                revision,
                caller: call.caller.clone(),
                claimed: call.claimed.clone(),
                provenance,
                scope: policy.owner_scope().cloned(),
                instance: self.instance,
                generation: self.current(),
                current: Arc::clone(&self.generation),
            })
        }
    }

    /// Turns a permit into a dispatch, rechecking that this engine issued it and that the
    /// policy it was decided under is still in force.
    pub fn begin(&self, permit: Permit) -> Result<Dispatch, Denial> {
        if !self.is_live(permit.instance, permit.generation) {
            return Err(self.denial(
                Reason::PolicyChanged,
                Some(permit.revision),
                Some(permit.rule),
            ));
        }
        Ok(Dispatch {
            request: permit.request,
            binding: permit.binding,
            rule: permit.rule,
            revision: permit.revision,
            provenance: permit.provenance,
            scope: permit.scope,
            generation: permit.generation,
            current: Arc::clone(&self.generation),
        })
    }

    /// [`Engine::begin`], then [`Dispatch::run`], for a host that has no need to release the
    /// engine while the provider runs.
    ///
    /// The host state is not looked at again: a permit does not expire, so dispatch it at once.
    pub fn execute<P: MailProvider + ?Sized>(&self, permit: Permit, provider: &P) -> Outcome {
        match self.begin(permit) {
            Ok(dispatch) => dispatch.run(provider),
            Err(denial) => Outcome::Refused(denial),
        }
    }

    /// The owner's approval of a pending request: a grant that expires
    /// [`Grant::LIFETIME_MS`] after `now`. It calls no provider, and takes the pending request
    /// by value, so that one request yields at most one grant. The caller of this function is
    /// the host's owner-only interface; the core cannot tell who asked it.
    pub fn approve(&self, pending: PendingApproval, now: Moment) -> Result<Grant, Denial> {
        if !self.is_current(&pending) {
            return Err(self.denial(
                Reason::PolicyChanged,
                Some(pending.revision),
                Some(pending.rule),
            ));
        }
        Ok(Grant {
            caller: pending.caller,
            operation: pending.operation,
            request: pending.request,
            binding: pending.binding,
            rule: pending.rule,
            revision: pending.revision,
            provenance: pending.provenance,
            scope: pending.scope,
            instance: pending.instance,
            generation: pending.generation,
            expires_at: Moment::from_millis(now.as_millis().saturating_add(Grant::LIFETIME_MS)),
        })
    }

    /// Consumes a grant for the call that asked, immediately before dispatch. In this order:
    /// this engine issued it and the policy has not changed; it has not expired; the call has
    /// the grant's caller and operation and its arguments validate to the grant's request; the
    /// provider supports the operation and the kind of marker of the grant's scope; the
    /// operating system permits it. The first failure is the denial and no provider is called.
    /// The grant is consumed whatever the outcome, and what the caller claims is not read.
    pub fn redeem(&self, grant: Grant, call: Call<'_>, now: Moment) -> Result<Dispatch, Denial> {
        let refuse =
            |reason| Err(self.denial(reason, Some(grant.revision), Some(grant.rule.clone())));
        if !self.is_live(grant.instance, grant.generation) {
            return refuse(Reason::PolicyChanged);
        }
        if now >= grant.expires_at {
            return refuse(Reason::GrantExpired);
        }
        if *call.caller != grant.caller
            || Operation::parse(call.operation) != Some(grant.operation)
            || request_of(grant.operation, call.arguments).as_ref()
                != Some(&Ok(grant.request.clone()))
        {
            return refuse(Reason::GrantMismatch);
        }
        if call.host.capabilities.support(grant.operation) == ProviderSupport::Unsupported
            || !applies(call.host, grant.scope.as_ref())
        {
            return refuse(Reason::Unsupported);
        }
        if call.host.os_permission != OsPermission::Granted {
            return refuse(Reason::PermissionRequired);
        }
        Ok(Dispatch {
            request: grant.request,
            binding: grant.binding,
            rule: grant.rule,
            revision: grant.revision,
            provenance: grant.provenance,
            scope: grant.scope,
            generation: grant.generation,
            current: Arc::clone(&self.generation),
        })
    }

    /// What the owner may ask a provider to count: nothing while locked or while the policy in
    /// force has no owner scope.
    pub fn census(&self) -> Option<Census> {
        let policy = self.in_force()?;
        Some(Census {
            revision: policy.revision(),
            scope: policy.owner_scope()?.clone(),
            bindings: policy.bindings().to_vec(),
        })
    }

    /// Looks up the four fields of the message a pending read names, for the owner to see
    /// before answering. It returns no body, is confined to the bound mailbox, and leaves the
    /// pending request as it was.
    pub fn preview<P: MailProvider + ?Sized>(
        &self,
        pending: &PendingApproval,
        provider: &P,
    ) -> Result<Preview, PreviewError> {
        if !self.is_current(pending) {
            return Err(PreviewError::Refused(self.denial(
                Reason::PolicyChanged,
                Some(pending.revision),
                Some(pending.rule.clone()),
            )));
        }
        pending.preview(provider)
    }

    /// Whether a pending approval could still be approved: this engine made it and the policy
    /// has not changed since.
    pub fn is_current(&self, pending: &PendingApproval) -> bool {
        self.is_live(pending.instance, pending.generation)
    }

    fn current(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    fn is_live(&self, instance: u64, generation: u64) -> bool {
        instance == self.instance && generation == self.current()
    }

    fn denial(
        &self,
        reason: Reason,
        revision: Option<PolicyRevision>,
        rule: Option<RuleId>,
    ) -> Denial {
        Denial::new(reason, Provenance::new(self.device.clone(), revision, rule))
    }
}

impl fmt::Debug for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Engine")
            .field("device", &self.device)
            .field("revision", &self.revision())
            .field("generation", &self.current())
            .finish_non_exhaustive()
    }
}

/// The validated request of an operation that has a contract; `None` for one that has none.
fn request_of(
    operation: Operation,
    arguments: &RawArguments,
) -> Option<Result<Request, InvalidRequest>> {
    match operation {
        Operation::MailSearch => Some(SearchRequest::from_raw(arguments).map(Request::Search)),
        Operation::MailRead => Some(ReadRequest::from_raw(arguments).map(Request::Read)),
        Operation::MailSend => None,
    }
}

/// The rules that decide for a caller of this profile. No rule of one list is ever read for
/// the other's caller.
fn rules_of(policy: &Policy, profile: Profile) -> &[Rule] {
    // Exhaustive on purpose: a new profile must not silently receive another's grants.
    match profile {
        Profile::Local => policy.rules(),
        Profile::Remote => policy.remote_rules(),
    }
}

/// Whether the operation is granted at all by these rules, whatever the arguments: no rule
/// denies the whole of it, some rule allows or asks for it, and it has a request contract.
fn granted(rules: &[Rule], operation: Operation) -> Result<(), (Reason, Option<&RuleId>)> {
    let mut rules = rules.iter().filter(|r| r.operation() == operation);
    let denies_all = |r: &&Rule| r.effect() == Effect::Deny && r.mailboxes().is_none();
    if let Some(rule) = rules.clone().find(denies_all) {
        return Err((Reason::OperationDenied, Some(rule.id())));
    }
    if !rules.any(|r| r.effect() != Effect::Deny) {
        return Err((Reason::OperationNotGranted, None));
    }
    if !operation.has_request_contract() {
        return Err((Reason::OperationUnavailable, None));
    }
    Ok(())
}

/// The rule that decides a validated request: among the matching rules the most restrictive
/// effect wins (deny, then ask, then allow), and of those the first written. The effect never
/// depends on the order of the rules.
fn resolve<'a>(
    rules: &'a [Rule],
    operation: Operation,
    mailbox: &MailboxAlias,
) -> Option<&'a Rule> {
    let matching = |effect| {
        rules.iter().find(move |rule| {
            rule.operation() == operation
                && rule.effect() == effect
                && rule
                    .mailboxes()
                    .is_none_or(|aliases| aliases.contains(mailbox))
        })
    };
    matching(Effect::Deny)
        .or_else(|| matching(Effect::Ask))
        .or_else(|| matching(Effect::Allow))
}
