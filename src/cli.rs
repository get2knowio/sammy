//! The command line (contracts/cli-and-endpoint.md §1 and §2). Everything comes from the
//! arguments: no environment variable, configuration file or default location is read.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

use sammy_core::DeviceId;

/// The usage text, printed on a usage error.
pub const USAGE: &str = "sammy serve --endpoint <path> --policy <file> (--store <file> \
                         [--bodies <file>] | --apple-mail | --outlook <profile>) --device <id> \
                         --audit <file> \
                         [--control <path>] [--approval-wait <seconds>] [--exit-when-stdin-closes] \
                         [--http-endpoint <path>] \
                         | sammy bridge --endpoint <path> | sammy owner --control <path>";

/// How long a request waits for the owner when `--approval-wait` is not given, in seconds.
pub const DEFAULT_APPROVAL_WAIT_S: u16 = 45;
/// The longest `--approval-wait`, in seconds.
pub const MAX_APPROVAL_WAIT_S: u16 = 600;

/// An orderly end.
pub const EXIT_OK: u8 = 0;
/// A usage error.
pub const EXIT_USAGE: u8 = 64;
/// The policy, the store or the bodies document was refused.
pub const EXIT_REFUSED: u8 = 65;
/// The policy, store or bodies file could not be read, or is too large.
pub const EXIT_UNREADABLE: u8 = 66;
/// Unsupported on this platform.
pub const EXIT_UNSUPPORTED: u8 = 69;
/// An endpoint, the key file or the audit file could not be created, already exists or is not
/// restricted.
pub const EXIT_ENDPOINT: u8 = 73;
/// The service could not be reached, or the connection to it ended too early.
pub const EXIT_SERVICE: u8 = 74;
/// An owner terminal is required, or the service did not accept the key.
pub const EXIT_OWNER: u8 = 77;

/// Where the service gets mail from. The owner chooses it on the command line.
#[derive(PartialEq, Eq)]
pub enum Source {
    /// A synthetic store.
    Synthetic {
        /// The synthetic store document.
        store: PathBuf,
        /// The synthetic bodies document.
        bodies: Option<PathBuf>,
    },
    /// Apple Mail, searched read only.
    AppleMail,
    /// Classic Outlook, searched read only, in the profile of this name.
    Outlook {
        /// The name of the Outlook profile the owner allows.
        profile: String,
    },
}

impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The paths and the profile are what the launcher passed, so they are not printed.
        f.write_str(match self {
            Self::Synthetic { .. } => "Synthetic(..)",
            Self::AppleMail => "AppleMail",
            Self::Outlook { .. } => "Outlook(..)",
        })
    }
}

/// What `serve` was given.
#[derive(PartialEq, Eq)]
pub struct Serve {
    /// Where the endpoint is made.
    pub endpoint: PathBuf,
    /// The owner's policy document.
    pub policy: PathBuf,
    /// Where mail comes from.
    pub source: Source,
    /// The deciding device's identifier.
    pub device: DeviceId,
    /// Where audit records are appended.
    pub audit: PathBuf,
    /// Where the owner's endpoint is made.
    pub control: Option<PathBuf>,
    /// How long a request waits for the owner, in seconds.
    pub approval_wait_s: u16,
    /// Stop in an orderly way when standard input ends.
    pub exit_when_stdin_closes: bool,
    /// Where the remote endpoint is made (spec 012). Without it there is none.
    pub http_endpoint: Option<PathBuf>,
}

impl fmt::Debug for Serve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Serve(..)")
    }
}

