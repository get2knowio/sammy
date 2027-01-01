//! The owner's side (scenario-matrix.md §8): `control::Session` and `owner::run`, in process,
//! with no socket.

mod harness;
mod support;

use std::io::{self, BufReader, Read, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use harness::owner::{Waiting, attached, await_pending, hello, key, start, tell};
use harness::{
    MARKER, PATIENCE, Rig, WAIT_MS, call_with, default_read, meta, rig, search, structured,
};
use sammy::control::{Session, VERIFIED};
use sammy::owner::{self, Ended};
use sammy::policy_file;
use sammy_mail_memory::MemoryProvider;
use serde_json::{Value, json};

// ---------------------------------------------------------------------------------------------
// Pipes
// ---------------------------------------------------------------------------------------------

/// The reading end of a pipe in memory: it ends when the sending end is gone.
struct PipeReader {
    chunks: Receiver<Vec<u8>>,
    left: Vec<u8>,
}

impl Read for PipeReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.left.is_empty() {
            self.left = self.chunks.recv().unwrap_or_default();
        }
        let count = self.left.len().min(buffer.len());
        buffer[..count].copy_from_slice(&self.left[..count]);
        self.left.drain(..count);
        Ok(count)
    }
}

struct PipeWriter(Sender<Vec<u8>>);

impl Write for PipeWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let _ = self.0.send(bytes.to_vec());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn pipe() -> (PipeWriter, PipeReader) {
    let (sender, chunks) = channel();
    (
        PipeWriter(sender),
        PipeReader {
            chunks,
            left: Vec::new(),
        },
    )
}

/// Everything a writer was given.
#[derive(Clone, Default)]
struct Screen(Arc<Mutex<Vec<u8>>>);

