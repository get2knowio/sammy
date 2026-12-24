//! The local endpoint of the owner's service, and the loop that serves it.
//!
//! **The boundary.** `sammy serve` is started by the owner. It takes the policy, the store, the
//! device identifier and the endpoint's path from its own command line, and nothing from a
//! client. Every connection it accepts is treated as the one local profile
//! ([`VerifiedCaller::local_endpoint`]); nothing a peer sends selects anything else, and the
//! endpoint has no method that reads or changes the policy, approves, grants or stops.
//!
//! **What is checked.** On Unix targets the endpoint is a socket in a directory that no other
//! account can enter. At every start the service verifies the directory's and the socket's
//! modes and that both have one owner, and serves nothing if it cannot.
//!
//! **What is not.** That another account is in fact refused is the operating system's part and
//! is not observed by any automated check (issue #4). The peer's identity is not read, so any
//! process of the owner's account can connect. The directories above the socket's own are not
//! checked: an account that can rename entries there could put its own directory in the place.
//! The bridge does not check what listens at the path it is given.
//!
//! **Windows** and other targets without Unix domain sockets are unsupported: the endpoint
//! cannot be restricted and checked there under the workspace's rules, so nothing is served
//! (issue #48).
//!
//! **The owner's endpoint** is a second socket of the same kind, served by [`serve_control`].
//! What is typed there is accepted only after a greeting with a key drawn at each start and
//! written to an owner-only file beside the socket. That keeps out what cannot read the file;
//! it does not keep out another process of the owner's account (issue #6).
//!
//! This file is the only one under `src/` that chooses code by target.

use std::ffi::OsString;
use std::fmt;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use sammy_core::{Caller, MailProvider, Policy, VerifiedCaller};

use crate::control::{self, Session};
use crate::diag;
use crate::mcp::{MAX_LINE_BYTES, Server};
use crate::service::{CallerTag, Host, Service};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix::random_bytes;
#[cfg(unix)]
pub use unix::{
    Listener, PrivateFile, SUPPORTED, Stream, connect, half_close, open, private_append,
    private_new,
};

#[cfg(not(unix))]
mod unsupported;
#[cfg(not(unix))]
use unsupported::random_bytes;
#[cfg(not(unix))]
pub use unsupported::{
    Listener, PrivateFile, SUPPORTED, Stream, connect, half_close, open, private_append,
    private_new,
};

/// The bytes of one run's owner key.
pub const KEY_BYTES: usize = 32;

/// The key of one run, as 64 lowercase hexadecimal characters. It prints nothing of itself.
pub struct Key(String);

impl Key {
    /// The key of these bytes.
    pub fn from_bytes(bytes: [u8; KEY_BYTES]) -> Self {
        Self(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    /// The characters, for the key file and the greeting.
    pub fn hex(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(<redacted>)")
    }
}

/// A new key from the operating system's random source.
pub fn random_key() -> Result<Key, EndpointError> {
    random_bytes().map(Key::from_bytes)
}

/// Where the key of the owner's endpoint at `control` is written: beside it.
pub fn key_path(control: &Path) -> PathBuf {
    let mut name = OsString::from(control.as_os_str());
    name.push(".key");
    PathBuf::from(name)
}

/// The most connections served at once. One accepted beyond it is closed without a reply.
pub const MAX_CONNECTIONS: usize = 16;

/// Why an endpoint or a private file could not be made or reached. It holds no path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointError {
    /// This target has no endpoint that can be restricted and checked.
    Unsupported,
    /// Something already exists at the path.
    Exists,
    /// The endpoint could not be shown to be restricted to the owner.
    NotRestricted,
    /// The endpoint could not be created.
    NotCreated,
    /// Nothing answered at the path.
    Unreachable,
}

impl fmt::Display for EndpointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unsupported => "unsupported",
            Self::Exists => "exists",
            Self::NotRestricted => "not restricted",
            Self::NotCreated => "not created",
            Self::Unreachable => "unreachable",
        })
    }
}