/// What the program was asked to do.
#[derive(PartialEq, Eq)]
pub enum Command {
    /// Run the owner's service.
    Serve(Box<Serve>),
    /// Carry bytes between standard streams and the endpoint.
    Bridge {
        /// Where the service listens.
        endpoint: PathBuf,
    },
    /// Answer what waits, from a terminal.
    Owner {
        /// Where the service's owner's endpoint is.
        control: PathBuf,
    },
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The paths are what the launcher passed, so they are not printed.
        f.write_str(match self {
            Self::Serve(_) => "Serve(..)",
            Self::Bridge { .. } => "Bridge(..)",
            Self::Owner { .. } => "Owner(..)",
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

/// Decimal digits only, from 1 to [`MAX_APPROVAL_WAIT_S`].
fn seconds(value: &OsString) -> Option<u16> {
    let digits = value.to_str()?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits
        .parse()
        .ok()
        .filter(|seconds| (1..=MAX_APPROVAL_WAIT_S).contains(seconds))
}

/// The most characters of an Outlook profile's name.
const MAX_PROFILE_CHARS: usize = 256;

/// A profile's name: Unicode, 1 to 256 characters, none of them a control character.
fn profile_name(value: &OsString) -> Option<String> {
    let name = value.to_str()?;
    let length = name.chars().take(MAX_PROFILE_CHARS + 1).count();
    ((1..=MAX_PROFILE_CHARS).contains(&length) && !name.chars().any(char::is_control))
        .then(|| name.to_owned())
}

/// Reads the arguments that follow the program's name.
pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Command, UsageError> {
    let mut arguments = arguments.into_iter();
    let command = arguments.next().ok_or(UsageError)?;
    let command = command.to_str().ok_or(UsageError)?;
    let (serve, bridge, owner) = (command == "serve", command == "bridge", command == "owner");
    if !(serve || bridge || owner) {
        return Err(UsageError);
    }
    let (mut endpoint, mut policy, mut store, mut device) = (None, None, None, None);
    let (mut audit, mut bodies, mut control, mut wait) = (None, None, None, None);
    let (mut exit_when_stdin_closes, mut apple_mail) = (false, false);
    let (mut outlook, mut http) = (None, None);
    while let Some(option) = arguments.next() {
        match option.to_str() {
            Some("--endpoint") if !owner => set(&mut endpoint, arguments.next())?,
            Some("--policy") if serve => set(&mut policy, arguments.next())?,
            Some("--store") if serve => set(&mut store, arguments.next())?,
            Some("--device") if serve => set(&mut device, arguments.next())?,
            Some("--audit") if serve => set(&mut audit, arguments.next())?,
            Some("--bodies") if serve => set(&mut bodies, arguments.next())?,
            Some("--control") if serve || owner => set(&mut control, arguments.next())?,
            Some("--approval-wait") if serve => set(&mut wait, arguments.next())?,
            Some("--http-endpoint") if serve => set(&mut http, arguments.next())?,
            Some("--apple-mail") if serve && !apple_mail => apple_mail = true,
            // The next argument is the value, whatever it begins with.
            Some("--outlook") if serve => set(&mut outlook, arguments.next())?,
            Some("--exit-when-stdin-closes") if serve && !exit_when_stdin_closes => {
                exit_when_stdin_closes = true;
            }
            _ => return Err(UsageError),
        }
    }
    let path = |value: Option<OsString>| value.map(PathBuf::from).ok_or(UsageError);
    if owner {
        return Ok(Command::Owner {
            control: path(control)?,
        });
    }
    let endpoint = path(endpoint)?;
    if bridge {
        return Ok(Command::Bridge { endpoint });
    }
    let device = device
        .as_deref()
        .and_then(|value| value.to_str())
        .and_then(DeviceId::parse)
        .ok_or(UsageError)?;
    let approval_wait_s = match &wait {
        Some(value) => seconds(value).ok_or(UsageError)?,
        None => DEFAULT_APPROVAL_WAIT_S,
    };
    let control = control.map(PathBuf::from);
    if control.as_ref() == Some(&endpoint) {
        return Err(UsageError);
    }
    // Each endpoint is a socket of its own.
    let http_endpoint = http.map(PathBuf::from);
    if http_endpoint
        .as_ref()
        .is_some_and(|http| *http == endpoint || Some(http) == control.as_ref())
    {
        return Err(UsageError);
    }
    // One source: a store, with or without bodies, or Apple Mail or Outlook with neither.
    let outlook = match &outlook {
        Some(value) => Some(profile_name(value).ok_or(UsageError)?),
        None => None,
    };
    let source = match (apple_mail, outlook, store, bodies) {
        (true, None, None, None) => Source::AppleMail,
        (false, Some(profile), None, None) => Source::Outlook { profile },
        (false, None, store, bodies) => Source::Synthetic {
            store: path(store)?,
            bodies: bodies.map(PathBuf::from),
        },
        _ => return Err(UsageError),
    };
    Ok(Command::Serve(Box::new(Serve {
        endpoint,
        policy: path(policy)?,
        source,
        device,
        audit: path(audit)?,
        control,
        approval_wait_s,
        exit_when_stdin_closes,
        http_endpoint,
    })))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::PathBuf;

    use super::{Command, Serve, Source, USAGE, UsageError, parse};

    fn run(arguments: &str) -> Result<Command, UsageError> {
        parse(arguments.split_whitespace().map(OsString::from))
    }

    const SERVE: &str = "serve --endpoint e --policy p --store s --device d-1 --audit a";

    #[test]
    fn the_valid_forms() {
        let serve = |exit| Serve {
            endpoint: PathBuf::from("e"),
            policy: PathBuf::from("p"),
            source: Source::Synthetic {
                store: PathBuf::from("s"),
                bodies: None,
            },
            device: sammy_core::DeviceId::parse("d-1").expect("an identifier"),
            audit: PathBuf::from("a"),
            control: None,
            approval_wait_s: 45,
            exit_when_stdin_closes: exit,
            http_endpoint: None,
        };
        let command = |serve| Command::Serve(Box::new(serve));
        assert!(run(SERVE) == Ok(command(serve(false))));
        assert!(run(&format!("{SERVE} --exit-when-stdin-closes")) == Ok(command(serve(true))));
        assert!(
            run(
                "serve --exit-when-stdin-closes --audit a --device d-1 --store s --policy p \
                 --endpoint e"
            ) == Ok(command(serve(true)))
        );
        assert!(
            run(&format!("{SERVE} --http-endpoint h"))
                == Ok(command(Serve {
                    http_endpoint: Some(PathBuf::from("h")),
                    ..serve(false)
                }))
        );
        for (wait, seconds) in [("1", 1), ("600", 600), ("0045", 45)] {
            assert!(
                run(&format!(
                    "{SERVE} --bodies b --control c --approval-wait {wait}"
                )) == Ok(command(Serve {
                    source: Source::Synthetic {
                        store: PathBuf::from("s"),
                        bodies: Some(PathBuf::from("b")),
                    },
                    control: Some(PathBuf::from("c")),
                    approval_wait_s: seconds,
                    ..serve(false)
                }))
            );
        }
        // CL01: Apple Mail takes no value and needs no store, in any order.
        let apple = Serve {
            source: Source::AppleMail,
            ..serve(false)
        };
        assert!(
            run("serve --endpoint e --apple-mail --policy p --device d-1 --audit a")
                == Ok(command(apple))
        );
        assert!(
            run("bridge --endpoint e")
                == Ok(Command::Bridge {
                    endpoint: PathBuf::from("e")
                })
        );
        assert!(
            run("owner --control c")
                == Ok(Command::Owner {
                    control: PathBuf::from("c")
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
            "serve --endpoint e --policy p --store s --device d",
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
            "bridge --control c",
            "owner",
            "owner --control",
            "owner --control c stray",
            "owner --control c approve a-1",
            "owner --control c --endpoint e",
            "owner --control c --control c",
            "owner --endpoint e",
            // CL03: one source, named once, on `serve` alone.
            "serve --endpoint e --policy p --device d --audit a",
            "serve --endpoint e --policy p --device d --audit a --bodies b",
            "serve --endpoint e --policy p --device d --audit a --apple-mail --store s",
            "serve --endpoint e --policy p --device d --audit a --apple-mail --bodies b",
            "serve --endpoint e --policy p --device d --audit a --apple-mail --store s --bodies b",
            "serve --endpoint e --policy p --device d --audit a --apple-mail --apple-mail",
            "serve --endpoint e --policy p --device d --audit a --apple-mail yes",
            "bridge --endpoint e --apple-mail",
            "owner --control c --apple-mail",
            "bridge --endpoint e --http-endpoint h",
            "owner --control c --http-endpoint h",
        ] {
            assert!(run(arguments) == Err(UsageError), "{arguments:?}");
        }
        for extra in [
            "--approval-wait 0",
            "--approval-wait 601",
            "--approval-wait abc",
            "--approval-wait +5",
            "--approval-wait 5 --approval-wait 5",
            "--control e",
            "--http-endpoint",
            "--http-endpoint e",
            "--control c --http-endpoint c",
            "--http-endpoint h --http-endpoint h",
            "--audit a",
            "--bodies b --bodies b",
        ] {
            assert!(
                run(&format!("{SERVE} {extra}")) == Err(UsageError),
                "{extra:?}"
            );
        }
    }

    /// CL04 and CL08.
    #[test]
    fn the_usage_text_is_one_line_and_names_the_alternative() {
        assert!(!USAGE.contains('\n'));
        assert!(
            USAGE.contains(
                "(--store <file> [--bodies <file>] | --apple-mail | --outlook <profile>)"
            )
        );
    }

    const OUTLOOK: &str = "serve --endpoint e --policy p --device d-1 --audit a";

    /// The source parsed from these arguments after [`OUTLOOK`], each kept whole.
    fn source(more: &[&str]) -> Result<Source, UsageError> {
        let arguments = OUTLOOK
            .split_whitespace()
            .chain(more.iter().copied())
            .map(OsString::from);
        match parse(arguments)? {
            Command::Serve(serve) => Ok(serve.source),
            _ => Err(UsageError),
        }
    }

    fn outlook(profile: &str) -> Source {
        Source::Outlook {
            profile: profile.to_owned(),
        }
    }

    /// CL05.
    #[test]
    fn cl05_outlook_takes_a_profile() {
        for profile in ["rc-profile", "--store", "My Profile 2", &"é".repeat(256)] {
            assert!(source(&["--outlook", profile]) == Ok(outlook(profile)));
        }
        assert_eq!(format!("{:?}", outlook("Prof-SEED-63")), "Outlook(..)");
    }

    /// CL06.
    #[test]
    fn cl06_the_other_sources_parse_as_before() {
        let synthetic = |bodies: Option<&str>| Source::Synthetic {
            store: PathBuf::from("s"),
            bodies: bodies.map(PathBuf::from),
        };
        assert!(source(&["--store", "s"]) == Ok(synthetic(None)));
        assert!(source(&["--store", "s", "--bodies", "b"]) == Ok(synthetic(Some("b"))));
        assert!(source(&["--apple-mail"]) == Ok(Source::AppleMail));
    }

    /// CL07.
    #[test]
    fn cl07_usage_errors_of_outlook() {
        let long = "x".repeat(257);
        for more in [
            &["--outlook", "p", "--store", "s"][..],
            &["--outlook", "p", "--bodies", "b"],
            &["--outlook", "p", "--apple-mail"],
            &[],
            &["--outlook", "p", "--outlook", "p"],
            &["--outlook"],
            &["--outlook", ""],
            &["--outlook", &long],
            &["--outlook", "a\nb"],
            &["--outlook", "a\u{7f}"],
        ] {
            assert!(source(more) == Err(UsageError), "{more:?}");
        }
        for arguments in [
            "bridge --endpoint e --outlook p",
            "owner --control c --outlook p",
        ] {
            assert!(run(arguments) == Err(UsageError), "{arguments:?}");
        }
    }
}
