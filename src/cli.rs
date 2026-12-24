//! The command line (contracts/cli-and-endpoint.md §1 and §2). Everything comes from the
//! arguments: no environment variable, configuration file or default location is read.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

use sammy_core::DeviceId;

/// The usage text, printed on a usage error.
pub const USAGE: &str = "sammy serve --endpoint <path> --policy <file> --store <file> \
                         --device <id> [--exit-when-stdin-closes] | sammy bridge --endpoint <path>";

/// An orderly end.
pub const EXIT_OK: u8 = 0;
/// A usage error.
pub const EXIT_USAGE: u8 = 64;
/// The policy or the store was refused.
pub const EXIT_REFUSED: u8 = 65;
/// The policy or the store file could not be read, or is too large.
pub const EXIT_UNREADABLE: u8 = 66;
/// Unsupported on this platform.
pub const EXIT_UNSUPPORTED: u8 = 69;
/// The endpoint could not be created, already exists or is not restricted.
pub const EXIT_ENDPOINT: u8 = 73;
/// The service could not be reached, or the connection to it ended too early.
pub const EXIT_SERVICE: u8 = 74;

/// What the program was asked to do.
#[derive(PartialEq, Eq)]
pub enum Command {
    /// Run the owner's service.
    Serve {
        /// Where the endpoint is made.
        endpoint: PathBuf,
        /// The owner's policy document.
        policy: PathBuf,
        /// The synthetic store document.
        store: PathBuf,
        /// The deciding device's identifier.
        device: DeviceId,
        /// Stop in an orderly way when standard input ends.
        exit_when_stdin_closes: bool,
    },
    /// Carry bytes between standard streams and the endpoint.
    Bridge {
        /// Where the service listens.
        endpoint: PathBuf,
    },
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The paths are what the launcher passed, so they are not printed.
        f.write_str(match self {
            Self::Serve { .. } => "Serve(..)",
            Self::Bridge { .. } => "Bridge(..)",
        })
    }
}

/// The arguments were not understood. It names none of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsageError;

/// An option's value, set at most once.
fn set(slot: &mut Option<OsString>, value: Option<OsString>) -> Result<(), UsageError> {
    match slot.replace(value.ok_or(UsageError)?) {
        None => Ok(()),
        Some(_) => Err(UsageError),
    }
}

/// Reads the arguments that follow the program's name.
pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Command, UsageError> {
    let mut arguments = arguments.into_iter();
    let command = arguments.next().ok_or(UsageError)?;
    let serve = match command.to_str() {
        Some("serve") => true,
        Some("bridge") => false,
        _ => return Err(UsageError),
    };
    let (mut endpoint, mut policy, mut store, mut device) = (None, None, None, None);
    let mut exit_when_stdin_closes = false;
    while let Some(option) = arguments.next() {
        match option.to_str() {
            Some("--endpoint") => set(&mut endpoint, arguments.next())?,
            Some("--policy") if serve => set(&mut policy, arguments.next())?,
            Some("--store") if serve => set(&mut store, arguments.next())?,
            Some("--device") if serve => set(&mut device, arguments.next())?,
            Some("--exit-when-stdin-closes") if serve && !exit_when_stdin_closes => {
                exit_when_stdin_closes = true;
            }
            _ => return Err(UsageError),
        }
    }
    let path = |value: Option<OsString>| value.map(PathBuf::from).ok_or(UsageError);
    let endpoint = path(endpoint)?;
    if !serve {
        return Ok(Command::Bridge { endpoint });
    }
    let device = device
        .as_deref()
        .and_then(|value| value.to_str())
        .and_then(DeviceId::parse)
        .ok_or(UsageError)?;
    Ok(Command::Serve {
        endpoint,
        policy: path(policy)?,
        store: path(store)?,
        device,
        exit_when_stdin_closes,
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::PathBuf;

    use super::{Command, UsageError, parse};

    fn run(arguments: &str) -> Result<Command, UsageError> {
        parse(arguments.split_whitespace().map(OsString::from))
    }

    const SERVE: &str = "serve --endpoint e --policy p --store s --device d-1";

    #[test]
    fn both_valid_forms() {
        let serve = |exit| Command::Serve {
            endpoint: PathBuf::from("e"),
            policy: PathBuf::from("p"),
            store: PathBuf::from("s"),
            device: sammy_core::DeviceId::parse("d-1").expect("an identifier"),
            exit_when_stdin_closes: exit,
        };
        assert!(run(SERVE) == Ok(serve(false)));
        assert!(run(&format!("{SERVE} --exit-when-stdin-closes")) == Ok(serve(true)));
        assert!(
            run("serve --exit-when-stdin-closes --device d-1 --store s --policy p --endpoint e")
                == Ok(serve(true))
        );
        assert!(
            run("bridge --endpoint e")
                == Ok(Command::Bridge {
                    endpoint: PathBuf::from("e")
                })
        );
    }

    #[test]
    fn everything_else_is_a_usage_error() {
        for arguments in [
            "",
            "run",
            "--endpoint e",
            "serve",
            "serve --endpoint e --policy p --store s",
            "serve --endpoint e --policy p --device d",
            "serve --endpoint e --store s --device d",
            "serve --policy p --store s --device d",
            "serve --endpoint e --endpoint e --policy p --store s --device d",
            "serve --endpoint e --policy p --store s --device d --extra x",
            "serve --endpoint e --policy p --store s --device",
            "serve --endpoint e --policy p --store s --device d stray",
            "serve --endpoint e --policy p --store s --device Bad_Id",
            "serve --endpoint e --policy p --store s --device d \
             --exit-when-stdin-closes --exit-when-stdin-closes",
            "bridge",
            "bridge --endpoint",
            "bridge --endpoint e --policy p",
            "bridge --endpoint e --exit-when-stdin-closes",
            "bridge --endpoint e stray",
        ] {
            assert!(run(arguments) == Err(UsageError), "{arguments:?}");
        }
    }
}
