//! Runs one program with a deadline and a bound on what it writes. It knows nothing of Outlook.
//!
//! The program gets the arguments, the variables and the directory it is given and nothing else:
//! the rest of the environment is cleared, standard input is closed, and standard error is
//! thrown away unread, because text written there may quote what the program was working on.
//! No shell is involved.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use super::TransportError;

/// How often an exit is looked for, once the output has ended.
const POLL: Duration = Duration::from_millis(5);

/// What is run: an absolute program, its arguments, the whole of its environment and where.
pub(super) struct Invocation<'a> {
    pub(super) program: &'a str,
    pub(super) arguments: &'a [&'a str],
    pub(super) environment: &'a [(&'a str, &'a str)],
    pub(super) directory: &'a str,
}

/// The program, its arguments and where it runs. The environment is still the caller's.
fn command(invocation: &Invocation<'_>) -> Command {
    let mut command = Command::new(invocation.program);
    command
        .args(invocation.arguments)
        .current_dir(invocation.directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    command
}

fn start(invocation: &Invocation<'_>) -> Result<Child, TransportError> {
    command(invocation)
        .env_clear()
        .envs(invocation.environment.iter().copied())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| TransportError::NotStarted)
}

/// Kills the child and reaps it, so that none is left behind. Both can fail only for a child
/// that is already gone.
fn end(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Collects what the child writes until it has ended its output and exited, or until `until`,
/// or until it has written more than `bound` bytes. The child is reaped on every return.
fn finish(child: &mut Child, until: Instant, bound: usize) -> Result<Vec<u8>, TransportError> {
    let Some(output) = child.stdout.take() else {
        end(child);
        return Err(TransportError::NotStarted);
    };
    // One byte more than the bound tells an answer at the bound from one beyond it.
    let limit = u64::try_from(bound).unwrap_or(u64::MAX).saturating_add(1);
    let (sender, receiver) = mpsc::channel();
    // Reading blocks, so it has a thread of its own. It is never joined: a program that left a
    // grandchild holding the pipe open must not hold the caller past the deadline.
    let reader = thread::Builder::new().spawn(move || {
        let mut bytes = Vec::new();
        let read = output.take(limit).read_to_end(&mut bytes);
        let _ = sender.send(read.map(|_| bytes));
    });
    if reader.is_err() {
        end(child);
        return Err(TransportError::NotStarted);
    }
    let bytes = match receiver.recv_timeout(until.saturating_duration_since(Instant::now())) {
        Ok(Ok(bytes)) => bytes,
        Err(mpsc::RecvTimeoutError::Timeout) => {
            end(child);
            return Err(TransportError::TimedOut);
        }
        // The output could not be read: an empty answer, which no parser accepts.
        Ok(Err(_)) | Err(mpsc::RecvTimeoutError::Disconnected) => {
            end(child);
            return Ok(Vec::new());
        }
    };
    if bytes.len() > bound {
        end(child);
        return Err(TransportError::TooLarge);
    }
    // The exit status is not looked at: the answer says what happened, and an empty or cut one
    // is refused by the parser.
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(bytes),
            Ok(None) if Instant::now() < until => thread::sleep(POLL),
            Ok(None) => {
                end(child);
                return Err(TransportError::TimedOut);
            }
            Err(_) => {
                end(child);
                return Ok(Vec::new());
            }
        }
    }
}

/// Runs the program once. The answer is what it wrote to standard output.
pub(super) fn run(
    invocation: &Invocation<'_>,
    deadline: Duration,
    bound: usize,
) -> Result<Vec<u8>, TransportError> {
    let until = Instant::now() + deadline;
    let mut child = start(invocation)?;
    finish(&mut child, until, bound)
}

/// **For a failed test only**: runs the program again, once as [`run`] does and once with the
/// test's own environment besides, and describes what each run did, standard error included. The
/// product never reads standard error and never calls this. It is given only synthetic data.
#[cfg(test)]
pub(super) fn diagnose(invocation: &Invocation<'_>, patience: Duration) -> String {
    let describe = |environment: &str, mut command: Command| {
        let started = Instant::now();
        let mut child = match command.stderr(Stdio::piped()).spawn() {
            Ok(child) => child,
            Err(error) => return format!("{environment} environment: not started: {error}"),
        };
        let mut ended = "by itself";
        // A program that fills a pipe waits here too, and is ended like one that hangs.
        while matches!(child.try_wait(), Ok(None)) {
            if started.elapsed() > patience {
                ended = "killed by the test";
                let _ = child.kill();
                break;
            }
            thread::sleep(POLL);
        }
        let after = started.elapsed();
        match child.wait_with_output() {
            Ok(output) => {
                let cut = |bytes: &[u8]| {
                    let shown = &bytes[..bytes.len().min(2_000)];
                    format!("{} bytes {:?}", bytes.len(), String::from_utf8_lossy(shown))
                };
                format!(
                    "{environment} environment: ended {ended} after {after:?}, {}\n  \
                     stdout: {}\n  stderr: {}",
                    output.status,
                    cut(&output.stdout),
                    cut(&output.stderr)
                )
            }
            Err(error) => format!("{environment} environment: output not read: {error}"),
        }
    };
    let mut fixed = command(invocation);
    fixed
        .env_clear()
        .envs(invocation.environment.iter().copied());
    let mut inherited = command(invocation);
    inherited.envs(invocation.environment.iter().copied());
    format!(
        "{}\n{}",
        describe("fixed", fixed),
        describe("inherited", inherited)
    )
}

