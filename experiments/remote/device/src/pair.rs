//! `pair`: the steps of contracts/programs.md §3 in their order. Nothing is created and nothing
//! is connected before the owner's typed confirmation, and there is no option that supplies it.
//!
//! The confirmation is read from standard input and no terminal is required, so it does not
//! show that a person typed it: any process of the owner's account can run this command.

use std::io::{BufRead, Read, Write};
use std::net::SocketAddr;
use std::path::Path;

use sammy_remote_link::frame::{Frame, Opaque, is_hex};
use sammy_remote_link::identity::{
    CertificateDer, DEVICE_NAME, Identity, certificate_from_base64, sha256_hex,
};
use sammy_remote_link::tls::{FrameReader, HANDSHAKE_TIMEOUT, connect, device_config, write_frame};
use serde_json::Value;

use crate::cli::Service;
use crate::describe::{describe, shown};
use crate::diag::{self, Line};
use crate::state::{self, Pairing, StateError};

/// The longest offer file read.
const MAX_OFFER_BYTES: u64 = 64 * 1024;

const EXIT_OK: u8 = 0;
const EXIT_UNREADABLE: u8 = 66;
const EXIT_STATE: u8 = 73;
const EXIT_SERVICE: u8 = 74;
const EXIT_CONSENT: u8 = 77;

/// Writes to standard output. An owner who cannot be shown anything cannot confirm it.
pub fn say(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes()).and_then(|()| out.flush());
}

/// What the gateway operator handed over (data-model.md §4).
struct Offer {
    link: SocketAddr,
    certificate: CertificateDer<'static>,
    certificate_base64: String,
    fingerprint: String,
    code: String,
}

fn read_offer(path: &Path) -> Option<Offer> {
    let mut text = String::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(MAX_OFFER_BYTES + 1)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() as u64 > MAX_OFFER_BYTES {
        return None;
    }
    let value: Value = serde_json::from_str(&text).ok()?;
    let offer = value.get("offer")?.as_object()?;
    if value.as_object()?.len() != 1 || offer.len() != 5 {
        return None;
    }
    let member = |name: &str| offer.get(name)?.as_str();
    let certificate = certificate_from_base64(member("certificate")?).ok()?;
    let found = Offer {
        link: member("link")?.parse().ok()?,
        certificate_base64: member("certificate")?.to_owned(),
        fingerprint: member("fingerprint")?.to_owned(),
        code: member("code")?.to_owned(),
        certificate,
    };
    (offer.get("expires_s")?.is_u64()
        && found.link.ip().is_loopback()
        && found.fingerprint == sha256_hex(&found.certificate)
        && is_hex(&found.code, 32))
    .then_some(found)
}

/// Sends the code and the new certificate, without a client certificate, to the gateway that
/// holds the offered one. Gives the pairing identifier.
async fn enrol(offer: &Offer, device: &str, identity: &Identity) -> Option<String> {
    let config = device_config(&offer.certificate, None).ok()?;
    let stream = connect(offer.link, config, &offer.certificate).await.ok()?;
    let (read, mut write) = tokio::io::split(stream);
    let request = Frame::Enrol {
        code: Opaque(offer.code.clone()),
        device: device.to_owned(),
        certificate: identity.certificate_base64(),
    };
    write_frame(&mut write, &request).await.ok()?;
    let mut reader = FrameReader::new(read);
    match tokio::time::timeout(HANDSHAKE_TIMEOUT, reader.frame()).await {
        Ok(Ok(Some(Frame::Enrolled { pairing }))) => Some(pairing),
        _ => None,
    }
}

/// Pairs, to the program's exit status.
pub async fn pair(directory: &Path, offer_path: &Path, service: &Service, device: &str) -> u8 {
    let Some(offer) = read_offer(offer_path) else {
        diag::emit(Line::OfferNotUsable);
        return EXIT_UNREADABLE;
    };
    let existed = std::fs::symlink_metadata(directory).is_ok();
    if existed {
        match state::check_directory(directory) {
            Ok(()) if !state::is_paired(directory) => {}
            Err(StateError::NotRestricted) => {
                diag::emit(Line::StateNotRestricted);
                return EXIT_STATE;
            }
            _ => {
                diag::emit(Line::StateNotUsable);
                return EXIT_STATE;
            }
        }
    }
    let Ok(description) = describe(service).await else {
        diag::emit(Line::ServiceNotReachable);
        return EXIT_SERVICE;
    };
    let ending = &offer.fingerprint[offer.fingerprint.len() - 8..];
    say(&format!(
        "pairing this device with a gateway\n  \
           gateway      {link}\n  \
           fingerprint  {fingerprint}\n\
         {device_lines}  \
           the gateway will be able to read the arguments and results of every remote call\n  \
           every call is still decided by this device's service and its owner console\n  \
           to pair, type: pair {ending}\n",
        link = offer.link,
        fingerprint = offer.fingerprint,
        device_lines = shown(device, service, &description),
    ));
    let mut typed = String::new();
    let read = std::io::stdin().lock().take(64).read_line(&mut typed);
    let typed = typed.strip_suffix('\n').unwrap_or(&typed);
    if read.is_err() || typed != format!("pair {ending}") {
        say("not paired\n");
        return EXIT_CONSENT;
    }

    match state::open_directory(directory) {
        Ok(()) => {}
        Err(StateError::NotRestricted) => {
            diag::emit(Line::StateNotRestricted);
            return EXIT_STATE;
        }
        Err(_) => {
            diag::emit(Line::StateNotUsable);
            return EXIT_STATE;
        }
    }
    let undo = |status: u8, line: Line| {
        let _ = state::remove_files(directory);
        if !existed {
            let _ = std::fs::remove_dir(directory);
        }
        diag::emit(line);
        status
    };
    let Ok(identity) = Identity::generate(DEVICE_NAME) else {
        return undo(EXIT_STATE, Line::StateNotUsable);
    };
    if state::write_identity(directory, &identity).is_err() {
        return undo(EXIT_STATE, Line::StateNotUsable);
    }
    let Some(pairing) = enrol(&offer, device, &identity).await else {
        return undo(EXIT_CONSENT, Line::LinkRefused);
    };
    let record = Pairing {
        pairing: pairing.clone(),
        device: device.to_owned(),
        gateway: offer.link,
        gateway_certificate: offer.certificate_base64.clone(),
    };
    if state::write_pairing(directory, &record).is_err() {
        return undo(EXIT_STATE, Line::StateNotUsable);
    }
    say(&format!("paired as {pairing}\n"));
    EXIT_OK
}
