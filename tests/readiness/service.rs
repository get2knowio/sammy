//! One service per test, in its own owner-only directory, stopped in order: the
//! configurations of `scenario-matrix.md` §0, their bridges, and the checks every run of the
//! service gets when it stops (the "every" rows).

use std::ffi::OsString;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::audit;
use super::canary::{Capture, SURFACES, Surface};
use super::evidence::{note, repository};
use super::expect;
use super::owner::Owner;
use super::process::{Ended, Process, TempDir};
use super::race;
use super::wire::{self, CLIENT, Client, Reply};

/// Only a guard against a hang.
const PATIENCE: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Config {
    Ref,
    Can,
    CanSo,
    CanSa,
    CanWb,
    /// Apple Mail selected, with the example policy.
    Am,
    /// Classic Outlook selected, for the profile `rc-profile`, with the example policy.
    Ol,
    /// The policy of `Can` with the generated documents in the run's directory (spec 013).
    Big,
    /// The scope store under an owner scope of the mark `ai-ok`, each read allowed (spec 015).
    ScopeMark,
    /// The same with each read asked.
    ScopeAsk,
    /// The same store and policy with no owner scope.
    ScopeNone,
    /// The same store under an owner scope of the mailbox `INBOX`.
    ScopeContainer,
}

pub fn fixture(name: &str) -> PathBuf {
    repository().join("fixtures").join(name)
}

impl Config {
    pub fn policy(self) -> PathBuf {
        match self {
            Self::Ref | Self::Am | Self::Ol => fixture("policy/example-owner-policy.json"),
            Self::Can | Self::Big => fixture("readiness/policy.json"),
            Self::CanSo => fixture("readiness/policy-search-only.json"),
            Self::CanSa => fixture("readiness/policy-send-allowed.json"),
            Self::CanWb => fixture("readiness/policy-work-bound.json"),
            Self::ScopeMark => fixture("readiness/policy-scope-mark.json"),
            Self::ScopeAsk => fixture("readiness/policy-scope-mark-ask.json"),
            Self::ScopeNone => fixture("readiness/policy-scope-none.json"),
            Self::ScopeContainer => fixture("readiness/policy-scope-container.json"),
        }
    }

    /// The committed store and bodies, unless the source is a mail application or the documents
    /// are generated in the run's directory.
    pub fn documents(self) -> Option<(PathBuf, PathBuf)> {
        let (store, bodies) = match self {
            Self::Am | Self::Ol | Self::Big => return None,
            Self::Ref => ("mail/store.json", "mail/bodies.json"),
            Self::ScopeMark | Self::ScopeAsk | Self::ScopeNone | Self::ScopeContainer => {
                ("readiness/scope-store.json", "readiness/scope-bodies.json")
            }
            _ => ("readiness/store.json", "readiness/bodies.json"),
        };
        Some((fixture(store), fixture(bodies)))
    }

    /// The rule identifiers of the policy.
    pub fn rules(self) -> &'static [&'static str] {
        match self {
            Self::Ref | Self::Am | Self::Ol => {
                &["search-personal-inbox", "read-asks-each-time", "never-send"]
            }
            _ => &["r1-search", "r2-read", "r3-send"],
        }
    }
}

/// The arguments of `serve` for a configuration, with its files in `directory`.
pub fn serve_arguments(
    config: Config,
    policy: &Path,
    directory: &Path,
    wait_s: u32,
    control: bool,
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = Vec::new();
    let mut push = |word: &str, value: Option<&Path>| {
        arguments.push(word.into());
        if let Some(value) = value {
            arguments.push(value.into());
        }
    };
    push("serve", None);
    push("--endpoint", Some(&directory.join("s")));
    push("--policy", Some(policy));
    match config.documents() {
        None if config == Config::Big => {
            push("--store", Some(&directory.join(race::hunt::STORE)));
            push("--bodies", Some(&directory.join(race::hunt::BODIES)));
        }
        Some((store, bodies)) => {
            push("--store", Some(&store));
            push("--bodies", Some(&bodies));
        }
        None if config == Config::Ol => push("--outlook", Some(Path::new("rc-profile"))),
        None => push("--apple-mail", None),
    }
    push("--audit", Some(&directory.join("a")));
    if control {
        push("--control", Some(&directory.join("o")));
    }
    push("--device", Some(Path::new("rc-device")));
    push("--approval-wait", Some(Path::new(&wait_s.to_string())));
    push("--exit-when-stdin-closes", None);
    arguments
}

