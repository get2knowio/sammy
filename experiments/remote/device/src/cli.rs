//! The connector's arguments (contracts/programs.md §3). Everything comes from them: no
//! environment variable, configuration file or default location is read. There is no option
//! for the owner's side of the service.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

/// The device's service, as the connector is told to reach it.
#[derive(Clone, PartialEq, Eq)]
pub struct Service {
    /// The `sammy` executable.
    pub sammy: PathBuf,
    /// The MCP endpoint of the service the owner started for this pairing.
    pub endpoint: PathBuf,
}

/// What the connector was asked to do.
#[derive(PartialEq, Eq)]
pub enum Command {
    /// Pair with a gateway, after consent.
    Pair {
        /// The state directory.
        state: PathBuf,
        /// The offer file.
        offer: PathBuf,
        /// The service to serve.
        service: Service,
        /// The device identifier.
        device: String,
    },
    /// Connect and serve requests.
    Run {
        /// The state directory.
        state: PathBuf,
        /// The service to serve.
        service: Service,
    },
    /// Print what would be shown at pairing.
    Describe {
        /// The service asked.
        service: Service,
        /// The device identifier.
        device: String,
    },
    /// Remove the pairing.
    Unpair {
        /// The state directory.
        state: PathBuf,
    },
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Command(..)")
    }
}

/// The arguments were not understood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsageError;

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
    let command = command.to_str().ok_or(UsageError)?;
    let allowed: &[&str] = match command {
        "pair" => &["--state", "--offer", "--sammy", "--endpoint", "--device"],
        "run" => &["--state", "--sammy", "--endpoint"],
        "describe" => &["--sammy", "--endpoint", "--device"],
        "unpair" => &["--state"],
        _ => return Err(UsageError),
    };
    let mut values: [Option<OsString>; 5] = Default::default();
    while let Some(option) = arguments.next() {
        let at = allowed
            .iter()
            .position(|name| option.to_str() == Some(name))
            .ok_or(UsageError)?;
        set(&mut values[at], arguments.next())?;
    }
    // Every option a command takes is required.
    let mut values = values.into_iter().take(allowed.len());
    let mut next = || values.next().flatten().ok_or(UsageError);
    let device = |value: OsString| {
        value
            .into_string()
            .ok()
            .filter(|text| is_device_id(text))
            .ok_or(UsageError)
    };
    Ok(match command {
        "pair" => {
            let (state, offer) = (next()?.into(), next()?.into());
            let service = Service {
                sammy: next()?.into(),
                endpoint: next()?.into(),
            };
            Command::Pair {
                state,
                offer,
                service,
                device: device(next()?)?,
            }
        }
        "run" => Command::Run {
            state: next()?.into(),
            service: Service {
                sammy: next()?.into(),
                endpoint: next()?.into(),
            },
        },
        "describe" => Command::Describe {
            service: Service {
                sammy: next()?.into(),
                endpoint: next()?.into(),
            },
            device: device(next()?)?,
        },
        _ => Command::Unpair {
            state: next()?.into(),
        },
    })
}

/// The product's grammar of a device identifier. Written here as well as in the link crate, so
/// that this module builds on every platform without it.
fn is_device_id(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !text.starts_with('-')
        && !text.ends_with('-')
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::{Command, UsageError, parse};

    fn run(arguments: &str) -> Result<Command, UsageError> {
        parse(arguments.split_whitespace().map(OsString::from))
    }

    #[test]
    fn the_four_commands_and_nothing_else() {
        for good in [
            "pair --state s --offer o --sammy m --endpoint e --device d-1",
            "pair --device d --endpoint e --sammy m --offer o --state s",
            "run --state s --sammy m --endpoint e",
            "describe --sammy m --endpoint e --device d",
            "unpair --state s",
        ] {
            assert!(run(good).is_ok(), "{good}");
        }
        for bad in [
            "",
            "serve",
            "pair --state s --offer o --sammy m --endpoint e",
            "pair --state s --offer o --sammy m --endpoint e --device Bad_Id",
            "pair --state s --offer o --sammy m --endpoint e --device d --yes",
            "run --state s --sammy m",
            "run --state s --state s --sammy m --endpoint e",
            "run --state s --sammy m --endpoint e --device d",
            "run --state s --sammy m --endpoint e --control c",
            "unpair",
            "unpair --state",
            "unpair --state s stray",
        ] {
            assert!(run(bad) == Err(UsageError), "{bad}");
        }
    }
}
