//! Sammy's policy core: the one place where a call is decided, and the only path by which a
//! request reaches a mail provider.
//!
//! The engine takes who a call arrived from (as the connection established it), the operation
//! name, the raw arguments, what the operating system permits, what the provider supports and
//! the owner's policy. It answers allow, deny or ask, with the rule and policy revision behind
//! the answer. A [`mail::MailProvider`] reads or searches only for an [`engine::Authorized`]
//! value, which only [`engine::Dispatch::run`] creates. A dispatch comes from an allow decision
//! ([`engine::Engine::begin`]) or from the owner's grant of an ask ([`engine::Engine::redeem`]).
//!
//! What the types guarantee: a grant is bound to the caller, the device, the operation, the
//! normalized arguments, the account and mailbox, the rule, the policy revision and an expiry,
//! and is used at most once. The policy is rechecked immediately before the provider is called
//! and again before its result leaves the core; a result produced after a revocation is
//! dropped. A result that `run` has already returned is not recalled. The sender and subject
//! of a waiting read can be looked up for the owner with a separate authority that reaches no
//! body ([`engine::ForOwner`]).
//!
//! The crate has no dependency and does no input or output. It reads no clock.
//!
//! What the type guarantee does not cover: whoever builds an [`engine::Engine`] chooses its
//! policy, whoever calls [`caller::VerifiedCaller::local_endpoint`] declares a caller
//! verified, and whoever passes a [`Moment`] tells the core the time. All three are the
//! trusted program. Nor does it bind code in the same process that opts out of the compiler's
//! safety checks or exploits a soundness hole in them.

mod grammar;

pub mod caller;
pub mod clock;
pub mod decision;
pub mod device;
pub mod engine;
pub mod host;
pub mod mail;
pub mod operation;
pub mod policy;
pub mod scope;

pub use caller::{Caller, ClaimedMetadata, Profile, VerifiedCaller};
pub use clock::Moment;
pub use decision::{Decision, Denial, Disclosure, Provenance, Reason};
pub use device::DeviceId;
pub use engine::{
    Authorized, Call, Census, Dispatch, Engine, ForOwner, Grant, Outcome, PendingApproval, Permit,
    Preview, PreviewError, Replacement,
};
pub use host::{HostState, OsPermission, ProviderCapabilities, ProviderSupport};
pub use mail::{
    CountRequest, Field, InvalidRequest, Limit, MailError, MailProvider, MailboxAlias, MessageBody,
    MessageId, MessageSummary, RawArguments, RawValue, ReadRequest, ReadResult, ReceivedAt,
    Request, SearchRequest, SearchResult, Sender, SubjectNeedle,
};
pub use operation::Operation;
pub use policy::{
    Binding, BindingDraft, Effect, Location, Policy, PolicyDefect, PolicyDraft, PolicyError,
    PolicyRevision, Rule, RuleDraft, RuleId,
};
pub use scope::{
    ItemCount, Marker, MarkerKind, MarkerSupport, Observed, OwnerScope, OwnerScopeDraft,
};