/// Runs the program to its end with its input closed.
pub fn run(arguments: &[OsString]) -> Ended {
    note(&format!("run sammy {arguments:?}"));
    let started = Instant::now();
    let ended = Process::start(arguments, &[]).finish();
    note(&format!("ended after {:?}: {ended:?}", started.elapsed()));
    ended
}

/// The names in a directory, sorted.
pub fn listing(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(directory)
        .expect("the directory")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The mode of a file as `ls -l` writes it.
pub fn mode_of(path: &Path) -> String {
    let metadata = std::fs::symlink_metadata(path).expect("the file's metadata");
    let kind = metadata.file_type();
    let mut text = String::from(if kind.is_socket() {
        "s"
    } else if kind.is_dir() {
        "d"
    } else if kind.is_file() {
        "-"
    } else {
        "?"
    });
    let mode = metadata.permissions().mode();
    for (bit, letter) in (0..9).rev().zip("rwxrwxrwx".chars()) {
        text.push(if mode & (1 << bit) != 0 { letter } else { '-' });
    }
    text
}

pub struct Start {
    pub wait_s: u32,
    pub control: bool,
    pub environment: Vec<(String, String)>,
    /// Ask for the remote endpoint of spec 012, at `h` in the run's directory.
    pub remote: bool,
    /// Units of the shell's `ulimit -f` under which to start the service (spec 013), with
    /// `SIGXFSZ` ignored. The environment is not passed then.
    pub limit: Option<u64>,
    /// A policy file of the test's own, instead of the configuration's: the one a `reload`
    /// reads again (spec 015). The test may rewrite it, so it is not among the files that must
    /// be unchanged at the end.
    pub policy: Option<PathBuf>,
}

impl Default for Start {
    fn default() -> Self {
        // Long enough that no owner's answer of the suite races the deadline on a slow host.
        Self {
            wait_s: 60,
            control: true,
            environment: Vec::new(),
            remote: false,
            limit: None,
            policy: None,
        }
    }
}

pub struct Service {
    pub config: Config,
    // Declared before `directory`: a service left by a failed test is killed first.
    process: Process,
    directory: TempDir,
    wait_s: u32,
    control: bool,
    environment: Vec<(String, String)>,
    capture: Arc<Mutex<Capture>>,
    calls: Arc<AtomicUsize>,
    diagnostics: Vec<String>,
    inputs: Vec<(PathBuf, Vec<u8>)>,
    holds_work_text: bool,
    /// The length of the audit file when this run of the service began.
    audit_from: usize,
}

/// What a service left when it stopped in order.
pub struct Stopped {
    pub capture: Capture,
    pub diagnostics: Vec<String>,
    /// The bytes this run added to the audit file.
    pub audit: Vec<u8>,
    /// Filled by [`Stopped::check`].
    pub records: Vec<Value>,
    pub directory: TempDir,
    config: Config,
    status: i32,
    stdout: Vec<String>,
    inputs: Vec<(PathBuf, Vec<u8>)>,
    calls: usize,
    holds_work_text: bool,
}

/// S8: the name of each file of a run's directory, and what the regular ones hold. Two are
/// held apart: the audit file is S1, and the key file's one line is the key itself. Anything
/// else in the key file is kept.
fn capture_files(capture: &mut Capture, directory: &Path) {
    for name in listing(directory) {
        capture.push(Surface::S8, name.as_bytes());
        let path = directory.join(&name);
        let regular = std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file());
        if name == "a" || !regular {
            continue;
        }
        let held = std::fs::read(&path).expect("a file of the run's directory");
        let held = if name == "o.key" {
            held.get(65..).unwrap_or_default()
        } else {
            &held[..]
        };
        capture.push(Surface::S8, held);
    }
}

impl Service {
    pub fn start(config: Config) -> Self {
        Self::start_with(config, Start::default())
    }

    pub fn start_with(config: Config, start: Start) -> Self {
        Self::start_in(config, start, TempDir::new())
    }

