//! What the operating system currently permits and what the mail provider supports. Both are
//! inputs of each call: the core asks nothing and no default exists.

use crate::operation::Operation;

/// The operating system's permission for the adapter's native access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OsPermission {
    /// Currently granted.
    Granted,
    /// Missing, refused or withdrawn.
    Missing,
}

/// Whether the provider on this platform can perform an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderSupport {
    /// The provider can perform it.
    Supported,
    /// The provider cannot.
    Unsupported,
}

/// What the provider supports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderCapabilities {
    search: ProviderSupport,
    read: ProviderSupport,
}

impl ProviderCapabilities {
    /// A provider that searches, or does not, and cannot read.
    #[must_use]
    pub fn new(search: ProviderSupport) -> Self {
        Self {
            search,
            read: ProviderSupport::Unsupported,
        }
    }

    /// The same, saying whether the provider can read a message.
    #[must_use]
    pub fn with_read(self, read: ProviderSupport) -> Self {
        Self { read, ..self }
    }

    /// `Unsupported` for every operation no provider method exists for.
    pub fn support(&self, operation: Operation) -> ProviderSupport {
        match operation {
            Operation::MailSearch => self.search,
            Operation::MailRead => self.read,
            Operation::MailSend => ProviderSupport::Unsupported,
        }
    }
}

/// The device's state at the time of one call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostState {
    /// The operating system's permission.
    pub os_permission: OsPermission,
    /// What the provider supports.
    pub capabilities: ProviderCapabilities,
}

#[cfg(test)]
mod tests {
    use super::{ProviderCapabilities, ProviderSupport};
    use crate::operation::Operation;

    #[test]
    fn reading_is_supported_only_when_the_host_says_so_and_sending_never() {
        use ProviderSupport::{Supported, Unsupported};
        for search in [Supported, Unsupported] {
            let capabilities = ProviderCapabilities::new(search);
            assert_eq!(capabilities.support(Operation::MailSearch), search);
            assert_eq!(capabilities.support(Operation::MailRead), Unsupported);
            for read in [Supported, Unsupported] {
                let capabilities = capabilities.with_read(read);
                assert_eq!(capabilities.support(Operation::MailSearch), search);
                assert_eq!(capabilities.support(Operation::MailRead), read);
                assert_eq!(capabilities.support(Operation::MailSend), Unsupported);
            }
        }
    }
}
