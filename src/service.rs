//! The one place a decision meets a provider. It knows the policy core and a provider, and no
//! wire format.

use std::fmt;

use sammy_core::{
    Call, Caller, ClaimedMetadata, Decision, Disclosure, Engine, Field, HostState, MailError,
    MailProvider, Operation, OsPermission, Outcome, ProviderCapabilities, ProviderSupport,
    RawArguments, SearchResult,
};

/// What the operating system currently permits and the provider supports.
pub trait Host {
    /// The state at the time of one call.
    fn state(&self) -> HostState;
}

/// The host of the in-memory provider: it needs no permission of the operating system and
/// supports search.
#[derive(Clone, Copy, Debug)]
pub struct MemoryHost;

impl Host for MemoryHost {
    fn state(&self) -> HostState {
        HostState {
            os_permission: OsPermission::Granted,
            capabilities: ProviderCapabilities::new(ProviderSupport::Supported),
        }
    }
}

/// What a caller may be told about one call. It carries no reason, rule or revision.
#[derive(Debug)]
pub enum CallReply {
    /// The provider's answer.
    Served(SearchResult),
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

/// An engine, a provider and a host. It has no method that replaces the engine's policy.
pub struct Service<P, H> {
    engine: Engine,
    provider: P,
    host: H,
}

impl<P: MailProvider, H: Host> Service<P, H> {
    /// A service deciding with `engine` and searching with `provider`.
    #[must_use]
    pub fn new(engine: Engine, provider: P, host: H) -> Self {
        Self {
            engine,
            provider,
            host,
        }
    }

    /// The operations this caller may be shown: [`Engine::visible_operations`].
    pub fn visible(&self, caller: &Caller) -> Vec<Operation> {
        self.engine.visible_operations(caller)
    }

    /// One call: [`Engine::decide`], then [`Engine::execute`] for an allow. `tool` is the name
    /// as sent. An "ask" is [`CallReply::Denied`]: there is no interface through which the
    /// owner could approve it.
    pub fn call(
        &self,
        caller: &Caller,
        claimed: &ClaimedMetadata,
        tool: &str,
        arguments: &RawArguments,
    ) -> CallReply {
        let host = self.host.state();
        let decision = self.engine.decide(Call {
            caller,
            claimed,
            operation: tool,
            arguments,
            host: &host,
        });
        match decision {
            Decision::Deny(denial) => denial.disclosure().into(),
            // The pending request is dropped: nothing can execute it.
            Decision::Ask(_) => CallReply::Denied,
            Decision::Allow(permit) => match self.engine.execute(permit, &self.provider) {
                Outcome::Served(result) => CallReply::Served(result),
                Outcome::Refused(denial) => denial.disclosure().into(),
                Outcome::Failed(error) => CallReply::Failed(error),
            },
        }
    }

    /// The provider.
    pub fn provider(&self) -> &P {
        &self.provider
    }
}

impl<P, H> fmt::Debug for Service<P, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Service(..)")
    }
}