impl std::error::Error for EndpointError {}

/// One connection's place among the [`MAX_CONNECTIONS`].
struct Place(Arc<AtomicUsize>);

impl Drop for Place {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Accepts connections for as long as the process lives, each on a thread of its own.
pub fn serve<P, H>(listener: &Listener, service: &Arc<Service<P, H>>) -> !
where
    P: MailProvider + Send + Sync + 'static,
    H: Host + Send + Sync + 'static,
{
    let open = Arc::new(AtomicUsize::new(0));
    let mut ordinal = 0;
    loop {
        let Ok(stream) = listener.accept() else {
            // A failure that persists, such as no free descriptor, must not spin.
            thread::sleep(Duration::from_millis(100));
            continue;
        };
        // Only this loop adds, so the count cannot pass the bound between the two steps.
        if open.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
            continue;
        }
        open.fetch_add(1, Ordering::SeqCst);
        let place = Place(Arc::clone(&open));
        let service = Arc::clone(service);
        ordinal += 1;
        let tag = CallerTag::new(ordinal);
        // If no thread can be had, the closure is dropped, which closes the connection and
        // gives its place back.
        let _ = thread::Builder::new().spawn(move || {
            let _place = place;
            connection(&stream, &service, tag);
        });
    }
}

/// Answers one connection's lines in order until its peer stops writing. A failed read or write
/// ends this connection only.
fn connection<P: MailProvider, H: Host>(stream: &Stream, service: &Service<P, H>, tag: CallerTag) {
    // The one place outside tests that declares a caller verified: the connection came in
    // through the endpoint whose restriction was checked.
    let caller = Caller::Verified(VerifiedCaller::local_endpoint());
    let server = Server::new(service.caller_port(), tag);
    let mut reader = BufReader::new(stream);
    let mut writer = stream;
    while let Ok(Some(line)) = read_line(&mut reader) {
        let reply = server.handle_line(&caller, &line);
        let written = match reply.line {
            Some(mut line) => {
                line.push('\n');
                writer.write_all(line.as_bytes())
            }
            None => Ok(()),
        };
        if let Some(class) = reply.outcome {
            diag::emit(&diag::Line::CallOutcome(class));
        }
        if written.is_err() {
            break;
        }
    }
}

/// The most connections to the owner's endpoint at once.
pub const MAX_CONTROL_CONNECTIONS: usize = 4;

/// Accepts connections to the owner's endpoint for as long as the process lives. `reload` reads
/// the policy file named at start.
pub fn serve_control<P, H, R>(
    listener: &Listener,
    service: &Arc<Service<P, H>>,
    key: &Arc<Key>,
    reload: &R,
) -> !
where
    P: MailProvider + Send + Sync + 'static,
    H: Host + Send + Sync + 'static,
    R: Fn() -> Result<Policy, ()> + Clone + Send + 'static,
{
    let open = Arc::new(AtomicUsize::new(0));
    loop {
        let Ok(stream) = listener.accept() else {
            thread::sleep(Duration::from_millis(100));
            continue;
        };
        if open.load(Ordering::SeqCst) >= MAX_CONTROL_CONNECTIONS {
            continue;
        }
        open.fetch_add(1, Ordering::SeqCst);
        let place = Place(Arc::clone(&open));
        let (service, key, reload) = (Arc::clone(service), Arc::clone(key), reload.clone());
        let _ = thread::Builder::new().spawn(move || {
            let _place = place;
            owner_connection(&stream, &service, &key, reload);
        });
    }
}

