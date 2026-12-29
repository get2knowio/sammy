//! The program's one connection outward: the service's remote endpoint, a Unix socket
//! (contracts/remote-endpoint.md). One request, one answer, and the connection is dropped.
//! Dropping it, because the caller has left, is what tells the service so.

use std::io;
use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

/// The longest answer read: far more than a reply holds.
const MAX_ANSWER_BYTES: usize = 16 << 20;
/// The longest head of an answer.
const MAX_HEAD_BYTES: usize = 64;
/// How long an answer is waited for: beyond the longest the service waits for its owner.
const ANSWER_WAIT: Duration = Duration::from_secs(660);

/// What the service answered.
pub(crate) enum Answer {
    Reply(Vec<u8>),
    Silent,
    Credential,
    Limit,
    Busy,
}

/// Sends one request. The token is written to the service and kept nowhere.
pub(crate) async fn exchange(service: &Path, token: &str, body: &[u8]) -> io::Result<Answer> {
    tokio::time::timeout(ANSWER_WAIT, one(service, token, body))
        .await
        .unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()))
}

/// The account this program runs under: a pair of its own sockets says so.
pub(crate) fn own_account() -> io::Result<u32> {
    let (one, _other) = UnixStream::pair()?;
    Ok(one.peer_cred()?.uid())
}

async fn one(service: &Path, token: &str, body: &[u8]) -> io::Result<Answer> {
    let mut stream = UnixStream::connect(service).await?;
    // What listens at the path can have been replaced since the start, and the system lets this
    // program connect to another account's open socket. The token goes to the owner's own only.
    let peer = match stream.peer_cred() {
        Ok(peer) if peer.uid() == own_account()? => Ok(()),
        Ok(_) => return Err(io::ErrorKind::PermissionDenied.into()),
        // Some systems say nothing of a peer that has closed, as a service without a free place
        // has. That word is then all that is taken from it, and it is sent nothing.
        Err(unknown) => Err(unknown),
    };
    let known = peer.is_ok();
    let head = format!("sammy-remote 1 {token} {}\n", body.len());
    // The service may answer and close before it has read everything (an unknown token, no free
    // place): a write that fails is then followed by an answer that says why, so it is read.
    let sent = match peer {
        Ok(()) => match stream.write_all(head.as_bytes()).await {
            Ok(()) => stream.write_all(body).await,
            failed => failed,
        },
        unknown => unknown,
    };
    // The writing side is left open: its end would mean the caller has gone.
    match read(&mut stream).await {
        Some(answer) if known || matches!(answer, Answer::Busy) => Ok(answer),
        _ => Err(sent
            .err()
            .unwrap_or_else(|| io::ErrorKind::InvalidData.into())),
    }
}

/// `word " " length "\n" bytes`, or `None`.
async fn read(stream: &mut UnixStream) -> Option<Answer> {
    let mut head = Vec::new();
    loop {
        let byte = stream.read_u8().await.ok()?;
        if byte == b'\n' {
            break;
        }
        head.push(byte);
        if head.len() > MAX_HEAD_BYTES {
            return None;
        }
    }
    let (word, length) = std::str::from_utf8(&head).ok()?.split_once(' ')?;
    let length = length
        .parse::<usize>()
        .ok()
        .filter(|length| *length <= MAX_ANSWER_BYTES)?;
    let mut bytes = vec![0; length];
    stream.read_exact(&mut bytes).await.ok()?;
    match word {
        "reply" => Some(Answer::Reply(bytes)),
        "silent" => Some(Answer::Silent),
        "credential" => Some(Answer::Credential),
        "limit" => Some(Answer::Limit),
        "busy" => Some(Answer::Busy),
        _ => None,
    }
}
