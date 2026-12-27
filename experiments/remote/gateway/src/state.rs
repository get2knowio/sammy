//! The gateway's state directory (data-model.md §2): its identity and its pairings, in files
//! only its owner can read, `pairings.json` replaced by rename.

use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use sammy_remote_link::identity::{GATEWAY_NAME, Identity};

use crate::registry::Registry;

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

/// A state directory that has been checked.
#[derive(Debug)]
pub struct State {
    directory: PathBuf,
}

impl State {
    /// Opens or creates the directory, and gives the gateway's identity and its pairings. An
    /// identity is made once; a gateway started again keeps it.
    pub fn open(directory: &Path) -> Result<(Self, Identity, Registry), StateError> {
        open_directory(directory)?;
        let certificate_path = directory.join("gateway-cert.pem");
        let key_path = directory.join("gateway-key.pem");
        let identity = match (read_private(&certificate_path)?, read_private(&key_path)?) {
            (Some(certificate), Some(key)) => {
                Identity::from_pem(&certificate, &key).map_err(|_| StateError::Malformed)?
            }
            (None, None) => {
                let made = Identity::generate(GATEWAY_NAME).map_err(|_| StateError::Failed)?;
                write_private(&key_path, made.key_pem().as_bytes())?;
                write_private(&certificate_path, made.certificate_pem().as_bytes())?;
                made
            }
            _ => return Err(StateError::Malformed),
        };
        let state = Self {
            directory: directory.to_owned(),
        };
        let registry = match read_private(&state.pairings())? {
            Some(text) => Registry::from_json(&text).ok_or(StateError::Malformed)?,
            None => Registry::default(),
        };
        Ok((state, identity, registry))
    }

    fn pairings(&self) -> PathBuf {
        self.directory.join("pairings.json")
    }

    /// Replaces `pairings.json`.
    pub fn save(&self, registry: &Registry) -> Result<(), StateError> {
        write_private(&self.pairings(), registry.to_json().as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use super::{
        State, StateError, check_directory, open_directory, read_private, restricted, write_private,
    };
    use crate::registry::tests::enrolled;

    const PREFIX: &str = "srg";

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
    fn the_identity_and_the_pairings_survive_a_reload() {
        let scratch = Scratch::new("reload");
        let directory = scratch.0.join("gw");
        let (state, identity, mut registry) = State::open(&directory).expect("opened");
        let pairing = enrolled(&mut registry, Instant::now(), "demo-device");
        state.save(&registry).expect("saved");
        for name in ["gateway-key.pem", "gateway-cert.pem", "pairings.json"] {
            assert_eq!(mode(&directory.join(name)), 0o600, "{name}");
        }
        let (_, again, reloaded) = State::open(&directory).expect("reopened");
        assert_eq!(identity.certificate(), again.certificate());
        assert_eq!(reloaded.to_json(), registry.to_json());
        assert!(reloaded.get(pairing.number()).is_some());
        fs::remove_file(directory.join("gateway-key.pem")).expect("removed");
        assert_eq!(State::open(&directory).err(), Some(StateError::Malformed));
    }
}
