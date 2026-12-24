//! A Unix domain socket in a directory only the owner can enter, restricted and checked with
//! the standard library (contracts/cli-and-endpoint.md §5).

use std::fmt;
use std::fs::{self, DirBuilder, Metadata, Permissions};
use std::io::{self, ErrorKind};
use std::net::Shutdown;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

use super::EndpointError;

/// This target has an endpoint.
pub const SUPPORTED: bool = true;

/// One connection.
pub type Stream = UnixStream;

/// A bound, restricted and checked socket.
pub struct Listener {
    socket: UnixListener,
    path: PathBuf,
    /// The device and inode of the socket this value created.
    identity: (u64, u64),
}

impl fmt::Debug for Listener {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Listener(..)")
    }
}

impl Listener {
    /// Waits for a connection.
    pub fn accept(&self) -> io::Result<Stream> {
        self.socket.accept().map(|(stream, _)| stream)
    }

    /// Removes the socket file, if it is still the one this value created.
    pub fn close(&self) {
        if fs::symlink_metadata(&self.path).is_ok_and(|m| identity(&m) == self.identity) {
            // A file that cannot be removed is left for the owner, as after a kill.
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn identity(metadata: &Metadata) -> (u64, u64) {
    (metadata.dev(), metadata.ino())
}

/// The directory read without following a link: a directory with no group or other bit.
fn owner_only_directory(path: &Path) -> Result<Metadata, EndpointError> {
    let metadata = fs::symlink_metadata(path).map_err(|_| EndpointError::NotRestricted)?;
    if metadata.is_dir() && metadata.mode() & 0o077 == 0 {
        Ok(metadata)
    } else {
        Err(EndpointError::NotRestricted)
    }
}

/// Opens the endpoint at `path`. It never removes or replaces a path it did not create, and
/// never changes the mode of a directory that existed.
pub fn open(path: &Path) -> Result<Listener, EndpointError> {
    if path.file_name().is_none() {
        return Err(EndpointError::NotCreated);
    }
    let parent = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };

    // 1. Create the directory, one level, if it is missing.
    match fs::symlink_metadata(parent) {
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {
            match DirBuilder::new().mode(0o700).create(parent) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(_) => return Err(EndpointError::NotCreated),
            }
        }
        Err(_) => return Err(EndpointError::NotCreated),
    }
    // 2. The directory is the control, checked before the socket exists.
    owner_only_directory(parent)?;
    // 3. The path is free.
    match fs::symlink_metadata(path) {
        Ok(_) => return Err(EndpointError::Exists),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(EndpointError::NotCreated),
    }
    // 4. Bind.
    let socket = UnixListener::bind(path).map_err(|_| EndpointError::NotCreated)?;
    // 5 and 6. Restrict, then read both again.
    restrict(parent, path).map(|identity| Listener {
        socket,
        path: path.to_owned(),
        identity,
    })
}

/// Restricts the socket just created and verifies it and its directory; removes the socket on
/// a failure.
fn restrict(parent: &Path, path: &Path) -> Result<(u64, u64), EndpointError> {
    let checked = fs::set_permissions(path, Permissions::from_mode(0o600))
        .ok()
        .and_then(|()| {
            let socket = fs::symlink_metadata(path).ok()?;
            let directory = owner_only_directory(parent).ok()?;
            (socket.file_type().is_socket()
                && socket.mode() & 0o077 == 0
                && socket.uid() == directory.uid())
            .then(|| identity(&socket))
        });
    checked.ok_or_else(|| {
        // Created a moment ago by this process.
        let _ = fs::remove_file(path);
        EndpointError::NotRestricted
    })
}

/// Connects to the service at `path`.
pub fn connect(path: &Path) -> Result<Stream, EndpointError> {
    UnixStream::connect(path).map_err(|_| EndpointError::Unreachable)
}

/// Tells the peer that no more will be written; replies still arrive.
pub fn half_close(stream: &Stream) {
    // A connection already closed needs no telling.
    let _ = stream.shutdown(Shutdown::Write);
}
