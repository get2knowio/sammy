//! The independent client against the compiled Sammy executable (spec 005,
//! contracts/scenario-matrix.md §4). The probe never starts the service; this harness does,
//! as the owner would.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the probe lies three levels below the root")
        .to_path_buf()
}

/// Builds the root package's executable with the same `cargo`, into a directory of its own.
fn sammy() -> PathBuf {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sammy-root");
    let status = Command::new(env!("CARGO"))
        .args(["build", "--locked", "--bin", "sammy", "--manifest-path"])
        .arg(repository().join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target)
        .status()
        .expect("cargo runs");
    assert!(status.success(), "the root executable did not build");
    target
        .join("debug")
        .join(format!("sammy{}", std::env::consts::EXE_SUFFIX))
}

/// H8: without a served path, both commands say so and do nothing.
#[cfg(not(unix))]
#[test]
fn the_served_path_is_reported_unsupported() {
    let sammy = sammy();
    for arguments in [
        &[
            "serve",
            "--audit",
            "a",
            "--endpoint",
            "e",
            "--policy",
            "p",
            "--store",
            "s",
            "--device",
            "d",
        ][..],
        &["bridge", "--endpoint", "e"],
    ] {
        let output = Command::new(&sammy)
            .args(arguments)
            .output()
            .expect("the executable runs");
        assert_eq!(output.status.code(), Some(69));
        assert!(output.stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "sammy: unsupported on this platform\n"
        );
    }
}

#[cfg(unix)]
mod unix {
    use std::io::{BufRead, BufReader, Read};
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc::{Receiver, channel};
    use std::thread::{sleep, spawn};
    use std::time::{Duration, Instant};

    use sammy_mcp_probe::{MARKER, capture_sammy_local};
    use serde_json::Value;

    use super::{repository, sammy};

    /// Only a guard against a hang.
    const PATIENCE: Duration = Duration::from_secs(60);

    const FIXTURES: [&str; 4] = [
        "fixtures/mail/store.json",
        "fixtures/mail/cases.json",
        "fixtures/policy/example-owner-policy.json",
        "fixtures/mail/bodies.json",
    ];

    /// A directory only the owner can enter, removed on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("smp{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir(&path).expect("a temporary directory");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
                .expect("an owner-only directory");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A child that is killed if the test fails part way.
    struct Service {
        child: Child,
        stderr: Receiver<String>,
        stdout: Receiver<Vec<u8>>,
    }

