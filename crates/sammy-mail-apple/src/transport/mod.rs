//! The one seam between the provider and Mail. Everything above [`Transport`] is the same code
//! on every platform; the only real implementation runs a program on macOS.
//!
//! This is the only file of the crate, besides the `SUPPORTED` constant, that chooses code by
//! target.

// The runner is part of the product on macOS alone. Other Unix targets compile it for this
// crate's unit tests, so that its deadline and bound are tested on them too.
#[cfg(any(target_os = "macos", all(unix, test)))]
mod runner;
#[cfg(target_os = "macos")]
mod system;

use std::fmt;

use crate::script::FixedScript;

/// Carries the fixed script and a target to Mail and brings back the bytes of the answer.
pub trait Transport {
    /// Runs the script once for this target.
    fn run(&self, script: &FixedScript, target: &Target<'_>) -> Result<Vec<u8>, TransportError>;
}

/// Why no answer was obtained. It holds no text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportError {
    /// This platform has no way to run the script.
    Unsupported,
    /// The program that runs the script could not be started.
    NotStarted,
    /// No complete answer within the deadline.
    TimedOut,
    /// The answer was longer than the bound.
    TooLarge,
}

/// The account and mailbox of one authorized binding: the only values that accompany the
/// script. Only the provider builds one.
pub struct Target<'a> {
    account: &'a str,
    mailbox: &'a str,
}

impl<'a> Target<'a> {
    pub(crate) fn new(account: &'a str, mailbox: &'a str) -> Self {
        Self { account, mailbox }
    }

    /// Mail's identifier for the account, as the owner bound it.
    #[must_use]
    pub fn account(&self) -> &'a str {
        self.account
    }

    /// The mailbox's name within the account, as the owner bound it.
    #[must_use]
    pub fn mailbox(&self) -> &'a str {
        self.mailbox
    }

    /// The script's two arguments. The prefixes keep a value that begins with `-` from being
    /// read as an option, and let the script check what it was given.
    #[must_use]
    pub fn arguments(&self) -> [String; 2] {
        [format!("a:{}", self.account), format!("m:{}", self.mailbox)]
    }
}

impl fmt::Debug for Target<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Target(<redacted>)")
    }
}

/// The transport that reaches Mail. It exists on every target and works only on macOS;
/// elsewhere it starts nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemTransport;

impl SystemTransport {
    /// The system transport.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Transport for SystemTransport {
    #[cfg(target_os = "macos")]
    fn run(&self, script: &FixedScript, target: &Target<'_>) -> Result<Vec<u8>, TransportError> {
        system::run(script, target)
    }

    #[cfg(not(target_os = "macos"))]
    fn run(&self, _script: &FixedScript, _target: &Target<'_>) -> Result<Vec<u8>, TransportError> {
        Err(TransportError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::Target;

    /// A35: the arguments are the two values, prefixed and otherwise unchanged.
    #[test]
    fn a35_the_arguments_are_the_values_prefixed() {
        let mailbox = "Ünïcødé ✓ "
            .repeat(26)
            .chars()
            .take(256)
            .collect::<String>();
        let target = Target::new("-x y", &mailbox);
        assert_eq!(
            target.arguments(),
            ["a:-x y".to_owned(), format!("m:{mailbox}")]
        );
        assert_eq!((target.account(), target.mailbox()), ("-x y", &*mailbox));
    }

    /// J5.
    #[test]
    fn j5_printing_a_target_shows_nothing_it_holds() {
        let target = Target::new("acct-SEED-41", "Box-SEED-52");
        assert_eq!(format!("{target:?}"), "Target(<redacted>)");
    }

    /// T08.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn t08_off_macos_the_system_transport_is_unsupported() {
        use super::{SystemTransport, Transport, TransportError};
        use crate::script::FixedScript;

        let supported = crate::SUPPORTED;
        assert!(!supported);
        let target = Target::new("account", "INBOX");
        assert_eq!(
            SystemTransport::new().run(&FixedScript::search(), &target),
            Err(TransportError::Unsupported)
        );
    }

    /// T09. The system transport is named and not run.
    #[cfg(target_os = "macos")]
    #[test]
    fn t09_on_macos_the_system_transport_is_supported_and_not_run() {
        let supported = crate::SUPPORTED;
        assert!(supported);
        let _ = super::SystemTransport::new();
    }
}
