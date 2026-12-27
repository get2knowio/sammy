//! The device's state directory (data-model.md §3): its key, its certificate and the pairing
//! record, in files only its owner can read. `pairing.json` is written last and removed first:
//! its presence means a pairing exists.

use std::fmt;
use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::net::SocketAddr;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use sammy_remote_link::frame::{is_device_id, is_pairing_id};
use sammy_remote_link::identity::{Identity, certificate_from_base64};
use serde_json::{Value, json};

/// The state directory or a file in it cannot be used. It holds no path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateError {
    /// It cannot be created, read or written, or exists when it must not.
    Failed,
    /// It is not restricted to the owner.
    NotRestricted,
    /// A file in it is not what it should be.
    Malformed,
}

/// No group or other permission bit, and the owner is `own`.
fn restricted(mode: u32, owner: u32, own: u32) -> bool {
    mode & 0o077 == 0 && owner == own
}

/// The account this process writes files as: the owner of a file it has just made.
fn own_uid(directory: &Path) -> Result<u32, StateError> {
    let probe = directory.join(format!(".probe-{}", std::process::id()));
    let _ = fs::remove_file(&probe);
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&probe)
        .map_err(|_| StateError::NotRestricted)?;
    let uid = file.metadata().map(|m| m.uid());
    let _ = fs::remove_file(&probe);
    uid.map_err(|_| StateError::Failed)
}

/// A directory, not a link, that only this account can enter.
pub fn check_directory(path: &Path) -> Result<(), StateError> {
    let metadata = fs::symlink_metadata(path).map_err(|_| StateError::Failed)?;
    if !metadata.is_dir() || metadata.mode() & 0o077 != 0 {
        return Err(StateError::NotRestricted);
    }
    if restricted(metadata.mode(), metadata.uid(), own_uid(path)?) {
        Ok(())
    } else {
        Err(StateError::NotRestricted)
    }
}

/// Creates the directory with mode `0700` if it is absent, then checks it. The mode of a
/// directory that existed is never changed.
pub fn open_directory(path: &Path) -> Result<(), StateError> {
    match DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => fs::set_permissions(path, Permissions::from_mode(0o700))
            .map_err(|_| StateError::Failed)?,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(_) => return Err(StateError::Failed),
    }
    check_directory(path)
}

/// Reads a regular file, not reached through a link, that only the owner of its directory can
/// reach. `None` if there is nothing at the path.
pub fn read_private(path: &Path) -> Result<Option<String>, StateError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(StateError::Failed),
    };
    let directory = path.parent().ok_or(StateError::Failed)?;
    let owner = fs::metadata(directory)
        .map_err(|_| StateError::Failed)?
        .uid();
    if !metadata.is_file() || !restricted(metadata.mode(), metadata.uid(), owner) {
        return Err(StateError::NotRestricted);
    }
    fs::read_to_string(path)
        .map(Some)
        .map_err(|_| StateError::Failed)
}

/// Writes a new file beside `path`, readable by its owner alone, and renames it into place.
pub fn write_private(path: &Path, content: &[u8]) -> Result<(), StateError> {
    let mut name = path.as_os_str().to_owned();
    name.push(".new");
    let new = PathBuf::from(name);
    let _ = fs::remove_file(&new);
    let written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&new)
        .and_then(|mut file| {
            file.set_permissions(Permissions::from_mode(0o600))?;
            file.write_all(content)
        })
        .and_then(|()| fs::rename(&new, path));
    written.map_err(|_| {
        let _ = fs::remove_file(&new);
        StateError::Failed
    })
}

const KEY: &str = "device-key.pem";
const CERTIFICATE: &str = "device-cert.pem";
const PAIRING: &str = "pairing.json";

/// What `pairing.json` holds.
#[derive(Clone, PartialEq, Eq)]
pub struct Pairing {
    /// `p-<n>`.
    pub pairing: String,
    /// The device identifier the owner gave.
    pub device: String,
    /// The gateway's link address.
    pub gateway: SocketAddr,
    /// The gateway certificate's DER bytes in standard base64.
    pub gateway_certificate: String,
}

