//! The audit-write failure, caused from outside (spec 013, `contracts/outside-faults.md` §1
//! and §2): the program is started behind a POSIX shell that ignores `SIGXFSZ` and limits the
//! size of a file, and the audit file is made long enough beforehand that a chosen record is the
//! first that does not fit. Nothing of the program is changed or known here.

use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use serde_json::Value;

use super::evidence::{append, note};
use super::owner::Owner;
use super::process::TempDir;
use super::service::{Config, Service, Start, Stopped};
use super::wire::{Reply, read, search};

/// The diagnostic of a record that could not be written (AUD §2 "Failure").
pub const AUDIT_FAILED: &str = "sammy: audit write failed";

/// The unit of the shell's `ulimit -f`, measured once per run of the suite, or why the limit is
/// not enforced here. Under `ulimit -f 1` with `SIGXFSZ` ignored, a shell that was started by
/// that one (so that an inherited ignored signal is looked at too) writes 8,192 bytes with its own
/// `printf`; the length the file reached is the unit.
pub fn unit() -> Result<u64, String> {
    static UNIT: OnceLock<Result<u64, String>> = OnceLock::new();
    UNIT.get_or_init(probe).clone()
}

fn probe() -> Result<u64, String> {
    const WRITTEN: usize = 8192;
    let directory = TempDir::new();
    let scratch = directory.path().join("probe");
    let output = Command::new("/bin/sh")
        .arg("-c")
        .arg(
            "trap \"\" XFSZ; ulimit -f 1 || exit 3; \
             exec /bin/sh -c 'printf %s \"$1\" >\"$0\"; exit 0' \"$0\" \"$1\"",
        )
        .arg(&scratch)
        .arg("x".repeat(WRITTEN))
        .output()
        .map_err(|e| format!("/bin/sh could not be run: {e}"))?;
    match output.status.code() {
        None => return Err("the shell was ended by a signal: SIGXFSZ was not ignored".into()),
        Some(0) => {}
        Some(code) => return Err(format!("the shell ended with status {code}")),
    }
    let reached = std::fs::metadata(&scratch).map_or(0, |m| m.len());
    if reached == 0 || reached >= WRITTEN as u64 {
        return Err(format!(
            "the file-size limit is not enforced: {reached} of {WRITTEN} bytes were written"
        ));
    }
    note(&format!("the unit of `ulimit -f` here is {reached} bytes"));
    Ok(reached)
}

/// Whether this host refuses the first write on a descriptor just opened for appending when
/// the file already ends at the limit. Linux does. One macOS host was seen to let such a write
/// through (CI run 52353739503: under a limit at the end of the filler the start record, the
/// first write of the service, was added in full and the next record failed). The question is
/// asked of the host the same way the service is started: a shell under `ulimit -f 1` with
/// `SIGXFSZ` ignored appends one byte to a file of exactly one unit.
pub fn first_append_refused() -> Result<bool, String> {
    static REFUSED: OnceLock<Result<bool, String>> = OnceLock::new();
    REFUSED
        .get_or_init(|| {
            let unit = unit()?;
            let directory = filled_directory(unit);
            let file = directory.path().join("a");
            let output = Command::new("/bin/sh")
                .arg("-c")
                .arg(
                    "trap \"\" XFSZ; ulimit -f 1 || exit 3; \
                     exec /bin/sh -c 'printf x >>\"$0\"; exit 0' \"$0\"",
                )
                .arg(&file)
                .output()
                .map_err(|e| format!("/bin/sh could not be run: {e}"))?;
            match output.status.code() {
                None => {
                    return Err("the shell was ended by a signal: SIGXFSZ was not ignored".into());
                }
                Some(0) => {}
                Some(code) => return Err(format!("the shell ended with status {code}")),
            }
            let length = std::fs::metadata(&file).map_or(0, |m| m.len());
            let refused = length == unit;
            note(&format!(
                "a first append to a file that ends at the limit is {} here ({length} bytes \
                 after it, {unit} before)",
                if refused { "refused" } else { "let through" }
            ));
            Ok(refused)
        })
        .clone()
}