    impl Drop for Service {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    impl Service {
        /// Starts `sammy serve` and waits for the line that says it is serving.
        fn start(program: &Path, endpoint: &Path) -> Self {
            let root = repository();
            let mut child = Command::new(program)
                .args(["serve", "--endpoint"])
                .arg(endpoint)
                .arg("--policy")
                .arg(root.join(FIXTURES[2]))
                .arg("--store")
                .arg(root.join(FIXTURES[0]))
                .arg("--bodies")
                .arg(root.join(FIXTURES[3]))
                .arg("--audit")
                .arg(endpoint.with_file_name("audit"))
                .args(["--device", "demo-device", "--exit-when-stdin-closes"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("the service starts");
            let errors = child.stderr.take().expect("a pipe");
            let (sender, stderr) = channel();
            spawn(move || {
                for line in BufReader::new(errors).lines() {
                    let Ok(line) = line else { break };
                    if sender.send(line).is_err() {
                        break;
                    }
                }
            });
            let mut output = child.stdout.take().expect("a pipe");
            let (sender, stdout) = channel();
            spawn(move || {
                let mut bytes = Vec::new();
                let _ = output.read_to_end(&mut bytes);
                let _ = sender.send(bytes);
            });
            let service = Self {
                child,
                stderr,
                stdout,
            };
            assert_eq!(
                service.stderr.recv_timeout(PATIENCE).as_deref(),
                Ok("sammy: serving"),
                "the service did not say it is serving"
            );
            service
        }

        /// Closes the service's standard input and returns its status, its standard output
        /// and the rest of its standard error.
        fn stop(mut self) -> (Option<i32>, Vec<u8>, Vec<String>) {
            drop(self.child.stdin.take());
            let started = Instant::now();
            let status = loop {
                match self.child.try_wait().expect("the child can be asked") {
                    Some(status) => break status,
                    None if started.elapsed() < PATIENCE => sleep(Duration::from_millis(5)),
                    None => panic!("the service did not end"),
                }
            };
            let stdout = self
                .stdout
                .recv_timeout(PATIENCE)
                .expect("standard output ends");
            let stderr = std::iter::from_fn(|| self.stderr.recv_timeout(PATIENCE).ok()).collect();
            (status.code(), stdout, stderr)
        }
    }

    /// The root package's version, from its manifest.
    fn root_version() -> String {
        std::fs::read_to_string(repository().join("Cargo.toml"))
            .expect("the root manifest")
            .lines()
            .skip_while(|line| line.trim() != "[workspace.package]")
            .find_map(|line| line.strip_prefix("version = \""))
            .and_then(|rest| rest.split('"').next())
            .expect("a package version")
            .to_owned()
    }

    fn fixtures() -> Vec<Vec<u8>> {
        FIXTURES
            .iter()
            .map(|name| std::fs::read(repository().join(name)).expect("a fixture"))
            .collect()
    }

    fn json(name: &str) -> Value {
        let text = std::fs::read_to_string(repository().join(name)).expect("a fixture");
        serde_json::from_str(&text).expect("a fixture is JSON")
    }

    fn five() -> Vec<String> {
        json(FIXTURES[1])["cases"]
            .as_array()
            .and_then(|cases| {
                cases
                    .iter()
                    .find(|c| c["label"] == "five-personal-receipts")
            })
            .and_then(|case| case["expect"]["ids"].as_array())
            .expect("the recorded case")
            .iter()
            .map(|id| id.as_str().expect("text").to_owned())
            .collect()
    }

    /// What no output may hold: the fields of every message outside the personal inbox that
    /// the personal inbox does not share, both account addresses, every `role`, and the marker.
    fn forbidden() -> Vec<String> {
        let store = json(FIXTURES[0]);
        let fields = |m: &Value| -> Vec<String> {
            [
                &m["id"],
                &m["subject"],
                &m["sender"]["name"],
                &m["sender"]["address"],
            ]
            .into_iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
        };
        let messages = store["messages"].as_array().expect("messages");
        let personal = |m: &&Value| m["account"] == "personal" && m["mailbox"] == "INBOX";
        let allowed: Vec<String> = messages.iter().filter(personal).flat_map(fields).collect();
        let mut forbidden: Vec<String> = messages
            .iter()
            .filter(|m| !personal(m))
            .flat_map(fields)
            .filter(|value| !allowed.contains(value))
            .collect();
        forbidden.extend(
            messages
                .iter()
                .filter_map(|m| m["role"].as_str().map(str::to_owned)),
        );
        forbidden.extend(
            store["accounts"]
                .as_array()
                .expect("accounts")
                .iter()
                .filter_map(|a| a["address"].as_str().map(str::to_owned)),
        );
        forbidden.push(MARKER.to_owned());
        // No body of any message: nothing here is ever approved.
        forbidden.extend(
            json(FIXTURES[3])["bodies"]
                .as_array()
                .expect("bodies")
                .iter()
                .filter_map(|b| b["body"].as_str())
                .filter(|body| !body.is_empty())
                .map(str::to_owned),
        );
        assert!(forbidden.len() > 10);
        forbidden
    }

    /// H1 to H7.
    #[test]
    fn the_compiled_executable_reproduces_the_committed_transcript() {
        let program = sammy();
        let directory = TempDir::new();
        let endpoint = directory.0.join("s");
        let before = fixtures();
        let service = Service::start(&program, &endpoint);

        let version = root_version();
        let first = capture_sammy_local(&program, &endpoint, &five(), &version).expect("a capture");
        let second =
            capture_sammy_local(&program, &endpoint, &five(), &version).expect("a capture");

        let (status, stdout, stderr) = service.stop();

        // H1.
        assert_eq!(first.transcript, second.transcript);
        let committed = include_str!("../../transcripts/sammy-local.txt");
        assert_eq!(first.transcript, committed);
        // H2 and H7.
        assert!(stdout.is_empty());
        assert_eq!(status, Some(0));
        assert!(std::fs::symlink_metadata(&endpoint).is_err());
        // H3.
        let mut expected = Vec::new();
        for _capture in 0..2 {
            let mut outcome = |class: &str, times: usize| {
                expected.extend(std::iter::repeat_n(
                    format!("sammy: call outcome={class}"),
                    times,
                ));
            };
            outcome("served", 1); // A03
            outcome("unknown_tool", 2); // A04, A05
            outcome("invalid_request", 2); // A06, A07
            outcome("denied", 2); // A08, A09
            outcome("invalid_request", 4); // A10 to A13
            outcome("served", 1); // A20
            outcome("denied", 1); // A21
            outcome("served", 1); // C01
        }
        // H4: the executable's own count against the served lines.
        let served = expected.iter().filter(|l| l.ends_with("=served")).count();
        assert_eq!(served, 6);
        expected.push(format!("sammy: stopped provider_calls={served}"));
        assert_eq!(stderr, expected);
        // H5.
        let forbidden = forbidden();
        for capture in [&first, &second] {
            for text in capture
                .replies
                .iter()
                .chain(&capture.diagnostics)
                .chain(&stderr)
            {
                for value in &forbidden {
                    assert!(!text.contains(value), "an output holds forbidden text");
                }
            }
        }
        // H6.
        assert!(fixtures() == before, "a fixture changed");
    }
}
