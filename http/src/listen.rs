//! Start-up and the accept loop. The loop is the program's own because it bounds what the web
//! framework's serving does not (research R-V4): the number of connections, the time for the
//! headers, their size and one request to a connection.

use std::convert::Infallible;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, Response};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite};
use tokio::net::{TcpListener, TcpStream};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::{Notify, Semaphore};

use crate::channel;
use crate::cli::{self, Config, Refused};
use crate::diag::{self, Line};
use crate::gate::Gate;

/// HTTP connections held at once; one more is closed.
const MAX_CONNECTIONS: usize = 32;
/// The time for the request line and the headers.
const HEADER_TIME: Duration = Duration::from_secs(5);
/// The header block, in bytes.
const MAX_HEADER_BYTES: usize = 16 * 1024;
/// The time for an answer to be taken, as the service gives its own.
const ANSWER_TIME: Duration = Duration::from_secs(5);
/// The most bytes read behind a request while it waits, to see whether its caller has left. A
/// connection has one request, so they are thrown away; a caller that sends more is let go.
const MAX_BEHIND_BYTES: usize = 65_536;
/// The wait after a connection could not be accepted, so that a lack of descriptors does not
/// spin.
const ACCEPT_AGAIN: Duration = Duration::from_millis(50);

const EXIT_OK: u8 = 0;
const EXIT_USAGE: u8 = 64;
const EXIT_ENDPOINT: u8 = 73;

/// Whether `path` is a socket only `account` can use, in a directory only it can enter. Who
/// listens there is asked again at each connection (`channel`).
fn owners_socket(path: &Path, account: u32) -> bool {
    let directory = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let (Ok(socket), Ok(directory)) = (fs::symlink_metadata(path), fs::symlink_metadata(directory))
    else {
        return false;
    };
    socket.file_type().is_socket()
        && socket.mode() & 0o077 == 0
        && directory.is_dir()
        && directory.mode() & 0o077 == 0
        && socket.uid() == account
        && directory.uid() == account
}

/// Runs the program to its exit status.
pub(crate) fn run(args: impl IntoIterator<Item = OsString>) -> u8 {
    let config = match cli::parse(args) {
        Ok(config) => config,
        Err(refused) => {
            diag::emit(&match refused {
                Refused::Usage => Line::Usage,
                Refused::NotLoopback => Line::NotLoopback,
            });
            return EXIT_USAGE;
        }
    };
    let Ok(runtime) = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    else {
        diag::emit(&Line::NotListening);
        return EXIT_ENDPOINT;
    };
    runtime.block_on(serve(config))
}

async fn serve(config: Config) -> u8 {
    if !channel::own_account().is_ok_and(|account| owners_socket(&config.service, account)) {
        diag::emit(&Line::ServiceSocketRefused);
        return EXIT_ENDPOINT;
    }
    let refused = || {
        diag::emit(&Line::NotListening);
        EXIT_ENDPOINT
    };
    let Ok(listener) = TcpListener::bind(config.listen).await else {
        return refused();
    };
    let Ok(address) = listener.local_addr() else {
        return refused();
    };
    // Before the address is told, so that whoever waits for it can then ask for the counts.
    let (Ok(mut terminate), Ok(mut interrupt)) = (
        signal(SignalKind::terminate()),
        signal(SignalKind::interrupt()),
    ) else {
        return refused();
    };
    let gate = Arc::new(Gate::new(address, config.service, config.hosts));
    diag::emit(&Line::Listening(address));

    let places = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept() => accepted,
            _ = terminate.recv() => break,
            _ = interrupt.recv() => break,
        };
        let Ok((stream, _)) = accepted else {
            tokio::time::sleep(ACCEPT_AGAIN).await;
            continue;
        };
        // No place: the connection is closed unread.
        let Ok(place) = Arc::clone(&places).try_acquire_owned() else {
            continue;
        };
        let gate = Arc::clone(&gate);
        tokio::spawn(async move {
            connection(stream, gate).await;
            drop(place);
        });
    }
    diag::emit(&Line::Stopped(gate.counts()));
    EXIT_OK
}

/// How far the one request of a connection has come.
#[derive(Default)]
pub(crate) struct Progress {
    /// It passed the gate, its body has been read, and the service is being asked.
    pub(crate) passed: Notify,
    /// Its answer is there to be written.
    answered: Notify,
}

