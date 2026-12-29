use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::build::{programs, root};

/// Only a guard against a hang.
pub const PATIENCE: Duration = Duration::from_secs(60);

/// The default search's arguments.
pub fn search_arguments() -> Value {
    json!({ "mailbox": "personal-inbox", "subject_contains": "receipt", "limit": 5 })
}

/// The default read's arguments.
pub fn read_arguments() -> Value {
    json!({ "mailbox": "personal-inbox", "id": "p-receipt-06" })
}

/// A local request line.
pub fn request_line(method: &str, extra: &Value) -> String {
    let mut params = json!({ "_meta": {
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": { "name": "sammy-test", "version": "0.1.0" },
    } });
    if let (Some(params), Some(extra)) = (params.as_object_mut(), extra.as_object()) {
        params.extend(extra.clone());
    }
    json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string()
}

pub fn parse(line: &str) -> Value {
    serde_json::from_str(line).unwrap_or_else(|_| panic!("not JSON: {line}"))
}

pub fn root_fixture(name: &str) -> PathBuf {
    root().join("fixtures").join(name)
}

pub fn own_fixture(name: &str) -> PathBuf {
    root().join("experiments/remote/fixtures").join(name)
}

pub fn example_policy() -> PathBuf {
    root_fixture("policy/example-owner-policy.json")
}

// ---------------------------------------------------------------------------------------------
// Directories and processes
// ---------------------------------------------------------------------------------------------

/// A short, owner-only directory, removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "sr{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).expect("a temporary directory");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
            .expect("owner only");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Default for TempDir {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The lines of a stream, read on a thread.
pub struct Lines {
    receiver: Receiver<String>,
    /// Every line taken so far.
    pub seen: Vec<String>,
}

impl Lines {
    fn new(stream: impl Read + Send + 'static) -> Self {
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            receiver,
            seen: Vec::new(),
        }
    }

    /// The next line.
    pub fn line(&mut self) -> String {
        let line = self.receiver.recv_timeout(PATIENCE).unwrap_or_else(|_| {
            let last = self.seen.len().saturating_sub(40);
            panic!("no line arrived; last seen: {:#?}", &self.seen[last..])
        });
        self.seen.push(line.clone());
        line
    }

    /// The next line that `wanted` accepts.
    pub fn until(&mut self, wanted: impl Fn(&str) -> bool) -> String {
        loop {
            let line = self.line();
            if wanted(&line) {
                return line;
            }
        }
    }

    /// Takes what is left until the stream ends, and gives every line.
    pub fn drain(&mut self) -> Vec<String> {
        while let Ok(line) = self.receiver.recv_timeout(PATIENCE) {
            self.seen.push(line);
        }
        self.seen.clone()
    }
}

/// A running program.
pub struct Process {
    child: Child,
    stdin: Option<ChildStdin>,
    pub stdout: Lines,
    pub stderr: Lines,
}

/// What a program left.
#[derive(Debug)]
pub struct Ended {
    pub status: i32,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
}

