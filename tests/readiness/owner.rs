//! The owner's endpoint client, from `owner-interface.md` §5: one line per message. The key is
//! read from the key file, kept in one private field with no `Debug`, and written nowhere.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

use super::canary::{Capture, Needle, Surface};
use super::evidence::note;

/// Only a guard against a hang.
const PATIENCE: Duration = Duration::from_secs(60);

/// The key of one run's owner's endpoint.
struct Key(String);

pub struct Owner {
    reader: BufReader<UnixStream>,
    capture: Arc<Mutex<Capture>>,
}

/// The key file holds 64 lowercase hexadecimal characters and a line feed (OWN §4).
fn key_of(control: &Path) -> Key {
    let mut path = control.as_os_str().to_owned();
    path.push(".key");
    let text = std::fs::read_to_string(path).expect("the key file");
    let key = text
        .strip_suffix('\n')
        .expect("the key file ends in a line feed");
    assert!(
        key.len() == 64 && key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        "the key file does not hold 64 lowercase hexadecimal characters"
    );
    Key(key.to_owned())
}

/// The string the scan of VK08 looks for.
pub fn key_needle(control: &Path) -> Needle {
    Needle::new("owner key", &key_of(control).0, &[])
}

/// The greeting line with the run's key, for the one row that sends it to the wrong endpoint.
pub fn greeting_for_the_client_endpoint(control: &Path) -> String {
    format!("hello 1 {}", key_of(control).0)
}

impl Owner {
    /// A connection that has said nothing.
    pub fn connect(control: &Path, capture: Arc<Mutex<Capture>>) -> Self {
        let stream = UnixStream::connect(control).expect("the owner's endpoint accepts");
        stream.set_read_timeout(Some(PATIENCE)).expect("a timeout");
        stream.set_write_timeout(Some(PATIENCE)).expect("a timeout");
        Self {
            reader: BufReader::new(stream),
            capture,
        }
    }

    fn write(&mut self, line: &str) {
        let stream = self.reader.get_mut();
        stream
            .write_all(format!("{line}\n").as_bytes())
            .and_then(|()| stream.flush())
            .expect("the owner's line is written");
    }

    pub fn send(&mut self, words: &str) {
        note(&format!("o> {words}"));
        self.write(words);
    }

    /// Sends `hello 1 <key>`.
    pub fn greet(&mut self, control: &Path) {
        note("o> hello 1 <key>");
        let key = key_of(control);
        self.write(&format!("hello 1 {}", key.0));
    }

    /// The next line, or `None` when the service closed the connection.
    pub fn next_line(&mut self) -> Option<String> {
        let mut line = String::new();
        let read = self
            .reader
            .read_line(&mut line)
            .expect("a line, or the end, arrives on the owner's endpoint");
        if read == 0 {
            note("o< <closed>");
            return None;
        }
        let line = line.strip_suffix('\n').expect("a whole line").to_owned();
        note(&format!("o< {line}"));
        self.capture
            .lock()
            .expect("the capture")
            .push(Surface::S7, line.as_bytes());
        Some(line)
    }

    /// The next line if one arrives within `patience`: `None` if nothing did, `Some(None)` if
    /// the service closed the connection.
    pub fn line_within(&mut self, patience: Duration) -> Option<Option<String>> {
        let set = |reader: &BufReader<UnixStream>, to| {
            reader
                .get_ref()
                .set_read_timeout(Some(to))
                .expect("a timeout")
        };
        set(&self.reader, patience);
        // An empty buffer and a timeout: nothing was due. A line once begun is read whole.
        let waited = std::io::BufRead::fill_buf(&mut self.reader).map(|b| b.len());
        set(&self.reader, PATIENCE);
        match waited {
            Ok(_) => Some(self.next_line()),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                None
            }
            Err(e) => panic!("the owner's endpoint: {e}"),
        }
    }

    pub fn next(&mut self) -> Value {
        let line = self.next_line().expect("the owner's connection is open");
        serde_json::from_str(&line).expect("the service sends JSON lines")
    }

    /// The `pending` object that is due.
    #[track_caller]
    pub fn pending(&mut self) -> Value {
        let line = self.next();
        assert!(line["pending"].is_object(), "not a pending line: {line}");
        line["pending"].clone()
    }

    /// The answer to a command and the `closed` line it causes, in whichever order they are
    /// written: OWN §5 promises both and no order between them.
    pub fn answer_and_closed(&mut self) -> [String; 2] {
        let first = self.next_line().expect("a line");
        let second = self.next_line().expect("a line");
        if first.starts_with("{\"closed\"") {
            [second, first]
        } else {
            [first, second]
        }
    }

    /// `approve <id>` or `deny <id>`, with both lines that follow it checked.
    #[track_caller]
    pub fn answer(&mut self, verb: &str, id: &str) {
        self.send(&format!("{verb} {id}"));
        let why = if verb == "approve" {
            "approved"
        } else {
            "denied_by_owner"
        };
        self.expect_pair(json!({"ok": verb, "id": id}), id, why);
    }

    #[track_caller]
    pub fn expect_pair(&mut self, ok: Value, id: &str, why: &str) {
        let [answer, closed] = self.answer_and_closed();
        let parse = |line: &str| serde_json::from_str::<Value>(line).expect("JSON");
        assert_eq!(parse(&answer), ok);
        assert_eq!(parse(&closed), json!({"closed": {"id": id, "why": why}}));
    }

    /// Sends words and takes the one line due.
    pub fn ask(&mut self, words: &str) -> Value {
        self.send(words);
        self.next()
    }

    /// Lines up to and including the first that `wanted` accepts.
    pub fn until(&mut self, wanted: impl Fn(&Value) -> bool) -> Vec<Value> {
        let mut lines = Vec::new();
        loop {
            lines.push(self.next());
            if lines.last().is_some_and(&wanted) {
                return lines;
            }
        }
    }

    /// The end of the connection, with nothing sent before it.
    #[track_caller]
    pub fn expect_closed(&mut self) {
        let line = self.next_line();
        assert_eq!(
            line, None,
            "something was sent before the connection closed"
        );
    }
}