    /// A service in the directory another run left, over that run's audit file.
    pub fn start_in(config: Config, start: Start, directory: TempDir) -> Self {
        let audit_from =
            std::fs::metadata(directory.path().join("a")).map_or(0, |m| m.len() as usize);
        let policy = start.policy.clone().unwrap_or_else(|| config.policy());
        let mut inputs = match start.policy {
            Some(_) => Vec::new(),
            None => vec![policy.clone()],
        };
        if let Some((store, bodies)) = config.documents() {
            inputs.extend([store, bodies]);
        }
        if config == Config::Big {
            inputs
                .extend([race::hunt::STORE, race::hunt::BODIES].map(|n| directory.path().join(n)));
        }
        let inputs = inputs
            .into_iter()
            .map(|path| {
                let bytes = std::fs::read(&path).expect("a fixture");
                (path, bytes)
            })
            .collect();
        let mut arguments = serve_arguments(
            config,
            &policy,
            directory.path(),
            start.wait_s,
            start.control,
        );
        if start.remote {
            arguments.push("--http-endpoint".into());
            arguments.push(directory.path().join("h").into());
        }
        note(&format!("serve {config:?} {arguments:?}"));
        let environment: Vec<(&str, &str)> = start
            .environment
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let process = match start.limit {
            Some(units) => Process::start_limited(units, directory.path(), &arguments),
            None => Process::start(&arguments, &environment),
        };
        let mut service = Self {
            config,
            process,
            directory,
            wait_s: start.wait_s,
            control: start.control,
            environment: start.environment,
            capture: Arc::default(),
            calls: Arc::default(),
            diagnostics: Vec::new(),
            inputs,
            holds_work_text: false,
            audit_from,
        };
        if config == Config::Am && !cfg!(target_os = "macos") {
            // SEL §2: written before `sammy: serving` where Apple Mail is unsupported.
            assert_eq!(
                service.diagnostic(),
                "sammy: apple mail unsupported on this platform"
            );
        }
        if config == Config::Ol {
            // SEL §2 of spec 008: Outlook is unsupported wherever the service runs (#48).
            assert_eq!(
                service.diagnostic(),
                "sammy: outlook unsupported on this platform"
            );
        }
        assert_eq!(service.diagnostic(), "sammy: serving");
        service
    }

    /// The next line of the service's diagnostics.
    pub fn diagnostic(&mut self) -> String {
        let line = self.process.diagnostic();
        note(&format!("! {line}"));
        self.diagnostics.push(line.clone());
        line
    }

    /// Waits for the line the service writes after it has answered a `tools/call`.
    pub fn call_diagnostic(&mut self) -> String {
        let line = self.diagnostic();
        assert!(line.starts_with("sammy: call outcome="), "{line}");
        line
    }

    pub fn directory(&self) -> &Path {
        self.directory.path()
    }

    pub fn endpoint(&self) -> PathBuf {
        self.directory().join("s")
    }

    pub fn control(&self) -> PathBuf {
        self.directory().join("o")
    }

    pub fn audit_path(&self) -> PathBuf {
        self.directory().join("a")
    }

    pub fn environment(&self) -> Vec<(&str, &str)> {
        self.environment
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect()
    }

    pub fn capture(&self) -> Arc<Mutex<Capture>> {
        Arc::clone(&self.capture)
    }

    /// The audit records written so far.
    pub fn records(&self) -> Vec<Value> {
        let bytes = std::fs::read(self.audit_path()).expect("the audit file");
        audit::check(&bytes[self.audit_from..], self.config.rules())
            .expect("the audit file follows its contract")
    }

