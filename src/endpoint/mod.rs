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
//! This file is the only one under `src/` that chooses code by target.

use std::fmt;
use std::io::{self, BufRead, BufReader, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use sammy_core::{Caller, MailProvider, VerifiedCaller};

use crate::diag;
use crate::mcp::{MAX_LINE_BYTES, Server};
use crate::service::{Host, Service};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::{Listener, SUPPORTED, Stream, connect, half_close, open};

#[cfg(not(unix))]
mod unsupported;
#[cfg(not(unix))]
pub use unsupported::{Listener, SUPPORTED, Stream, connect, half_close, open};

/// The most connections served at once. One accepted beyond it is closed without a reply.
pub const MAX_CONNECTIONS: usize = 16;

/// Why the endpoint could not be opened or reached. It holds no path.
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
        // If no thread can be had, the closure is dropped, which closes the connection and
        // gives its place back.
        let _ = thread::Builder::new().spawn(move || {
            let _place = place;
            connection(&stream, &service);
        });
    }
}

/// Answers one connection's lines in order until its peer stops writing. A failed read or write
/// ends this connection only.
fn connection<P: MailProvider, H: Host>(stream: &Stream, service: &Service<P, H>) {
    // The one place outside tests that declares a caller verified: the connection came in
    // through the endpoint whose restriction was checked.
    let caller = Caller::Verified(VerifiedCaller::local_endpoint());
    let server = Server::new(service);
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
