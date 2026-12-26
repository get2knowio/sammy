//! The one seam between the provider and Outlook. Everything above [`Transport`] is the same
//! code on every platform; the only real implementation runs a program on Windows.
//!
//! This is the only file of the crate, besides the `SUPPORTED` constant, that chooses code by
//! target.

// The runner is part of the product on Windows alone. Every target compiles it for this crate's
// unit tests, so that its deadline and bound are tested where the work happens too.
#[cfg(any(target_os = "windows", test))]
mod runner;
#[cfg(target_os = "windows")]
mod system;

use std::fmt;

use crate::profile::Profile;
use crate::script::FixedScript;

/// Carries the fixed script and a target to Outlook and brings back the bytes of the answer.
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

/// The owner's profile and the store and folder of one authorized binding: the only values that
/// accompany the script. Only the provider builds one, after it has checked the binding's form.
pub struct Target<'a> {
    profile: &'a Profile,
    store: &'a str,
    folder: &'a str,
}

impl<'a> Target<'a> {
    pub(crate) fn new(profile: &'a Profile, store: &'a str, folder: &'a str) -> Self {
        Self {
            profile,
            store,
            folder,
        }
    }

    /// The name of the profile the owner named.
    #[must_use]
    pub fn profile(&self) -> &'a str {
        self.profile.name()
    }

    /// The binding's account: the store's fingerprint.
    #[must_use]
    pub fn store(&self) -> &'a str {
        self.store
    }

    /// The binding's mailbox: the folder's identifier.
    #[must_use]
    pub fn folder(&self) -> &'a str {
        self.folder
    }

    /// The script's three environment variables. All three values are hexadecimal digits: the
    /// profile name as four digits for each UTF-16 code unit, and the binding's two values,
    /// which the provider has checked.
    #[must_use]
    pub fn variables(&self) -> [(&'static str, String); 3] {
        let profile = self
            .profile()
            .encode_utf16()
            .map(|unit| format!("{unit:04x}"))
            .collect();
        [
            ("SAMMY_OUTLOOK_PROFILE", profile),
            ("SAMMY_OUTLOOK_STORE", self.store.to_owned()),
            ("SAMMY_OUTLOOK_FOLDER", self.folder.to_owned()),
        ]
    }
}

impl fmt::Debug for Target<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Target(<redacted>)")
    }
}

/// The transport that reaches Outlook. It exists on every target and works only on Windows;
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
    #[cfg(target_os = "windows")]
    fn run(&self, script: &FixedScript, target: &Target<'_>) -> Result<Vec<u8>, TransportError> {
        system::run(script, target)
    }

    #[cfg(not(target_os = "windows"))]
    fn run(&self, _script: &FixedScript, _target: &Target<'_>) -> Result<Vec<u8>, TransportError> {
        Err(TransportError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::Target;
    use crate::profile::Profile;
    use crate::script::FixedScript;

    fn profile(text: &str) -> Profile {
        Profile::parse(text).expect("a profile")
    }

    /// O34: the profile travels as the hex text of its UTF-16 units.
    #[test]
    fn o34_the_three_variables() {
        let owner = profile("Ünï 😀 x");
        let store = "0".repeat(64);
        let target = Target::new(&owner, &store, "00AF");
        assert_eq!(
            target.variables(),
            [
                (
                    "SAMMY_OUTLOOK_PROFILE",
                    "00dc006e00ef0020d83dde0000200078".to_owned()
                ),
                ("SAMMY_OUTLOOK_STORE", store.clone()),
                ("SAMMY_OUTLOOK_FOLDER", "00AF".to_owned()),
            ]
        );
        assert_eq!(
            (target.profile(), target.store(), target.folder()),
            ("Ünï 😀 x", &*store, "00AF")
        );
    }

    /// PS16: the names the script reads are the names that are set.
    #[test]
    fn ps16_the_variable_names_are_the_scripts() {
        let owner = profile("p");
        let target = Target::new(&owner, "s", "f");
        let body = FixedScript::search().body();
        let mut read: Vec<&str> = body
            .split("$env:")
            .skip(1)
            .filter_map(|rest| {
                rest.split(|c: char| !(c.is_ascii_uppercase() || c == '_'))
                    .next()
            })
            .collect();
        read.sort_unstable();
        let mut set: Vec<&str> = target.variables().iter().map(|(name, _)| *name).collect();
        set.sort_unstable();
        assert_eq!(read, set);
    }

    /// J10.
    #[test]
    fn j10_printing_a_target_shows_nothing_it_holds() {
        let owner = profile("Prof-SEED-63");
        let target = Target::new(&owner, "store-SEED", "folder-SEED");
        assert_eq!(format!("{target:?}"), "Target(<redacted>)");
    }

    /// TR13.
    #[cfg(not(target_os = "windows"))]
    #[test]
    fn tr13_off_windows_the_system_transport_is_unsupported() {
        use super::{SystemTransport, Transport, TransportError};

        let supported = crate::SUPPORTED;
        assert!(!supported);
        let owner = profile("p");
        let target = Target::new(&owner, "s", "f");
        assert_eq!(
            SystemTransport::new().run(&FixedScript::search(), &target),
            Err(TransportError::Unsupported)
        );
    }

    /// TR14. The system transport is named and not run.
    #[cfg(target_os = "windows")]
    #[test]
    fn tr14_on_windows_the_system_transport_is_supported_and_not_run() {
        let supported = crate::SUPPORTED;
        assert!(supported);
        let _ = super::SystemTransport::new();
    }
}
