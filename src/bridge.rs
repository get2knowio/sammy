//! `sammy bridge`: what an MCP client launches over stdio.
//!
//! It takes the endpoint's location and nothing else, connects, and copies bytes: standard
//! input to the service, the service to standard output. It does not look for line breaks,
//! parse, buffer a whole message, or add or drop a byte, so it decides nothing. It does not
//! start a service, create a directory or retry, and it does not check what listens at the path.
//! `tests/independence.rs` checks what this file may name.

use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use crate::cli::{EXIT_OK, EXIT_SERVICE, EXIT_UNSUPPORTED};
use crate::diag::{self, Line};
use crate::endpoint::{self, EndpointError};

/// Which side of a copy failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyError {
    /// Reading.
    Read,
    /// Writing or flushing.
    Write,
}

/// Copies until the reader's end, flushing after each read.
pub fn copy(reader: &mut impl Read, writer: &mut impl Write) -> Result<(), CopyError> {
    let mut buffer = [0_u8; 8192];
    loop {
        let read = match reader.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(CopyError::Read),
        };
        writer
            .write_all(&buffer[..read])
            .and_then(|()| writer.flush())
            .map_err(|_| CopyError::Write)?;
    }
}

/// Runs the bridge to its exit status.
pub fn run(endpoint: &Path) -> u8 {
    let stream = match endpoint::connect(endpoint) {
        Ok(stream) => Arc::new(stream),
        Err(EndpointError::Unsupported) => {
            diag::emit(&Line::Unsupported);
            return EXIT_UNSUPPORTED;
        }
        Err(_) => {
            diag::emit(&Line::ServiceNotReachable);
            return EXIT_SERVICE;
        }
    };
    let input_ended = Arc::new(AtomicBool::new(false));
    let upward = {
        let stream = Arc::clone(&stream);
        let input_ended = Arc::clone(&input_ended);
        thread::Builder::new().spawn(move || {
            // A write that fails means the service's end has gone, which the other direction
            // reports. Anything else means the client's end has closed.
            if copy(&mut io::stdin().lock(), &mut &*stream) != Err(CopyError::Write) {
                input_ended.store(true, Ordering::SeqCst);
                endpoint::half_close(&stream);
            }
        })
    };
    if upward.is_err() {
        diag::emit(&Line::ServiceConnectionClosed);
        return EXIT_SERVICE;
    }
    // The other thread may still be blocked on standard input; returning ends the process.
    match copy(&mut &*stream, &mut io::stdout().lock()) {
        Ok(()) if input_ended.load(Ordering::SeqCst) => EXIT_OK,
        // The client no longer reads: there is nothing to tell it.
        Err(CopyError::Write) => EXIT_SERVICE,
        _ => {
            diag::emit(&Line::ServiceConnectionClosed);
            EXIT_SERVICE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::copy;

    /// X15.
    #[test]
    fn the_bytes_written_are_the_bytes_read() {
        let long = vec![b'x'; 70_000];
        for input in [
            &b""[..],
            b"\xff\xfe\x00 not UTF-8",
            b"one\ntwo\r\nthree",
            b"no final line feed",
            &long,
        ] {
            let mut written = Vec::new();
            assert_eq!(copy(&mut &input[..], &mut written), Ok(()));
            assert_eq!(written, input);
        }
    }
}