/// The two scenarios of §2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    /// Three searches that match, then a read with no owner attached.
    Searches,
    /// The owner attaches; a search; an approved read; a second search.
    Approved,
}

impl Scenario {
    pub fn name(self) -> &'static str {
        match self {
            Self::Searches => "SA",
            Self::Approved => "SB",
        }
    }

    /// The events of an undisturbed run, record by record (§2).
    pub fn events(self) -> &'static [&'static str] {
        match self {
            Self::Searches => &[
                "service_started",
                "call",
                "call",
                "call",
                "call",
                "service_stopped",
            ],
            Self::Approved => &[
                "service_started",
                "owner_attached",
                "call",
                "approval_requested",
                "approval_answered",
                "call",
                "call",
                "service_stopped",
            ],
        }
    }
}

/// What the caller and the owner were told.
pub struct Observed {
    /// The replies, in order.
    pub replies: Vec<Reply>,
    /// What the owner was answered to the greeting and to `approve a-1`.
    pub owner: Vec<String>,
    /// A `pending` line arrived where the request's record could not have been written.
    pub pending_unexpected: bool,
}

fn three() -> Value {
    search("personal-inbox", "zq7needle", 5)
}

/// The calls of a scenario. `failing` is the record that the limit makes fail, if any: where it
/// is one that must stop the owner from being asked (2 or 4), the owner is listened to for one
/// second, and denies anything it is nevertheless shown, so that nothing waits.
fn drive(service: &Service, scenario: Scenario, failing: Option<usize>) -> Observed {
    let mut observed = Observed {
        replies: Vec::new(),
        owner: Vec::new(),
        pending_unexpected: false,
    };
    match scenario {
        Scenario::Searches => {
            let mut client = service.bridge();
            for _ in 0..3 {
                observed.replies.push(client.call(three()));
            }
            observed
                .replies
                .push(client.call(read("personal-inbox", "rc-p-01")));
            client.close();
        }
        Scenario::Approved => {
            let mut owner = Owner::connect(&service.control(), service.capture());
            owner.greet(&service.control());
            if let Some(Some(line)) = owner.line_within(Duration::from_secs(5)) {
                observed.owner.push(line);
            }
            let mut client = service.bridge();
            observed.replies.push(client.call(three()));
            let id = client.send("tools/call", read("personal-inbox", "rc-p-01"));
            if matches!(failing, Some(2 | 4)) {
                if let Some(Some(line)) = owner.line_within(Duration::from_secs(1)) {
                    observed.pending_unexpected = line.starts_with("{\"pending\"");
                    owner.send("deny a-1");
                }
            } else {
                assert_eq!(owner.pending()["id"], "a-1");
                owner.send("approve a-1");
                // The answer and the `closed` line, as far as they come.
                for _ in 0..2 {
                    match owner.line_within(Duration::from_secs(5)) {
                        Some(Some(line)) => observed.owner.push(line),
                        _ => break,
                    }
                }
            }
            observed.replies.push(client.receive(id));
            observed.replies.push(client.call(three()));
            client.close();
        }
    }
    observed
}

/// Runs a scenario with no limit and returns the length of each line it added to the audit file,
/// after checking that its records are the expected ones.
pub fn measure(scenario: Scenario) -> Vec<u64> {
    let service = Service::start(Config::Can);
    let observed = drive(&service, scenario, None);
    assert_eq!(observed.replies.len(), scenario.calls());
    // Both scenarios make three calls that reach the provider.
    let stopped = service.stop(3);
    let events: Vec<&str> = stopped
        .records
        .iter()
        .map(|r| r["event"].as_str().expect("an event"))
        .collect();
    assert_eq!(
        events,
        scenario.events(),
        "the measured run of {scenario:?}"
    );
    let outcomes: Vec<&str> = stopped
        .records
        .iter()
        .filter(|r| r["event"] == "call")
        .map(|r| r["outcome"].as_str().expect("an outcome"))
        .collect();
    let expected: &[&str] = match scenario {
        Scenario::Searches => &["served", "served", "served", "refused"],
        Scenario::Approved => &["served", "served", "served"],
    };
    assert_eq!(outcomes, expected, "the measured run of {scenario:?}");
    stopped
        .audit
        .split_inclusive(|&b| b == b'\n')
        .map(|line| line.len() as u64)
        .collect()
}

