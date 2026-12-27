//! The gateway's arguments (contracts/programs.md §2). Everything comes from them: no
//! environment variable, configuration file or default location is read.

use std::ffi::OsString;
use std::fmt;
use std::net::SocketAddr;
use std::path::PathBuf;

/// The usage text, printed on a usage error.
pub const USAGE: &str =
    "sammy-remote-gateway --state <dir> --http <ip:port> --link <ip:port> [--deadline <seconds>]";

/// The deadline when `--deadline` is not given, in seconds.
pub const DEFAULT_DEADLINE_S: u64 = 60;
/// The longest `--deadline`, in seconds.
pub const MAX_DEADLINE_S: u64 = 600;

/// What the gateway was given.
#[derive(PartialEq, Eq)]
pub struct Options {
    /// The state directory.
    pub state: PathBuf,
    /// Where MCP is served. Loopback.
    pub http: SocketAddr,
    /// Where devices connect. Loopback.
    pub link: SocketAddr,
    /// How long a request may take, in seconds.
    pub deadline_s: u64,
}

impl fmt::Debug for Options {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Options(..)")
    }
}

/// The arguments were not understood, or name an address that is not a loopback address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsageError;

fn set(slot: &mut Option<OsString>, value: Option<OsString>) -> Result<(), UsageError> {
    match slot.replace(value.ok_or(UsageError)?) {
        None => Ok(()),
        Some(_) => Err(UsageError),
    }
}

/// An IP address and a port, the address a loopback one. A host name is not an address.
fn loopback(value: &OsString) -> Result<SocketAddr, UsageError> {
    value
        .to_str()
        .and_then(|text| text.parse::<SocketAddr>().ok())
        .filter(|address| address.ip().is_loopback())
        .ok_or(UsageError)
}

fn seconds(value: &OsString) -> Result<u64, UsageError> {
    value
        .to_str()
        .filter(|text| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse().ok())
        .filter(|seconds| (1..=MAX_DEADLINE_S).contains(seconds))
        .ok_or(UsageError)
}

/// Reads the arguments that follow the program's name.
pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Options, UsageError> {
    let (mut state, mut http, mut link, mut deadline) = (None, None, None, None);
    let mut arguments = arguments.into_iter();
    while let Some(option) = arguments.next() {
        let slot = match option.to_str() {
            Some("--state") => &mut state,
            Some("--http") => &mut http,
            Some("--link") => &mut link,
            Some("--deadline") => &mut deadline,
            _ => return Err(UsageError),
        };
        set(slot, arguments.next())?;
    }
    Ok(Options {
        state: state.map(PathBuf::from).ok_or(UsageError)?,
        http: loopback(&http.ok_or(UsageError)?)?,
        link: loopback(&link.ok_or(UsageError)?)?,
        deadline_s: deadline.map_or(Ok(DEFAULT_DEADLINE_S), |value| seconds(&value))?,
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::{UsageError, parse};

    fn run(arguments: &str) -> Result<super::Options, UsageError> {
        parse(arguments.split_whitespace().map(OsString::from))
    }

    #[test]
    fn loopback_addresses_and_a_bounded_deadline() {
        let good = "--state s --http 127.0.0.1:0 --link [::1]:5";
        assert_eq!(run(good).map(|o| o.deadline_s), Ok(60));
        for (text, seconds) in [("1", 1), ("600", 600)] {
            let options = run(&format!("{good} --deadline {text}"));
            assert_eq!(options.map(|o| o.deadline_s), Ok(seconds));
        }
        assert!(run("--link 127.9.9.9:0 --state s --http 127.0.0.1:1").is_ok());
        for bad in ["0", "601", "", "+1", "1.5", "a"] {
            assert_eq!(
                run(&format!("{good} --deadline {bad}")),
                Err(UsageError),
                "{bad}"
            );
        }
        for address in [
            "0.0.0.0:0",
            "[::]:0",
            "192.0.2.1:0",
            "localhost:0",
            "127.0.0.1",
            "[::ffff:127.0.0.1]:0",
        ] {
            for arguments in [
                format!("--state s --http {address} --link 127.0.0.1:0"),
                format!("--state s --http 127.0.0.1:0 --link {address}"),
            ] {
                assert_eq!(run(&arguments), Err(UsageError), "{address}");
            }
        }
        for bad in [
            "",
            "--state s",
            "--state s --http 127.0.0.1:0",
            "--state s --state s --http 127.0.0.1:0 --link 127.0.0.1:0",
            "--state s --http 127.0.0.1:0 --link 127.0.0.1:0 --other x",
            "--state s --http 127.0.0.1:0 --link",
        ] {
            assert_eq!(run(bad), Err(UsageError), "{bad}");
        }
    }
}
