//! The pairings and the unused pairing codes (data-model.md §2). No network and no clock of
//! its own: the instant is given, so that a test decides when a code has expired.
//!
//! Codes and credentials are kept and compared as SHA-256 digests, so that a comparison does
//! not depend on where two secrets first differ.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::time::{Duration, Instant};

use sammy_remote_link::frame::{is_device_id, is_hex};
use sammy_remote_link::identity::{
    CertificateDer, certificate_from_base64, is_trust_anchor, sha256_hex,
};
use serde_json::{Value, json};

/// How long a pairing code can be redeemed.
pub const CODE_LIFETIME: Duration = Duration::from_secs(120);
/// The most unused codes. One more drops the oldest.
pub const MAX_CODES: usize = 8;

/// The number of a pairing, written `p-<n>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PairingId(u32);

impl PairingId {
    /// `n`.
    pub fn number(self) -> u32 {
        self.0
    }

    /// `p-<n>`.
    pub fn name(self) -> String {
        format!("p-{}", self.0)
    }

    /// Reads `p-<n>`.
    pub fn parse(text: &str) -> Option<Self> {
        if !sammy_remote_link::frame::is_pairing_id(text) {
            return None;
        }
        text[2..].parse().ok().map(Self)
    }
}

/// One paired device.
#[derive(Clone, PartialEq, Eq)]
pub struct Pairing {
    /// The device identifier.
    pub device: String,
    /// The certificate's DER bytes in standard base64.
    certificate: String,
    /// The SHA-256 of the caller credential.
    credential: String,
    /// The only tools forwarded, or `None` for whatever the device lists.
    pub allow: Option<Vec<String>>,
    /// `false` once retired.
    pub active: bool,
}

impl fmt::Debug for Pairing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Pairing(..)")
    }
}

impl Pairing {
    /// The device's certificate.
    pub fn certificate(&self) -> Option<CertificateDer<'static>> {
        certificate_from_base64(&self.certificate).ok()
    }

    /// Whether the allow-list, if there is one, names the tool.
    pub fn allows(&self, tool: &str) -> bool {
        self.allow
            .as_ref()
            .is_none_or(|names| names.iter().any(|name| name == tool))
    }
}

/// An enrolment was not accepted. The device is not told why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

/// Every pairing, and the codes not yet used.
#[derive(Default)]
pub struct Registry {
    pairings: BTreeMap<PairingId, Pairing>,
    last: u32,
    codes: VecDeque<(String, Instant)>,
}

impl fmt::Debug for Registry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Registry(..)")
    }
}

impl Registry {
    /// Remembers a code offered at `now`.
    pub fn offer(&mut self, code: &str, now: Instant) {
        if self.codes.len() >= MAX_CODES {
            self.codes.pop_front();
        }
        self.codes.push_back((sha256_hex(code.as_bytes()), now));
    }

    /// Uses the code up. True if it was offered, is unused and has not expired.
    fn redeem(&mut self, code: &str, now: Instant) -> bool {
        let digest = sha256_hex(code.as_bytes());
        let Some(at) = self.codes.iter().position(|(known, _)| *known == digest) else {
            return false;
        };
        self.codes
            .remove(at)
            .is_some_and(|(_, made)| now.saturating_duration_since(made) < CODE_LIFETIME)
    }

    /// Makes a pairing from a redeemed code. The first enrolment that presents a code consumes
    /// it, whether or not the rest is accepted.
    pub fn enrol(
        &mut self,
        code: &str,
        now: Instant,
        device: &str,
        certificate: &str,
        credential: &str,
    ) -> Result<PairingId, Refused> {
        if !self.redeem(code, now) {
            return Err(Refused);
        }
        let parsed = certificate_from_base64(certificate).map_err(|_| Refused)?;
        // A certificate the TLS library cannot take as a trust anchor cannot ever connect.
        if !is_trust_anchor(&parsed) {
            return Err(Refused);
        }
        let taken = self
            .pairings
            .values()
            .any(|p| p.active && (p.device == device || p.certificate().as_ref() == Some(&parsed)));
        if taken || !is_device_id(device) {
            return Err(Refused);
        }
        self.last = self.last.checked_add(1).ok_or(Refused)?;
        let id = PairingId(self.last);
        self.pairings.insert(
            id,
            Pairing {
                device: device.to_owned(),
                certificate: certificate.to_owned(),
                credential: sha256_hex(credential.as_bytes()),
                allow: None,
                active: true,
            },
        );
        Ok(id)
    }