impl Process {
    pub fn start(program: &Path, arguments: &[OsString]) -> Self {
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let stdout = Lines::new(child.stdout.take().expect("a pipe"));
        let stderr = Lines::new(child.stderr.take().expect("a pipe"));
        let stdin = child.stdin.take();
        Self {
            child,
            stdin,
            stdout,
            stderr,
        }
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn send(&mut self, line: &str) {
        if let Some(stdin) = self.stdin.as_mut() {
            let _ = stdin
                .write_all(format!("{line}\n").as_bytes())
                .and_then(|()| stdin.flush());
        }
    }

    pub fn close_input(&mut self) {
        drop(self.stdin.take());
    }

    /// Waits for the program to end by itself.
    pub fn wait(mut self) -> Ended {
        let started = Instant::now();
        let status = loop {
            match self.child.try_wait().expect("the child can be asked") {
                Some(status) => break status,
                None if started.elapsed() < PATIENCE => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                None => panic!("the program did not end; stderr: {:#?}", self.stderr.seen),
            }
        };
        Ended {
            status: status.code().expect("not signalled"),
            stdout: self.stdout.drain(),
            stderr: self.stderr.drain(),
        }
    }

    /// Closes standard input, then waits.
    pub fn finish(mut self) -> Ended {
        self.close_input();
        self.wait()
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

// ---------------------------------------------------------------------------------------------
// The device's service and its two local parties
// ---------------------------------------------------------------------------------------------

/// What a service is started with.
pub struct ServiceSetup {
    pub device: &'static str,
    pub policy: PathBuf,
    pub store: PathBuf,
    pub bodies: PathBuf,
    pub extra: Vec<&'static str>,
}

impl Default for ServiceSetup {
    fn default() -> Self {
        Self {
            device: "demo-device",
            policy: example_policy(),
            store: root_fixture("mail/store.json"),
            bodies: root_fixture("mail/bodies.json"),
            extra: Vec::new(),
        }
    }
}

/// A running `sammy serve` in a directory of its own.
pub struct Sammy {
    pub directory: TempDir,
    pub endpoint: PathBuf,
    pub control: PathBuf,
    pub audit: PathBuf,
    process: Option<Process>,
}

impl Sammy {
    pub fn start(setup: &ServiceSetup) -> Self {
        let directory = TempDir::new();
        let (endpoint, control, audit) = (
            directory.join("r"),
            directory.join("rc"),
            directory.join("au"),
        );
        let mut arguments: Vec<OsString> = vec!["serve".into()];
        for (name, value) in [
            ("--endpoint", &endpoint),
            ("--control", &control),
            ("--audit", &audit),
            ("--policy", &setup.policy),
            ("--store", &setup.store),
            ("--bodies", &setup.bodies),
        ] {
            arguments.push(name.into());
            arguments.push(value.into());
        }
        for word in ["--device", setup.device, "--exit-when-stdin-closes"] {
            arguments.push(word.into());
        }
        arguments.extend(setup.extra.iter().map(OsString::from));
        let mut process = Process::start(&programs().sammy, &arguments);
        assert_eq!(process.stderr.line(), "sammy: serving");
        Self {
            directory,
            endpoint,
            control,
            audit,
            process: Some(process),
        }
    }

    pub fn records(&self) -> Vec<Value> {
        std::fs::read_to_string(&self.audit)
            .expect("the audit file")
            .lines()
            .map(parse)
            .collect()
    }

    pub fn events(&self, event: &str) -> usize {
        self.records()
            .iter()
            .filter(|record| record["event"] == event)
            .count()
    }

    /// Sends one line through a new `sammy bridge`, as a local client does.
    pub fn local(&self, line: &str) -> Value {
        let mut bridge = self.bridge();
        bridge.send(line);
        let reply = parse(&bridge.stdout.line());
        assert_eq!(bridge.finish().status, 0);
        reply
    }

    /// A bridge of a local client, for a request that waits.
    pub fn bridge(&self) -> Process {
        Process::start(
            &programs().sammy,
            &[
                "bridge".into(),
                "--endpoint".into(),
                self.endpoint.clone().into(),
            ],
        )
    }

    /// Stops the service and gives the number of provider calls it made.
    pub fn stop(self) -> u64 {
        self.stop_with_diagnostics().0
    }

    /// Stops the service; gives the provider calls and every line of its standard error.
    pub fn stop_with_diagnostics(mut self) -> (u64, Vec<String>) {
        let ended = self.process.take().expect("running").finish();
        assert_eq!(ended.status, 0, "{:?}", ended.stderr);
        // Not always the last line: a call that has just ended can print its own after it.
        let count = ended
            .stderr
            .iter()
            .rev()
            .find_map(|line| line.strip_prefix("sammy: stopped provider_calls="))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no stopped line: {:?}", ended.stderr));
        (count, ended.stderr)
    }
}

/// The owner's side over the owner's endpoint, with the key file.
pub struct Owner {
    stream: UnixStream,
    lines: Lines,
}

impl Owner {
    pub fn greet(sammy: &Sammy) -> Self {
        let mut key = sammy.control.clone().into_os_string();
        key.push(".key");
        let key = std::fs::read_to_string(key).expect("the key file");
        let stream = UnixStream::connect(&sammy.control).expect("a connection");
        let lines = Lines::new(stream.try_clone().expect("a second handle"));
        let mut owner = Self { stream, lines };
        owner.send(&format!("hello 1 {}", key.trim_end()));
        assert_eq!(owner.line()["ok"], "hello");
        owner
    }

    fn send(&mut self, line: &str) {
        self.stream
            .write_all(format!("{line}\n").as_bytes())
            .expect("written");
    }

    pub fn line(&mut self) -> Value {
        parse(&self.lines.line())
    }

    /// The next request that starts waiting: its identifier and what is shown of it.
    pub fn pending(&mut self) -> (String, Value) {
        let line = self.line();
        let shown = line["pending"].clone();
        let id = shown["id"].as_str().expect("a pending line").to_owned();
        (id, shown)
    }

    pub fn tell(&mut self, command: &str) -> Value {
        self.send(command);
        self.line()
    }

    /// Approves, and reads the closing line.
    pub fn approve(&mut self, id: &str) {
        assert_eq!(self.tell(&format!("approve {id}"))["ok"], "approve");
        assert_eq!(self.line()["closed"]["why"], "approved");
    }

    pub fn deny(&mut self, id: &str) {
        assert_eq!(self.tell(&format!("deny {id}"))["ok"], "deny");
        assert_eq!(self.line()["closed"]["why"], "denied_by_owner");
    }

    /// Denies `id`, whose caller may already have gone. The service looks for a departed caller
    /// from time to time (spec 011), so it may close the request as `caller_gone` before the
    /// denial arrives, and the denial is then answered `not_pending`. Both orders are right;
    /// which one happens is a matter of timing (the second was first seen on macOS x86_64, CI
    /// run 52431410393).
    pub fn deny_or_gone(&mut self, id: &str) {
        let first = self.tell(&format!("deny {id}"));
        if first["ok"] == "deny" {
            assert_eq!(self.line()["closed"]["why"], "denied_by_owner");
            return;
        }
        assert_eq!(first["closed"]["id"], id, "{first}");
        assert_eq!(first["closed"]["why"], "caller_gone", "{first}");
        let answer = self.line();
        assert_eq!(answer["error"], "not_pending", "{answer}");
    }

    /// The service closes `id` because its caller has gone (spec 011): it is no longer listed,
    /// and `command` for it (`approve` or `deny`) is answered `not_pending`.
    pub fn caller_gone(&mut self, id: &str, command: &str) {
        let closed = self.line();
        assert_eq!(closed["closed"]["id"], id, "{closed}");
        assert_eq!(closed["closed"]["why"], "caller_gone", "{closed}");
        assert_eq!(self.waiting(), 0);
        let answer = self.tell(&format!("{command} {id}"));
        assert_eq!(answer["error"], "not_pending", "{answer}");
    }

    /// Whether a request is still waiting.
    pub fn waiting(&mut self) -> u64 {
        self.send("list");
        loop {
            let line = self.line();
            if line["ok"] == "list" {
                return line["count"].as_u64().expect("a count");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The gateway and the connector
// ---------------------------------------------------------------------------------------------

/// A running gateway.
pub struct Gateway {
    pub directory: TempDir,
    pub http: String,
    pub link: String,
    pub fingerprint: String,
    pub process: Process,
    /// Operator lines read and not yet asked for.
    held: Vec<Value>,
}

/// What a pairing gave.
#[derive(Clone)]
pub struct Paired {
    pub pairing: String,
    pub device: String,
    pub credential: String,
}

impl Gateway {
    pub fn start(deadline: Option<u64>) -> Self {
        Self::start_in(TempDir::new(), "127.0.0.1:0", "127.0.0.1:0", deadline)
    }

    pub fn start_in(directory: TempDir, http: &str, link: &str, deadline: Option<u64>) -> Self {
        let mut arguments: Vec<OsString> = vec![
            "--state".into(),
            directory.join("gw").into(),
            "--http".into(),
            http.into(),
            "--link".into(),
            link.into(),
        ];
        if let Some(seconds) = deadline {
            arguments.push("--deadline".into());
            arguments.push(seconds.to_string().into());
        }
        let mut process = Process::start(&programs().gateway, &arguments);
        assert_eq!(process.stderr.line(), "sammy-remote-gateway: serving");
        let ready = parse(&process.stdout.line());
        let member = |name: &str| ready["ready"][name].as_str().expect(name).to_owned();
        Self {
            directory,
            http: member("http"),
            link: member("link"),
            fingerprint: member("fingerprint"),
            process,
            held: Vec::new(),
        }
    }

    /// The next operator line with the member `key`.
    pub fn told(&mut self, key: &str) -> Value {
        if let Some(at) = self.held.iter().position(|v| v.get(key).is_some()) {
            return self.held.remove(at);
        }
        loop {
            let value = parse(&self.process.stdout.line());
            if value.get(key).is_some() {
                return value;
            }
            self.held.push(value);
        }
    }

    /// The next diagnostic that ends with `text`.
    pub fn saw(&mut self, text: &str) {
        let wanted = format!("sammy-remote-gateway: {text}");
        self.process.stderr.until(|line| line == wanted);
    }

    pub fn offer(&mut self) -> Value {
        self.process.send("offer");
        self.told("offer")
    }

    pub fn list(&mut self) -> Value {
        self.process.send("list");
        self.told("pairings")["pairings"].clone()
    }

    pub fn allow(&mut self, pairing: &str, names: &str) {
        self.process.send(&format!("allow {pairing} {names}"));
        assert_eq!(self.told("ok")["ok"], "allow");
    }

    pub fn retire(&mut self, pairing: &str) {
        self.process.send(&format!("retire {pairing}"));
        assert_eq!(self.told("ok")["ok"], "retire");
    }

    pub fn paired(&mut self) -> Paired {
        let line = self.told("paired");
        let member = |name: &str| line["paired"][name].as_str().expect(name).to_owned();
        Paired {
            pairing: member("pairing"),
            device: member("device"),
            credential: member("credential"),
        }
    }

    /// Waits for the link of `pairing` to be `up` or `down`.
    pub fn link_is(&mut self, pairing: &str, state: &str) {
        loop {
            let line = self.told("link");
            if line["link"]["pairing"] == pairing && line["link"]["state"] == state {
                return;
            }
        }
    }

    /// Stops it: its state directory and what it left.
    pub fn stop(self) -> (TempDir, Ended) {
        (self.directory, self.process.finish())
    }
}

/// Where a connector keeps its pairing and what service it serves.
pub struct Connector {
    pub directory: TempDir,
}

impl Connector {
    pub fn new() -> Self {
        Self {
            directory: TempDir::new(),
        }
    }

    pub fn state(&self) -> PathBuf {
        self.directory.join("dev")
    }

    /// Starts `pair` with the offer written to a file.
    pub fn start_pair(&self, offer: &Value, sammy: &Sammy, device: &str) -> Process {
        let path = self.directory.join("offer.json");
        std::fs::write(&path, offer.to_string()).expect("the offer file");
        self.start_pair_from(&path, sammy, device)
    }

    pub fn start_pair_from(&self, offer: &Path, sammy: &Sammy, device: &str) -> Process {
        Process::start(
            &programs().device,
            &[
                "pair".into(),
                "--state".into(),
                self.state().into(),
                "--offer".into(),
                offer.into(),
                "--sammy".into(),
                programs().sammy.clone().into(),
                "--endpoint".into(),
                sammy.endpoint.clone().into(),
                "--device".into(),
                device.into(),
            ],
        )
    }

    /// Pairs with the typed confirmation.
    pub fn pair(&self, gateway: &mut Gateway, sammy: &Sammy, device: &str) -> Paired {
        let offer = gateway.offer();
        let mut process = self.start_pair(&offer, sammy, device);
        process.send(&confirmation(&offer));
        let ended = process.finish();
        assert_eq!(ended.status, 0, "{ended:?}");
        gateway.paired()
    }

    /// Starts `run` and waits until the gateway reports the link.
    pub fn run(&self, gateway: &mut Gateway, sammy: &Sammy, pairing: &str) -> Process {
        let process = self.start_run(&sammy.endpoint);
        gateway.link_is(pairing, "up");
        process
    }

    pub fn start_run(&self, endpoint: &Path) -> Process {
        Process::start(
            &programs().device,
            &[
                "run".into(),
                "--state".into(),
                self.state().into(),
                "--sammy".into(),
                programs().sammy.clone().into(),
                "--endpoint".into(),
                endpoint.into(),
            ],
        )
    }

    pub fn unpair(&self) -> Ended {
        Process::start(
            &programs().device,
            &["unpair".into(), "--state".into(), self.state().into()],
        )
        .finish()
    }
}

impl Default for Connector {
    fn default() -> Self {
        Self::new()
    }
}

/// The line the owner types for an offer.
pub fn confirmation(offer: &Value) -> String {
    let fingerprint = offer["offer"]["fingerprint"]
        .as_str()
        .expect("a fingerprint");
    format!("pair {}", &fingerprint[fingerprint.len() - 8..])
}

/// The next diagnostic of the connector that ends with `text`.
pub fn device_saw(process: &mut Process, text: &str) {
    let wanted = format!("sammy-remote-device: {text}");
    process.stderr.until(|line| line == wanted);
}

/// The counts of the connector's last line.
pub fn device_stopped(ended: &Ended) -> (u64, u64) {
    let line = ended.stderr.last().expect("a last line");
    let counts = line
        .strip_prefix("sammy-remote-device: stopped requests=")
        .unwrap_or_else(|| panic!("not the stopped line: {line}"));
    let (requests, bridges) = counts.split_once(" bridges=").expect("two counts");
    (
        requests.parse().expect("requests"),
        bridges.parse().expect("bridges"),
    )
}

/// One service, gateway and paired, linked connector.
pub struct World {
    pub sammy: Sammy,
    pub gateway: Gateway,
    pub connector: Connector,
    pub device: Process,
    pub paired: Paired,
}

impl World {
    pub fn start(setup: &ServiceSetup, deadline: Option<u64>) -> Self {
        let sammy = Sammy::start(setup);
        let mut gateway = Gateway::start(deadline);
        let connector = Connector::new();
        let paired = connector.pair(&mut gateway, &sammy, setup.device);
        let device = connector.run(&mut gateway, &sammy, &paired.pairing);
        Self {
            sammy,
            gateway,
            connector,
            device,
            paired,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The closed sets of standard error (contracts/programs.md)
// ---------------------------------------------------------------------------------------------

const GATEWAY_LINES: [&str; 17] = [
    "serving",
    "link up",
    "link down",
    "link refused",
    "request outcome=forwarded",
    "request outcome=narrowed",
    "request outcome=unauthenticated",
    "request outcome=unavailable",
    "request outcome=deadline",
    "request outcome=refused",
    "request outcome=cancelled",
    "paired",
    "retired",
    "unsupported on this platform",
    "state not restricted",
    "state cannot be used",
    "cannot bind",
];

const DEVICE_LINES: [&str; 21] = [
    "link up",
    "link down",
    "link refused",
    "request outcome=answered",
    "request outcome=wrong_connection",
    "request outcome=wrong_device",
    "request outcome=replayed",
    "request outcome=busy",
    "request outcome=retired",
    "request outcome=expired",
    "request outcome=cancelled",
    "request outcome=dropped",
    "request outcome=service_unavailable",
    "request outcome=service_failure",
    "request outcome=unsupported",
    "pairing retired",
    "unsupported on this platform",
    "state not restricted",
    "state cannot be used",
    "service not reachable",
    "offer cannot be used",
];

fn counted(rest: &str, names: &[&str]) -> bool {
    let words: Vec<&str> = rest.split(' ').collect();
    words.len() == names.len()
        && words.iter().zip(names).all(|(word, name)| {
            word.strip_prefix(name)
                .and_then(|n| n.strip_prefix('='))
                .is_some_and(|n| n.parse::<u64>().is_ok())
        })
}

/// Fails on any line of the gateway's standard error that is not one of the fixed lines.
pub fn assert_gateway_lines(lines: &[String]) {
    for line in lines {
        let rest = line
            .strip_prefix("sammy-remote-gateway: ")
            .unwrap_or_else(|| panic!("not the gateway's line: {line:?}"));
        let fixed = GATEWAY_LINES.contains(&rest)
            || rest
                .strip_prefix("stopped ")
                .is_some_and(|c| counted(c, &["requests", "connections", "frames"]));
        assert!(fixed, "not a fixed line: {line:?}");
    }
}

/// Fails on any line of the connector's standard error that is not one of the fixed lines.
pub fn assert_device_lines(lines: &[String]) {
    for line in lines {
        let rest = line
            .strip_prefix("sammy-remote-device: ")
            .unwrap_or_else(|| panic!("not the connector's line: {line:?}"));
        let fixed = DEVICE_LINES.contains(&rest)
            || rest
                .strip_prefix("stopped ")
                .is_some_and(|c| counted(c, &["requests", "bridges"]));
        assert!(fixed, "not a fixed line: {line:?}");
    }
}

/// The stopped line of the gateway: requests, connections and frames.
pub fn gateway_stopped(ended: &Ended) -> (u64, u64, u64) {
    let line = ended.stderr.last().expect("a last line");
    let rest = line
        .strip_prefix("sammy-remote-gateway: stopped ")
        .unwrap_or_else(|| panic!("not the stopped line: {line}"));
    let mut counts = rest
        .split(' ')
        .map(|word| word.split_once('=').expect("a count").1)
        .map(|n| n.parse().expect("a number"));
    let mut next = || counts.next().expect("three counts");
    (next(), next(), next())
}
