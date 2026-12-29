//! The two real programs on loopback: `sammy serve` with the synthetic store, and `sammy-http`
//! on port 0, with the owner attached over the control socket and a client that writes HTTP by
//! hand. Every wait is bounded; nothing sleeps as a way to synchronise.
//!
//! **The safety net's count is read for every `sammy-http` a test starts**, when it is stopped,
//! and must be zero.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

pub mod differences;

/// Only a guard against a hang.
pub const PATIENCE: Duration = Duration::from_secs(60);

pub const SAMMY_HTTP: &str = env!("CARGO_BIN_EXE_sammy-http");

/// Remote rules that grant what the example grants locally.
pub const LIKE_LOCAL: &str = r#"[
  {"id": "remote-search", "operation": "mail.search", "effect": "allow",
   "mailboxes": ["personal-inbox"]},
  {"id": "remote-read", "operation": "mail.read", "effect": "ask"},
  {"id": "remote-never-send", "operation": "mail.send", "effect": "deny"}
]"#;

/// The root of the repository.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("http is one level below the root")
        .to_owned()
}

pub fn fixture(name: &str) -> PathBuf {
    root().join("fixtures").join(name)
}

/// The product, built once per test binary: Cargo gives a test no binary of another package.
pub fn sammy() -> &'static Path {
    static SAMMY: OnceLock<PathBuf> = OnceLock::new();
    SAMMY.get_or_init(|| {
        let test = std::env::current_exe().expect("the test's own path");
        let target = test
            .ancestors()
            .find(|path| path.join("CACHEDIR.TAG").is_file())
            .expect("the test runs inside a target directory")
            .join("sammy-root");
        let status = Command::new(env!("CARGO"))
            .args(["build", "--locked", "--quiet", "--bin", "sammy"])
            .arg("--manifest-path")
            .arg(root().join("Cargo.toml"))
            .arg("--target-dir")
            .arg(&target)
            .status()
            .expect("cargo runs");
        assert!(status.success(), "cargo build of sammy failed");
        target.join("debug").join("sammy")
    })
}

/// A short, owner-only directory, removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "sh{}-{}",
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

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The lines of a stream, read on a thread.
pub struct Lines {
    receiver: Receiver<String>,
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

    pub fn line(&mut self) -> String {
        let line = self
            .receiver
            .recv_timeout(PATIENCE)
            .unwrap_or_else(|_| panic!("no line arrived; seen: {:#?}", self.seen));
        self.seen.push(line.clone());
        line
    }

    /// Takes what is left until the stream ends, and gives every line.
    pub fn drain(&mut self) -> Vec<String> {
        while let Ok(line) = self.receiver.recv_timeout(PATIENCE) {
            self.seen.push(line);
        }
        self.seen.clone()
    }
}

/// A running program, killed on drop.
pub struct Process {
    pub child: Child,
    stdin: Option<ChildStdin>,
    pub stdout: Lines,
    pub stderr: Lines,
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

    pub fn send(&mut self, line: &[u8]) {
        if let Some(stdin) = self.stdin.as_mut() {
            let _ = stdin
                .write_all(line)
                .and_then(|()| stdin.write_all(b"\n"))
                .and_then(|()| stdin.flush());
        }
    }

    /// Closes standard input and waits for the program to end by itself.
    pub fn finish(&mut self) -> i32 {
        drop(self.stdin.take());
        self.wait()
    }

