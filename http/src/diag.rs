//! Everything the program writes: fixed lines on standard error. No variant holds text that a
//! caller sent.

use std::fmt;
use std::io::Write;
use std::net::SocketAddr;

use crate::cli::USAGE;

/// One diagnostic line.
pub(crate) enum Line {
    Usage,
    NotLoopback,
    /// Constructed only where the program is unsupported.
    #[allow(dead_code)]
    Unsupported,
    /// At start: there is no service socket, or it is not restricted to its owner.
    ServiceSocketRefused,
    NotListening,
    /// The address the program listens on, which the owner gave.
    Listening(SocketAddr),
    /// A request could not be taken to the service. Said once until one is again.
    ServiceUnreachable,
    /// The program is ending: what it refused, by kind. Numbers and fixed words only.
    Stopped(String),
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("sammy-http: ")?;
        match self {
            Self::Usage => write!(f, "usage: {USAGE}"),
            Self::NotLoopback => f.write_str(
                "--listen takes a loopback address and a port (127.0.0.0/8 or ::1). This program \
                 speaks plain HTTP, so a token sent to it from another machine would cross the \
                 network unprotected",
            ),
            Self::Unsupported => f.write_str("unsupported on this platform"),
            Self::ServiceSocketRefused => {
                f.write_str("the service's socket is missing or is not restricted to its owner")
            }
            Self::NotListening => f.write_str("could not listen on that address"),
            Self::Listening(address) => write!(f, "listening on http://{address}/mcp"),
            Self::ServiceUnreachable => f.write_str("the service cannot be reached"),
            Self::Stopped(counts) => write!(f, "stopped {counts}"),
        }
    }
}

/// Writes the line. A standard error that cannot be written to is nowhere to say so.
pub(crate) fn emit(line: &Line) {
    let _ = writeln!(std::io::stderr().lock(), "{line}");
}
