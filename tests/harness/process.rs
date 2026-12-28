//! Processes of the compiled executable: a fresh temporary directory, a short socket name,
//! the readiness line with a bounded wait, and children that are killed on drop. Nothing
//! sleeps for a fixed time before it goes on.

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

/// Only a guard against a hang.
const PATIENCE: Duration = Duration::from_secs(60);

pub const SAMMY: &str = env!("CARGO_BIN_EXE_sammy");

pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

pub fn policy_path() -> PathBuf {
    fixture("policy/example-owner-policy.json")
}

pub fn store_path() -> PathBuf {
    fixture("mail/store.json")
}

/// A directory of its own under the system's temporary directory, removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "sm{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).expect("a temporary directory");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
                .expect("an owner-only directory");
        }
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// A short socket path inside the directory.
    pub fn socket(&self) -> PathBuf {
        self.0.join("s")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn lines(stream: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (sender, receiver) = channel();
    spawn(move || {
        let mut reader = BufReader::new(stream);
        loop {
            let mut line = Vec::new();
            match reader.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if sender.send(line).is_err() {
                        break;
                    }
                }
            }
        }
    });
    receiver
}

fn text(line: Vec<u8>) -> String {
    String::from_utf8(line)
        .expect("output is UTF-8")
        .trim_end_matches('\n')
        .to_owned()
}

/// A running `sammy` process with its three streams.
pub struct Process {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: Receiver<Vec<u8>>,
    stderr: Receiver<Vec<u8>>,
}

/// What a process left once it ended: lines not yet read.
#[derive(Debug)]
pub struct Ended {
    pub status: i32,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
}

impl Process {
    pub fn start<I, S>(arguments: I, environment: &[(&str, &str)]) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = Command::new(SAMMY);
        command.args(arguments).envs(environment.iter().copied());
        Self::spawn(command)
    }

    /// The program behind a POSIX shell that ignores `SIGXFSZ` and limits the size of any file
    /// it writes to `units` of the shell's unit, then **replaces itself** with the program: the
    /// process held is `sammy`, with its streams, its status and kill-on-drop. Started in
    /// `directory`.
    #[cfg(unix)]
    pub fn start_limited<I, S>(units: u64, directory: &Path, arguments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = Command::new("/bin/sh");
        command
            .arg("-c")
            .arg(format!(
                "trap \"\" XFSZ; ulimit -f {units}; exec \"$0\" \"$@\""
            ))
            .arg(SAMMY)
            .args(arguments)
            .current_dir(directory);
        Self::spawn(command)
    }

    fn spawn(mut command: Command) -> Self {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().expect("the executable starts");
        let stdout = lines(child.stdout.take().expect("a pipe"));
        let stderr = lines(child.stderr.take().expect("a pipe"));
        let stdin = child.stdin.take();
        Self {
            child,
            stdin,
            stdout,
            stderr,
        }
    }

    /// Writes bytes and flushes. A closed pipe is not an error here: the caller sees it in
    /// what comes back.
    pub fn write(&mut self, bytes: &[u8]) {
        if let Some(stdin) = self.stdin.as_mut() {
            let _ = stdin.write_all(bytes).and_then(|()| stdin.flush());
        }
    }

    pub fn send(&mut self, line: &str) {
        self.write(format!("{line}\n").as_bytes());
    }

    pub fn close_input(&mut self) {
        drop(self.stdin.take());
    }

    pub fn reply(&self) -> String {
        text(
            self.stdout
                .recv_timeout(PATIENCE)
                .expect("a reply line arrives"),
        )
    }

    pub fn diagnostic(&self) -> String {
        text(
            self.stderr
                .recv_timeout(PATIENCE)
                .expect("a diagnostic line arrives"),
        )
    }

    /// Waits for the process to end and collects what it left.
    pub fn wait(mut self) -> Ended {
        let status = self.ended_status();
        let status = status.code().expect("the process was not signalled");
        self.ended(status)
    }

    /// Closes standard input, waits, and says whether a signal ended the process instead of its
    /// own exit.
    #[cfg(unix)]
    pub fn finish_or_signal(mut self) -> Result<Ended, i32> {
        use std::os::unix::process::ExitStatusExt;
        self.close_input();
        let status = self.ended_status();
        match status.code() {
            Some(code) => Ok(self.ended(code)),
            None => Err(status.signal().expect("a signal ended it")),
        }
    }

    fn ended_status(&mut self) -> std::process::ExitStatus {
        let started = Instant::now();
        loop {
            match self.child.try_wait().expect("the child can be asked") {
                Some(status) => return status,
                None if started.elapsed() < PATIENCE => sleep(Duration::from_millis(5)),
                None => panic!("the process did not end"),
            }
        }
    }

    fn ended(&self, status: i32) -> Ended {
        let rest = |receiver: &Receiver<Vec<u8>>| {
            std::iter::from_fn(|| receiver.recv_timeout(PATIENCE).ok())
                .map(text)
                .collect()
        };
        Ended {
            status,
            stdout: rest(&self.stdout),
            stderr: rest(&self.stderr),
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
        // Only reached with a live process when a check failed part way.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// An audit file in the test's temporary directory that holds `endpoint`, which the endpoint's
/// own directory may not yet be.
pub fn audit_beside(endpoint: &Path) -> PathBuf {
    let start = format!("sm{}-", std::process::id());
    endpoint
        .ancestors()
        .find(|path| {
            path.file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|name| name.starts_with(&start))
        })
        .expect("the endpoint is in a temporary directory of the test")
        .join("audit")
}

/// The arguments of `serve` on `endpoint`.
pub fn serve_arguments(endpoint: &Path, policy: &Path, store: &Path) -> Vec<std::ffi::OsString> {
    let mut arguments: Vec<std::ffi::OsString> = vec!["serve".into(), "--endpoint".into()];
    arguments.push(endpoint.into());
    arguments.push("--policy".into());
    arguments.push(policy.into());
    arguments.push("--store".into());
    arguments.push(store.into());
    arguments.push("--audit".into());
    arguments.push(audit_beside(endpoint).into());
    for word in ["--device", "demo-device", "--exit-when-stdin-closes"] {
        arguments.push(word.into());
    }
    arguments
}

/// A service that has said it is serving on `endpoint`.
pub fn spawn_serve(endpoint: &Path, environment: &[(&str, &str)]) -> Process {
    let service = Process::start(
        serve_arguments(endpoint, &policy_path(), &store_path()),
        environment,
    );
    assert_eq!(
        service.diagnostic(),
        "sammy: serving",
        "the service did not say it is serving"
    );
    service
}

pub fn spawn_bridge(endpoint: &Path, environment: &[(&str, &str)]) -> Process {
    Process::start(
        [
            OsStr::new("bridge"),
            OsStr::new("--endpoint"),
            endpoint.as_os_str(),
        ],
        environment,
    )
}

/// Sends the lines through a new bridge, one reply each, and ends it cleanly.
pub fn through_bridge(endpoint: &Path, requests: &[&str]) -> Vec<String> {
    let mut bridge = spawn_bridge(endpoint, &[]);
    let replies = requests
        .iter()
        .map(|request| {
            bridge.send(request);
            bridge.reply()
        })
        .collect();
    let ended = bridge.finish();
    assert_eq!(
        (ended.status, ended.stdout, ended.stderr),
        (0, Vec::new(), Vec::new())
    );
    replies
}
