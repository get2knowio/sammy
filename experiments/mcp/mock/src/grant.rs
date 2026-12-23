//! The **stand-in** grants: three built-in allow rules, one of which is chosen when the mock is
//! launched.
//!
//! This is not the policy engine (SP-004) and not a precedent for its design. It exists only so
//! that a hidden tool and a forbidden mailbox can be produced over the protocol. Choosing the
//! grant at launch is exactly the influence that made decision 01 give a client-launched server
//! the verdict `stop`.

/// The one alias the grant `personal` allows.
const PERSONAL_ALIAS: &str = "personal-inbox";

/// A built-in stand-in grant. Constant for the life of the process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grant {
    /// Nothing is granted. The default.
    #[default]
    None,
    /// `mail.search` on the personal alias only.
    Personal,
    /// `mail.search` on any alias. Used only to run the recorded cases.
    All,
}

impl Grant {
    /// The grant named by the launch value, if it is one of the three.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "none" => Some(Self::None),
            "personal" => Some(Self::Personal),
            "all" => Some(Self::All),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Personal => "personal",
            Self::All => "all",
        }
    }

    /// Whether `mail.search` is listed and callable.
    pub fn lists_search(self) -> bool {
        !matches!(self, Self::None)
    }

    /// Whether a search of this alias is within the grant.
    pub fn allows(self, alias: &str) -> bool {
        match self {
            Self::None => false,
            Self::Personal => alias == PERSONAL_ALIAS,
            Self::All => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Grant;

    #[test]
    fn the_table_is_closed_and_denies_by_default() {
        assert_eq!(Grant::default(), Grant::None);
        for (value, listed, personal, work, unbound) in [
            ("none", false, false, false, false),
            ("personal", true, true, false, false),
            ("all", true, true, true, true),
        ] {
            let grant = Grant::parse(value);
            assert_eq!(grant.map(Grant::name), Some(value));
            let grant = grant.unwrap_or_default();
            assert_eq!(grant.lists_search(), listed, "{value}");
            assert_eq!(grant.allows("personal-inbox"), personal, "{value}");
            assert_eq!(grant.allows("work-inbox"), work, "{value}");
            assert_eq!(grant.allows("finance-inbox"), unbound, "{value}");
        }
        for value in ["", "None", "Personal", "all ", "owner"] {
            assert_eq!(Grant::parse(value), None, "{value}");
        }
    }
}
