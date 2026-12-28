//! Who a call arrived from, as the connection established it, and what it says about itself.

use std::fmt;

/// Who a call arrived from. Only the code that accepts connections decides this; nothing a
/// caller writes is converted into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Caller {
    /// The connection verified the caller.
    Verified(VerifiedCaller),
    /// The connection did not verify the caller. Denied.
    Unknown,
}

/// A caller verified by the connection it arrived on. Opaque: it cannot be built from text,
/// from [`ClaimedMetadata`] or by a struct literal.
///
/// What a caller claims about itself is not an identity. The permitted program takes the
/// identity from the connection and carries the claim beside it:
///
/// ```
/// use sammy_core::caller::{ClaimedMetadata, VerifiedCaller};
///
/// let claimed = ClaimedMetadata::new(Some("owner".to_owned()), None);
/// let verified: VerifiedCaller = VerifiedCaller::local_endpoint();
/// let remote: VerifiedCaller = VerifiedCaller::remote_endpoint();
/// ```
///
/// Where a caller came from cannot be written by hand: each value is made by one of the two
/// functions above, which only the code that accepted the connection calls.
///
/// ```compile_fail,E0451
/// use sammy_core::caller::VerifiedCaller;
///
/// fn another(caller: VerifiedCaller) -> VerifiedCaller {
///     VerifiedCaller { ..caller }
/// }
/// ```
///
/// Converting the claim into an identity does not compile:
///
/// ```compile_fail,E0277
/// use sammy_core::caller::{ClaimedMetadata, VerifiedCaller};
///
/// let claimed = ClaimedMetadata::new(Some("owner".to_owned()), None);
/// let verified: VerifiedCaller = claimed.into();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedCaller {
    origin: Origin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    LocalEndpoint,
    RemoteEndpoint,
}

impl VerifiedCaller {
    /// Only for the code that accepted a connection on the owner-restricted local endpoint.
    ///
    /// The core cannot verify a connection itself, so it trusts whoever calls this. That code
    /// is part of the trusted program.
    #[must_use]
    pub fn local_endpoint() -> Self {
        Self {
            origin: Origin::LocalEndpoint,
        }
    }

    /// Only for the code that accepted a request on the owner-restricted remote endpoint and
    /// has itself verified the credential the request carried. Trusted as
    /// [`VerifiedCaller::local_endpoint`] is.
    #[must_use]
    pub fn remote_endpoint() -> Self {
        Self {
            origin: Origin::RemoteEndpoint,
        }
    }

    /// The set of grants this caller receives.
    pub fn profile(&self) -> Profile {
        match self.origin {
            Origin::LocalEndpoint => Profile::Local,
            Origin::RemoteEndpoint => Profile::Remote,
        }
    }
}

/// The set of grants a verified caller receives.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// The one owner-controlled, least-privilege profile shared by all local callers.
    Local,
    /// The one profile shared by all remote callers. It grants nothing until the owner writes
    /// a rule for it.
    Remote,
}

/// What a caller says about itself. Unverified, carried for display only, and never read by a
/// decision. It has no conversion to or from an identity.
#[derive(Clone, PartialEq, Eq)]
pub struct ClaimedMetadata {
    name: Option<String>,
    version: Option<String>,
}

impl ClaimedMetadata {
    /// Nothing claimed.
    #[must_use]
    pub fn none() -> Self {
        Self::new(None, None)
    }

    /// The client name and version as the client sent them.
    #[must_use]
    pub fn new(name: Option<String>, version: Option<String>) -> Self {
        Self { name, version }
    }

    /// The claimed name. Do not use it to decide anything.
    pub fn unverified_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The claimed version. Do not use it to decide anything.
    pub fn unverified_version(&self) -> Option<&str> {
        self.version.as_deref()
    }
}

impl fmt::Debug for ClaimedMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClaimedMetadata(<redacted>)")
    }
}
