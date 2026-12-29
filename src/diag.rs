//! Everything either command writes to standard error: one fixed line per variant
//! (contracts/cli-and-endpoint.md §3). No variant holds text that a caller or a document
//! supplied.

use std::fmt;
use std::io::Write;

use sammy_core::{Location, PolicyDefect};

use crate::cli::USAGE;
use crate::mcp::CallClass;
use crate::policy_file::{FileDefect, LoadError, Position as PolicyPosition};
use crate::store_file::{Position as StorePosition, StoreDefect, StoreFileError};

/// Why the policy was refused: the loader's defect and position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolicyRefusal {
    /// The text is not a policy document.
    File(FileDefect, PolicyPosition),
    /// The document describes an invalid policy.
    Policy(PolicyDefect, Location),
}

impl From<LoadError> for PolicyRefusal {
    fn from(error: LoadError) -> Self {
        match error {
            LoadError::File(error) => Self::File(error.defect, error.at),
            LoadError::Policy(error) => Self::Policy(error.defect, error.at),
        }
    }
}

/// One diagnostic line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// The command line was not understood.
    Usage,
    /// The policy file cannot be read, or is too large.
    PolicyUnreadable,
    /// The store file cannot be read, or is too large.
    StoreUnreadable,
    /// The policy was refused.
    PolicyRefused(PolicyRefusal),
    /// The store was refused.
    StoreRefused(StoreDefect, StorePosition),
    /// This platform has no endpoint that can be restricted and checked.
    Unsupported,
    /// Something already exists at the endpoint's path.
    EndpointExists,
    /// The endpoint could not be shown to be restricted to the owner.
    EndpointNotRestricted,
    /// The endpoint could not be created.
    EndpointNotCreated,
    /// The endpoint is bound, restricted and checked.
    Serving,
    /// What one `tools/call` was told.
    CallOutcome(CallClass),
    /// The service stopped, having entered its provider this many times.
    Stopped(u64),
    /// The bridge could not connect.
    ServiceNotReachable,
    /// The service's end closed while the client's end was open.
    ServiceConnectionClosed,
    /// The bodies file cannot be read, or is too large.
    BodiesUnreadable,
    /// The bodies document was refused.
    BodiesRefused(StoreDefect, StorePosition),
    /// The audit file cannot be opened.
    AuditNotOpened,
    /// An existing audit file is not a regular file only its owner can reach.
    AuditNotRestricted,
    /// Something already exists at the owner's endpoint's path or its key file's.
    ControlExists,
    /// The owner's endpoint could not be shown to be restricted to the owner.
    ControlNotRestricted,
    /// The owner's endpoint or its key file could not be created.
    ControlNotCreated,
    /// `--apple-mail` was given to a build that cannot reach Mail. The service still serves.
    AppleMailUnsupported,
    /// `--outlook` was given to a build that cannot reach Outlook. The service still serves.
    OutlookUnsupported,
    /// A record could not be written. Calls are refused from here on.
    AuditWriteFailed,
    /// Something already exists at the remote endpoint's path.
    HttpEndpointExists,
    /// The remote endpoint could not be shown to be restricted to the owner.
    HttpEndpointNotRestricted,
    /// The remote endpoint could not be created.
    HttpEndpointNotCreated,
    /// The clients file cannot be read.
    ClientsUnreadable,
    /// The clients file is not one.
    ClientsRefused,
    /// The clients file can be accessed by others.
    ClientsNotRestricted,
    /// The owner's command was not given a terminal.
    OwnerTerminalRequired,
    /// The owner's command has no key the service accepts.
    OwnerKeyRefused,
}

impl From<StoreFileError> for Line {
    fn from(error: StoreFileError) -> Self {
        Self::StoreRefused(error.defect, error.at)
    }
}

impl From<LoadError> for Line {
    fn from(error: LoadError) -> Self {
        Self::PolicyRefused(error.into())
    }
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("sammy: ")?;
        match self {
            Self::Usage => write!(f, "usage: {USAGE}"),
            Self::PolicyUnreadable => f.write_str("policy file cannot be read"),
            Self::StoreUnreadable => f.write_str("store file cannot be read"),
            Self::PolicyRefused(PolicyRefusal::File(defect, at)) => {
                write!(f, "policy refused: {defect} at {at}")
            }
            Self::PolicyRefused(PolicyRefusal::Policy(defect, at)) => {
                write!(f, "policy refused: {defect} at {at}")
            }
            Self::StoreRefused(defect, at) => write!(f, "store refused: {defect} at {at}"),
            Self::Unsupported => f.write_str("unsupported on this platform"),
            Self::EndpointExists => f.write_str("endpoint path exists"),
            Self::EndpointNotRestricted => f.write_str("endpoint not restricted"),
            Self::EndpointNotCreated => f.write_str("endpoint cannot be created"),
            Self::Serving => f.write_str("serving"),
            Self::CallOutcome(class) => write!(f, "call outcome={}", class.name()),
            Self::Stopped(calls) => write!(f, "stopped provider_calls={calls}"),
            Self::ServiceNotReachable => f.write_str("service not reachable"),
            Self::ServiceConnectionClosed => f.write_str("service connection closed"),
            Self::BodiesUnreadable => f.write_str("bodies file cannot be read"),
            Self::BodiesRefused(defect, at) => write!(f, "bodies refused: {defect} at {at}"),
            Self::AuditNotOpened => f.write_str("audit file cannot be opened"),
            Self::AuditNotRestricted => f.write_str("audit file not restricted"),
            Self::ControlExists => f.write_str("control endpoint path exists"),
            Self::ControlNotRestricted => f.write_str("control endpoint not restricted"),
            Self::ControlNotCreated => f.write_str("control endpoint cannot be created"),
            Self::AppleMailUnsupported => f.write_str("apple mail unsupported on this platform"),
            Self::OutlookUnsupported => f.write_str("outlook unsupported on this platform"),
            Self::AuditWriteFailed => f.write_str("audit write failed"),
            Self::HttpEndpointExists => f.write_str("http endpoint path exists"),
            Self::HttpEndpointNotRestricted => f.write_str("http endpoint not restricted"),
            Self::HttpEndpointNotCreated => f.write_str("http endpoint cannot be created"),
            Self::ClientsUnreadable => f.write_str("clients file cannot be read"),
            Self::ClientsRefused => f.write_str("clients file refused"),
            Self::ClientsNotRestricted => f.write_str("clients file not restricted"),
            Self::OwnerTerminalRequired => f.write_str("owner terminal required"),
            Self::OwnerKeyRefused => f.write_str("owner key refused"),
        }
    }
}

