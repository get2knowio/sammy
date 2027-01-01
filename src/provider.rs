//! Which provider the running service has: the synthetic store, Apple Mail or classic Outlook
//! (specs/007-macos-mail-search/contracts/service-selection.md §4 and
//! specs/008-windows-mail-search/contracts/outlook-provider.md §9). The choice is the owner's,
//! on the command line. This module and `main.rs` are the only places that name the two native
//! providers, and nothing here chooses code by target: each provider's crate says whether it can
//! reach its application in this build.

use std::fmt;

use sammy_core::{
    Authorized, CountRequest, ForOwner, HostState, ItemCount, MailError, MailProvider,
    MessageSummary, OsPermission, ProviderCapabilities, ProviderSupport, ReadRequest, ReadResult,
    SearchRequest, SearchResult,
};
use sammy_mail_apple::{AppleMailProvider, ProcessKey, SystemTransport};
use sammy_mail_memory::MemoryProvider;
use sammy_mail_outlook::{OutlookProvider, Profile};

use crate::service::{Host, MemoryHost};

/// The provider of one run of the service.
pub enum Provider {
    /// The synthetic store.
    Memory(MemoryProvider),
    /// Apple Mail, read only, search only.
    AppleMail(AppleMailProvider<SystemTransport>),
    /// Classic Outlook, read only, search only.
    Outlook(OutlookProvider<sammy_mail_outlook::SystemTransport>),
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

    /// Outlook through the system's transport, for the owner's profile. Nothing is asked of
    /// Outlook here. `None` if the name cannot be a profile's.
    #[must_use]
    pub fn outlook(profile: &str) -> Option<Self> {
        Some(Self::Outlook(OutlookProvider::new(
            sammy_mail_outlook::SystemTransport::new(),
            sammy_mail_outlook::ProcessKey::new(),
            Profile::parse(profile)?,
        )))
    }

    /// How many times `search` or `read` has been entered.
    #[must_use]
    pub fn calls(&self) -> u64 {
        match self {
            Self::Memory(provider) => provider.calls(),
            Self::AppleMail(provider) => provider.calls(),
            Self::Outlook(provider) => provider.calls(),
        }
    }
}

impl fmt::Debug for Provider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Memory(provider) => provider.fmt(f),
            Self::AppleMail(provider) => provider.fmt(f),
            Self::Outlook(provider) => provider.fmt(f),
        }
    }
}

impl MailProvider for Provider {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        match self {
            Self::Memory(provider) => provider.search(request),
            Self::AppleMail(provider) => provider.search(request),
            Self::Outlook(provider) => provider.search(request),
        }
    }

    fn read(&self, request: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        match self {
            Self::Memory(provider) => provider.read(request),
            Self::AppleMail(provider) => provider.read(request),
            Self::Outlook(provider) => provider.read(request),
        }
    }

    fn preview(&self, request: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        match self {
            Self::Memory(provider) => provider.preview(request),
            Self::AppleMail(provider) => provider.preview(request),
            Self::Outlook(provider) => provider.preview(request),
        }
    }

    fn count(&self, request: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        match self {
            Self::Memory(provider) => provider.count(request),
            Self::AppleMail(provider) => provider.count(request),
            Self::Outlook(provider) => provider.count(request),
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
            capabilities: ProviderCapabilities::new(search).with_markers(sammy_mail_apple::MARKERS),
        }
    }
}

/// What the running build of the Outlook provider supports: search where its transport can
/// reach Outlook, and never reading. It says nothing about whether the service can run there
/// (issue #48).
///
/// Windows asks no permission of the user for this, so it is reported as granted. A refusal by
/// Outlook's guard is found when Outlook is first asked, and that call fails with
/// `permission_required` (docs/verification/windows.md).
#[derive(Clone, Copy, Debug, Default)]
pub struct OutlookHost;

impl Host for OutlookHost {
    fn state(&self) -> HostState {
        let search = if sammy_mail_outlook::SUPPORTED {
            ProviderSupport::Supported
        } else {
            ProviderSupport::Unsupported
        };
        HostState {
            os_permission: OsPermission::Granted,
            capabilities: ProviderCapabilities::new(search)
                .with_markers(sammy_mail_outlook::MARKERS),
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
    /// Of Outlook.
    Outlook(OutlookHost),
}

impl Host for ProviderHost {
    fn state(&self) -> HostState {
        match self {
            Self::Memory(host) => host.state(),
            Self::AppleMail(host) => host.state(),
            Self::Outlook(host) => host.state(),
        }
    }
}