    /// The pairing numbered `n`, retired or not.
    pub fn get(&self, n: u32) -> Option<&Pairing> {
        self.pairings.get(&PairingId(n))
    }

    /// Every pairing, in number order.
    pub fn iter(&self) -> impl Iterator<Item = (PairingId, &Pairing)> {
        self.pairings.iter().map(|(id, pairing)| (*id, pairing))
    }

    fn active(&self) -> impl Iterator<Item = (PairingId, &Pairing)> {
        self.iter().filter(|(_, pairing)| pairing.active)
    }

    /// The active pairing whose caller credential this is.
    pub fn by_credential(&self, credential: &str) -> Option<PairingId> {
        let digest = sha256_hex(credential.as_bytes());
        self.active()
            .find(|(_, pairing)| pairing.credential == digest)
            .map(|(id, _)| id)
    }

    /// The active pairing whose certificate this is.
    pub fn by_certificate(&self, certificate: &CertificateDer<'_>) -> Option<PairingId> {
        self.active()
            .find(|(_, pairing)| pairing.certificate().as_ref() == Some(certificate))
            .map(|(id, _)| id)
    }

    /// The certificates the link's trust store holds.
    pub fn active_certificates(&self) -> Vec<CertificateDer<'static>> {
        self.active()
            .filter_map(|(_, pairing)| pairing.certificate())
            .collect()
    }

    /// `active → retired`. False if there is no active pairing of that number.
    pub fn retire(&mut self, id: PairingId) -> bool {
        match self.pairings.get_mut(&id) {
            Some(pairing) if pairing.active => {
                pairing.active = false;
                true
            }
            _ => false,
        }
    }

    /// Sets or removes the allow-list. False if there is no active pairing of that number.
    pub fn set_allow(&mut self, id: PairingId, allow: Option<Vec<String>>) -> bool {
        match self.pairings.get_mut(&id) {
            Some(pairing) if pairing.active => {
                pairing.allow = allow;
                true
            }
            _ => false,
        }
    }

    /// The content of `pairings.json`.
    pub fn to_json(&self) -> String {
        let pairings: Vec<Value> = self
            .iter()
            .map(|(id, p)| {
                json!({
                    "pairing": id.name(),
                    "device": p.device,
                    "certificate": p.certificate,
                    "credential_sha256": p.credential,
                    "allow": p.allow,
                    "state": if p.active { "active" } else { "retired" },
                })
            })
            .collect();
        json!({ "schema": 1, "next": u64::from(self.last) + 1, "pairings": pairings }).to_string()
    }

    /// Reads `pairings.json`. `None` if it is not one.
    pub fn from_json(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        if value.get("schema") != Some(&json!(1)) {
            return None;
        }
        let next = u32::try_from(value.get("next")?.as_u64()?).ok()?;
        let mut registry = Self {
            last: next.checked_sub(1)?,
            ..Self::default()
        };
        for entry in value.get("pairings")?.as_array()? {
            let text = |name: &str| entry.get(name)?.as_str().map(str::to_owned);
            let id = PairingId::parse(&text("pairing")?)?;
            let allow = match entry.get("allow")? {
                Value::Null => None,
                Value::Array(names) => Some(
                    names
                        .iter()
                        .map(|name| name.as_str().map(str::to_owned))
                        .collect::<Option<Vec<_>>>()?,
                ),
                _ => return None,
            };
            let pairing = Pairing {
                device: text("device")?,
                certificate: text("certificate")?,
                credential: text("credential_sha256")?,
                allow,
                active: match text("state")?.as_str() {
                    "active" => true,
                    "retired" => false,
                    _ => return None,
                },
            };
            let sound = id.number() <= registry.last
                && is_device_id(&pairing.device)
                && pairing.certificate().is_some()
                && is_hex(&pairing.credential, 64);
            if !sound || registry.pairings.insert(id, pairing).is_some() {
                return None;
            }
        }
        Some(registry)
    }
}

/// RP04, and the storage half of RN04.
#[cfg(test)]
pub(crate) mod tests {
    use std::time::{Duration, Instant};

    use sammy_remote_link::identity::{DEVICE_NAME, Identity, random_hex};

    use super::{CODE_LIFETIME, PairingId, Refused, Registry};

