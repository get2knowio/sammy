//! Lines on the wire: starting a server process, writing one request line, reading one reply
//! line, and the canonical spelling of a reply.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

pub const PROTOCOL_VERSION: &str = "2026-07-28";

/// Only a guard against a hung server: nothing the probe records depends on elapsed time.
const PATIENCE: Duration = Duration::from_secs(60);

/// The `_meta` of a request: the two required members and, if given, the self-reported client.
pub fn request_meta(version: &str, client: Option<(&str, &str)>) -> Value {
    let mut meta = json!({
        "io.modelcontextprotocol/protocolVersion": version,
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    if let Some((name, client_version)) = client {
        meta["io.modelcontextprotocol/clientInfo"] =
            json!({ "name": name, "version": client_version });
    }
    meta
}

/// A request whose only parameter is `_meta`.
pub fn request_line(id: u32, method: &str, meta: &Value) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":{},"params":{{"_meta":{}}}}}"#,
        Value::from(method),
        canonical(meta)
    )
}

/// A `tools/call`. `arguments` is raw text, so that it can be something a serializer would not
/// write, such as a repeated key.
pub fn call_line(id: u32, name: &str, arguments: &str, meta: &Value) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"_meta":{},"name":{},"arguments":{arguments}}}}}"#,
        canonical(meta),
        Value::from(name)
    )
}

/// The same value with object members in sorted order and no insignificant whitespace.
pub fn canonical(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let members: Vec<String> = keys
                .into_iter()
                .map(|key| {
                    format!(
                        "{}:{}",
                        Value::from(key.as_str()),
                        canonical(&map[key.as_str()])
                    )
                })
                .collect();
            format!("{{{}}}", members.join(","))
        }
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(canonical).collect();
            format!("[{}]", items.join(","))
        }
        other => other.to_string(),
    }
}

/// A running server process, driven over its standard streams.
pub struct Server {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<std::io::Result<Vec<u8>>>,
    stderr: Option<JoinHandle<std::io::Result<String>>>,
}

/// What a server left behind once it ended.
pub struct Stopped {
    pub status: i32,
    /// Every line it wrote to standard error.
    pub stderr: Vec<String>,
    /// Lines of standard output that no one had read.
    pub unread: Vec<String>,
}

impl Server {
    pub fn start(program: &Path, arguments: &[&str]) -> Result<Self, String> {
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "the server did not start".to_owned())?;
        let (Some(stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
            return Err("the server has no output pipes".to_owned());
        };
        let stdin = child.stdin.take();
        let (sender, lines) = channel();
        spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut line = Vec::new();
                let read = reader.read_until(b'\n', &mut line);
                let ended = !matches!(read, Ok(count) if count > 0);
                if matches!(read, Ok(0)) || sender.send(read.map(|_| line)).is_err() || ended {
                    break;
                }
            }
        });
        let stderr = spawn(move || {
            let mut text = String::new();
            stderr.read_to_string(&mut text).map(|_| text)
        });
        Ok(Self {
            child,
            stdin,
            lines,
            stderr: Some(stderr),
        })
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Writes one line, ending it with a line feed on every platform.
    pub fn send(&mut self, line: &str) -> Result<(), String> {
        let stdin = self.stdin.as_mut().ok_or("standard input is closed")?;
        stdin
            .write_all(format!("{line}\n").as_bytes())
            .and_then(|()| stdin.flush())
            .map_err(|_| "the request could not be written".to_owned())
    }

    /// The next line of standard output, which must be exactly one JSON object.
    pub fn read(&mut self) -> Result<(String, Value), String> {
        let line = match self.lines.recv_timeout(PATIENCE) {
            Ok(Ok(line)) => line,
            Ok(Err(_)) => return Err("standard output could not be read".to_owned()),
            Err(RecvTimeoutError::Timeout) => return Err("no reply arrived".to_owned()),
            Err(RecvTimeoutError::Disconnected) => {
                return Err("standard output ended where a reply was due".to_owned());
            }
        };
        one_message(&line)
    }

    /// Closes standard input, waits for the server to end and collects what it left.
    pub fn stop(mut self) -> Result<Stopped, String> {
        drop(self.stdin.take());
        let started = Instant::now();
        let status = loop {
            match self.child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() < PATIENCE => sleep(Duration::from_millis(5)),
                _ => return Err("the server did not end".to_owned()),
            }
        };
        let status = status.code().ok_or("the server was ended by a signal")?;
        let mut unread = Vec::new();
        while let Ok(line) = self.lines.recv_timeout(PATIENCE) {
            let line = line.map_err(|_| "standard output could not be read")?;
            unread.push(String::from_utf8_lossy(&line).into_owned());
        }
        let stderr = self
            .stderr
            .take()
            .and_then(|thread| thread.join().ok())
            .and_then(Result::ok)
            .ok_or("standard error could not be read")?;
        let stderr = stderr.split_terminator('\n').map(str::to_owned).collect();
        Ok(Stopped {
            status,
            stderr,
            unread,
        })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Only reached with a live process when a check failed part way. Errors mean it has
        // already ended.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn one_message(line: &[u8]) -> Result<(String, Value), String> {
    let text = std::str::from_utf8(line).map_err(|_| "a line of output is not UTF-8")?;
    let text = text
        .strip_suffix('\n')
        .ok_or("a line of output has no line feed")?;
    if text.contains(['\n', '\r']) {
        return Err("a line of output holds a line break".to_owned());
    }
    let value: Value =
        serde_json::from_str(text).map_err(|_| "a line of output is not one JSON value")?;
    if !value.is_object() {
        return Err("a line of output is not a JSON object".to_owned());
    }
    Ok((text.to_owned(), value))
}

#[cfg(test)]
mod tests {
    use super::one_message;

    #[test]
    fn only_one_object_per_line_is_accepted() {
        assert!(one_message(b"{\"a\":1}\n").is_ok());
        for line in [
            &b"{\"a\":1}"[..],
            b"{\"a\":1}\r\n",
            b"{} {}\n",
            b"[]\n",
            b"mock: stopped\n",
            b"\n",
        ] {
            assert!(one_message(line).is_err());
        }
    }
}
