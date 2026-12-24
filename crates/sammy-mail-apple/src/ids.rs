//! Message identifiers: opaque, and the same for the same message for as long as one provider
//! runs (research R9). They do not survive a restart (issue #17).

use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};

use sammy_core::MessageId;

/// Derives a number for one message of one mailbox of one account.
pub trait IdSource {
    /// The same number for the same three texts, for as long as `self` lives.
    fn digest(&self, account: &str, mailbox: &str, native: &str) -> u64;
}

/// A hash keyed at random once. The key never leaves the process, so that an identifier says
/// nothing about the account, the mailbox or Mail's own identifier.
pub struct ProcessKey(RandomState);

impl ProcessKey {
    /// A key of its own.
    #[must_use]
    pub fn new() -> Self {
        Self(RandomState::new())
    }
}

impl Default for ProcessKey {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for ProcessKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProcessKey(<redacted>)")
    }
}

impl IdSource for ProcessKey {
    fn digest(&self, account: &str, mailbox: &str, native: &str) -> u64 {
        let mut hasher = self.0.build_hasher();
        for part in [account, mailbox, native] {
            // The length first, so that no two triples are one byte sequence.
            hasher.write_usize(part.len());
            hasher.write(part.as_bytes());
        }
        hasher.finish()
    }
}

/// A digest as sixteen lowercase hexadecimal digits. `None` cannot happen for that form.
pub(crate) fn message_id(digest: u64) -> Option<MessageId> {
    MessageId::parse(&format!("{digest:016x}"))
}

#[cfg(test)]
mod tests {
    use super::{IdSource, ProcessKey, message_id};

    #[test]
    fn sixteen_lowercase_hexadecimal_digits() {
        for (digest, text) in [
            (0, "0000000000000000"),
            (0xabc, "0000000000000abc"),
            (u64::MAX, "ffffffffffffffff"),
        ] {
            let id = message_id(digest).expect("an identifier");
            assert_eq!(id.as_str(), text);
        }
    }

    #[test]
    fn the_same_under_one_key_and_the_parts_do_not_run_together() {
        let key = ProcessKey::new();
        let digest = key.digest("a", "INBOX", "1");
        assert_eq!(key.digest("a", "INBOX", "1"), digest);
        assert_ne!(key.digest("aI", "NBOX", "1"), digest);
        assert_ne!(key.digest("a", "INBOX", "2"), digest);
        assert_ne!(ProcessKey::new().digest("a", "INBOX", "1"), digest);
        assert_eq!(format!("{key:?}"), "ProcessKey(<redacted>)");
    }
}