/// Feeds one connection's lines to a session and writes what becomes due meanwhile.
fn owner_connection<P, H, R>(stream: &Stream, service: &Service<P, H>, key: &Key, reload: R)
where
    P: MailProvider + Sync,
    H: Host + Sync,
    R: Fn() -> Result<Policy, ()> + Send,
{
    // One lock over the session and the writing, so that lines go out in the order they
    // became due.
    let session = Mutex::new(Session::new(service.owner_port(), key, reload));
    let done = AtomicBool::new(false);
    let seen = AtomicU64::new(0);
    thread::scope(|scope| {
        let events = thread::Builder::new().spawn_scoped(scope, || {
            while !done.load(Ordering::SeqCst) {
                let now = service.owner_port().changes(seen.load(Ordering::SeqCst));
                seen.store(now, Ordering::SeqCst);
                let mut session = session.lock().unwrap_or_else(PoisonError::into_inner);
                let lines = session.events();
                if write_lines(stream, lines).is_err() {
                    break;
                }
            }
        });
        // Without the thread that tells of requests, the connection is of no use.
        if events.is_ok() {
            let mut reader = BufReader::new(stream);
            while let Ok(Some(line)) = read_bounded(&mut reader, control::MAX_LINE_BYTES) {
                let mut session = session.lock().unwrap_or_else(PoisonError::into_inner);
                let step = session.handle_line(&line);
                if write_lines(stream, step.lines).is_err() || step.close {
                    break;
                }
            }
        }
        done.store(true, Ordering::SeqCst);
    });
    // Dropping the session here detaches it.
}

fn write_lines(mut stream: &Stream, lines: Vec<String>) -> io::Result<()> {
    for mut line in lines {
        line.push('\n');
        stream.write_all(line.as_bytes())?;
    }
    Ok(())
}

/// The next line without its line feed, or the first `bound + 1` bytes of a longer one, as soon
/// as they are there; `None` at the end.
fn read_bounded(reader: &mut impl BufRead, bound: usize) -> io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    loop {
        let available = match reader.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if available.is_empty() {
            return Ok((!line.is_empty()).then_some(line));
        }
        let end = available.iter().position(|byte| *byte == b'\n');
        let chunk = &available[..end.unwrap_or(available.len())];
        let room = (bound + 1).saturating_sub(line.len());
        line.extend_from_slice(&chunk[..chunk.len().min(room)]);
        let used = end.map_or(available.len(), |end| end + 1);
        reader.consume(used);
        if end.is_some() || line.len() > bound {
            return Ok(Some(line));
        }
    }
}

/// The next line without its line feed; `None` at the end. Of a line over the bound only one
/// byte more than the bound is kept, which is what gets it refused, and the rest is read and
/// discarded.
fn read_line(reader: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    let mut any = false;
    loop {
        let available = match reader.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if available.is_empty() {
            return Ok(any.then_some(line));
        }
        any = true;
        let end = available.iter().position(|byte| *byte == b'\n');
        let chunk = &available[..end.unwrap_or(available.len())];
        let room = (MAX_LINE_BYTES + 1).saturating_sub(line.len());
        line.extend_from_slice(&chunk[..chunk.len().min(room)]);
        let used = end.map_or(available.len(), |end| end + 1);
        reader.consume(used);
        if end.is_some() {
            return Ok(Some(line));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::BufReader;

    use super::read_line;
    use crate::mcp::MAX_LINE_BYTES;

    #[test]
    fn lines_are_bounded_and_the_next_is_read() {
        let mut input = vec![b'a'; MAX_LINE_BYTES + 500];
        input.extend_from_slice(b"\nnext\n\nlast");
        let mut reader = BufReader::with_capacity(97, input.as_slice());
        let mut lines = Vec::new();
        while let Ok(Some(line)) = read_line(&mut reader) {
            lines.push(line);
        }
        let lengths: Vec<usize> = lines.iter().map(Vec::len).collect();
        assert_eq!(lengths, [MAX_LINE_BYTES + 1, 4, 0, 4]);
        assert_eq!(lines.last().map(Vec::as_slice), Some(&b"last"[..]));
    }
}
