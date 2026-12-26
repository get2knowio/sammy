//! The Outlook profile the owner named.

use std::fmt;

/// The most characters of a profile name.
const MOST: usize = 256;

/// The name of an Outlook profile: 1 to 256 characters, none of them a control character. It is
/// never printed.
#[derive(Clone)]
pub struct Profile(String);

impl Profile {
    /// The profile of this name, if the name may be one.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        let length = name.chars().take(MOST + 1).count();
        ((1..=MOST).contains(&length) && !name.chars().any(char::is_control))
            .then(|| Self(name.to_owned()))
    }

    pub(crate) fn name(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Profile(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::Profile;

    #[test]
    fn o34_what_a_profile_may_be() {
        for refused in [
            String::new(),
            "p".repeat(257),
            "a\tb".to_owned(),
            "a\nb".to_owned(),
            "a\u{7f}".to_owned(),
            "a\u{85}".to_owned(),
        ] {
            assert!(Profile::parse(&refused).is_none(), "{refused:?}");
        }
        for accepted in [
            "p".repeat(256),
            "é".repeat(256),
            " a profile ".to_owned(),
            "Ünï 😀 x".to_owned(),
            "--x".to_owned(),
        ] {
            assert!(Profile::parse(&accepted).is_some(), "{accepted:?}");
        }
    }

    /// J10.
    #[test]
    fn j10_printing_a_profile_shows_nothing_of_it() {
        let profile = Profile::parse("Prof-SEED-63").expect("a profile");
        assert_eq!(format!("{profile:?}"), "Profile(<redacted>)");
    }
}
