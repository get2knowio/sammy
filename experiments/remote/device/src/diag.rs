//! Everything the connector writes to standard error: one fixed line per variant
//! (contracts/programs.md §3). No variant holds text that a gateway, a service or a file
//! supplied.

use std::fmt;
use std::io::Write;

/// The usage text, printed on a usage error.
pub const USAGE: &str = "sammy-remote-device pair --state <dir> --offer <file> --sammy <program> \
     --endpoint <path> --device <id> | run --state <dir> --sammy <program> --endpoint <path> \
     | describe --sammy <program> --endpoint <path> --device <id> | unpair --state <dir>";

/// What became of one request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The service's reply was sent.
    Answered,
    /// Another link's connection value.
    WrongConnection,
    /// Another device's identifier.
    WrongDevice,
    /// A request identifier seen before.
    Replayed,
    /// Too many in flight.
    Busy,
    /// The pairing is gone.
    Retired,
    /// The time ran out.
    Expired,
    /// The gateway cancelled it.
    Cancelled,
    /// The reply was read and not sent.
    Dropped,
    /// The service could not be reached.
    ServiceUnavailable,
    /// The service's reply was not one.
    ServiceFailure,
    /// This platform has no served path.
    Unsupported,
}

impl Outcome {
    /// Every class.
    pub const ALL: [Outcome; 12] = [
        Self::Answered,
        Self::WrongConnection,
        Self::WrongDevice,
        Self::Replayed,
        Self::Busy,
        Self::Retired,
        Self::Expired,
        Self::Cancelled,
        Self::Dropped,
        Self::ServiceUnavailable,
        Self::ServiceFailure,
        Self::Unsupported,
    ];

    /// The word printed.
    pub fn name(self) -> &'static str {
        match self {
            Self::Answered => "answered",
            Self::WrongConnection => "wrong_connection",
            Self::WrongDevice => "wrong_device",
            Self::Replayed => "replayed",
            Self::Busy => "busy",
            Self::Retired => "retired",
            Self::Expired => "expired",
            Self::Cancelled => "cancelled",
            Self::Dropped => "dropped",
            Self::ServiceUnavailable => "service_unavailable",
            Self::ServiceFailure => "service_failure",
            Self::Unsupported => "unsupported",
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
    /// The state directory or a file in it cannot be used, or holds no pairing.
    StateNotUsable,
    /// The offer file cannot be read or is not an offer.
    OfferNotUsable,
    /// The device's service could not be asked.
    ServiceNotReachable,
    /// The link is up.
    LinkUp,
    /// The link ended.
    LinkDown,
    /// The gateway did not take the connection, or was not the one paired.
    LinkRefused,
    /// What became of one request.
    Request(Outcome),
    /// The pairing is retired or gone.
    PairingRetired,
    /// The connector stopped: requests received and bridge processes started for them.
    Stopped {
        /// `list` and `call` frames received.
        requests: u64,
        /// Bridge processes started for requests.
        bridges: u64,
    },
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("sammy-remote-device: ")?;
        match self {
            Self::Usage => write!(f, "usage: {USAGE}"),
            Self::Unsupported => f.write_str("unsupported on this platform"),
            Self::StateNotRestricted => f.write_str("state not restricted"),
            Self::StateNotUsable => f.write_str("state cannot be used"),
            Self::OfferNotUsable => f.write_str("offer cannot be used"),
            Self::ServiceNotReachable => f.write_str("service not reachable"),
            Self::LinkUp => f.write_str("link up"),
            Self::LinkDown => f.write_str("link down"),
            Self::LinkRefused => f.write_str("link refused"),
            Self::Request(outcome) => write!(f, "request outcome={}", outcome.name()),
            Self::PairingRetired => f.write_str("pairing retired"),
            Self::Stopped { requests, bridges } => {
                write!(f, "stopped requests={requests} bridges={bridges}")
            }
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
    use super::{Line, Outcome, USAGE};

    #[test]
    fn every_line_is_the_contract_text() {
        let usage = format!("usage: {USAGE}");
        for (line, text) in [
            (Line::Usage, usage.as_str()),
            (Line::Unsupported, "unsupported on this platform"),
            (Line::StateNotRestricted, "state not restricted"),
            (Line::StateNotUsable, "state cannot be used"),
            (Line::OfferNotUsable, "offer cannot be used"),
            (Line::ServiceNotReachable, "service not reachable"),
            (Line::LinkUp, "link up"),
            (Line::LinkDown, "link down"),
            (Line::LinkRefused, "link refused"),
            (Line::PairingRetired, "pairing retired"),
            (
                Line::Stopped {
                    requests: 2,
                    bridges: 1,
                },
                "stopped requests=2 bridges=1",
            ),
        ] {
            assert_eq!(line.to_string(), format!("sammy-remote-device: {text}"));
        }
        let names: Vec<&str> = Outcome::ALL.iter().map(|o| o.name()).collect();
        assert_eq!(
            names.join(" "),
            "answered wrong_connection wrong_device replayed busy retired expired cancelled \
             dropped service_unavailable service_failure unsupported"
        );
        assert!(!USAGE.contains('\n') && !USAGE.contains("  "));
    }
}