    /// Waits until a record of this event is in the audit file.
    pub fn wait_for_record(&self, event: &str) {
        let wanted = format!("\"event\":\"{event}\"");
        let started = Instant::now();
        loop {
            let audit = std::fs::read_to_string(self.audit_path()).expect("the audit file");
            if audit.contains(&wanted) {
                return;
            }
            assert!(
                started.elapsed() < PATIENCE,
                "no `{event}` record after {:?}:\n{audit}",
                started.elapsed()
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// A new connection through `sammy bridge`.
    pub fn bridge(&self) -> Bridge {
        self.bridge_as(CLIENT)
    }

    pub fn bridge_as(&self, client: Client) -> Bridge {
        let process = Process::start(
            [
                OsString::from("bridge"),
                "--endpoint".into(),
                self.endpoint().into(),
            ],
            &self.environment(),
        );
        Bridge {
            process,
            client,
            next: 0,
            last_sent: String::new(),
            apple_mail: self.config == Config::Am,
            capture: self.capture(),
            calls: Arc::clone(&self.calls),
        }
    }

    /// One request on a connection of its own.
    pub fn once(&self, method: &str, params: Value) -> Reply {
        let mut bridge = self.bridge();
        let reply = bridge.ask(method, params);
        bridge.close();
        reply
    }

    pub fn tools_call(&self, params: Value) -> Reply {
        self.once("tools/call", params)
    }

    /// The owner's interface, attached (OWN §5).
    pub fn owner(&self) -> Owner {
        assert!(self.control, "this service has no owner's endpoint");
        let mut owner = Owner::connect(&self.control(), self.capture());
        owner.greet(&self.control());
        assert_eq!(
            owner.next(),
            json!({"ok": "hello", "device": "rc-device", "wait_s": self.wait_s})
        );
        owner
    }

    /// This test releases the text of the committed instruction message, which names a work
    /// identifier; VS06 covers the rows of scenario-matrix.md §2 to §8, not this one.
    pub fn releases_instruction_text(&mut self) {
        self.holds_work_text = true;
    }

    /// Stops the service in order, and checks what every run must show.
    #[track_caller]
    pub fn stop(self, provider_calls: usize) -> Stopped {
        let mut stopped = self.finish();
        stopped.check(provider_calls);
        stopped
    }

    /// Stops the service in order and keeps everything it wrote, on every surface, with
    /// nothing checked: a scan then sees a leak that a check would have stopped at.
    pub fn finish(self) -> Stopped {
        match self.finish_or_signal() {
            Ok(stopped) => stopped,
            Err(signal) => panic!("the service was ended by signal {signal}"),
        }
    }

    /// As [`finish`](Self::finish), but a service that a signal ended is returned as that
    /// signal's number.
    pub fn finish_or_signal(mut self) -> Result<Stopped, i32> {
        let mut capture = self.capture.lock().expect("the capture").clone();
        capture_files(&mut capture, self.directory.path());
        let started = Instant::now();
        let ended = self.process.finish_or_signal()?;
        note(&format!(
            "service ended after {:?}: {ended:?}",
            started.elapsed()
        ));
        capture_files(&mut capture, self.directory.path());
        for line in &ended.stdout {
            capture.push(Surface::S3, line.as_bytes());
        }
        self.diagnostics.extend(ended.stderr);
        for line in &self.diagnostics {
            capture.push(Surface::S2, line.as_bytes());
        }
        let audit = std::fs::read(self.directory.path().join("a")).expect("the audit file");
        let audit = audit[self.audit_from..].to_vec();
        for line in audit.split_inclusive(|&b| b == b'\n') {
            capture.push(Surface::S1, line);
        }
        Ok(Stopped {
            capture,
            diagnostics: self.diagnostics,
            audit,
            records: Vec::new(),
            directory: self.directory,
            config: self.config,
            status: ended.status,
            stdout: ended.stdout,
            inputs: self.inputs,
            calls: self.calls.load(Ordering::SeqCst),
            holds_work_text: self.holds_work_text,
        })
    }
}

impl Stopped {
    pub fn status(&self) -> i32 {
        self.status
    }

    pub fn stdout(&self) -> &[String] {
        &self.stdout
    }

    /// VM01: the policy, store and bodies files are as they were.
    #[track_caller]
    pub fn inputs_unchanged(&self) {
        for (path, before) in &self.inputs {
            let after = std::fs::read(path).expect("a fixture");
            assert!(*before == after, "VM01: {path:?} changed");
        }
    }

    /// What every run must show: VA12 (the provider count), VL01 to VL03 (the audit file),
    /// VL07 (nothing on standard output), VM01 (the input files), VM03 (what is left in the
    /// directory) and, for the committed fixtures, VS06.
    #[track_caller]
    pub fn check(&mut self, provider_calls: usize) {
        assert_eq!(self.status, 0, "{:?}", self.diagnostics);
        assert_eq!(self.stdout, Vec::<String>::new(), "VL07");
        assert_eq!(
            self.diagnostics.last().map(String::as_str),
            Some(format!("sammy: stopped provider_calls={provider_calls}").as_str()),
            "VA12: {:?}",
            self.diagnostics
        );
        self.inputs_unchanged();
        assert_eq!(listing(self.directory.path()), ["a"], "VM03");
        self.records = audit::check(&self.audit, self.config.rules()).expect("VL01, VL03");
        let recorded = self.records.iter().filter(|r| r["event"] == "call").count();
        assert_eq!(recorded, self.calls, "VL02");
        if matches!(self.config, Config::Ref | Config::Am | Config::Ol) && !self.holds_work_text {
            for surface in SURFACES {
                for chunk in self.capture.chunks(surface) {
                    let chunk = String::from_utf8_lossy(chunk);
                    for text in expect::WORK_AND_ARCHIVE {
                        assert!(
                            !chunk.contains(text),
                            "VS06: `{text}` on {surface:?}: {chunk}"
                        );
                    }
                }
            }
        }
    }
}

/// One connection: a `sammy bridge` process.
pub struct Bridge {
    process: Process,
    pub client: Client,
    /// The last request line sent.
    pub last_sent: String,
    next: u64,
    apple_mail: bool,
    capture: Arc<Mutex<Capture>>,
    calls: Arc<AtomicUsize>,
}

impl Bridge {
    /// Sends a request and returns its identifier.
    pub fn send(&mut self, method: &str, params: Value) -> u64 {
        self.next += 1;
        let line = wire::request(self.next, self.client, method, params);
        self.send_line(&line);
        self.last_sent = line;
        self.next
    }

    /// Sends a line as it is.
    pub fn send_line(&mut self, line: &str) {
        // R13: on macOS nothing may make a service with Apple Mail selected call Mail.
        assert!(
            !(cfg!(target_os = "macos") && self.apple_mail && line.contains("tools/call")),
            "a tools/call to Apple Mail on macOS"
        );
        if wire::is_recorded_call(line) {
            self.calls.fetch_add(1, Ordering::SeqCst);
        }
        note(&format!("> {line}"));
        self.process.send(line);
    }

    /// Sends bytes that are not one request of the protocol. None of it may be a recorded
    /// call, so nothing is counted: `stop` then fails if one was.
    pub fn send_unsound(&mut self, line: &str) {
        assert!(!self.apple_mail, "not for Apple Mail");
        let shown: String = line.chars().take(200).collect();
        note(&format!("> ({} bytes) {shown}", line.len()));
        self.process.send(line);
    }

    /// Asks for the tool list and returns whatever was written before its reply.
    pub fn before_a_list(&mut self) -> Vec<Value> {
        let id = self.send("tools/list", json!({}));
        let mut before = Vec::new();
        loop {
            let line = self.process.reply();
            note(&format!("< {line}"));
            let value: Value = serde_json::from_str(&line).expect("a reply is JSON");
            if value["id"] == id {
                return before;
            }
            self.capture
                .lock()
                .expect("the capture")
                .push(Surface::S5, line.as_bytes());
            before.push(value);
        }
    }

    /// Sends the owner's greeting, key and all, to the client endpoint (VA09), and logs it
    /// without the key.
    pub fn send_greeting(&mut self, greeting: &str) {
        note("> hello 1 <key>");
        self.process.send(greeting);
    }

    /// The reply to the request `id`.
    pub fn receive(&mut self, id: u64) -> Reply {
        let started = Instant::now();
        note(&format!("waiting for the reply to {id}"));
        let line = self.process.reply();
        note(&format!("< after {:?}: {line}", started.elapsed()));
        let reply = Reply::new(id, line);
        let surface = if reply.is_error() {
            Surface::S5
        } else {
            Surface::S6
        };
        self.capture
            .lock()
            .expect("the capture")
            .push(surface, reply.line.as_bytes());
        reply
    }

    pub fn ask(&mut self, method: &str, params: Value) -> Reply {
        let id = self.send(method, params);
        self.receive(id)
    }

    pub fn call(&mut self, params: Value) -> Reply {
        self.ask("tools/call", params)
    }

    /// Ends the client's input and leaves the bridge running: it shuts down its writing half
    /// and goes on copying replies.
    pub fn end_input(&mut self) {
        note("> <end of input>");
        self.process.close_input();
    }

    /// Ends the client's side: the bridge must end with status 0, having written nothing
    /// more on either stream.
    #[track_caller]
    pub fn close(self) {
        clean(&self.finish());
    }

    /// Ends the client's side and keeps what the bridge still wrote, unchecked: on standard
    /// error as S4, and on standard output as a reply nobody asked for (S6, whose count of
    /// bodies is exact).
    pub fn finish(self) -> Ended {
        let ended = self.process.finish();
        let mut capture = self.capture.lock().expect("the capture");
        for (surface, lines) in [(Surface::S4, &ended.stderr), (Surface::S6, &ended.stdout)] {
            for line in lines {
                capture.push(surface, line.as_bytes());
            }
        }
        drop(capture);
        ended
    }
}

/// A bridge that ended as it should.
#[track_caller]
pub fn clean(ended: &Ended) {
    assert_eq!(
        (ended.status, &ended.stdout, &ended.stderr),
        (0, &Vec::new(), &Vec::new()),
        "the bridge did not end cleanly"
    );
}
