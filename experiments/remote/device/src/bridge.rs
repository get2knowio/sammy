//! The one place that starts a program: `sammy bridge --endpoint <path>`, which is how any
//! local client reaches the service. One line goes in and one bounded line comes out
//! (contracts/link-protocol.md §7). The child is killed when this is dropped.

use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use sammy_remote_link::tls::{FrameReader, write_line};
use tokio::process::Command;

use crate::cli::Service;

/// The service's own bound on a line, not counting its line feed.
pub const MAX_LINE_BYTES: usize = 1 << 20;
/// How long a bridge may take to end after its input is closed, before it is killed.
const PATIENCE: Duration = Duration::from_secs(5);
/// The status with which `sammy` reports that the served path does not exist.
const STATUS_UNSUPPORTED: i32 = 69;

/// No reply came back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeError {
    /// This platform has no served path.
    Unsupported,
    /// The bridge could not be started, or ended before a reply.
    Unavailable,
    /// The reply was longer than the bound.
    Failure,
}

/// Writes `line` to a new bridge and reads one line. `started` counts the bridges started.
pub async fn exchange(
    service: &Service,
    line: &str,
    started: Option<&AtomicU64>,
) -> Result<Vec<u8>, BridgeError> {
    let mut child = Command::new(&service.sammy)
        .arg("bridge")
        .arg("--endpoint")
        .arg(&service.endpoint)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| BridgeError::Unavailable)?;
    if let Some(started) = started {
        started.fetch_add(1, Ordering::SeqCst);
    }
    let mut input = child.stdin.take().ok_or(BridgeError::Unavailable)?;
    let output = child.stdout.take().ok_or(BridgeError::Unavailable)?;
    let mut output = FrameReader::new(output);
    // The input stays open until the reply is read: its end would say that nobody waits. A
    // write that fails means the bridge has gone, which the read reports.
    let writing = async {
        let _ = write_line(&mut input, line.as_bytes()).await;
    };
    let ((), read) = tokio::join!(writing, output.line());
    drop(input);
    match read {
        Ok(Some(reply)) => {
            let _ = tokio::time::timeout(PATIENCE, child.wait()).await;
            if reply.len() > MAX_LINE_BYTES {
                Err(BridgeError::Failure)
            } else {
                Ok(reply)
            }
        }
        Ok(None) => match tokio::time::timeout(PATIENCE, child.wait()).await {
            Ok(Ok(status)) if status.code() == Some(STATUS_UNSUPPORTED) => {
                Err(BridgeError::Unsupported)
            }
            _ => Err(BridgeError::Unavailable),
        },
        Err(_) => Err(BridgeError::Failure),
    }
}