/// Writes the line to standard error. A diagnostic that cannot be written is dropped.
pub fn emit(line: &Line) {
    let text = format!("{line}\n");
    // One write, so that lines from two threads do not interleave. Nowhere is left to report
    // a failure.
    let _ = std::io::stderr().lock().write_all(text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::{Line, PolicyRefusal, StoreDefect, StorePosition};
    use crate::mcp::CallClass;
    use crate::policy_file::{self, FileDefect, Position};
    use crate::store_file;

    #[test]
    fn every_line_is_the_contract_text() {
        let policy_file = policy_file::load("{}").map_err(Line::from);
        let store_file = store_file::load("[]").map_err(Line::from);
        let table: Vec<(Line, &str)> = vec![
            (
                Line::Usage,
                "sammy: usage: sammy serve --endpoint <path> --policy <file> (--store <file> \
                 [--bodies <file>] | --apple-mail | --outlook <profile>) --device <id> --audit \
                 <file> \
                 [--control <path>] [--approval-wait <seconds>] [--exit-when-stdin-closes] \
                 [--http-endpoint <path>] \
                 | sammy bridge --endpoint <path> | sammy owner --control <path>",
            ),
            (Line::PolicyUnreadable, "sammy: policy file cannot be read"),
            (Line::StoreUnreadable, "sammy: store file cannot be read"),
            (
                Line::PolicyRefused(PolicyRefusal::File(
                    FileDefect::UnknownField,
                    Position::Path("/rules/0".to_owned()),
                )),
                "sammy: policy refused: unknown_field at /rules/0",
            ),
            (Line::Unsupported, "sammy: unsupported on this platform"),
            (Line::EndpointExists, "sammy: endpoint path exists"),
            (
                Line::EndpointNotRestricted,
                "sammy: endpoint not restricted",
            ),
            (
                Line::EndpointNotCreated,
                "sammy: endpoint cannot be created",
            ),
            (Line::Serving, "sammy: serving"),
            (Line::BodiesUnreadable, "sammy: bodies file cannot be read"),
            (
                Line::BodiesRefused(StoreDefect::UnknownField, StorePosition::Whole),
                "sammy: bodies refused: unknown_field at the whole text",
            ),
            (Line::AuditNotOpened, "sammy: audit file cannot be opened"),
            (Line::AuditNotRestricted, "sammy: audit file not restricted"),
            (Line::ControlExists, "sammy: control endpoint path exists"),
            (
                Line::ControlNotRestricted,
                "sammy: control endpoint not restricted",
            ),
            (
                Line::ControlNotCreated,
                "sammy: control endpoint cannot be created",
            ),
            (
                Line::AppleMailUnsupported,
                "sammy: apple mail unsupported on this platform",
            ),
            (
                Line::OutlookUnsupported,
                "sammy: outlook unsupported on this platform",
            ),
            (Line::AuditWriteFailed, "sammy: audit write failed"),
            (
                Line::OwnerTerminalRequired,
                "sammy: owner terminal required",
            ),
            (Line::OwnerKeyRefused, "sammy: owner key refused"),
            (Line::HttpEndpointExists, "sammy: http endpoint path exists"),
            (
                Line::HttpEndpointNotRestricted,
                "sammy: http endpoint not restricted",
            ),
            (
                Line::HttpEndpointNotCreated,
                "sammy: http endpoint cannot be created",
            ),
            (
                Line::ClientsUnreadable,
                "sammy: clients file cannot be read",
            ),
            (Line::ClientsRefused, "sammy: clients file refused"),
            (
                Line::ClientsNotRestricted,
                "sammy: clients file not restricted",
            ),
            (Line::Stopped(0), "sammy: stopped provider_calls=0"),
            (Line::Stopped(12), "sammy: stopped provider_calls=12"),
            (Line::ServiceNotReachable, "sammy: service not reachable"),
            (
                Line::ServiceConnectionClosed,
                "sammy: service connection closed",
            ),
        ];
        for (line, text) in table {
            assert_eq!(line.to_string(), text);
        }
        for class in CallClass::ALL {
            assert_eq!(
                Line::CallOutcome(class).to_string(),
                format!("sammy: call outcome={}", class.name())
            );
        }
        assert_eq!(
            CallClass::ALL.map(CallClass::name),
            [
                "served",
                "unknown_tool",
                "invalid_request",
                "denied",
                "unsupported",
                "permission_required",
                "unknown_mailbox",
                "unavailable",
                "provider_failure",
                "unknown_message",
            ]
        );
        assert_eq!(
            policy_file.map(|_| ()).map_err(|line| line.to_string()),
            Err("sammy: policy refused: missing_field at /schema".to_owned())
        );
        assert_eq!(
            store_file.map(|_| ()).map_err(|line| line.to_string()),
            Err("sammy: store refused: wrong_type at the document".to_owned())
        );
    }
}
