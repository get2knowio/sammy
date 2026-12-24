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
}

impl ProviderCapabilities {
    /// `search` is the only operation a provider has a method for.
    #[must_use]
    pub fn new(search: ProviderSupport) -> Self {
        Self { search }
    }

    /// `Unsupported` for every operation no provider method exists for.
    pub fn support(&self, operation: Operation) -> ProviderSupport {
        match operation {
            Operation::MailSearch => self.search,
            Operation::MailRead | Operation::MailSend => ProviderSupport::Unsupported,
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
    fn reserved_operations_are_never_supported() {
        for search in [ProviderSupport::Supported, ProviderSupport::Unsupported] {
            let capabilities = ProviderCapabilities::new(search);
            assert_eq!(capabilities.support(Operation::MailSearch), search);
            for reserved in [Operation::MailRead, Operation::MailSend] {
                assert_eq!(capabilities.support(reserved), ProviderSupport::Unsupported);
            }
        }
    }
}
