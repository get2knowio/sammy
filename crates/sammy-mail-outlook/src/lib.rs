//! Sammy's read-only classic Outlook provider: `mail.search` over the one store and folder that
//! the owner's policy binds to the requested alias, in the one profile the owner named.
//!
//! **Native support is unverified.** Nothing in this crate has run against Outlook. See
//! `docs/verification/windows.md`, which also holds the steps that would verify it.
//!
//! - [`OutlookProvider`] checks the form of the authorized binding (a store fingerprint and a
//!   folder identifier), hands them and the [`Profile`] with one [`FixedScript`] to a
//!   [`Transport`], parses a strict answer and applies the normalization, matching, ordering,
//!   tie-break and limit of decision 02 here, in Rust. The search text is never part of what
//!   Outlook or PowerShell is given.
//! - The script (`src/script.rs`) reads six header columns of a read-only table of one folder
//!   and names nothing else.
//! - [`SystemTransport`] runs the script with Windows PowerShell, and does so only on Windows.
//!   Elsewhere it answers [`TransportError::Unsupported`] and starts nothing.
//! - `read` and `preview` keep the trait's defaults: this provider cannot read a message.
//! - A folder is searched whole or not at all, up to [`MAX_MESSAGES`].
//!
//! The service does not run on Windows yet (issue #48), so no agent can reach Outlook through
//! Sammy.
//!
//! What this cannot enforce: Outlook gives a program of the signed-in user no narrower grant
//! than its whole object model, and PowerShell is a general interpreter. The script's fixed text
//! is the only thing that keeps Sammy's use narrow.
//!
//! The crate depends on the policy core alone. It holds no policy and decides nothing.

mod answer;
mod ids;
mod normalize;
mod profile;
mod provider;
mod script;
mod transport;

use std::time::Duration;

pub use ids::{IdSource, ProcessKey};
pub use profile::Profile;
pub use provider::OutlookProvider;
pub use script::FixedScript;
pub use transport::{SystemTransport, Target, Transport, TransportError};

/// Whether this build has a transport that can reach Outlook: exactly when compiled for
/// Windows. It says nothing about whether Outlook is there, running or permitted, nor about
/// whether the service can run there.
#[cfg(target_os = "windows")]
pub const SUPPORTED: bool = true;
/// Whether this build has a transport that can reach Outlook: exactly when compiled for
/// Windows. It says nothing about whether Outlook is there, running or permitted, nor about
/// whether the service can run there.
#[cfg(not(target_os = "windows"))]
pub const SUPPORTED: bool = false;

/// The kinds of owner-scope marker this build applies (spec 015): neither.
pub const MARKERS: sammy_core::MarkerSupport = sammy_core::MarkerSupport {
    container: sammy_core::ProviderSupport::Unsupported,
    mark: sammy_core::ProviderSupport::Unsupported,
};

/// The most messages of a folder that are searched. A larger folder is unsupported rather than
/// searched in part. The script carries the same number.
pub const MAX_MESSAGES: usize = 5_000;

/// The most bytes read of an answer.
pub const MAX_ANSWER_BYTES: usize = 48 * 1024 * 1024;

/// How long the helper has for one call, its start included.
pub const DEADLINE: Duration = Duration::from_secs(30);
