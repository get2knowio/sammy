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
//! **The remote endpoint** (spec 012) is a further socket of the same kind, served by
//! [`serve_remote`] and opened only when the owner asks for it. It takes one request per
//! connection, with a client's token; a request whose token is a registered client's is a
//! remote call, decided by the policy's remote rules alone. It carries no command of the
//! owner's. It is not a network socket: any process of the owner's account can connect to it,
//! and gets nothing without a token.
//!
//! **The owner's endpoint** is a second socket of the same kind, served by [`serve_control`].
//! What is typed there is accepted only after a greeting with a key drawn at each start and
//! written to an owner-only file beside the socket. That keeps out what cannot read the file;
//! it does not keep out another process of the owner's account (issue #6).
//!
//! This file is the only one under `src/` that chooses code by target.

use std::ffi::OsString;
use std::fmt;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use sammy_core::{Caller, MailProvider, Policy, VerifiedCaller};

use crate::control::{self, Session};
use crate::diag;
use crate::limits::Bound;
use crate::mcp::{MAX_LINE_BYTES, Server};
use crate::service::{Admission, CallerTag, Host, Presence, Service};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix::random_bytes;
#[cfg(unix)]
pub use unix::{
    Listener, PrivateFile, SUPPORTED, Stream, connect, half_close, open, private_append,
    private_new, private_read, private_replace,
};

#[cfg(not(unix))]
mod unsupported;
#[cfg(not(unix))]
use unsupported::random_bytes;
#[cfg(not(unix))]
pub use unsupported::{
    Listener, PrivateFile, SUPPORTED, Stream, connect, half_close, open, private_append,
    private_new, private_read, private_replace,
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

/// Where the clients of the remote endpoint at `remote` are kept: beside it.
pub fn clients_path(remote: &Path) -> PathBuf {
    let mut name = OsString::from(remote.as_os_str());
    name.push(".clients");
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
    let mut reader = Incoming::new(stream);
    let mut writer = stream;
    while let Ok(Some(line)) = read_line(&mut reader) {
        // The same reader says whether the caller is still there while the call waits.
        let reply = server.handle_line_watching(&caller, &line, &mut reader);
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

/// The most bytes a connection reads ahead of the line it is answering, to see whether its
/// caller's input has ended. With more than this unread it looks no further: a departure is then
/// not noticed, by the check after an approval either, and an approved message is read.
pub const LOOKAHEAD_BYTES: usize = 65_536;

/// The bytes asked for by one read of a connection.
const CHUNK: usize = 8192;

/// One connection's input: its stream and the bytes read ahead of the line being answered. It
/// hands them out in the order sent, and is the connection's [`Presence`]: the caller is gone
/// once a read has found the end of input or has failed. Only the thread that serves the
/// connection holds it, so the non-blocking look is seen by no other. It prints nothing.
struct Incoming<'s> {
    stream: &'s Stream,
    held: Vec<u8>,
    /// The bytes of `held` already handed out.
    taken: usize,
    ended: bool,
    /// The failure that ended the input, given to the reader once `held` is used up.
    failed: Option<io::ErrorKind>,
}

impl<'s> Incoming<'s> {
    fn new(stream: &'s Stream) -> Self {
        Self {
            stream,
            held: Vec::new(),
            taken: 0,
            ended: false,
            failed: None,
        }
    }

    fn unread(&self) -> usize {
        self.held.len() - self.taken
    }

    /// One read of the stream into `held`; the end and a failure are remembered. `Err` also
    /// for a read that found nothing to take now, which ends nothing.
    fn take_in(&mut self) -> io::Result<()> {
        self.held.drain(..self.taken);
        self.taken = 0;
        let mut chunk = [0; CHUNK];
        let mut stream = self.stream;
        match stream.read(&mut chunk) {
            Ok(0) => self.ended = true,
            Ok(read) => self.held.extend_from_slice(&chunk[..read]),
            Err(error) => {
                if !matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) {
                    self.ended = true;
                    self.failed = Some(error.kind());
                }
                return Err(error);
            }
        }
        Ok(())
    }
}

impl Read for Incoming<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let available = self.fill_buf()?;
        let read = available.len().min(into.len());
        into[..read].copy_from_slice(&available[..read]);
        self.consume(read);
        Ok(read)
    }
}

impl BufRead for Incoming<'_> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.unread() == 0 {
            if !self.ended {
                self.take_in()?;
            } else if let Some(kind) = self.failed {
                return Err(kind.into());
            }
        }
        Ok(&self.held[self.taken..])
    }

    fn consume(&mut self, used: usize) {
        self.taken = self.held.len().min(self.taken + used);
    }
}

