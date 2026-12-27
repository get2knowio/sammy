//! A key pair and self-signed certificate made by `rcgen` on the machine that holds them, and
//! the digests and random values of the protocol (contracts/link-protocol.md §1).
//!
//! No cryptography is written here: certificates come from `rcgen`, PEM and base64 are read by
//! `rustls-pki-types`, digests are `sha2`'s and random bytes the TLS provider's.

use std::fmt;

pub use rustls::pki_types::CertificateDer;
use rustls::pki_types::PrivateKeyDer;
use rustls::pki_types::pem::PemObject;
use sha2::{Digest, Sha256};

/// The gateway certificate's only subject alternative name. No DNS lookup is made of it.
pub const GATEWAY_NAME: &str = "gateway.sammy.invalid";
/// The device certificate's subject alternative name.
pub const DEVICE_NAME: &str = "device.sammy.invalid";

/// An identity could not be made or read. It holds nothing of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdentityError;

/// A certificate and its private key.
pub struct Identity {
    certificate: CertificateDer<'static>,
    certificate_pem: String,
    key: PrivateKeyDer<'static>,
    key_pem: String,
}

impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Identity(<redacted>)")
    }
}

impl Identity {
    /// A new key pair and certificate for `name`.
    pub fn generate(name: &str) -> Result<Self, IdentityError> {
        let made =
            rcgen::generate_simple_self_signed(vec![name.to_owned()]).map_err(|_| IdentityError)?;
        Self::from_pem(&made.cert.pem(), &made.signing_key.serialize_pem())
    }

    /// Reads both PEM texts back.
    pub fn from_pem(certificate_pem: &str, key_pem: &str) -> Result<Self, IdentityError> {
        Ok(Self {
            certificate: CertificateDer::from_pem_slice(certificate_pem.as_bytes())
                .map_err(|_| IdentityError)?,
            certificate_pem: certificate_pem.to_owned(),
            key: PrivateKeyDer::from_pem_slice(key_pem.as_bytes()).map_err(|_| IdentityError)?,
            key_pem: key_pem.to_owned(),
        })
    }

    /// The certificate.
    pub fn certificate(&self) -> &CertificateDer<'static> {
        &self.certificate
    }

    /// The certificate as PEM.
    pub fn certificate_pem(&self) -> &str {
        &self.certificate_pem
    }

    /// The private key.
    pub fn key(&self) -> PrivateKeyDer<'static> {
        self.key.clone_key()
    }

    /// The private key as PEM, for its owner-only file alone.
    pub fn key_pem(&self) -> &str {
        &self.key_pem
    }

    /// The certificate's DER bytes in standard base64: the body of its PEM text.
    pub fn certificate_base64(&self) -> String {
        self.certificate_pem
            .lines()
            .filter(|line| !line.starts_with("-----"))
            .collect()
    }
}

/// The certificate whose DER bytes are `text` in standard base64.
pub fn certificate_from_base64(text: &str) -> Result<CertificateDer<'static>, IdentityError> {
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=');
    if text.is_empty() || !text.bytes().all(plain) {
        return Err(IdentityError);
    }
    let pem = format!("-----BEGIN CERTIFICATE-----\n{text}\n-----END CERTIFICATE-----\n");
    CertificateDer::from_pem_slice(pem.as_bytes()).map_err(|_| IdentityError)
}

/// Whether the TLS library can take the certificate as a trust anchor. One it cannot take
/// could never connect.
pub fn is_trust_anchor(certificate: &CertificateDer<'static>) -> bool {
    rustls::RootCertStore::empty()
        .add(certificate.clone())
        .is_ok()
}

/// Lowercase hexadecimal of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Lowercase hexadecimal SHA-256: of a certificate's DER bytes, its fingerprint.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// `bytes` random bytes from the TLS provider's secure random source, in hexadecimal.
pub fn random_hex(bytes: usize) -> Result<String, IdentityError> {
    let mut random = vec![0; bytes];
    rustls::crypto::aws_lc_rs::default_provider()
        .secure_random
        .fill(&mut random)
        .map_err(|_| IdentityError)?;
    Ok(hex(&random))
}

#[cfg(test)]
mod tests {
    use super::{DEVICE_NAME, Identity, certificate_from_base64, random_hex, sha256_hex};

    #[test]
    fn an_identity_round_trips_through_its_pem_texts() {
        let made = Identity::generate(DEVICE_NAME).expect("an identity");
        let read = Identity::from_pem(made.certificate_pem(), made.key_pem()).expect("read");
        assert_eq!(made.certificate(), read.certificate());
        assert!(made.key().secret_der() == read.key().secret_der());
        assert_eq!(
            &certificate_from_base64(&made.certificate_base64()).expect("base64"),
            made.certificate()
        );
        assert!(!format!("{made:?}").contains("BEGIN"));
        assert!(certificate_from_base64("not base64!").is_err());
        assert!(certificate_from_base64("").is_err());
    }

    #[test]
    fn the_fingerprint_is_the_sha_256_of_the_der() {
        // The digest of "abc" (FIPS 180-2's first example).
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let made = Identity::generate(DEVICE_NAME).expect("an identity");
        assert_eq!(sha256_hex(made.certificate()).len(), 64);
        let (a, b) = (
            random_hex(16).expect("random"),
            random_hex(16).expect("random"),
        );
        assert!(a.len() == 32 && a != b);
    }
}