    fn certificate() -> String {
        Identity::generate(DEVICE_NAME)
            .expect("an identity")
            .certificate_base64()
    }

    fn random() -> String {
        random_hex(16).expect("random")
    }

    pub(crate) fn enrolled(registry: &mut Registry, now: Instant, device: &str) -> PairingId {
        let code = random();
        registry.offer(&code, now);
        registry
            .enrol(&code, now, device, &certificate(), &random())
            .expect("enrolled")
    }

    #[test]
    fn rp04_a_code_is_redeemed_once_and_expires() {
        let mut registry = Registry::default();
        let now = Instant::now();
        let try_code = |registry: &mut Registry, code: &str, at: Instant, device: &str| {
            registry.enrol(code, at, device, &certificate(), &random())
        };
        // In time, then twice.
        let code = random();
        registry.offer(&code, now);
        let last_moment = now + CODE_LIFETIME - Duration::from_millis(1);
        assert!(try_code(&mut registry, &code, last_moment, "a").is_ok());
        assert_eq!(try_code(&mut registry, &code, now, "b"), Err(Refused));
        // Expired, and unknown.
        let code = random();
        registry.offer(&code, now);
        assert_eq!(
            try_code(&mut registry, &code, now + CODE_LIFETIME, "b"),
            Err(Refused)
        );
        assert_eq!(try_code(&mut registry, &random(), now, "b"), Err(Refused));
        // A ninth offer drops the oldest unused one.
        let codes: Vec<String> = (0..9).map(|_| random()).collect();
        for code in &codes {
            registry.offer(code, now);
        }
        assert_eq!(try_code(&mut registry, &codes[0], now, "b"), Err(Refused));
        assert!(try_code(&mut registry, &codes[1], now, "b").is_ok());
    }

    #[test]
    fn a_pairing_is_made_only_from_a_redeemed_code_and_never_twice() {
        let mut registry = Registry::default();
        let now = Instant::now();
        let (code, certificate_a) = (random(), certificate());
        registry.offer(&code, now);
        assert!(
            registry
                .enrol(&code, now, "a", &certificate_a, &random())
                .is_ok()
        );
        for (device, certificate) in [("a", certificate()), ("b", certificate_a.clone())] {
            let code = random();
            registry.offer(&code, now);
            assert_eq!(
                registry.enrol(&code, now, device, &certificate, &random()),
                Err(Refused)
            );
        }
        // A code is consumed even when the rest is refused.
        let code = random();
        registry.offer(&code, now);
        assert_eq!(
            registry.enrol(&code, now, "c", "AAAA", &random()),
            Err(Refused)
        );
        assert_eq!(
            registry.enrol(&code, now, "c", &certificate(), &random()),
            Err(Refused)
        );
        assert_eq!(registry.iter().count(), 1);
    }

    #[test]
    fn a_retired_pairing_resolves_nothing_and_keeps_its_row() {
        let mut registry = Registry::default();
        let now = Instant::now();
        let (code, certificate, credential) = (random(), certificate(), random());
        registry.offer(&code, now);
        let id = registry
            .enrol(&code, now, "a", &certificate, &credential)
            .expect("enrolled");
        let der = registry.get(1).and_then(super::Pairing::certificate);
        let der = der.expect("a certificate");
        assert_eq!(registry.by_credential(&credential), Some(id));
        assert_eq!(registry.by_certificate(&der), Some(id));
        assert!(registry.set_allow(id, Some(vec!["mail.search".to_owned()])));
        let reloaded = Registry::from_json(&registry.to_json()).expect("reads back");
        let pairing = reloaded.get(1).expect("kept");
        assert!(pairing.allows("mail.search") && !pairing.allows("mail.read"));

        assert!(registry.retire(id));
        assert!(!registry.retire(id));
        assert!(!registry.set_allow(id, None));
        assert_eq!(registry.by_credential(&credential), None);
        assert_eq!(registry.by_certificate(&der), None);
        assert!(registry.active_certificates().is_empty());
        assert!(!registry.get(1).expect("kept").active);
        // Its identifier and certificate are free again, its number is not.
        let again = enrolled(&mut registry, now, "a");
        assert_eq!(again.name(), "p-2");
        let reloaded = Registry::from_json(&registry.to_json()).expect("reads back");
        assert_eq!(reloaded.to_json(), registry.to_json());
        assert!(!registry.to_json().contains(&credential));
    }
}