impl Presence for Incoming<'_> {
    /// Reads what is there now, without waiting, up to the bound; true once the end is seen.
    fn gone(&mut self) -> bool {
        if self.ended {
            return true;
        }
        if self.unread() > LOOKAHEAD_BYTES {
            return false;
        }
        // A connection that cannot be looked at has failed: whether anybody waits is not known,
        // so nothing is read for its caller.
        if self.stream.set_nonblocking(true).is_err() {
            self.ended = true;
            return true;
        }
        while !self.ended && self.unread() <= LOOKAHEAD_BYTES {
            match self.take_in() {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        // A connection that cannot be made to block again cannot be served: nothing is read for
        // its caller.
        if self.stream.set_nonblocking(false).is_err() {
            self.ended = true;
        }
        self.ended
    }
}

/// The most connections to the remote endpoint at once, counted apart from
/// [`MAX_CONNECTIONS`] and [`MAX_CONTROL_CONNECTIONS`]. One accepted beyond it is answered
/// `busy` and closed.
pub const MAX_REMOTE_CONNECTIONS: usize = 32;

/// The longest header line of a remote request, in bytes, not counting its line feed.
const HEADER_BYTES: usize = 128;

/// How long the header of a remote request may take to arrive, and then its body.
const FRAME_TIME: Duration = Duration::from_secs(5);

/// How long a remote answer may take to be taken.
const ANSWER_TIME: Duration = Duration::from_secs(5);

/// How often the counts of the minutes that are over are recorded.
const TICK: Duration = Duration::from_millis(200);

/// Accepts connections to the remote endpoint for as long as the process lives, each on a
/// thread of its own.
pub fn serve_remote<P, H>(listener: &Listener, service: &Arc<Service<P, H>>) -> !
where
    P: MailProvider + Send + Sync + 'static,
    H: Host + Send + Sync + 'static,
{
    let ticking = Arc::clone(service);
    // Without it a minute's count is recorded at the next refusal or at the stop.
    let _ = thread::Builder::new().spawn(move || {
        loop {
            thread::sleep(TICK);
            ticking.remote_port().tick();
        }
    });
    let open = Arc::new(AtomicUsize::new(0));
    let mut ordinal = 0;
    loop {
        let Ok(stream) = listener.accept() else {
            thread::sleep(Duration::from_millis(100));
            continue;
        };
        if open.load(Ordering::SeqCst) >= MAX_REMOTE_CONNECTIONS {
            answer(&stream, "busy", b"");
            service.remote_port().busy();
            continue;
        }
        open.fetch_add(1, Ordering::SeqCst);
        let place = Place(Arc::clone(&open));
        let service = Arc::clone(service);
        ordinal += 1;
        let number = ordinal;
        let _ = thread::Builder::new().spawn(move || {
            let _place = place;
            remote_connection(&stream, &service, number);
        });
    }
}

/// The caller of one remote request: its connection, and whether a bound refused it.
struct RemoteCaller<'s> {
    input: Incoming<'s>,
    limited: Option<Bound>,
}

impl Presence for RemoteCaller<'_> {
    fn gone(&mut self) -> bool {
        self.input.gone()
    }

    fn refused_by_limit(&mut self, bound: Bound) {
        self.limited = Some(bound);
    }
}