impl fmt::Debug for Pairing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Pairing(..)")
    }
}

impl Pairing {
    fn to_json(&self) -> String {
        json!({
            "schema": 1,
            "pairing": self.pairing,
            "device": self.device,
            "gateway": self.gateway.to_string(),
            "gateway_certificate": self.gateway_certificate,
        })
        .to_string()
    }

    fn from_json(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        let member = |name: &str| value.get(name)?.as_str().map(str::to_owned);
        let pairing = Self {
            pairing: member("pairing")?,
            device: member("device")?,
            gateway: member("gateway")?.parse().ok()?,
            gateway_certificate: member("gateway_certificate")?,
        };
        (value.as_object()?.len() == 5
            && value.get("schema") == Some(&json!(1))
            && is_pairing_id(&pairing.pairing)
            && is_device_id(&pairing.device)
            && pairing.gateway.ip().is_loopback()
            && certificate_from_base64(&pairing.gateway_certificate).is_ok())
        .then_some(pairing)
    }
}

/// Whether the pairing record is there.
pub fn is_paired(directory: &Path) -> bool {
    fs::symlink_metadata(directory.join(PAIRING)).is_ok()
}

/// Whether the pairing record is there and is still `pairing`. A device that was unpaired and
/// paired again has a record, and not this one.
pub fn is_still(directory: &Path, pairing: &Pairing) -> bool {
    matches!(read_private(&directory.join(PAIRING)), Ok(Some(text))
        if Pairing::from_json(&text).as_ref() == Some(pairing))
}

/// Reads the pairing and the identity. `None` if there is no pairing.
pub fn load(directory: &Path) -> Result<Option<(Pairing, Identity)>, StateError> {
    match fs::symlink_metadata(directory) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        _ => check_directory(directory)?,
    }
    let Some(record) = read_private(&directory.join(PAIRING))? else {
        return Ok(None);
    };
    let pairing = Pairing::from_json(&record).ok_or(StateError::Malformed)?;
    let certificate = read_private(&directory.join(CERTIFICATE))?.ok_or(StateError::Malformed)?;
    let key = read_private(&directory.join(KEY))?.ok_or(StateError::Malformed)?;
    let identity = Identity::from_pem(&certificate, &key).map_err(|_| StateError::Malformed)?;
    Ok(Some((pairing, identity)))
}

/// Writes the key and the certificate, before enrolment.
pub fn write_identity(directory: &Path, identity: &Identity) -> Result<(), StateError> {
    write_private(&directory.join(KEY), identity.key_pem().as_bytes())?;
    write_private(
        &directory.join(CERTIFICATE),
        identity.certificate_pem().as_bytes(),
    )
}

/// Writes the pairing record, last.
pub fn write_pairing(directory: &Path, pairing: &Pairing) -> Result<(), StateError> {
    write_private(&directory.join(PAIRING), pairing.to_json().as_bytes())
}

/// `unpair`: removes what `pair` wrote, from a directory that is the owner's alone. Succeeds
/// whether or not there was a pairing.
pub fn unpair(directory: &Path) -> Result<(), StateError> {
    match fs::symlink_metadata(directory) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        _ => check_directory(directory)?,
    }
    remove_files(directory)?;
    let _ = fs::remove_dir(directory);
    Ok(())
}

