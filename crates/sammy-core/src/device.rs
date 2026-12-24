//! The computer that makes the decision.

use std::fmt;

use crate::grammar::is_name;

/// The deciding device's identifier, given to the engine by the host that builds it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeviceId(String);

impl DeviceId {
    /// 1 to 64 characters of the alias grammar.
    pub fn parse(text: &str) -> Option<Self> {
        is_name(text, 64).then(|| Self(text.to_owned()))
    }

    /// The identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::DeviceId;

    #[test]
    fn the_grammar_is_checked_at_its_edges() {
        for good in ["a", "0", "device-1", &"a".repeat(64)] {
            assert_eq!(
                DeviceId::parse(good).as_ref().map(DeviceId::as_str),
                Some(good)
            );
        }
        for bad in ["", "-a", "a-", "A", "a b", "a_b", "é", &"a".repeat(65)] {
            assert_eq!(DeviceId::parse(bad), None, "{bad:?}");
        }
    }
}
