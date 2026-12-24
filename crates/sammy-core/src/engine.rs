//! The decision point and the only path to a provider.
//!
//! [`Permit`], [`PendingApproval`] and [`Authorized`] are defined in this file, with no child
//! module: their private fields are what seals them, and privacy is by module.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::caller::{Caller, ClaimedMetadata, Profile};
use crate::decision::{Decision, Denial, Provenance, Reason};
use crate::device::DeviceId;
use crate::host::{HostState, OsPermission, ProviderSupport};
use crate::mail::{MailError, MailProvider, RawArguments, SearchRequest, SearchResult};
use crate::operation::Operation;
use crate::policy::{Binding, Effect, Policy, PolicyRevision, Rule, RuleId};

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
    /// Advances on every change of state. Permits and pending approvals record it.
    generation: u64,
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

/// The result of dispatching a permit.
pub enum Outcome {
    /// The provider answered.
    Served(SearchResult),
    /// The provider was not called.
    Refused(Denial),
    /// The provider was called and failed. Nothing is released.
    Failed(MailError),
}

impl fmt::Debug for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Served(result) => f.debug_tuple("Served").field(result).finish(),
            Self::Refused(denial) => f.debug_tuple("Refused").field(denial).finish(),
            Self::Failed(error) => f.debug_tuple("Failed").field(error).finish(),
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
    request: SearchRequest,
    binding: Binding,
    rule: RuleId,
    revision: PolicyRevision,
    provenance: Provenance,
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
    request: SearchRequest,
    caller: Caller,
    claimed: ClaimedMetadata,
    provenance: Provenance,
    instance: u64,
    generation: u64,
}

impl PendingApproval {
    /// The operation asked for.
    pub fn operation(&self) -> Operation {
        self.operation
    }

    /// The exact request an approval would cover.
    pub fn request(&self) -> &SearchRequest {
        &self.request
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
}

impl fmt::Debug for PendingApproval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingApproval")
            .field("operation", &self.operation)
            .field("provenance", &self.provenance)
            .finish_non_exhaustive()
    }
}

/// The only thing a provider accepts. It borrows from the dispatch that created it, and
/// only [`Engine::execute`] creates it. It has no `Clone`, `Default`, `From` or public field.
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
}

impl<R> fmt::Debug for Authorized<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Authorized")
            .field("rule", &self.rule)
            .field("revision", &self.revision)
            .finish_non_exhaustive()
    }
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
            generation: 0,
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

    /// Replaces the policy. Takes the *result* of loading one, so that a failed load cannot be
    /// forgotten.
    ///
    /// A valid policy with a higher revision is installed. A policy identical to the one in
    /// force changes nothing. A refused load, or different content at the same or a lower
    /// revision, leaves no policy in force until a higher revision, or the last policy that
    /// was in force, arrives. Every outcome but [`Replacement::Unchanged`] voids all earlier
    /// permits and pending approvals.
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
        self.generation = self.generation.wrapping_add(1);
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
            .filter(|operation| granted(policy, caller.profile(), *operation).is_ok())
            .collect()
    }

    /// Decides one call. It calls no provider and never reads what the caller claims.
    ///
    /// The checks are made in this order and the first that fails is the outcome: the caller is
    /// verified; a policy is in force; the operation is known; it is granted at all; the
    /// arguments are valid; the rules matching them allow or ask; the provider supports it;
    /// the operating system permits it.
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
        if let Err((reason, rule)) = granted(policy, verified.profile(), operation) {
            return deny(reason, Some(revision), rule);
        }
        let request = match operation {
            Operation::MailSearch => SearchRequest::from_raw(call.arguments),
            // No contract, so never allowed: `granted` has refused these already.
            Operation::MailRead | Operation::MailSend => {
                return deny(Reason::OperationUnavailable, Some(revision), None);
            }
        };
        let request = match request {
            Ok(request) => request,
            Err(invalid) => {
                return deny(Reason::InvalidRequest(invalid.field), Some(revision), None);
            }
        };
        let (effect, rule) = match resolve(policy.rules(), operation, &request) {
            Some(rule) if rule.effect() == Effect::Deny => {
                return deny(Reason::DeniedByRule, Some(revision), Some(rule.id()));
            }
            Some(rule) => (rule.effect(), rule.id()),
            None => return deny(Reason::NoMatchingRule, Some(revision), None),
        };
        if call.host.capabilities.support(operation) == ProviderSupport::Unsupported {
            return deny(Reason::Unsupported, Some(revision), Some(rule));
        }
        if call.host.os_permission != OsPermission::Granted {
            return deny(Reason::PermissionRequired, Some(revision), Some(rule));
        }

        // `Policy::new` accepts no rule for an undeclared alias, so there always is one.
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
                instance: self.instance,
                generation: self.generation,
            })
        } else {
            Decision::Ask(PendingApproval {
                operation,
                request,
                caller: call.caller.clone(),
                claimed: call.claimed.clone(),
                provenance,
                instance: self.instance,
                generation: self.generation,
            })
        }
    }

    /// Dispatches a permit: the only path to a provider.
    ///
    /// Immediately before the call it rechecks that this engine issued the permit and that the
    /// policy it was decided under is still in force. Otherwise it refuses with
    /// [`Reason::PolicyChanged`] without calling the provider. A result longer than the
    /// authorized limit is a provider failure and none of it is released.
    ///
    /// The host state is not looked at again: a permit does not expire, so dispatch it at once.
    pub fn execute<P: MailProvider + ?Sized>(&self, permit: Permit, provider: &P) -> Outcome {
        if !self.is_live(permit.instance, permit.generation) {
            return Outcome::Refused(self.denial(
                Reason::PolicyChanged,
                Some(permit.revision),
                Some(permit.rule),
            ));
        }
        let authorized = Authorized {
            request: &permit.request,
            binding: &permit.binding,
            rule: &permit.rule,
            revision: permit.revision,
        };
        match provider.search(authorized) {
            Ok(result) if result.messages().len() > usize::from(permit.request.limit().get()) => {
                Outcome::Failed(MailError::ProviderFailure)
            }
            Ok(result) => Outcome::Served(result),
            Err(error) => Outcome::Failed(error),
        }
    }

    /// Whether a pending approval could still be approved: this engine made it and the policy
    /// has not changed since.
    pub fn is_current(&self, pending: &PendingApproval) -> bool {
        self.is_live(pending.instance, pending.generation)
    }

    fn is_live(&self, instance: u64, generation: u64) -> bool {
        instance == self.instance && generation == self.generation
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
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

/// Whether the operation is granted at all to the profile, whatever the arguments: no rule
/// denies the whole of it, some rule allows or asks for it, and it has a request contract.
fn granted(
    policy: &Policy,
    profile: Profile,
    operation: Operation,
) -> Result<(), (Reason, Option<&RuleId>)> {
    // Exhaustive on purpose: a second profile must not silently receive the local grants.
    match (policy.profile(), profile) {
        (Profile::Local, Profile::Local) => {}
    }
    let mut rules = policy.rules().iter().filter(|r| r.operation() == operation);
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
    request: &SearchRequest,
) -> Option<&'a Rule> {
    let matching = |effect| {
        rules.iter().find(move |rule| {
            rule.operation() == operation
                && rule.effect() == effect
                && rule
                    .mailboxes()
                    .is_none_or(|aliases| aliases.contains(request.mailbox()))
        })
    };
    matching(Effect::Deny)
        .or_else(|| matching(Effect::Ask))
        .or_else(|| matching(Effect::Allow))
}
