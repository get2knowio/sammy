//! The closed set of operations a policy can name.

use std::fmt;

/// An operation a policy can name. Anything else is unknown and denied.
///
/// `MailRead` and `MailSend` are reserved: a policy can ask about or deny them, but they have
/// no request contract and no provider method, so no call to them is ever allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// `mail.search`.
    MailSearch,
    /// `mail.read` (reserved).
    MailRead,
    /// `mail.send` (reserved).
    MailSend,
}

impl Operation {
    /// Every operation, in a fixed order.
    pub const ALL: [Operation; 3] = [Self::MailSearch, Self::MailRead, Self::MailSend];

    /// Exact match only: no case folding and no trimming.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|operation| operation.name() == name)
    }

    /// The name used by policies and by the protocol.
    pub fn name(self) -> &'static str {
        match self {
            Self::MailSearch => "mail.search",
            Self::MailRead => "mail.read",
            Self::MailSend => "mail.send",
        }
    }

    /// False for the reserved operations `MailRead` and `MailSend`.
    pub fn has_request_contract(self) -> bool {
        matches!(self, Self::MailSearch)
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::Operation;

    #[test]
    fn the_three_names_parse_exactly() {
        for operation in Operation::ALL {
            assert_eq!(Operation::parse(operation.name()), Some(operation));
        }
        assert!(Operation::MailSearch.has_request_contract());
        assert!(!Operation::MailRead.has_request_contract());
        assert!(!Operation::MailSend.has_request_contract());
    }

    #[test]
    fn anything_else_is_unknown() {
        for name in [
            "Mail.Search",
            "MAIL.SEARCH",
            " mail.search",
            "mail.search ",
            "mail.search\n",
            "",
            "mail.delete",
            "mail",
            "shell.exec",
        ] {
            assert_eq!(Operation::parse(name), None, "{name:?}");
        }
    }
}
