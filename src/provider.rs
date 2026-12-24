//! Which provider the running service has: the synthetic store or Apple Mail
//! (specs/007-macos-mail-search/contracts/service-selection.md §4). The choice is the owner's,
//! on the command line. This module and `main.rs` are the only places that name the Apple Mail
//! provider, and nothing here chooses code by target: the provider's crate says whether it can
//! reach Mail in this build.

use std::fmt;

use sammy_core::{
    Authorized, ForOwner, HostState, MailError, MailProvider, MessageSummary, OsPermission,
    ProviderCapabilities, ProviderSupport, ReadRequest, ReadResult, SearchRequest, SearchResult,
};
use sammy_mail_apple::{AppleMailProvider, ProcessKey, SystemTransport};
use sammy_mail_memory::MemoryProvider;

use crate::service::{Host, MemoryHost};

/// The provider of one run of the service.
pub enum Provider {
    /// The synthetic store.
    Memory(MemoryProvider),
    /// Apple Mail, read only, search only.
    AppleMail(AppleMailProvider<SystemTransport>),
}

impl Provider {
    /// Apple Mail through the system's transport. Nothing is asked of Mail here.
    #[must_use]
    pub fn apple_mail() -> Self {
        Self::AppleMail(AppleMailProvider::new(
            SystemTransport::new(),
            ProcessKey::new(),
        ))
    }

    /// How many times `search` or `read` has been entered.
    #[must_use]
    pub fn calls(&self) -> u64 {
        match self {
            Self::Memory(provider) => provider.calls(),
            Self::AppleMail(provider) => provider.calls(),
        }
    }
}

impl fmt::Debug for Provider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Memory(provider) => provider.fmt(f),
            Self::AppleMail(provider) => provider.fmt(f),
        }
    }
}

impl MailProvider for Provider {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        match self {
            Self::Memory(provider) => provider.search(request),
            Self::AppleMail(provider) => provider.search(request),
        }
    }

    fn read(&self, request: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        match self {
            Self::Memory(provider) => provider.read(request),
            Self::AppleMail(provider) => provider.read(request),
        }
    }

    fn preview(&self, request: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        match self {
            Self::Memory(provider) => provider.preview(request),
            Self::AppleMail(provider) => provider.preview(request),
        }
    }
}

/// What the running build of the Apple Mail provider supports: search where the transport can
/// reach Mail, and never reading.
///
/// The operating system's permission is reported as granted because it cannot be asked
/// without asking the owner, or running code this program does not have. A missing consent is
/// found when Mail is first asked, and that call fails with `permission_required`
/// (issue #69; docs/verification/macos.md).
#[derive(Clone, Copy, Debug, Default)]
pub struct AppleMailHost;

impl Host for AppleMailHost {
    fn state(&self) -> HostState {
        let search = if sammy_mail_apple::SUPPORTED {
            ProviderSupport::Supported
        } else {
            ProviderSupport::Unsupported
        };
        HostState {
            os_permission: OsPermission::Granted,
            capabilities: ProviderCapabilities::new(search),
        }
    }
}

/// The host that goes with the provider.
#[derive(Clone, Copy, Debug)]
pub enum ProviderHost {
    /// Of the synthetic store.
    Memory(MemoryHost),
    /// Of Apple Mail.
    AppleMail(AppleMailHost),
}

impl Host for ProviderHost {
    fn state(&self) -> HostState {
        match self {
            Self::Memory(host) => host.state(),
            Self::AppleMail(host) => host.state(),
        }
    }
}
