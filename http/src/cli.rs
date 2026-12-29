//! The command line (contracts/http-surface.md §1). Everything comes from the arguments: no
//! environment variable, configuration file or default turns anything on.

use std::ffi::OsString;
use std::net::SocketAddr;
use std::path::PathBuf;

/// The usage text.
pub(crate) const USAGE: &str =
    "sammy-http --listen <ip>:<port> --service <path> [--host <name[:port]>]...";

/// What the program was given.
pub(crate) struct Config {
    /// A loopback address and a port; port 0 asks for any free one.
    pub(crate) listen: SocketAddr,
    /// The service's remote endpoint.
    pub(crate) service: PathBuf,
    /// Further `Host` values accepted, as written.
    pub(crate) hosts: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// Not the usage.
    Usage,
    /// `--listen` names something other than a loopback address and a port.
    NotLoopback,
}

/// The one rule for where the program may listen: `127.0.0.0/8` and `::1`.
pub(crate) fn loopback(address: SocketAddr) -> bool {
    address.ip().is_loopback()
}

/// A `--host` value: visible ASCII without the characters that would make it a list, a pattern
/// or a path.
fn host_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 255
        && value
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !b"*,/@?#".contains(&byte))
}

pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Config, Refused> {
    let mut args = args.into_iter();
    let (mut listen, mut service, mut hosts) = (None, None, Vec::new());
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(Refused::Usage)?;
        match flag.to_str() {
            Some("--listen") if listen.is_none() => listen = Some(value),
            Some("--service") if service.is_none() && !value.is_empty() => {
                service = Some(PathBuf::from(value));
            }
            Some("--host") => {
                let value = value.into_string().map_err(|_| Refused::Usage)?;
                if !host_name(&value) {
                    return Err(Refused::Usage);
                }
                hosts.push(value);
            }
            _ => return Err(Refused::Usage),
        }
    }
    let (Some(listen), Some(service)) = (listen, service) else {
        return Err(Refused::Usage);
    };
    // A name is not resolved: it is not an address, so it is not accepted.
    let listen = listen
        .to_str()
        .and_then(|text| text.parse::<SocketAddr>().ok())
        .filter(|address| loopback(*address))
        .ok_or(Refused::NotLoopback)?;
    Ok(Config {
        listen,
        service,
        hosts,
    })
}