#[cfg(test)]
mod tests {
    use std::process::Child;
    use std::time::{Duration, Instant};

    #[cfg(unix)]
    use super::diagnose;
    use super::{Invocation, TransportError, finish, run, start};

    /// Only a guard against a hang: no test but those of the deadline depends on time.
    const AMPLE: Duration = Duration::from_secs(60);

    #[cfg(unix)]
    const ROOT: &str = "/";
    #[cfg(windows)]
    const ROOT: &str = r"C:\Windows";

    #[cfg(unix)]
    const BASE: &[(&str, &str)] = &[];
    #[cfg(windows)]
    const BASE: &[(&str, &str)] = &[("SystemRoot", r"C:\Windows")];

    fn invocation<'a>(program: &'a str, arguments: &'a [&'a str]) -> Invocation<'a> {
        Invocation {
            program,
            arguments,
            environment: BASE,
            directory: ROOT,
        }
    }

    fn output(program: &str, arguments: &[&str]) -> Result<Vec<u8>, TransportError> {
        run(&invocation(program, arguments), AMPLE, 4_096)
    }

    #[test]
    fn tr04_a_program_that_is_not_there() {
        assert_eq!(
            output("/nonexistent/sammy-no-such-program", &[]),
            Err(TransportError::NotStarted)
        );
    }

    /// Starts a program, gives it until the deadline and bound, and returns how it ended. The
    /// child has been reaped on every return.
    fn ended(
        program: &str,
        arguments: &[&str],
        patience: Duration,
        bound: usize,
    ) -> Result<Vec<u8>, TransportError> {
        let mut child = start(&invocation(program, arguments)).expect("it starts");
        let started = Instant::now();
        let ended = finish(&mut child, started + patience, bound);
        // Far less than any of the programs would have taken.
        assert!(started.elapsed() < Duration::from_secs(300), "{program}");
        assert_reaped(&mut child);
        ended
    }

    #[cfg(unix)]
    fn assert_reaped(child: &mut Child) {
        // A child that was not reaped would still be listed, as a zombie.
        let id = child.id().to_string();
        assert_eq!(
            output("/bin/ps", &["-o", "pid=", "-p", &id]),
            Ok(Vec::new())
        );
    }

    #[cfg(windows)]
    fn assert_reaped(child: &mut Child) {
        assert!(matches!(child.try_wait(), Ok(Some(_))));
    }

    #[cfg(unix)]
    mod unix {
        use super::*;

        fn misbehaving(script: &str) -> Result<Vec<u8>, TransportError> {
            ended(
                "/bin/sh",
                &["-c", script],
                Duration::from_millis(300),
                4_096,
            )
        }

        #[test]
        fn tr01_what_the_program_writes_is_the_answer() {
            assert_eq!(output("/bin/echo", &["answer"]), Ok(b"answer\n".to_vec()));
        }

        #[test]
        fn tr02_past_the_deadline_the_program_is_killed_and_reaped() {
            assert_eq!(
                ended("/bin/sleep", &["600"], Duration::from_millis(200), 4_096),
                Err(TransportError::TimedOut)
            );
        }

        #[test]
        fn tr03_more_than_the_bound_is_too_large() {
            assert_eq!(
                ended("/usr/bin/yes", &[], AMPLE, 1_024),
                Err(TransportError::TooLarge)
            );
            // Exactly the bound is within it.
            let echo = invocation("/bin/echo", &["abc"]);
            assert_eq!(run(&echo, AMPLE, 4), Ok(b"abc\n".to_vec()));
            assert_eq!(run(&echo, AMPLE, 3), Err(TransportError::TooLarge));
        }

        #[test]
        fn tr05_the_environment_is_exactly_what_is_given() {
            let given = [("SAMMY_A", "1"), ("SAMMY_B", "two words")];
            let env = Invocation {
                environment: &given,
                ..invocation("/usr/bin/env", &[])
            };
            let bytes = run(&env, AMPLE, 4_096).expect("env runs");
            let text = String::from_utf8(bytes).expect("ASCII");
            let mut lines: Vec<&str> = text.lines().collect();
            lines.sort_unstable();
            assert_eq!(lines, ["SAMMY_A=1", "SAMMY_B=two words"]);
            assert_eq!(output("/usr/bin/env", &[]), Ok(Vec::new()));
            assert_eq!(output("/bin/pwd", &[]), Ok(b"/\n".to_vec()));
            assert_eq!(output("/bin/cat", &[]), Ok(Vec::new()));
        }

        #[test]
        fn tr06_standard_error_is_not_read() {
            assert_eq!(
                output("/bin/ls", &["/nonexistent/sammy-no-such-file"]),
                Ok(Vec::new())
            );
        }

        #[test]
        fn tr07_programs_that_will_not_end_are_ended_at_the_deadline() {
            for script in [
                "trap '' TERM INT HUP; exec /bin/sleep 600",
                "echo whole; exec >&-; exec /bin/sleep 600",
                // The program itself ends at once; its child holds the pipe.
                "/bin/sleep 30 & echo whole",
                "echo part; exec /bin/sleep 600",
            ] {
                assert_eq!(
                    misbehaving(script),
                    Err(TransportError::TimedOut),
                    "{script}"
                );
            }
        }

        #[test]
        fn tr08_a_long_output_and_a_failing_status() {
            let zeros = invocation("/bin/dd", &["if=/dev/zero", "bs=65536", "count=64"]);
            let read = run(&zeros, AMPLE, 8 * 1_024 * 1_024);
            assert_eq!(read.map(|bytes| bytes.len()), Ok(4 * 1_024 * 1_024));
            assert_eq!(
                output("/bin/sh", &["-c", "echo part; echo text >&2; exit 3"]),
                Ok(b"part\n".to_vec())
            );
            assert_eq!(output("/bin/sh", &["-c", "kill -9 $$"]), Ok(Vec::new()));
        }

        /// The report that a failed row of `system.rs` prints says what is needed to explain it.
        #[test]
        fn a_diagnosis_shows_the_status_and_both_outputs() {
            let script = ["-c", "echo out; echo err >&2; exit 3"];
            let report = diagnose(&invocation("/bin/sh", &script), AMPLE);
            for expected in ["exit status: 3", r#"4 bytes "out\n""#, r#"4 bytes "err\n""#] {
                assert_eq!(report.matches(expected).count(), 2, "{expected}: {report}");
            }
            let sleep = invocation("/bin/sleep", &["600"]);
            let report = diagnose(&sleep, Duration::from_millis(100));
            assert_eq!(report.matches("killed by the test").count(), 2, "{report}");
            let none = invocation("/nonexistent/sammy-no-such-program", &[]);
            let report = diagnose(&none, AMPLE);
            assert_eq!(report.matches("not started").count(), 2, "{report}");
        }
    }

    #[cfg(windows)]
    mod windows {
        use super::*;

        const CMD: &str = r"C:\Windows\System32\cmd.exe";

        #[test]
        fn tr09_what_the_program_writes_is_the_answer() {
            assert_eq!(
                output(CMD, &["/d", "/c", "echo", "sammy"]),
                Ok(b"sammy\r\n".to_vec())
            );
        }

        #[test]
        fn tr10_past_the_deadline_the_program_is_killed_and_reaped() {
            // A signal name of letters alone: nobody sends it.
            let waitfor = r"C:\Windows\System32\waitfor.exe";
            assert_eq!(
                ended(
                    waitfor,
                    &["sammynever", "/t", "600"],
                    Duration::from_millis(500),
                    4_096
                ),
                Err(TransportError::TimedOut)
            );
        }

        #[test]
        fn tr11_the_environment_is_what_is_given() {
            let given = [("SystemRoot", r"C:\Windows"), ("SAMMY_A", "1")];
            let set = Invocation {
                environment: &given,
                ..invocation(CMD, &["/d", "/c", "set"])
            };
            let bytes = run(&set, AMPLE, 4_096).expect("cmd runs");
            let text = String::from_utf8_lossy(&bytes);
            // What `cmd.exe` adds for itself, and what Windows on ARM64 gives every
            // process whatever its parent passes (observed on the ARM64 CI leg).
            const ADDED: [&str; 5] = [
                "COMSPEC",
                "PATHEXT",
                "PROMPT",
                "PROCESSOR_ARCHITECTURE",
                "PROCESSOR_ARCHITEW6432",
            ];
            let mut names: Vec<String> = text
                .lines()
                .filter_map(|line| line.split_once('='))
                .map(|(name, _)| name.to_ascii_uppercase())
                .filter(|name| !ADDED.contains(&name.as_str()))
                .collect();
            names.sort_unstable();
            assert_eq!(names, ["SAMMY_A", "SYSTEMROOT"], "{text}");
        }

        #[test]
        fn tr12_more_than_the_bound_is_too_large() {
            let endless = [
                "/d", "/c", "for", "/l", "%i", "in", "(1,0,2)", "do", "@echo", "sammy",
            ];
            assert_eq!(
                ended(CMD, &endless, AMPLE, 1_024),
                Err(TransportError::TooLarge)
            );
        }
    }
}