/// Removes the pairing record, then the key and the certificate.
pub fn remove_files(directory: &Path) -> Result<(), StateError> {
    for name in [PAIRING, KEY, CERTIFICATE] {
        match fs::remove_file(directory.join(name)) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(_) => return Err(StateError::Failed),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};

    use sammy_remote_link::identity::{DEVICE_NAME, GATEWAY_NAME, Identity};

    use super::{
        Pairing, StateError, check_directory, is_paired, is_still, load, open_directory,
        read_private, restricted, unpair, write_identity, write_pairing, write_private,
    };

    const PREFIX: &str = "srd";

    /// A scratch directory under the system's temporary directory, removed on drop.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("{PREFIX}-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir(&path).expect("a directory");
            fs::set_permissions(&path, Permissions::from_mode(0o700)).expect("owner only");
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn mode(path: &Path) -> u32 {
        fs::symlink_metadata(path).expect("metadata").mode() & 0o777
    }

    /// RP14.
    #[test]
    fn rp14_the_directory_and_its_files_are_the_owners_alone() {
        let scratch = Scratch::new("modes");
        let state = scratch.0.join("state");
        assert_eq!(open_directory(&state), Ok(()));
        assert_eq!(mode(&state), 0o700);
        let file = state.join("f");
        assert_eq!(write_private(&file, b"one"), Ok(()));
        assert_eq!(write_private(&file, b"two"), Ok(()));
        assert_eq!(mode(&file), 0o600);
        assert_eq!(read_private(&file), Ok(Some("two".to_owned())));
        assert_eq!(read_private(&state.join("none")), Ok(None));
        assert!(!state.join("f.new").exists());

        for bits in [0o640, 0o604] {
            fs::set_permissions(&file, Permissions::from_mode(bits)).expect("mode");
            assert_eq!(read_private(&file), Err(StateError::NotRestricted));
        }
        let link = state.join("link");
        std::os::unix::fs::symlink(&file, &link).expect("a link");
        assert_eq!(read_private(&link), Err(StateError::NotRestricted));
        for bits in [0o750, 0o701] {
            fs::set_permissions(&state, Permissions::from_mode(bits)).expect("mode");
            assert_eq!(check_directory(&state), Err(StateError::NotRestricted));
            assert_eq!(open_directory(&state), Err(StateError::NotRestricted));
            assert_eq!(mode(&state), bits, "the mode was changed");
        }
        fs::set_permissions(&state, Permissions::from_mode(0o700)).expect("mode");
        let linked = scratch.0.join("linked");
        std::os::unix::fs::symlink(&state, &linked).expect("a link");
        assert_eq!(check_directory(&linked), Err(StateError::NotRestricted));
        // Another owner's directory or file. A test cannot give a file away without root, so
        // the comparison itself is what is checked.
        assert!(restricted(0o700, 7, 7) && !restricted(0o700, 7, 8));
    }

    #[test]
    fn a_pairing_is_stored_read_and_removed() {
        let scratch = Scratch::new("pairing");
        let directory = scratch.0.join("dev");
        assert!(load(&directory).expect("nothing").is_none());
        open_directory(&directory).expect("opened");
        let identity = Identity::generate(DEVICE_NAME).expect("an identity");
        let gateway = Identity::generate(GATEWAY_NAME).expect("an identity");
        let pairing = Pairing {
            pairing: "p-1".to_owned(),
            device: "demo-device".to_owned(),
            gateway: "127.0.0.1:9".parse().expect("an address"),
            gateway_certificate: gateway.certificate_base64(),
        };
        write_identity(&directory, &identity).expect("written");
        assert!(!is_paired(&directory), "no pairing without its record");
        write_pairing(&directory, &pairing).expect("written");
        for name in ["device-key.pem", "device-cert.pem", "pairing.json"] {
            assert_eq!(mode(&directory.join(name)), 0o600, "{name}");
        }
        let (read, key) = load(&directory).expect("readable").expect("paired");
        assert!(read == pairing && key.certificate() == identity.certificate());
        let printed = format!("{read:?} {key:?}");
        assert!(
            !printed.contains("p-1") && !printed.contains("PRIVATE"),
            "{printed}"
        );
        assert!(is_still(&directory, &pairing));
        let next = Pairing {
            pairing: "p-2".to_owned(),
            ..pairing.clone()
        };
        write_pairing(&directory, &next).expect("written");
        assert!(is_paired(&directory) && !is_still(&directory, &pairing));
        unpair(&directory).expect("removed");
        assert!(!is_still(&directory, &next));
        assert!(!directory.exists());
        unpair(&directory).expect("nothing to remove");
    }
}