/// The next bytes of the connection if any arrive before `deadline`; `None` at the end, at a
/// failure and at the deadline.
fn arriving<'r>(reader: &'r mut Incoming<'_>, deadline: Instant) -> Option<&'r [u8]> {
    while reader.unread() == 0 && !reader.ended {
        let left = deadline.checked_duration_since(Instant::now())?;
        if left.is_zero() || reader.stream.set_read_timeout(Some(left)).is_err() {
            return None;
        }
        match reader.take_in() {
            Ok(()) => {}
            // As after the program was stopped and continued.
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    match reader.fill_buf() {
        Ok([]) | Err(_) => None,
        Ok(bytes) => Some(bytes),
    }
}

/// The token and the body's length of a header line, without its line feed.
fn header(line: &[u8]) -> Option<(&str, usize)> {
    let rest = std::str::from_utf8(line)
        .ok()?
        .strip_prefix("sammy-remote 1 ")?;
    let (token, length) = rest.split_once(' ')?;
    let plain = !length.is_empty()
        && length.bytes().all(|b| b.is_ascii_digit())
        && (length == "0" || !length.starts_with('0'));
    if token.is_empty() || !plain {
        return None;
    }
    let length = length.parse().ok().filter(|n| *n <= MAX_LINE_BYTES)?;
    Some((token, length))
}

/// The first part of a request, its header: the token and the length of the body.
fn read_header(reader: &mut Incoming<'_>) -> Option<(String, usize)> {
    let deadline = Instant::now() + FRAME_TIME;
    let mut line = Vec::new();
    loop {
        let bytes = arriving(reader, deadline)?;
        let end = bytes.iter().position(|byte| *byte == b'\n');
        let taken = end.unwrap_or(bytes.len());
        if line.len() + taken > HEADER_BYTES {
            return None;
        }
        line.extend_from_slice(&bytes[..taken]);
        reader.consume(taken + usize::from(end.is_some()));
        if end.is_some() {
            break;
        }
    }
    header(&line).map(|(token, length)| (token.to_owned(), length))
}

/// The second part, its body of exactly this length.
fn read_body(reader: &mut Incoming<'_>, length: usize) -> Option<Vec<u8>> {
    let deadline = Instant::now() + FRAME_TIME;
    let mut body = Vec::new();
    while body.len() < length {
        let bytes = arriving(reader, deadline)?;
        let taken = bytes.len().min(length - body.len());
        body.extend_from_slice(&bytes[..taken]);
        reader.consume(taken);
    }
    Some(body)
}

/// Writes one answer. A caller that has not taken it in [`ANSWER_TIME`], however slowly it
/// goes on taking it, is given up on.
fn answer(mut stream: &Stream, word: &str, bytes: &[u8]) {
    let mut out = format!("{word} {}\n", bytes.len()).into_bytes();
    out.extend_from_slice(bytes);
    let deadline = Instant::now() + ANSWER_TIME;
    // In pieces, because the time limit of a socket is for each wait and not for the whole.
    for piece in out.chunks(CHUNK) {
        let left = deadline.saturating_duration_since(Instant::now());
        // There is nobody else to tell.
        if left.is_zero()
            || stream.set_write_timeout(Some(left)).is_err()
            || stream.write_all(piece).is_err()
        {
            return;
        }
    }
}

/// Answers the one request of a remote connection.
fn remote_connection<P: MailProvider, H: Host>(
    stream: &Stream,
    service: &Service<P, H>,
    ordinal: u64,
) {
    let mut watched = RemoteCaller {
        input: Incoming::new(stream),
        limited: None,
    };
    let port = service.remote_port();
    let Some((token, length)) = read_header(&mut watched.input) else {
        return port.bad_frame();
    };
    // Nothing more is read, held or waited for on behalf of a caller without a token.
    if !port.recognizes(&token) {
        return answer(stream, "credential", b"");
    }
    let Some(body) = read_body(&mut watched.input, length) else {
        return port.bad_frame();
    };
    // Checked again: the client may have been revoked while the body arrived.
    let tag = match port.admit(ordinal, &token) {
        Admission::Client(tag) => tag,
        Admission::Unknown => return answer(stream, "credential", b""),
        Admission::Limited(bound) => return answer(stream, "limit", bound.name().as_bytes()),
    };
    // The second and last place outside tests that declares a caller verified: the request
    // came in through the endpoint whose restriction was checked, with a registered token.
    let caller = Caller::Verified(VerifiedCaller::remote_endpoint());
    let server = Server::new(service.caller_port(), tag);
    let reply = server.handle_line_watching(&caller, &body, &mut watched);
    match (watched.limited, reply.line) {
        (Some(bound), _) => answer(stream, "limit", bound.name().as_bytes()),
        (None, Some(line)) => answer(stream, "reply", line.as_bytes()),
        (None, None) => answer(stream, "silent", b""),
    }
    if let Some(class) = reply.outcome {
        diag::emit(&diag::Line::CallOutcome(class));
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

    /// The connection's reader over a pair of connected sockets (spec 011, rows CG30 to CG35).
    #[cfg(unix)]
    mod incoming {
        use std::io::{BufRead, BufReader, Write};
        use std::net::Shutdown;
        use std::os::unix::net::UnixStream;
        use std::thread;
        use std::time::{Duration, Instant};

        use super::super::{Incoming, LOOKAHEAD_BYTES, read_line};
        use crate::mcp::MAX_LINE_BYTES;
        use crate::service::Presence;

        /// Only a guard against a hang.
        const PATIENCE: Duration = Duration::from_secs(30);

        fn pair() -> (UnixStream, UnixStream) {
            let (service, peer) = UnixStream::pair().expect("a pair");
            service
                .set_read_timeout(Some(PATIENCE))
                .expect("a guard against a hang");
            (service, peer)
        }

        fn next(reader: &mut Incoming<'_>) -> Option<String> {
            read_line(reader)
                .expect("read")
                .map(|line| String::from_utf8(line).expect("text"))
        }

        #[test]
        fn cg30_the_end_is_seen() {
            let (service, peer) = pair();
            let mut reader = Incoming::new(&service);
            drop(peer);
            assert!(reader.gone());
            assert!(reader.gone());
            assert_eq!(next(&mut reader), None);
            assert!(reader.gone());
        }

        #[test]
        fn cg31_a_half_closed_peer() {
            let (service, peer) = pair();
            let mut reader = Incoming::new(&service);
            peer.shutdown(Shutdown::Write).expect("shut down");
            assert!(reader.gone());
            (&service).write_all(b"denied\n").expect("written");
            let mut reply = String::new();
            BufReader::new(&peer).read_line(&mut reply).expect("read");
            assert_eq!(reply, "denied\n");
        }

        #[test]
        fn cg32_a_silent_peer() {
            let (service, mut peer) = pair();
            let mut reader = Incoming::new(&service);
            let asked = Instant::now();
            assert!(!reader.gone());
            assert!(asked.elapsed() < Duration::from_secs(5));
            // Blocking again: a read waits for what comes later.
            let later = thread::spawn(move || {
                thread::sleep(Duration::from_millis(100));
                peer.write_all(b"later\n").expect("written");
                peer
            });
            assert_eq!(next(&mut reader).as_deref(), Some("later"));
            drop(later.join().expect("the peer"));
        }

        #[test]
        fn cg33_nothing_is_lost() {
            let (service, mut peer) = pair();
            let mut reader = Incoming::new(&service);
            peer.write_all(b"one\ntwo\nthree\nfo").expect("written");
            assert!(!reader.gone());
            assert_eq!(next(&mut reader).as_deref(), Some("one"));
            peer.write_all(b"ur\n").expect("written");
            drop(peer);
            assert!(reader.gone());
            for line in ["two", "three", "four"] {
                assert_eq!(next(&mut reader).as_deref(), Some(line));
            }
            assert_eq!(next(&mut reader), None);
        }

        #[test]
        fn cg34_the_look_ahead_bound() {
            let (service, mut peer) = pair();
            let mut reader = Incoming::new(&service);
            let lines = (LOOKAHEAD_BYTES + 20_000) / 100;
            // On a thread of its own: a socket holds less than this.
            let sending = thread::spawn(move || {
                let line = [&[b'a'; 99][..], b"\n"].concat();
                for _ in 0..lines {
                    peer.write_all(&line).expect("written");
                }
            });
            let started = Instant::now();
            while reader.unread() <= LOOKAHEAD_BYTES {
                assert!(!reader.gone());
                assert!(started.elapsed() < PATIENCE);
            }
            assert!(!reader.gone());
            assert!(
                reader.unread() <= LOOKAHEAD_BYTES + 8192,
                "{}",
                reader.unread()
            );
            for _ in 0..lines {
                assert_eq!(next(&mut reader).map(|line| line.len()), Some(99));
            }
            sending.join().expect("all was sent");
            assert!(reader.gone());
            assert_eq!(next(&mut reader), None);
        }

        #[test]
        fn cg36_the_bound_itself() {
            for (sent, seen) in [(LOOKAHEAD_BYTES, true), (LOOKAHEAD_BYTES + 1, false)] {
                let (service, mut peer) = pair();
                let mut reader = Incoming::new(&service);
                // The peer sends all of it, no line feed among it, and closes.
                let sending = thread::spawn(move || {
                    peer.write_all(&vec![b'a'; sent]).expect("written");
                });
                let started = Instant::now();
                while reader.unread() < sent {
                    reader.gone();
                    assert!(started.elapsed() < PATIENCE);
                }
                sending.join().expect("all was sent");
                assert_eq!(reader.gone(), seen, "{sent}");
                assert_eq!(next(&mut reader).map(|line| line.len()), Some(sent));
                assert!(reader.gone());
            }
        }

        #[test]
        fn cg35_the_line_bound_survives() {
            let (service, mut peer) = pair();
            let mut reader = Incoming::new(&service);
            let sending = thread::spawn(move || {
                let mut input = vec![b'a'; MAX_LINE_BYTES + 500];
                input.extend_from_slice(b"\nnext\n\nlast");
                peer.write_all(&input).expect("written");
            });
            let mut lengths = Vec::new();
            let mut last = None;
            loop {
                reader.gone();
                let Some(line) = next(&mut reader) else {
                    break;
                };
                lengths.push(line.len());
                last = Some(line);
            }
            sending.join().expect("all was sent");
            assert_eq!(lengths, [MAX_LINE_BYTES + 1, 4, 0, 4]);
            assert_eq!(last.as_deref(), Some("last"));
        }
    }
}
