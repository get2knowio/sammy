//! A Unix domain socket in a directory only the owner can enter, restricted and checked with
//! the standard library (contracts/cli-and-endpoint.md §5).

use std::fmt;
use std::fs::{self, DirBuilder, File, Metadata, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::{
    DirBuilderExt, FileExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt,
};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

use super::{EndpointError, KEY_BYTES};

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

/// The directory a path names a file in.
fn directory_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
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
    let parent = directory_of(path);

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

/// Bytes from the operating system's random source.
pub(super) fn random_bytes() -> Result<[u8; KEY_BYTES], EndpointError> {
    let mut bytes = [0; KEY_BYTES];
    File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .map_err(|_| EndpointError::NotCreated)?;
    Ok(bytes)
}

/// A file this process created, to be removed at the end.
pub struct PrivateFile {
    path: PathBuf,
    identity: (u64, u64),
}

impl fmt::Debug for PrivateFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrivateFile(..)")
    }
}

impl PrivateFile {
    /// Removes the file, if it is still the one this value created.
    pub fn remove(&self) {
        if fs::symlink_metadata(&self.path).is_ok_and(|m| identity(&m) == self.identity) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Creates a file that must not exist, readable and writable by its owner alone, and writes
/// `content` to it.
pub fn private_new(path: &Path, content: &[u8]) -> Result<PrivateFile, EndpointError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => EndpointError::Exists,
            _ => EndpointError::NotCreated,
        })?;
    let made = file.metadata().map_err(|_| EndpointError::NotCreated)?;
    let made = PrivateFile {
        path: path.to_owned(),
        identity: identity(&made),
    };
    file.set_permissions(Permissions::from_mode(0o600))
        .and_then(|()| file.write_all(content))
        .map(|()| made)
        .map_err(|_| {
            // Created a moment ago by this process.
            let _ = fs::remove_file(path);
            EndpointError::NotCreated
        })
}

/// The content of an owner-only file of at most `bound` bytes, or of the first `bound + 1` of a
/// longer one; `None` if there is no file. A file that others can access, that is reached
/// through a link or that is not its directory's owner's is refused.
pub fn private_read(path: &Path, bound: usize) -> Result<Option<Vec<u8>>, EndpointError> {
    let found = match fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(EndpointError::NotCreated),
    };
    let private = |m: &Metadata| {
        m.is_file()
            && m.mode() & 0o077 == 0
            && fs::metadata(directory_of(path)).is_ok_and(|directory| directory.uid() == m.uid())
    };
    if !private(&found) {
        return Err(EndpointError::NotRestricted);
    }
    let file = File::open(path).map_err(|_| EndpointError::NotCreated)?;
    // What was opened is what was checked.
    let opened = file.metadata().map_err(|_| EndpointError::NotCreated)?;
    if !private(&opened) || identity(&opened) != identity(&found) {
        return Err(EndpointError::NotRestricted);
    }
    let mut content = Vec::new();
    file.take(bound as u64 + 1)
        .read_to_end(&mut content)
        .map_err(|_| EndpointError::NotCreated)?;
    Ok(Some(content))
}

/// Puts `content` in place of the file at `path`, which need not exist: a new file made as
/// [`private_new`] makes one, in the same directory, then renamed over it. Either the whole of
/// the new content is there afterwards or the old file is as it was. The directory is flushed
/// too, so that a power cut does not bring the old file back; if only that fails, the new
/// content is there and the answer is still an error.
pub fn private_replace(path: &Path, content: &[u8]) -> Result<(), EndpointError> {
    let mut name = path.as_os_str().to_owned();
    name.push(".new-");
    // A name no earlier run can have left behind.
    name.push(&super::random_key()?.hex()[..16]);
    let new = PathBuf::from(name);
    let made = private_new(&new, content)?;
    File::open(&new)
        .and_then(|file| file.sync_all())
        .and_then(|()| fs::rename(&new, path))
        .map_err(|_| {
            made.remove();
            EndpointError::NotCreated
        })?;
    File::open(directory_of(path))
        .and_then(|directory| directory.sync_all())
        .map_err(|_| EndpointError::NotCreated)
}

/// Opens for appending a file that does not exist, which is created for its owner alone, or a
/// regular file, not reached through a link, with no group or other bit and the owner of its
/// directory. Nothing in an existing file is changed, its mode included; if its last line was
/// cut short, a line feed is appended, so that what is written next is a line of its own.
pub fn private_append(path: &Path) -> Result<File, EndpointError> {
    let parent = directory_of(path);
    let private = |m: &Metadata| {
        m.is_file()
            && m.mode() & 0o077 == 0
            && fs::metadata(parent).is_ok_and(|directory| directory.uid() == m.uid())
    };
    let existing = match fs::symlink_metadata(path) {
        Ok(found) if found.is_dir() => return Err(EndpointError::NotCreated),
        Ok(found) if private(&found) => Some(identity(&found)),
        Ok(_) => return Err(EndpointError::NotRestricted),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(_) => return Err(EndpointError::NotCreated),
    };
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create_new(existing.is_none())
        .mode(0o600)
        .open(path)
        .map_err(|_| EndpointError::NotCreated)?;
    // What was opened is what was checked.
    let opened = file.metadata().map_err(|_| EndpointError::NotCreated)?;
    if !private(&opened) || existing.is_some_and(|checked| checked != identity(&opened)) {
        return Err(EndpointError::NotRestricted);
    }
    end_last_line(&mut file, opened.len()).map_err(|_| EndpointError::NotCreated)?;
    Ok(file)
}

/// Ends the last line of a file of `length` bytes if it was cut short. Only that byte is read.
fn end_last_line(file: &mut File, length: u64) -> io::Result<()> {
    let Some(last) = length.checked_sub(1) else {
        return Ok(());
    };
    let mut byte = [0];
    file.read_exact_at(&mut byte, last)?;
    if byte == *b"\n" {
        return Ok(());
    }
    file.write_all(b"\n")
}
