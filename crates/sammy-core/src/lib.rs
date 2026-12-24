//! Sammy's policy core: the one place where a call is decided, and the only path by which a
//! request reaches a mail provider.
//!
//! The engine takes who a call arrived from (as the connection established it), the operation
//! name, the raw arguments, what the operating system permits, what the provider supports and
//! the owner's policy. It answers allow, deny or ask, with the rule and policy revision behind
//! the answer. A [`mail::MailProvider`] accepts only an [`engine::Authorized`] value, which
//! only [`engine::Engine::execute`] creates, after an allow decision and a recheck that the
//! policy has not changed.
//!
//! The crate has no dependency and does no input or output.
//!
//! What the type guarantee does not cover: whoever builds an [`engine::Engine`] chooses its
//! policy, and whoever calls [`caller::VerifiedCaller::local_endpoint`] declares a caller
//! verified. Both are the trusted program. Nor does it bind code in the same process that
//! opts out of the compiler's safety checks or exploits a soundness hole in them.

mod grammar;

pub mod caller;
pub mod decision;
pub mod device;
pub mod engine;
pub mod host;
pub mod mail;
pub mod operation;
pub mod policy;

pub use caller::{Caller, ClaimedMetadata, Profile, VerifiedCaller};
pub use decision::{Decision, Denial, Disclosure, Provenance, Reason};
pub use device::DeviceId;
pub use engine::{Authorized, Call, Engine, Outcome, PendingApproval, Permit, Replacement};
pub use host::{HostState, OsPermission, ProviderCapabilities, ProviderSupport};
pub use mail::{
    Field, InvalidRequest, Limit, MailError, MailProvider, MailboxAlias, MessageId, MessageSummary,
    RawArguments, RawValue, ReceivedAt, SearchRequest, SearchResult, Sender, SubjectNeedle,
};
pub use operation::Operation;
pub use policy::{
    Binding, BindingDraft, Effect, Location, Policy, PolicyDefect, PolicyDraft, PolicyError,
    PolicyRevision, Rule, RuleDraft, RuleId,
};