/// One connection, one request.
async fn connection(stream: TcpStream, gate: Arc<Gate>) {
    // A connection that cannot be watched is not served.
    let Ok((stream, behind)) = twice(stream) else {
        return;
    };
    one_request(stream, behind, move |request, progress| {
        let gate = Arc::clone(&gate);
        async move { gate.handle(request, &progress).await }
    })
    .await;
}

/// Two handles on one connection, each woken for itself.
fn twice(stream: TcpStream) -> io::Result<(TcpStream, TcpStream)> {
    let stream = stream.into_std()?;
    let behind = stream.try_clone()?;
    Ok((TcpStream::from_std(stream)?, TcpStream::from_std(behind)?))
}

/// Serves the one request of `stream`, and ends when its answer is written, when the caller has
/// left, or when the caller does not take the answer. `behind` reads the same connection.
async fn one_request<F, A>(
    stream: impl AsyncRead + AsyncWrite + Unpin,
    behind: impl AsyncRead + Unpin,
    handle: F,
) where
    F: Fn(Request<Incoming>, Arc<Progress>) -> A,
    A: Future<Output = Response<Body>>,
{
    let progress = Arc::new(Progress::default());
    let service = service_fn(|request| {
        let progress = Arc::clone(&progress);
        let answer = handle(request, Arc::clone(&progress));
        async move {
            let answer = answer.await;
            progress.answered.notify_one();
            Ok::<_, Infallible>(answer)
        }
    });
    let serving = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_TIME)
        .keep_alive(false)
        .max_buf_size(MAX_HEADER_BYTES)
        .serve_connection(TokioIo::new(stream), service);
    let over = async {
        tokio::select! {
            () = async {
                progress.passed.notified().await;
                left(behind).await;
            } => return,
            () = progress.answered.notified() => {}
        }
        tokio::time::sleep(ANSWER_TIME).await;
    };
    // Dropping the request's own future closes the service's side, which is how a caller that
    // leaves reaches it. A connection that fails has nobody to be told.
    tokio::select! {
        biased;
        _ = serving => {}
        () = over => {}
    }
}

/// Returns when the caller has left: at the end of its input. hyper sees that too, but looks no
/// further once a byte stands behind the request.
async fn left(mut behind: impl AsyncRead + Unpin) {
    let mut chunk = [0; 1024];
    let mut read = 0;
    while read <= MAX_BEHIND_BYTES {
        match behind.read(&mut chunk).await {
            Ok(0) | Err(_) => return,
            Ok(more) => read += more,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::os::unix::net::UnixListener;
    use std::time::Instant;

    use tokio::io::AsyncWriteExt;

    use super::*;

    /// A short path nothing has.
    fn fresh(prefix: &str) -> std::path::PathBuf {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let now = now.expect("after 1970").as_nanos();
        std::env::temp_dir().join(format!("{prefix}{now:x}"))
    }

    /// The start check names the account: a socket and a directory that are restricted, but to
    /// somebody else, are not the owner's.
    #[test]
    fn only_the_accounts_own_socket_is_the_owners() {
        let directory = fresh("shu");
        fs::create_dir(&directory).expect("a directory");
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("restricted");
        let path = directory.join("s");
        let _listener = UnixListener::bind(&path).expect("a socket");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("restricted");
        let account = fs::metadata(&path).expect("there").uid();
        assert!(owners_socket(&path, account));
        assert!(!owners_socket(&path, account.wrapping_add(1)));
        fs::remove_dir_all(&directory).expect("removed");
    }

    /// The account the program finds is the one its files get.
    #[tokio::test]
    async fn the_own_account_is_the_one_that_owns_a_new_file() {
        let path = fresh("sha");
        fs::write(&path, "").expect("written");
        let owner = fs::metadata(&path).expect("there").uid();
        fs::remove_file(&path).expect("removed");
        assert_eq!(channel::own_account().expect("known"), owner);
    }

    /// A caller that takes nothing of its answer. The system's buffers are out of the picture:
    /// how much they hold is not this program's to say.
    #[tokio::test]
    async fn an_answer_that_is_not_taken_is_given_up() {
        let (mut caller, stream) = tokio::io::duplex(1024);
        let (_open, behind) = tokio::io::duplex(1);
        caller
            .write_all(b"GET / HTTP/1.1\r\nHost: a\r\n\r\n")
            .await
            .expect("sent");
        let started = Instant::now();
        let served = one_request(stream, behind, |_, _| async {
            Response::new(Body::from(vec![b' '; 100_000]))
        });
        tokio::time::timeout(Duration::from_secs(30), served)
            .await
            .expect("the connection was held");
        assert!(started.elapsed() >= Duration::from_secs(4));
        drop(caller);
    }
}
