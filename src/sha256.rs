//! SHA-256, of which this program needs one thing: the digest of a client token.
//!
//! **The whole module is one function, bytes in and 32 bytes out.** The hash itself is the
//! `sha2` package's; the maintainer chose it over a hash written in this repository. It is
//! checked against the published vectors in `tests/sha256.rs`, and it is used for nothing but
//! telling whether a presented token is one that was issued.

use sha2::{Digest, Sha256};

/// The SHA-256 digest of `message`.
#[must_use]
pub fn digest(message: &[u8]) -> [u8; 32] {
    Sha256::digest(message).into()
}
