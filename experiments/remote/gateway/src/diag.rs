//! Everything the gateway writes to standard error: one fixed line per variant
//! (contracts/programs.md §2). No variant holds text that a caller, a device or a file supplied.

use std::fmt;
use std::io::Write;

use crate::cli::USAGE;

/// What became of one HTTP request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The device's answer was returned.
    Forwarded,
    /// Refused by the allow-list, without contacting the device.
    Narrowed,
    /// No active pairing's credential.
    Unauthenticated,
    /// No link, or the link was lost.
    Unavailable,
    /// The deadline passed.
    Deadline,
    /// The device refused.
    Refused,
    /// The client went away.
    Cancelled,
}

impl Outcome {
    /// The word printed.
    pub fn name(self) -> &'static str {
        match self {
            Self::Forwarded => "forwarded",
            Self::Narrowed => "narrowed",
            Self::Unauthenticated => "unauthenticated",
            Self::Unavailable => "unavailable",
            Self::Deadline => "deadline",
            Self::Refused => "refused",
            Self::Cancelled => "cancelled",
        }
    }
}

/// One diagnostic line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// The command line was not understood.
    Usage,
    /// This platform is not supported.
    Unsupported,
    /// The state directory or a file in it is not the owner's alone.
    StateNotRestricted,
    /// The state directory or a file in it cannot be used.
    StateNotUsable,
    /// A listener could not be bound.
    CannotBind,
    /// Both listeners are bound.
    Serving,
    /// A device's link came up.
    LinkUp,
    /// A device's link ended.
    LinkDown,
    /// A connection on the link address was refused.
    LinkRefused,
    /// What became of one request.
    Request(Outcome),
    /// A device enrolled.
    Paired,
    /// A pairing was retired.
    Retired,
    /// The gateway stopped: requests answered, connections accepted on the link address,
    /// `list` and `call` frames sent.
    Stopped {
        /// HTTP requests answered.
        requests: u64,
        /// Connections accepted on the link address.
        connections: u64,
        /// Frames sent.
        frames: u64,
    },
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("sammy-remote-gateway: ")?;
        match self {
            Self::Usage => write!(f, "usage: {USAGE}"),
            Self::Unsupported => f.write_str("unsupported on this platform"),
            Self::StateNotRestricted => f.write_str("state not restricted"),
            Self::StateNotUsable => f.write_str("state cannot be used"),
            Self::CannotBind => f.write_str("cannot bind"),
            Self::Serving => f.write_str("serving"),
            Self::LinkUp => f.write_str("link up"),
            Self::LinkDown => f.write_str("link down"),
            Self::LinkRefused => f.write_str("link refused"),
            Self::Request(outcome) => write!(f, "request outcome={}", outcome.name()),
            Self::Paired => f.write_str("paired"),
            Self::Retired => f.write_str("retired"),
            Self::Stopped {
                requests,
                connections,
                frames,
            } => write!(
                f,
                "stopped requests={requests} connections={connections} frames={frames}"
            ),
        }
    }
}

/// Writes the line to standard error in one write. A line that cannot be written is dropped.
pub fn emit(line: Line) {
    let text = format!("{line}\n");
    let _ = std::io::stderr().lock().write_all(text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::{Line, Outcome};

    #[test]
    fn every_line_is_the_contract_text() {
        let prefix = "sammy-remote-gateway: ";
        for (line, text) in [
            (
                Line::Usage,
                "usage: sammy-remote-gateway --state <dir> --http <ip:port> --link <ip:port> \
                 [--deadline <seconds>]",
            ),
            (Line::Unsupported, "unsupported on this platform"),
            (Line::StateNotRestricted, "state not restricted"),
            (Line::StateNotUsable, "state cannot be used"),
            (Line::CannotBind, "cannot bind"),
            (Line::Serving, "serving"),
            (Line::LinkUp, "link up"),
            (Line::LinkDown, "link down"),
            (Line::LinkRefused, "link refused"),
            (
                Line::Request(Outcome::Forwarded),
                "request outcome=forwarded",
            ),
            (Line::Request(Outcome::Narrowed), "request outcome=narrowed"),
            (
                Line::Request(Outcome::Unauthenticated),
                "request outcome=unauthenticated",
            ),
            (
                Line::Request(Outcome::Unavailable),
                "request outcome=unavailable",
            ),
            (Line::Request(Outcome::Deadline), "request outcome=deadline"),
            (Line::Request(Outcome::Refused), "request outcome=refused"),
            (
                Line::Request(Outcome::Cancelled),
                "request outcome=cancelled",
            ),
            (Line::Paired, "paired"),
            (Line::Retired, "retired"),
            (
                Line::Stopped {
                    requests: 1,
                    connections: 2,
                    frames: 3,
                },
                "stopped requests=1 connections=2 frames=3",
            ),
        ] {
            assert_eq!(line.to_string(), format!("{prefix}{text}"));
        }
    }
}