impl Screen {
    fn text(&self) -> String {
        let bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

impl Write for Screen {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A screen before an owner who types only once something is shown on it: the service's
/// greeting and the keyboard are read on two threads, in no order of their own.
struct Prompted {
    screen: Screen,
    typing: Option<(PipeWriter, String)>,
}

impl Write for Prompted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let written = self.screen.write(bytes)?;
        if let Some((mut keyboard, input)) = self.typing.take() {
            let _ = keyboard.write(input.as_bytes());
        }
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

const HELLO: &str = r#"{"ok":"hello","device":"demo-device","wait_s":45}"#;

/// What the owner sees once the greeting is accepted.
const ATTACHED: &str = "attached to demo-device; requests wait 45 s\n";

/// What the owner sees of these lines from the service, after the line that says it is
/// attached.
fn shown(lines: &[String]) -> String {
    let (mut to_owner, from_service) = pipe();
    for line in std::iter::once(HELLO.to_owned()).chain(lines.iter().cloned()) {
        let _ = to_owner.write_all(format!("{line}\n").as_bytes());
    }
    // The service stays open until the owner's end of input has been told to it.
    let open = Arc::new(Mutex::new(Some(to_owner)));
    let closing = Arc::clone(&open);
    let mut screen = Screen::default();
    let ended = owner::run(
        io::empty(),
        &mut screen,
        from_service,
        io::sink(),
        move || {
            drop(
                closing
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .take(),
            )
        },
    );
    assert_eq!(ended, Ended::Finished);
    screen
        .text()
        .strip_prefix(ATTACHED)
        .expect("the owner is told it is attached")
        .to_owned()
}

/// Runs the owner's side over a service that has greeted and stays open, with these typed
/// lines: what was sent, what was shown and how it ended.
fn typed(lines: &[&str]) -> (String, String, Ended) {
    let (mut to_owner, from_service) = pipe();
    let _ = to_owner.write_all(format!("{HELLO}\n").as_bytes());
    let open = Arc::new(Mutex::new(Some(to_owner)));
    let closing = Arc::clone(&open);
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    let (keyboard, input) = pipe();
    let screen = Screen::default();
    let mut prompted = Prompted {
        screen: screen.clone(),
        typing: Some((keyboard, text)),
    };
    let sent = Screen::default();
    let ended = owner::run(
        BufReader::new(input),
        &mut prompted,
        from_service,
        sent.clone(),
        move || {
            drop(
                closing
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .take(),
            )
        },
    );
    let seen = screen.text();
    let after = seen
        .strip_prefix(ATTACHED)
        .expect("the owner is told it is attached");
    (sent.text(), after.to_owned(), ended)
}

// ---------------------------------------------------------------------------------------------
// The greeting and the words
// ---------------------------------------------------------------------------------------------

fn session_lines(rig: &Rig<MemoryProvider>) -> impl Fn(&[u8]) -> (Vec<String>, bool) {
    move |line| {
        let mut session = Session::new(rig.service.owner_port(), &key(), || Err(()));
        let step = session.handle_line(line);
        (step.lines, step.close)
    }
}

#[test]
fn oc01_the_greeting() {
    let rig = rig("example");
    let mut session = Session::new(rig.service.owner_port(), &key(), || Err(()));
    let step = session.handle_line(&hello());
    assert!(!step.close);
    assert_eq!(
        support::json(&step.lines[0]),
        json!({ "ok": "hello", "device": "test-device", "wait_s": 45 })
    );
    assert_eq!(rig.audit.of("owner_attached").len(), 1);
}

#[test]
fn oc02_no_key_no_entry() {
    let rig = rig("example");
    let first = session_lines(&rig);
    let good = String::from_utf8(hello()).expect("text");
    let wrong = good.replace("ab", "cd");
    let longer = format!("{good} ");
    let lines: [&[u8]; 7] = [
        wrong.as_bytes(),
        longer.as_bytes(),
        &good.as_bytes()[..good.len() - 1],
        b"list",
        b"",
        br#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
        b"revoke",
    ];
    for (count, line) in lines.iter().enumerate() {
        assert_eq!(first(line), (Vec::new(), true));
        assert_eq!(rig.audit.of("owner_rejected").len(), count + 1);
    }
    assert!(rig.audit.of("owner_attached").is_empty());
    assert!(rig.audit.of("revoked").is_empty());
    assert!(!rig.audit.text().contains(key().hex()));
    assert!(rig.diagnostics().is_empty());
    assert!(!format!("{:?}", key()).contains("abab"));
}

#[test]
fn oc03_one_at_a_time() {
    let rig = rig("example");
    let mut first = attached(&rig.service, "example");
    let mut second = Session::new(rig.service.owner_port(), &key(), || Err(()));
    let step = second.handle_line(&hello());
    assert!(step.close);
    assert_eq!(support::json(&step.lines[0]), json!({ "error": "busy" }));
    drop(second);
    assert_eq!(
        tell(&mut first, "list"),
        [json!({ "ok": "list", "count": 0 })]
    );
    assert!(rig.audit.of("owner_detached").is_empty());
}

#[test]
fn oc04_strict_words_and_oc05_identifiers() {
    let rig = rig("example");
    let mut session = attached(&rig.service, "example");
    let invalid = json!({ "error": "invalid" });
    let greeting = String::from_utf8(hello()).expect("text");
    for line in [
        "LIST",
        "approve  a-1",
        "list ",
        " list",
        "",
        greeting.as_str(),
        "approve a-01",
        "approve a-",
        "approve a-99999999999",
        "approve b-1",
        "deny a-01",
    ] {
        assert_eq!(
            tell(&mut session, line),
            std::slice::from_ref(&invalid),
            "{line:?}"
        );
    }
    assert!(rig.audit.of("revoked").is_empty());
    let step = session.handle_line(&[b'a'; 257]);
    assert!(step.close && step.lines.is_empty());
}

fn one_waiting(rig: &Rig<MemoryProvider>) -> Waiting {
    let waiting = start(&rig.service, 1, &default_read("1"));
    await_pending(&rig.service, 1);
    waiting
}

const MEMBERS: [&str; 22] = [
    "id",
    "operation",
    "caller",
    "verified",
    "claimed_name",
    "claimed_version",
    "device",
    "alias",
    "account",
    "mailbox",
    "rule",
    "revision",
    "message_id",
    "sender_name",
    "sender_address",
    "subject",
    "received_at",
    "search_text",
    "limit",
    "scope_kind",
    "scope_marker",
    "scope_count",
];

fn pending_of(line: &str) -> Value {
    let value = support::json(line);
    assert_eq!(value.as_object().map(serde_json::Map::len), Some(1));
    let pending = value["pending"].clone();
    let mut members: Vec<&str> = pending
        .as_object()
        .expect("a pending object")
        .keys()
        .map(String::as_str)
        .collect();
    let mut expected = MEMBERS.to_vec();
    members.sort_unstable();
    expected.sort_unstable();
    assert_eq!(members, expected);
    pending
}

#[test]
fn oc06_the_pending_object() {
    let rig = rig("example");
    let mut session = attached(&rig.service, "example");
    let waiting = one_waiting(&rig);
    let events = session.events();
    let read = pending_of(&events[0]);
    assert_eq!(read["operation"], "mail.read");
    assert_eq!(read["message_id"], "p-receipt-06");
    assert!(read["search_text"].is_null() && read["limit"].is_null());
    drop(session);
    waiting.reply();

    let rig = harness::rig("ask-work");
    let mut session = attached(&rig.service, "ask-work");
    let waiting = start(
        &rig.service,
        1,
        &search("8", &harness::arguments("work-inbox", "5")),
    );
    await_pending(&rig.service, 1);
    let found = pending_of(&session.events()[0]);
    assert_eq!(found["operation"], "mail.search");
    assert_eq!(found["search_text"], "receipt");
    assert_eq!(found["limit"], 5);
    assert_eq!(found["verified"], VERIFIED);
    for member in [
        "message_id",
        "sender_name",
        "sender_address",
        "subject",
        "received_at",
    ] {
        assert!(found[member].is_null(), "{member}");
    }
    drop(session);
    waiting.reply();
}

#[test]
fn oc07_list_and_oc08_closed() {
    let rig = rig("example");
    let mut session = attached(&rig.service, "example");
    let first = one_waiting(&rig);
    let second = start(&rig.service, 2, &default_read("2"));
    await_pending(&rig.service, 2);
    assert_eq!(session.events().len(), 2);
    let listed = tell(&mut session, "list");
    assert_eq!(listed.len(), 3);
    assert_eq!(listed[0]["pending"]["id"], "a-1");
    assert_eq!(listed[1]["pending"]["id"], "a-2");
    assert_eq!(listed[2], json!({ "ok": "list", "count": 2 }));

    let closed = |session_lines: Vec<String>, id: &str, why: &str| {
        let expected = json!({ "closed": { "id": id, "why": why } });
        assert!(
            session_lines.iter().any(|l| support::json(l) == expected),
            "{why}: {session_lines:?}"
        );
    };
    assert_eq!(
        tell(&mut session, "approve a-1"),
        [json!({ "ok": "approve", "id": "a-1" })]
    );
    closed(session.events(), "a-1", "approved");
    assert_eq!(
        tell(&mut session, "deny a-2"),
        [json!({ "ok": "deny", "id": "a-2" })]
    );
    closed(session.events(), "a-2", "denied_by_owner");
    first.reply();
    second.reply();
    assert_eq!(
        tell(&mut session, "approve a-2"),
        [json!({ "error": "not_pending" })]
    );

    let late = one_waiting(&rig);
    rig.clock.advance(WAIT_MS);
    late.reply();
    closed(session.events(), "a-3", "approval_timeout");
    let revoked = one_waiting(&rig);
    tell(&mut session, "revoke");
    revoked.reply();
    closed(session.events(), "a-4", "revoked");
    assert_eq!(
        tell(&mut session, "reload"),
        [json!({ "ok": "reload", "result": "installed" })]
    );
    let changed = one_waiting(&rig);
    let mut narrower = Session::new(rig.service.owner_port(), &key(), || Err(()));
    assert!(narrower.handle_line(&hello()).close, "one interface only");
    rig.service
        .owner_port()
        .replace(support::named("example-r2").ok_or(()));
    changed.reply();
    closed(session.events(), "a-5", "policy_changed");
}

#[test]
fn oc09_revoke_and_reload() {
    let rig = rig("example");
    let document = format!(r#"{{"{MARKER}":1}}"#);
    let mut session = Session::new(rig.service.owner_port(), &key(), move || {
        policy_file::load(&document).map_err(|_| ())
    });
    assert!(!session.handle_line(&hello()).close);
    assert_eq!(tell(&mut session, "revoke"), [json!({ "ok": "revoke" })]);
    let step = session.handle_line(b"reload");
    assert_eq!(step.lines, [r#"{"ok":"reload","result":"locked"}"#]);
    assert!(!rig.audit.text().contains(MARKER));
    let records = rig.audit.of("policy_reloaded");
    assert_eq!(records[0]["reason"], "locked");
}

#[test]
fn oc10_leaving() {
    let rig = rig("example");
    let session = attached(&rig.service, "example");
    let waiting = one_waiting(&rig);
    drop(session);
    let reply = waiting.json();
    assert_eq!(structured(&reply)["error"]["code"], "denied");
    assert_eq!(rig.audit.of("call")[0]["reason"], "approval_unavailable");
    assert_eq!(rig.audit.of("owner_detached").len(), 1);
    attached(&rig.service, "example");
}

// ---------------------------------------------------------------------------------------------
// The owner's command
// ---------------------------------------------------------------------------------------------

fn read_line_of(change: impl FnOnce(&mut Value)) -> String {
    let mut line = json!({ "pending": {
        "id": "a-3",
        "operation": "mail.read",
        "caller": "local-2",
        "verified": VERIFIED,
        "claimed_name": "sammy-probe",
        "claimed_version": "0.0.0",
        "device": "demo-device",
        "alias": "personal-inbox",
        "account": "personal",
        "mailbox": "INBOX",
        "rule": "read-asks-each-time",
        "revision": 1,
        "message_id": "p-receipt-06",
        "sender_name": "Fixture Books",
        "sender_address": "orders@books.example",
        "subject": "Your RECEIPT from Fixture Books",
        "received_at": "2026-11-15T16:45:10Z",
        "search_text": null,
        "limit": null,
        "scope_kind": null,
        "scope_marker": null,
        "scope_count": null,
    } });
    change(&mut line["pending"]);
    line.to_string()
}

const DISPLAY: &str = r#"approval a-3  mail.read
  caller    local-2  (verified: local endpoint, shared local profile)
  claims    name "sammy-probe"  version "0.0.0"  (unverified, written by the caller)
  device    demo-device
  mailbox   personal-inbox -> account "personal", mailbox "INBOX"
  rule      read-asks-each-time  (policy revision 1)
  owner scope: none
  message   p-receipt-06  received 2026-11-15T16:45:10Z
  from      "Fixture Books" <"orders@books.example">
  subject   "Your RECEIPT from Fixture Books"
  answer    approve a-3 | deny a-3   (waits 45 s)
"#;

#[test]
fn oc11_the_display() {
    assert_eq!(shown(&[read_line_of(|_| {})]), DISPLAY);
    let search = read_line_of(|pending| {
        pending["operation"] = "mail.search".into();
        for member in [
            "message_id",
            "sender_name",
            "sender_address",
            "subject",
            "received_at",
        ] {
            pending[member] = Value::Null;
        }
        pending["search_text"] = "receipt".into();
        pending["limit"] = 5.into();
        pending["claimed_name"] = Value::Null;
    });
    let mut expected: Vec<&str> = DISPLAY.lines().collect();
    expected.splice(7..10, ["  search    text \"receipt\"  limit 5"]);
    let expected = expected
        .join("\n")
        .replace(r#"name "sammy-probe""#, "name (none)")
        .replace("a-3  mail.read", "a-3  mail.search");
    assert_eq!(shown(&[search]), format!("{expected}\n"));
}

#[test]
fn oc12_inert_text() {
    let long = "a".repeat(400);
    let cut = format!("{}...", "a".repeat(320));
    let cases: [(&str, &str); 9] = [
        ("\u{1b}[2J", r"\u{1b}[2J"),
        ("a\r\nb", r"a\u{d}\u{a}b"),
        ("a\u{202e}b", r"a\u{202e}b"),
        ("a\u{200b}b", r"a\u{200b}b"),
        ("a\u{0}b", r"a\u{0}b"),
        ("a\"b", r"a\u{22}b"),
        ("a\\b", r"a\u{5c}b"),
        (
            "x\n  answer    approve a-9",
            r"x\u{a} \u{20}answer \u{20}\u{20}\u{20}approve a-9",
        ),
        (long.as_str(), cut.as_str()),
    ];
    for (value, expected) in cases {
        assert_eq!(owner::inert(value), expected, "{value:?}");
        for member in [
            "subject",
            "sender_name",
            "sender_address",
            "claimed_name",
            "account",
        ] {
            let display = shown(&[read_line_of(|pending| pending[member] = value.into())]);
            assert_eq!(display.lines().count(), 11, "{member} {value:?}");
            assert!(display.contains(&format!("\"{expected}\"")), "{display}");
            assert!(!display.contains(['\u{1b}', '\r', '\u{202e}', '\u{200b}', '\0']));
        }
        let display = shown(&[read_line_of(|pending| {
            pending["operation"] = "mail.search".into();
            pending["search_text"] = value.into();
            pending["limit"] = 5.into();
        })]);
        assert_eq!(display.lines().count(), 9, "{value:?}");
        assert!(
            display.contains(&format!("text \"{expected}\"")),
            "{display}"
        );
    }
    // Letters of any script stay; letters drawn blank do not.
    assert_eq!(owner::inert("Å β 漢"), "Å β 漢");
    for (blank, written) in [
        ('\u{115f}', r"\u{115f}"),
        ('\u{1160}', r"\u{1160}"),
        ('\u{3164}', r"\u{3164}"),
        ('\u{ffa0}', r"\u{ffa0}"),
        ('\u{13441}', r"\u{13441}"),
        ('\u{13442}', r"\u{13442}"),
        // Nor do those drawn as the quote that closes the field.
        ('\u{2ba}', r"\u{2ba}"),
        ('\u{2ee}', r"\u{2ee}"),
    ] {
        assert_eq!(owner::inert(&blank.to_string()), written);
    }
    // Whatever the character, what is shown is a letter or a digit, or ASCII that cannot act.
    for character in '\0'..=char::MAX {
        for c in owner::inert(&character.to_string()).chars() {
            assert!(
                c == ' ' || c.is_alphanumeric() || (c.is_ascii_punctuation() && c != '"'),
                "{character:?}"
            );
        }
    }
}

#[test]
fn oc13_what_the_owner_types() {
    let (sent, screen, ended) = typed(&[
        "list",
        "  approve a-1  ",
        "deny a-2",
        "revoke",
        "reload",
        "help",
        "",
        "approve",
        "approve 1",
        "hello 1 x",
        "quit",
    ]);
    assert_eq!(sent, "list\napprove a-1\ndeny a-2\nrevoke\nreload\n");
    assert_eq!(
        screen,
        format!(
            "list\napprove <id>\ndeny <id>\nrevoke\nreload\nscope\nclient add <name> [expires=<days>]\n\
             client list\nclient revoke <name>\nquit\nhelp\n{}",
            "not a command; type help\n".repeat(4)
        )
    );
    assert_eq!(ended, Ended::Finished);
}

#[test]
fn oc14_a_service_that_misbehaves() {
    let unreadable = "(unreadable line from the service)\n";
    for line in [
        "not json",
        "[]",
        r#"{"ok":"revoke","more":1}"#,
        r#"{"closed":{"id":"a-1","why":"because"}}"#,
        r#"{"pending":{"id":"a-1"}}"#,
        r#"{"error":"other"}"#,
    ] {
        assert_eq!(shown(&[line.to_owned()]), unreadable, "{line}");
    }
    assert_eq!(
        shown(&[r#"{"closed":{"id":"a-0\u001b","why":"revoked"}}"#.to_owned()]),
        "closed (invalid): revoked\n"
    );
    let display = shown(&[read_line_of(|pending| {
        pending["id"] = "a-01".into();
        pending["caller"] = "local-\u{1b}".into();
        pending["rule"] = "two words".into();
        pending["message_id"] = "a b".into();
    })]);
    assert_eq!(display.lines().count(), 11);
    assert!(display.starts_with("approval (invalid)  mail.read\n"));
    assert_eq!(display.matches("(invalid)").count(), 6, "{display}");
    let others = [
        r#"{"ok":"approve","id":"a-1"}"#,
        r#"{"ok":"deny","id":"a-2"}"#,
        r#"{"error":"not_pending"}"#,
        r#"{"ok":"revoke"}"#,
        r#"{"ok":"reload","result":"installed"}"#,
        r#"{"ok":"reload","result":"unchanged"}"#,
        r#"{"ok":"reload","result":"locked"}"#,
        r#"{"ok":"list","count":2}"#,
        r#"{"closed":{"id":"a-3","why":"policy_changed"}}"#,
    ];
    assert_eq!(
        shown(&others.map(str::to_owned)),
        "approved a-1\ndenied a-2\nnot waiting\nrevoked: no policy in force\n\
         reload: installed\nreload: unchanged\nreload: no policy in force\n2 waiting\n\
         closed a-3: policy_changed\n"
    );
}

/// CG25, spec 011: the sixth reason of a `closed` line; anything else is still OC14's
/// misbehaving service.
#[test]
fn cg25_the_sixth_reason() {
    assert_eq!(
        shown(&[r#"{"closed":{"id":"a-1","why":"caller_gone"}}"#.to_owned()]),
        "closed a-1: caller_gone\n"
    );
    assert_eq!(
        shown(&[r#"{"closed":{"id":"a-1","why":"caller_left"}}"#.to_owned()]),
        "(unreadable line from the service)\n"
    );
}

#[test]
fn oc15_ending() {
    // The end of the owner's input.
    assert_eq!(typed(&[]).2, Ended::Finished);
    // The service's end closing first, with the owner still there.
    let run = |lines: &[&str]| {
        let (mut to_owner, from_service) = pipe();
        for line in lines {
            let _ = to_owner.write_all(format!("{line}\n").as_bytes());
        }
        drop(to_owner);
        let (keyboard, input) = pipe();
        let mut screen = Screen::default();
        let ended = owner::run(
            BufReader::new(input),
            &mut screen,
            from_service,
            io::sink(),
            || {},
        );
        drop(keyboard);
        (ended, screen.text())
    };
    assert_eq!(run(&[HELLO]).0, Ended::ServiceClosed);
    assert_eq!(run(&[]).0, Ended::KeyRefused);
    assert_eq!(
        run(&[r#"{"error":"busy"}"#]),
        (
            Ended::Busy,
            "another owner interface is attached\n".to_owned()
        )
    );
}

#[test]
fn oc16_the_whole_loop() {
    let rig = rig("example");
    let (to_service, from_owner) = pipe();
    let (mut to_owner, from_service) = pipe();
    let screen = Screen::default();
    let (mut keyboard, input) = pipe();

    let service = Arc::clone(&rig.service);
    // The service's side, as the endpoint's loop drives a session.
    let serving = thread::spawn(move || {
        let mut session = Session::new(service.owner_port(), &key(), || Err(()));
        let mut buffer = Vec::new();
        let started = Instant::now();
        loop {
            assert!(started.elapsed() < PATIENCE);
            let mut lines = Vec::new();
            match from_owner.chunks.recv_timeout(Duration::from_millis(5)) {
                Ok(chunk) => buffer.extend(chunk),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            while let Some(end) = buffer.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = buffer.drain(..=end).collect();
                lines.extend(session.handle_line(&line[..end]).lines);
            }
            lines.extend(session.events());
            for line in lines {
                let _ = to_owner.write_all(format!("{line}\n").as_bytes());
            }
        }
    });

    let mut to_service = to_service;
    let _ = to_service.write_all(format!("{}\n", owner::greeting(key().hex())).as_bytes());
    let terminal = screen.clone();
    let running = thread::spawn(move || {
        let mut screen = terminal;
        let sending = Arc::new(Mutex::new(Some(to_service)));
        let finishing = Arc::clone(&sending);
        owner::run(
            BufReader::new(input),
            &mut screen,
            from_service,
            Shared(sending),
            move || {
                drop(
                    finishing
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .take(),
                )
            },
        )
    });

    // The call starts once the interface is attached.
    let started = Instant::now();
    let mut seen = 0;
    while rig.audit.of("owner_attached").is_empty() {
        assert!(started.elapsed() < PATIENCE);
        seen = rig.service.owner_port().changes(seen);
    }
    let waiting = start(
        &rig.service,
        1,
        &call_with(
            "16",
            "mail.read",
            harness::READ_ARGUMENTS,
            &meta(Some(("sammy-probe", "0.0.0"))),
        ),
    );
    while !screen.text().contains("answer    approve a-1") {
        assert!(started.elapsed() < PATIENCE, "{}", screen.text());
        seen = rig.service.owner_port().changes(seen);
    }
    let _ = keyboard.write_all(b"approve a-1\n");
    let reply = waiting.json();
    assert_eq!(structured(&reply)["message"]["id"], "p-receipt-06");
    assert_eq!(rig.spy().reads(), 1);
    let _ = keyboard.write_all(b"quit\n");
    assert_eq!(running.join().expect("the owner's side"), Ended::Finished);
    serving.join().expect("the service's side");
    assert!(
        screen.text().contains("approved a-1\n"),
        "{}",
        screen.text()
    );
}

struct Shared(Arc<Mutex<Option<PipeWriter>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            Some(writer) => writer.write(bytes),
            None => Ok(bytes.len()),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// Clients (spec 012, contracts/clients-and-tokens.md §1 and §2)
// ---------------------------------------------------------------------------------------------

#[test]
fn ct_the_three_commands_are_typed() {
    let (sent, shown, ended) = typed(&[
        "client add laptop-agent",
        "client list",
        "client revoke laptop-agent",
        "client add Upper",
        "client revoke -x",
        "client",
        "client add",
        "client add a b",
        "quit",
    ]);
    assert_eq!(
        sent,
        "client add laptop-agent\nclient list\nclient revoke laptop-agent\n"
    );
    assert_eq!(
        shown,
        "client refused: bad_name\nclient refused: bad_name\n\
         not a command; type help\nnot a command; type help\nnot a command; type help\n"
    );
    assert_eq!(ended, Ended::Finished);
    let (_, help, _) = typed(&["help", "quit"]);
    for line in [
        "client add <name> [expires=<days>]",
        "client list",
        "client revoke <name>",
    ] {
        assert!(help.lines().any(|l| l == line), "{help}");
    }
}

#[test]
fn ct_an_expiry_is_typed_after_the_name() {
    let (sent, shown, _) = typed(&[
        "client add laptop-agent expires=1",
        "client add other expires=3650",
        "client add a expires=0",
        "client add a expires=3651",
        "client add a expires=",
        "client add A expires=1",
        "client add a expires=1 more",
        "client add expires=1",
        "quit",
    ]);
    assert_eq!(
        sent,
        "client add laptop-agent expires=1\nclient add other expires=3650\n"
    );
    assert_eq!(
        shown,
        "client refused: bad_expiry\nclient refused: bad_expiry\nclient refused: bad_expiry\n\
         client refused: bad_name\nnot a command; type help\nclient refused: bad_name\n"
    );
}

/// The closing of a request whose client's token expired is told in the owner's words.
#[test]
fn ct_an_expired_client_is_told_as_the_reason() {
    assert_eq!(
        shown(&[r#"{"closed":{"id":"a-1","why":"credential_expired"}}"#.to_owned()]),
        "closed a-1: credential_expired\n"
    );
}

#[test]
fn ct_their_replies_are_shown_and_the_token_once() {
    let token = sammy::clients::token_of(&"a".repeat(64));
    let added = json!({ "ok": "client_added", "name": "laptop-agent", "token": token });
    let text = shown(&[added.to_string()]);
    assert_eq!(
        text,
        format!("client laptop-agent added\n{token}\nshown once; it cannot be shown again\n")
    );
    assert_eq!(text.matches(&token).count(), 1);
    let listed = json!({ "ok": "clients", "clients": [
        { "name": "a", "registered_at": "2026-12-24T10:00:00Z",
          "expires_at": "never", "last_used": "not since start" },
        { "name": "b", "registered_at": "2026-12-24T10:00:01Z",
          "expires_at": "2027-01-23T10:00:01Z", "last_used": "2026-12-24T11:00:00Z" },
    ] });
    assert_eq!(
        shown(&[listed.to_string()]),
        "a  registered 2026-12-24T10:00:00Z  expires never  last used not since start\n\
         b  registered 2026-12-24T10:00:01Z  expires 2027-01-23T10:00:01Z  \
         last used 2026-12-24T11:00:00Z\n"
    );
    // Neither column takes a word the service does not say.
    let odd = json!({ "ok": "clients", "clients": [
        { "name": "a", "registered_at": "2026-12-24T10:00:00Z",
          "expires_at": "not since start", "last_used": "never" },
    ] });
    assert_eq!(
        shown(&[odd.to_string()]),
        "a  registered 2026-12-24T10:00:00Z  expires (invalid)  last used (invalid)\n"
    );
    let none = json!({ "ok": "clients", "clients": [] });
    assert_eq!(shown(&[none.to_string()]), "no clients\n");
    let revoked = json!({ "ok": "client_revoked", "name": "a", "closed": 2 });
    assert_eq!(
        shown(&[revoked.to_string()]),
        "client a revoked; waiting requests closed: 2\n"
    );
    assert_eq!(
        shown(&[r#"{"closed":{"id":"a-1","why":"client_revoked"}}"#.to_owned()]),
        "closed a-1: client_revoked\n"
    );
    // What is not of the form is not shown.
    let forged = json!({ "ok": "client_added", "name": "a", "token": "sammy1-\u{1b}[2J" });
    let text = shown(&[forged.to_string()]);
    assert!(!text.contains('\u{1b}'), "{text:?}");
}

#[test]
fn ct_each_refusal_word_is_shown() {
    for word in [
        "bad_name",
        "name_taken",
        "too_many_clients",
        "no_such_client",
        "http_off",
        "store_failed",
        "bad_expiry",
    ] {
        assert_eq!(
            shown(&[json!({ "error": word }).to_string()]),
            format!("client refused: {word}\n")
        );
    }
}

#[test]
fn fr034_a_waiting_remote_request_names_its_client() {
    let rig = rig("example");
    let mut session = attached(&rig.service, "example");
    let _waiting: Waiting = start(&rig.service, 1, &default_read("1"));
    await_pending(&rig.service, 1);
    let mut line = tell(&mut session, "list").remove(0);
    line["pending"]["caller"] = json!("remote-laptop-agent");
    line["pending"]["verified"] = json!("remote endpoint, remote profile, client token");
    let text = shown(&[line.to_string()]);
    assert!(
        text.contains(
            "  caller    remote-laptop-agent  remote client laptop-agent  \
             (verified: remote endpoint, remote profile, client token)\n"
        ),
        "{text}"
    );
    // The two do not mix.
    line["pending"]["verified"] = json!(VERIFIED);
    assert!(shown(&[line.to_string()]).contains("(verified: (invalid))"));
}
