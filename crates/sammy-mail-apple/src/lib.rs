//! Sammy's read-only Apple Mail provider: `mail.search` over the one account and mailbox that the
//! owner's policy binds to the requested alias.
//!
//! **Native support is unverified.** Nothing in this crate has run against Apple Mail. See
//! `docs/verification/macos.md`, which also holds the steps that would verify it.
//!
//! - [`AppleMailProvider`] takes the account and mailbox of the authorized binding, hands them
//!   with one [`FixedScript`] to a [`Transport`], parses a strict answer and applies the
//!   normalization, matching, ordering, tie-break and limit of decision 02 here, in Rust. The
//!   search text is never part of what Mail or the script runner is given.
//! - The script (`src/script.rs`) reads header properties of one mailbox's messages and names
//!   nothing else.
//! - [`SystemTransport`] runs the script with the operating system's script runner, and does so
//!   only on macOS. Elsewhere it answers [`TransportError::Unsupported`] and starts nothing.
//! - `read` and `preview` keep the trait's defaults: this provider cannot read a message
//!   (issue #70).
//! - A mailbox is searched whole or not at all, up to [`MAX_MESSAGES`] (issue #67).
//!
//! What this cannot enforce: the consent macOS gives to whatever sends the events is wide, and
//! is probably given to the program that started Sammy rather than to Sammy (unverified, issues
//! #65 and #66).
//!
//! The crate depends on the policy core alone. It holds no policy and decides nothing.

mod answer;
mod ids;
mod normalize;
mod provider;
mod script;
mod transport;

use std::time::Duration;

pub use ids::{IdSource, ProcessKey};
pub use provider::AppleMailProvider;
pub use script::FixedScript;
pub use transport::{SystemTransport, Target, Transport, TransportError};

/// Whether this build has a transport that can reach Mail: exactly when compiled for macOS.
/// It says nothing about whether Mail is there, running or permitted.
#[cfg(target_os = "macos")]
pub const SUPPORTED: bool = true;
/// Whether this build has a transport that can reach Mail: exactly when compiled for macOS.
/// It says nothing about whether Mail is there, running or permitted.
#[cfg(not(target_os = "macos"))]
pub const SUPPORTED: bool = false;

/// The kinds of owner-scope marker this build applies (spec 015): a mailbox (`container`)
/// exactly where the provider is supported, and a `mark` never.
pub const MARKERS: sammy_core::MarkerSupport = sammy_core::MarkerSupport {
    container: if SUPPORTED {
        sammy_core::ProviderSupport::Supported
    } else {
        sammy_core::ProviderSupport::Unsupported
    },
    mark: sammy_core::ProviderSupport::Unsupported,
};

/// The most messages of a mailbox that are searched. A larger mailbox is unsupported rather
/// than searched in part. The script carries the same number.
pub const MAX_MESSAGES: usize = 5_000;

/// The most bytes read of an answer.
pub const MAX_ANSWER_BYTES: usize = 32 * 1024 * 1024;

/// How long the script runner has for one call. The script carries the same number and ends
/// itself once it has passed, before its next request of Mail (spec 011).
pub const DEADLINE: Duration = Duration::from_secs(30);