impl Scenario {
    fn calls(self) -> usize {
        match self {
            Self::Searches => 4,
            Self::Approved => 3,
        }
    }
}

/// Where the limit is for one placement, and the filler that puts it there.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub unit: u64,
    pub units: u64,
    pub limit: u64,
    pub filler: u64,
}

/// The smallest `units` whose limit lies after the records before record `k` (1-based).
pub fn placement(unit: u64, lengths: &[u64], k: usize) -> Placement {
    let before: u64 = lengths[..k - 1].iter().sum();
    let units = before / unit + 1;
    Placement {
        unit,
        units,
        limit: units * unit,
        filler: units * unit - before,
    }
}

/// An owner-only directory that holds the filler as the audit file: `#`, ended by a line feed.
pub fn filled_directory(filler: u64) -> TempDir {
    let directory = TempDir::new();
    let mut bytes = vec![b'#'; filler as usize];
    *bytes.last_mut().expect("at least one byte") = b'\n';
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(directory.path().join("a"))
        .and_then(|mut file| file.write_all(&bytes))
        .expect("the filler");
    directory
}

/// Whether the fault was caused: §1, "The fault was caused".
pub fn why_not_caused(
    signal: Option<i32>,
    audit: &Path,
    diagnostics: &[String],
    limit: u64,
) -> Option<String> {
    if let Some(signal) = signal {
        return Some(format!(
            "the service was ended by signal {signal}: SIGXFSZ was not ignored on this host"
        ));
    }
    let length = std::fs::metadata(audit).map_or(0, |m| m.len());
    if length != limit {
        return Some(format!(
            "the audit file is {length} bytes long, not the {limit} of the limit"
        ));
    }
    if !diagnostics.iter().any(|line| line == AUDIT_FAILED) {
        return Some(format!("`{AUDIT_FAILED}` was not written"));
    }
    None
}

/// One run of a scenario under a limit placed on record `k`.
pub struct Run {
    pub observed: Observed,
    pub stopped: Stopped,
}

/// Runs a scenario with record `k` the first that cannot be written, or says why the fault was
/// not caused. Writes the run's line of `faults.tsv` either way, once the run has ended.
pub fn run(row: &str, scenario: Scenario, lengths: &[u64], k: usize) -> Result<Run, String> {
    let placement = placement(unit()?, lengths, k);
    let directory = filled_directory(placement.filler);
    let service = Service::start_in(
        Config::Can,
        Start {
            limit: Some(placement.units),
            ..Start::default()
        },
        directory,
    );
    let observed = drive(&service, scenario, Some(k));
    let stopped = match service.finish_or_signal() {
        Ok(stopped) => stopped,
        Err(signal) => {
            return Err(format!(
                "the service was ended by signal {signal}: SIGXFSZ was not ignored on this host"
            ));
        }
    };
    let count = stopped
        .diagnostics
        .last()
        .and_then(|line| line.strip_prefix("sammy: stopped provider_calls="))
        .unwrap_or("?");
    let owner = if observed.owner.is_empty() {
        "-".to_owned()
    } else {
        observed.owner.join(" ")
    };
    append(
        "faults.tsv",
        &format!(
            "{row}\t{}\t{k}\tunit={}\tlimit={}\tcount={count}\towner={owner}\n",
            scenario.name(),
            placement.unit,
            placement.limit
        ),
    );
    println!(
        "{row} {} placement={k} unit={} units={} limit={} count={count}",
        scenario.name(),
        placement.unit,
        placement.units,
        placement.limit
    );
    let audit = stopped.directory.path().join("a");
    if let Some(why) = why_not_caused(None, &audit, &stopped.diagnostics, placement.limit) {
        return Err(why);
    }
    Ok(Run { observed, stopped })
}