    pub fn wait(&mut self) -> i32 {
        let started = Instant::now();
        loop {
            match self.child.try_wait().expect("the child can be asked") {
                Some(status) => return status.code().expect("not signalled"),
                None if started.elapsed() < PATIENCE => {
                    std::thread::sleep(Duration::from_millis(2));
                }
                None => panic!("the program did not end; stderr: {:#?}", self.stderr.seen),
            }
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A running `sammy serve` in a directory of its own, with the remote endpoint.
pub struct Service {
    pub directory: TempDir,
    pub endpoint: PathBuf,
    pub control: PathBuf,
    pub remote: PathBuf,
    pub audit: PathBuf,
    process: Option<Process>,
}

/// The example policy with these remote rules, or as it is.
pub fn policy(remote: Option<&str>) -> String {
    let example = std::fs::read_to_string(fixture("policy/example-owner-policy.json"))
        .expect("the example policy");
    match remote {
        Some(rules) => example.replacen(
            r#""rules": ["#,
            &format!(r#""remote": {{"rules": {rules}}}, "rules": ["#),
            1,
        ),
        None => example,
    }
}

impl Service {
    pub fn start(remote_rules: Option<&str>) -> Self {
        Self::start_with(remote_rules, &[])
    }

    pub fn start_with(remote_rules: Option<&str>, extra: &[&str]) -> Self {
        let directory = TempDir::new();
        let (endpoint, control, remote, audit, policy_file) = (
            directory.join("l"),
            directory.join("c"),
            directory.join("h"),
            directory.join("a"),
            directory.join("p"),
        );
        std::fs::write(&policy_file, policy(remote_rules)).expect("written");
        let mut arguments: Vec<OsString> = vec!["serve".into()];
        for (name, value) in [
            ("--endpoint", endpoint.clone()),
            ("--control", control.clone()),
            ("--http-endpoint", remote.clone()),
            ("--audit", audit.clone()),
            ("--policy", policy_file),
            ("--store", fixture("mail/store.json")),
            ("--bodies", fixture("mail/bodies.json")),
        ] {
            arguments.push(name.into());
            arguments.push(value.into());
        }
        for word in ["--device", "demo-device", "--exit-when-stdin-closes"] {
            arguments.push(word.into());
        }
        arguments.extend(extra.iter().map(OsString::from));
        let mut process = Process::start(sammy(), &arguments);
        assert_eq!(process.stderr.line(), "sammy: serving");
        Self {
            directory,
            endpoint,
            control,
            remote,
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

    /// A `sammy bridge`, as a local client starts one.
    pub fn bridge(&self) -> Process {
        Process::start(
            sammy(),
            &[
                "bridge".into(),
                "--endpoint".into(),
                self.endpoint.clone().into(),
            ],
        )
    }

    /// One line through a bridge of its own.
    pub fn local(&self, line: &[u8]) -> Value {
        let mut bridge = self.bridge();
        bridge.send(line);
        parse(&bridge.stdout.line())
    }

    /// What stdio answers to this line: `None` if nothing. A `tools/list`, which reaches no
    /// provider, is sent behind it to tell silence from slowness.
    pub fn stdio(&self, line: &[u8]) -> Option<Value> {
        let mut bridge = self.bridge();
        bridge.send(line);
        bridge.send(&request(r#""behind""#, "tools/list", &json!({})));
        let reply = parse(&bridge.stdout.line());
        (reply["id"] != "behind").then_some(reply)
    }

    /// Stops the service; gives how often it entered its provider, and its standard error.
    pub fn stop(mut self) -> (u64, Vec<String>) {
        let mut process = self.process.take().expect("running");
        assert_eq!(process.finish(), 0, "{:?}", process.stderr.seen);
        let stderr = process.stderr.drain();
        let calls = stderr
            .iter()
            .rev()
            .find_map(|line| line.strip_prefix("sammy: stopped provider_calls="))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no stopped line: {stderr:?}"));
        (calls, stderr)
    }

    /// Kills the service without a word.
    pub fn kill(&mut self) {
        self.process.take();
    }
}

/// The owner attached over the control socket.
pub struct Owner {
    stream: UnixStream,
    lines: Lines,
}

impl Owner {
    pub fn greet(service: &Service) -> Self {
        let mut key = service.control.clone().into_os_string();
        key.push(".key");
        let key = std::fs::read_to_string(key).expect("the key file");
        let stream = UnixStream::connect(&service.control).expect("a connection");
        let lines = Lines::new(stream.try_clone().expect("a second handle"));
        let mut owner = Self { stream, lines };
        owner.send(&format!("hello 1 {}", key.trim_end()));
        assert_eq!(owner.line()["ok"], "hello");
        owner
    }

    pub fn send(&mut self, line: &str) {
        self.stream
            .write_all(format!("{line}\n").as_bytes())
            .expect("written");
    }

    pub fn line(&mut self) -> Value {
        parse(&self.lines.line())
    }

    /// Sends a command and gives its answer, passing over `pending` and `closed` lines.
    pub fn tell(&mut self, command: &str) -> Value {
        self.send(command);
        loop {
            let line = self.line();
            // A reply names itself with `ok` or `error`; the other lines are notices.
            if line.get("ok").is_some() || line.get("error").is_some() {
                return line;
            }
        }
    }

    pub fn add(&mut self, name: &str) -> String {
        let added = self.tell(&format!("client add {name}"));
        added["token"].as_str().expect("a token").to_owned()
    }

    /// The next request that starts waiting.
    pub fn pending(&mut self) -> (String, Value) {
        let line = self.line();
        let shown = line["pending"].clone();
        let id = shown["id"].as_str().expect("a pending line").to_owned();
        (id, shown)
    }

    /// The next line, which must close `id`; gives why.
    pub fn closed(&mut self, id: &str) -> String {
        let line = self.line();
        assert_eq!(line["closed"]["id"], id, "{line}");
        line["closed"]["why"].as_str().expect("why").to_owned()
    }

    pub fn approve(&mut self, id: &str) {
        self.send(&format!("approve {id}"));
        assert_eq!(self.line()["ok"], "approve");
        assert_eq!(self.closed(id), "approved");
    }

    /// How many requests wait.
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

/// A running `sammy-http`.
pub struct Http {
    pub address: SocketAddr,
    process: Process,
    stopped: bool,
    pub net_allowed: bool,
}

/// What `sammy-http` counted, and all it wrote on standard error.
pub struct Counted {
    pub counts: BTreeMap<String, u64>,
    pub stderr: Vec<String>,
    pub stdout: Vec<String>,
}

impl Http {
    pub fn start(service: &Path) -> Self {
        Self::start_with(service, &[])
    }

    pub fn start_with(service: &Path, extra: &[&str]) -> Self {
        let mut arguments: Vec<OsString> = vec![
            "--listen".into(),
            "127.0.0.1:0".into(),
            "--service".into(),
            service.as_os_str().to_owned(),
        ];
        arguments.extend(extra.iter().map(OsString::from));
        Self::launch(&arguments)
    }

    pub fn launch(arguments: &[OsString]) -> Self {
        let mut process = Process::start(Path::new(SAMMY_HTTP), arguments);
        let line = process.stderr.line();
        let address = line
            .strip_prefix("sammy-http: listening on http://")
            .and_then(|rest| rest.strip_suffix("/mcp"))
            .and_then(|address| address.parse().ok())
            .unwrap_or_else(|| panic!("not the listening line: {line}"));
        Self {
            address,
            process,
            stopped: false,
            net_allowed: false,
        }
    }

    pub fn id(&self) -> u32 {
        self.process.child.id()
    }

    fn end(&mut self) -> Counted {
        self.stopped = true;
        let status = Command::new("kill")
            .args(["-TERM", &self.process.child.id().to_string()])
            .status()
            .expect("kill runs");
        assert!(status.success(), "sammy-http had already ended");
        assert_eq!(self.process.wait(), 0);
        let stderr = self.process.stderr.drain();
        let stdout = self.process.stdout.drain();
        let line = stderr
            .iter()
            .find_map(|line| line.strip_prefix("sammy-http: stopped "))
            .unwrap_or_else(|| panic!("no counts: {stderr:?}"));
        let counts: BTreeMap<String, u64> = line
            .split(' ')
            .map(|item| {
                let (kind, count) = item.split_once('=').expect("kind=count");
                (kind.to_owned(), count.parse().expect("a count"))
            })
            .collect();
        assert!(
            self.net_allowed || counts["net"] == 0,
            "the safety net answered: {line}"
        );
        Counted {
            counts,
            stderr,
            stdout,
        }
    }

    /// Stops the program as its owner would and gives its counts.
    pub fn stop(mut self) -> Counted {
        self.end()
    }

    /// Kills it without a word.
    pub fn kill(mut self) {
        self.stopped = true;
        let _ = self.process.child.kill();
    }
}

impl Drop for Http {
    fn drop(&mut self) {
        if !self.stopped && !std::thread::panicking() {
            self.end();
        }
    }
}

/// The service, the access point, the owner attached and one registered client. Fields drop in
/// this order: the access point first, so that its counts are read while all else runs.
pub struct World {
    pub http: Http,
    pub owner: Owner,
    pub token: String,
    pub service: Service,
}

impl World {
    pub fn start() -> Self {
        Self::with(Some(LIKE_LOCAL))
    }

    pub fn with(remote_rules: Option<&str>) -> Self {
        let service = Service::start(remote_rules);
        let mut owner = Owner::greet(&service);
        let token = owner.add("agent");
        let http = Http::start(&service.remote);
        Self {
            http,
            owner,
            token,
            service,
        }
    }

    /// A well-formed HTTP request carrying this body.
    pub fn post(&self, body: &[u8]) -> Request {
        Request::post(self.http.address, &self.token, body)
    }

    pub fn send(&self, body: &[u8]) -> Response {
        self.post(body).send()
    }

    pub fn call(&self, tool: &str, arguments: &Value) -> Response {
        self.send(&call(tool, arguments))
    }
}

pub fn parse(line: &str) -> Value {
    serde_json::from_str(line).unwrap_or_else(|_| panic!("not JSON: {line}"))
}

/// The metadata every request carries.
pub fn meta() -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": { "name": "sammy-test", "version": "0.1.0" },
    })
}

/// A request line with this id as written.
pub fn request(id: &str, method: &str, extra: &Value) -> Vec<u8> {
    let mut params = json!({ "_meta": meta() });
    if let (Some(params), Some(extra)) = (params.as_object_mut(), extra.as_object()) {
        params.extend(extra.clone());
    }
    format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#).into_bytes()
}

pub fn call(tool: &str, arguments: &Value) -> Vec<u8> {
    request(
        "1",
        "tools/call",
        &json!({ "name": tool, "arguments": arguments }),
    )
}

pub fn search_arguments() -> Value {
    json!({ "mailbox": "personal-inbox", "subject_contains": "receipt", "limit": 5 })
}

pub fn read_arguments() -> Value {
    json!({ "mailbox": "personal-inbox", "id": "p-receipt-06" })
}

pub fn search() -> Vec<u8> {
    call("mail.search", &search_arguments())
}

pub fn read() -> Vec<u8> {
    call("mail.read", &read_arguments())
}

/// An HTTP request written by hand: every header can be changed, repeated or left out.
#[derive(Clone)]
pub struct Request {
    pub address: SocketAddr,
    pub method: String,
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    /// As a client that keeps to the protocol writes it: the headers say what the body says.
    pub fn post(address: SocketAddr, token: &str, body: &[u8]) -> Self {
        let parsed: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        let method = parsed["method"].as_str().unwrap_or("tools/list").to_owned();
        let mut headers = vec![
            ("Host".to_owned(), address.to_string()),
            ("Authorization".to_owned(), format!("Bearer {token}")),
            ("Content-Type".to_owned(), "application/json".to_owned()),
            (
                "Accept".to_owned(),
                "application/json, text/event-stream".to_owned(),
            ),
            ("MCP-Protocol-Version".to_owned(), "2026-07-28".to_owned()),
            ("Mcp-Method".to_owned(), method),
        ];
        if let Some(name) = parsed["params"]["name"].as_str()
            && name
                .bytes()
                .all(|byte| byte == b' ' || byte.is_ascii_graphic())
        {
            headers.push(("Mcp-Name".to_owned(), name.to_owned()));
        }
        Self {
            address,
            method: "POST".to_owned(),
            target: "/mcp".to_owned(),
            headers,
            body: body.to_vec(),
        }
    }

    pub fn without(mut self, name: &str) -> Self {
        self.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        self
    }

    pub fn set(self, name: &str, value: &str) -> Self {
        self.without(name).add(name, value)
    }

    pub fn add(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    /// The request line and headers, with the body's length.
    pub fn head(&self) -> Vec<u8> {
        let mut head = format!("{} {} HTTP/1.1\r\n", self.method, self.target);
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        if !self
            .headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        {
            head.push_str(&format!("Content-Length: {}\r\n", self.body.len()));
        }
        head.push_str("\r\n");
        head.into_bytes()
    }

    /// Writes the request and leaves the connection open.
    pub fn start(&self) -> Connection {
        let mut connection = Connection::open(self.address);
        let mut bytes = self.head();
        bytes.extend_from_slice(&self.body);
        connection.write(&bytes);
        connection
    }

    pub fn send(&self) -> Response {
        self.start().response().expect("an answer")
    }
}

pub struct Connection(pub TcpStream);

impl Connection {
    pub fn open(address: SocketAddr) -> Self {
        let stream = TcpStream::connect(address).expect("a connection");
        // Set before the other end can have closed: macOS refuses it afterwards.
        stream.set_read_timeout(Some(PATIENCE)).expect("a guard");
        stream.set_write_timeout(Some(PATIENCE)).expect("a guard");
        Self(stream)
    }

    pub fn write(&mut self, bytes: &[u8]) {
        // The other end may answer and close before it has taken everything.
        let _ = self.0.write_all(bytes);
    }

    /// Everything until the connection ends; `None` if it ended without a byte.
    pub fn response(&mut self) -> Option<Response> {
        let mut all = Vec::new();
        let mut chunk = [0; 8192];
        loop {
            match self.0.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => all.extend_from_slice(&chunk[..read]),
                // A read with a time limit is not restarted after a signal, as under a tracer.
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                // Closed with something unread: what was sent before has arrived.
                Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => break,
                Err(error) => panic!("no answer and no end: {error}"),
            }
        }
        if all.is_empty() {
            return None;
        }
        let end = all
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("a head");
        let head = std::str::from_utf8(&all[..end]).expect("text");
        let mut lines = head.split("\r\n");
        let status = lines
            .next()
            .and_then(|line| line.split(' ').nth(1))
            .and_then(|status| status.parse().ok())
            .expect("a status");
        let headers = lines
            .map(|line| {
                let (name, value) = line.split_once(':').expect("a header");
                (name.to_ascii_lowercase(), value.trim().to_owned())
            })
            .collect();
        Some(Response {
            status,
            headers,
            body: all[end + 4..].to_vec(),
            raw: all,
        })
    }
}

#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub raw: Vec<u8>,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, value)| value.as_str())
    }

    /// The body as JSON; `None` if there is none.
    pub fn json(&self) -> Option<Value> {
        (!self.body.is_empty()).then(|| parse(std::str::from_utf8(&self.body).expect("text")))
    }

    /// The body of a `200`.
    pub fn reply(&self) -> Value {
        assert_eq!(self.status, 200, "{}", String::from_utf8_lossy(&self.raw));
        self.json().expect("a body")
    }
}
