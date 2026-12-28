//! The transcript (contracts/evidence-format.md §3), `rows.tsv` and `leak-scan.txt` (§4).
//! Nothing is written unless `SAMMY_READINESS_OUT` names a directory.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// The directory of this run's evidence, if one was asked for.
pub fn directory() -> Option<PathBuf> {
    std::env::var_os("SAMMY_READINESS_OUT").map(PathBuf::from)
}

pub fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Appends to a file of the evidence directory. One lock, one write: tests run in parallel.
pub fn append(name: &str, text: &str) {
    static LOCK: Mutex<()> = Mutex::new(());
    let Some(directory) = directory() else {
        return;
    };
    let _held = LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    std::fs::create_dir_all(&directory).expect("the evidence directory");
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join(name))
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .expect("an evidence file can be written");
}

/// A line for the log of a failed test: what happened and when. `cargo test` shows it only
/// when the test fails. The owner's key is never passed to it.
pub fn note(text: &str) {
    static START: OnceLock<Instant> = OnceLock::new();
    let at = START.get_or_init(Instant::now).elapsed();
    eprintln!("[{:>8.3}s] {text}", at.as_secs_f64());
}

fn read_tree(at: &Path, into: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in std::fs::read_dir(at).expect("a directory of the fixtures") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            read_tree(&path, into);
        } else {
            let bytes = std::fs::read(&path).expect("a fixture file");
            into.insert(path, bytes);
        }
    }
}

/// Every file under `fixtures/` with its bytes.
pub fn fixtures() -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    read_tree(&repository().join("fixtures"), &mut files);
    files
}

fn fixtures_at_first() -> &'static BTreeMap<PathBuf, Vec<u8>> {
    static FIRST: OnceLock<BTreeMap<PathBuf, Vec<u8>>> = OnceLock::new();
    FIRST.get_or_init(fixtures)
}

/// The rows one test covers. When the test ends it reports them, `pass` or `fail` (or, for a
/// row that must first cause a fault and could not, `not observed`), and checks that the
/// fixtures are as they were before the first test began (VM04): the last test to end has then
/// compared them after all the others.
pub struct Rows {
    ids: &'static [&'static str],
    test: &'static str,
    /// Set by a fault-causing row that could not cause its fault.
    not_caused: Cell<bool>,
}

pub fn rows(test: &'static str, ids: &'static [&'static str]) -> Rows {
    fixtures_at_first();
    note(&format!("test {test}"));
    Rows {
        ids,
        test,
        not_caused: Cell::new(false),
    }
}

impl Rows {
    /// Says that the test's fault was not caused. Only the rows that must first cause one (VR10,
    /// VR11, VL11 to VL13) may use it, and the test must then fail.
    pub fn declare_not_caused(&self) {
        self.not_caused.set(true);
    }

    /// Ends the test with `not caused:`; its rows are recorded `not observed`.
    #[track_caller]
    #[cfg_attr(not(unix), allow(dead_code))]
    pub fn not_caused(&self, why: &str) -> ! {
        self.declare_not_caused();
        panic!("not caused: {why}");
    }

    /// The word written for the rows. A test that declared the fault not caused and then passed
    /// is a failure, never a pass.
    pub fn ending(&self, panicking: bool, fixtures_unchanged: bool) -> &'static str {
        match (fixtures_unchanged, panicking, self.not_caused.get()) {
            (true, false, false) => "pass",
            (true, true, true) => "not observed",
            _ => "fail",
        }
    }
}

impl Drop for Rows {
    fn drop(&mut self) {
        let unchanged = *fixtures_at_first() == fixtures();
        let outcome = self.ending(std::thread::panicking(), unchanged);
        for id in self.ids {
            append("rows.tsv", &format!("{id}\t{}\t{outcome}\n", self.test));
        }
        if !unchanged && !std::thread::panicking() {
            panic!("a file under fixtures/ changed during the run");
        }
    }
}

/// The first line at which two transcripts differ: its number, and both lines.
pub fn first_difference(expected: &[u8], actual: &[u8]) -> Option<(usize, String, String)> {
    if expected == actual {
        return None;
    }
    let lines = |bytes: &[u8]| -> Vec<String> {
        bytes
            .split_inclusive(|&b| b == b'\n')
            .map(|line| String::from_utf8_lossy(line).into_owned())
            .collect()
    };
    let (expected, actual) = (lines(expected), lines(actual));
    let at = (0..)
        .find(|&i| expected.get(i) != actual.get(i))
        .expect("the two differ");
    let show = |lines: &[String]| lines.get(at).cloned().unwrap_or_else(|| "<end>".into());
    Some((at + 1, show(&expected), show(&actual)))
}

#[cfg(unix)]
pub use sanitized::Transcript;

#[cfg(unix)]
mod sanitized {
    /// Replaces the value of each `"<member>":"…"` that follows `after` in the line.
    fn replace_value(line: &str, after: &str, member: &str, with: &str) -> String {
        let key = format!("\"{member}\":\"");
        let Some(anchor) = line.find(after) else {
            return line.to_owned();
        };
        let Some(start) = line[anchor..].find(&key).map(|i| anchor + i + key.len()) else {
            return line.to_owned();
        };
        let Some(end) = line[start..].find('"').map(|i| start + i) else {
            return line.to_owned();
        };
        format!("{}{with}{}", &line[..start], &line[end..])
    }

    /// The transcript of the reference scenario, built line by line.
    pub struct Transcript {
        text: String,
        directory: String,
    }

    impl Transcript {
        pub fn new(directory: &std::path::Path, header: &[&str]) -> Self {
            let text = header.iter().map(|line| format!("# {line}\n")).collect();
            Self {
                text,
                directory: directory.to_string_lossy().into_owned(),
            }
        }

        /// One line with its prefix, sanitized as §3 says and no further.
        pub fn line(&mut self, prefix: &str, line: &str) {
            let mut line = line.replace(&self.directory, "<dir>");
            if prefix == "a" {
                line = replace_value(&line, "{", "time", "<time>");
            }
            if prefix == "<" {
                line = replace_value(
                    &line,
                    "\"io.modelcontextprotocol/serverInfo\":{",
                    "version",
                    "<version>",
                );
            }
            self.text.push_str(&format!("{prefix} {line}\n"));
        }

        pub fn label(&mut self, label: &str) {
            self.text.push_str(&format!("== {label}\n"));
        }

        pub fn text(&self) -> &str {
            &self.text
        }
    }
}
