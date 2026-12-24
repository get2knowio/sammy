//! The one identifier grammar shared by mailbox aliases, rule identifiers and device
//! identifiers (decision 02 §5), at different maximum lengths.

/// 1 to `max` characters from `a`-`z`, `0`-`9` and `-`, not beginning or ending with `-`.
pub(crate) fn is_name(text: &str, max: usize) -> bool {
    !text.is_empty()
        && text.len() <= max
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !text.starts_with('-')
        && !text.ends_with('-')
}
