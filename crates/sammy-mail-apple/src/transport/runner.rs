//! Runs one program with a deadline and a bound on what it writes. It knows nothing of Mail.
//!
//! The program gets the arguments it is given and nothing else: an empty environment, `/` as
//! its directory, no standard input, and its standard error thrown away unread, because text
//! written there may quote what the program was working on. No shell is involved.
//!
//! The deadline here is kept by the caller's process: if that process dies, nothing here ends
//! the program. The one script this crate runs therefore carries the same number and ends itself
//! before its next request (spec 011); that does not end a single request that never returns.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use super::TransportError;

/// How often an exit is looked for, once the output has ended.
const POLL: Duration = Duration::from_millis(5);

/// The program, its arguments and where it runs. The environment is still the caller's.
fn command(program: &str, arguments: &[&str]) -> Command {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .current_dir(Path::new("/"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    command
}

fn start(program: &str, arguments: &[&str]) -> Result<Child, TransportError> {
    command(program, arguments)
        .env_clear()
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

/// Runs `program` once. The answer is what it wrote to standard output.
pub(super) fn run(
    program: &str,
    arguments: &[&str],
    deadline: Duration,
    bound: usize,
) -> Result<Vec<u8>, TransportError> {
    let until = Instant::now() + deadline;
    let mut child = start(program, arguments)?;
    finish(&mut child, until, bound)
}

/// **For a failed test only**: runs the program again, once as [`run`] does and once with the
/// test's own environment, and describes what each run did, standard error included. The
/// product never reads standard error and never calls this. It is given only synthetic data.
#[cfg(test)]
pub(super) fn diagnose(program: &str, arguments: &[&str], patience: Duration) -> String {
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
    let mut empty = command(program, arguments);
    empty.env_clear();
    format!(
        "{}\n{}",
        describe("empty", empty),
        describe("inherited", command(program, arguments))
    )
}

#[cfg(test)]
mod tests {
    use std::process::Child;
    use std::time::{Duration, Instant};

    use super::{TransportError, diagnose, finish, run, start};

    /// Only a guard against a hang: no test but the one of the deadline depends on time.
    const AMPLE: Duration = Duration::from_secs(60);

    fn output(program: &str, arguments: &[&str]) -> Result<Vec<u8>, TransportError> {
        run(program, arguments, AMPLE, 4_096)
    }

    /// A child that was not reaped would still be listed, as a zombie.
    fn assert_reaped(child: &Child) {
        let id = child.id().to_string();
        assert_eq!(
            output("/bin/ps", &["-o", "pid=", "-p", &id]),
            Ok(Vec::new())
        );
    }

    /// Runs a shell command as a stand-in for a badly behaved program, for at most 300 ms.
    fn misbehaving(script: &str) -> Result<Vec<u8>, TransportError> {
        let mut child = start("/bin/sh", &["-c", script]).expect("the shell starts");
        let started = Instant::now();
        let ended = finish(&mut child, started + Duration::from_millis(300), 4_096);
        // Far less than any of the programs would have taken.
        assert!(started.elapsed() < Duration::from_secs(20), "{script}");
        assert_reaped(&child);
        ended
    }

    #[test]
    fn t01_what_the_program_writes_is_the_answer() {
        assert_eq!(output("/bin/echo", &["answer"]), Ok(b"answer\n".to_vec()));
    }

    #[test]
    fn t02_past_the_deadline_the_program_is_killed_and_reaped() {
        let mut child = start("/bin/sleep", &["600"]).expect("sleep starts");
        let started = Instant::now();
        let until = started + Duration::from_millis(200);
        assert_eq!(
            finish(&mut child, until, 4_096),
            Err(TransportError::TimedOut)
        );
        // Far less than the program would have taken.
        assert!(started.elapsed() < Duration::from_secs(300));
        assert_reaped(&child);
    }

    #[test]
    fn t03_more_than_the_bound_is_too_large() {
        let mut child = start("/usr/bin/yes", &[]).expect("yes starts");
        assert_eq!(
            finish(&mut child, Instant::now() + AMPLE, 1_024),
            Err(TransportError::TooLarge)
        );
        assert_reaped(&child);
        // Exactly the bound is within it.
        assert_eq!(run("/bin/echo", &["abc"], AMPLE, 4), Ok(b"abc\n".to_vec()));
        assert_eq!(
            run("/bin/echo", &["abc"], AMPLE, 3),
            Err(TransportError::TooLarge)
        );
    }

    #[test]
    fn t04_a_program_that_is_not_there() {
        assert_eq!(
            output("/nonexistent/sammy-no-such-program", &[]),
            Err(TransportError::NotStarted)
        );
    }

    #[test]
    fn t05_the_environment_is_empty() {
        assert_eq!(output("/usr/bin/env", &[]), Ok(Vec::new()));
    }

    #[test]
    fn t06_standard_error_is_not_read() {
        assert_eq!(
            output("/bin/ls", &["/nonexistent/sammy-no-such-file"]),
            Ok(Vec::new())
        );
    }

    #[test]
    fn t07_arguments_arrive_as_given() {
        assert_eq!(
            output("/usr/bin/printf", &["[%s]", "-n", "a b", "héllo"]),
            Ok("[-n][a b][héllo]".as_bytes().to_vec())
        );
    }

    #[test]
    fn t10_a_program_that_ignores_being_asked_to_end() {
        assert_eq!(
            misbehaving("trap '' TERM INT HUP; exec /bin/sleep 600"),
            Err(TransportError::TimedOut)
        );
    }

    #[test]
    fn t11_output_ended_but_still_running_or_held_open_by_another() {
        assert_eq!(
            misbehaving("echo whole; exec >&-; exec /bin/sleep 600"),
            Err(TransportError::TimedOut)
        );
        // The program itself ends at once and is not waited for longer than the deadline.
        assert_eq!(
            misbehaving("/bin/sleep 30 & echo whole"),
            Err(TransportError::TimedOut)
        );
        // What was written before the deadline is not an answer.
        assert_eq!(
            misbehaving("echo part; exec /bin/sleep 600"),
            Err(TransportError::TimedOut)
        );
    }

    #[test]
    fn t12_the_exit_status_adds_nothing_to_the_output() {
        assert_eq!(
            output("/bin/sh", &["-c", "echo part; echo text >&2; exit 3"]),
            Ok(b"part\n".to_vec())
        );
        assert_eq!(output("/bin/sh", &["-c", "kill -9 $$"]), Ok(Vec::new()));
    }

    /// Far more than a pipe holds, within the bound.
    #[test]
    fn t13_a_long_output_is_read_while_it_is_written() {
        let zeros = ["if=/dev/zero", "bs=65536", "count=64"];
        let read = run("/bin/dd", &zeros, AMPLE, 8 * 1_024 * 1_024);
        assert_eq!(read.map(|bytes| bytes.len()), Ok(4 * 1_024 * 1_024));
    }

    #[test]
    fn t14_an_argument_that_cannot_be_passed_starts_nothing() {
        assert_eq!(
            output("/bin/echo", &["a:x\0y"]),
            Err(TransportError::NotStarted)
        );
    }

    #[test]
    fn t15_no_input_and_the_root_directory() {
        assert_eq!(output("/bin/cat", &[]), Ok(Vec::new()));
        assert_eq!(output("/bin/pwd", &[]), Ok(b"/\n".to_vec()));
    }

    /// The report that a failed row of `system.rs` prints says what is needed to explain it.
    #[test]
    fn a_diagnosis_shows_the_status_and_both_outputs() {
        let script = "echo out; echo err >&2; exit 3";
        let report = diagnose("/bin/sh", &["-c", script], AMPLE);
        for expected in ["exit status: 3", r#"4 bytes "out\n""#, r#"4 bytes "err\n""#] {
            assert_eq!(report.matches(expected).count(), 2, "{expected}: {report}");
        }
        let report = diagnose("/bin/sleep", &["600"], Duration::from_millis(100));
        assert_eq!(report.matches("killed by the test").count(), 2, "{report}");
        let report = diagnose("/nonexistent/sammy-no-such-program", &[], AMPLE);
        assert_eq!(report.matches("not started").count(), 2, "{report}");
    }
}
