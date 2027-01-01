//! What the owner sees of the owner scope (spec 015, contracts/owner-view.md; rows SV01 to
//! SV10 of contracts/scenario-matrix.md), and that a caller sees none of it. All data is
//! synthetic.

mod harness;
mod support;

use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use harness::clock::ManualClock;
use harness::owner::{attached, await_pending, start, tell};
use harness::scope::{self, document, rig, rig_with, store};
use harness::{
    HostWith, Rig, Sink, WAIT_MS, call, line, list, read, read_of, request, search, send,
};
use sammy::control::Session;
use sammy::owner::{self, Ended};
use sammy_core::{
    Authorized, CountRequest, ForOwner, ItemCount, MailError, MailProvider, MessageSummary,
    ReadRequest, ReadResult, SearchRequest, SearchResult,
};
use sammy_mail_memory::MemoryProvider;
use serde_json::{Value, json};

/// The members of a `pending` object: the nineteen of spec 006 and the three of spec 015.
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

// ---------------------------------------------------------------------------------------------
// A provider whose counts the test chooses
// ---------------------------------------------------------------------------------------------

/// How `count` answers.
#[derive(Clone)]
enum Counting {
    /// As the synthetic store counts.
    Store,
    /// A number nothing else in a run writes, so that a leak of it is found.
    Is(u64),
    Fails(MailError),
    /// Eight, after moving the service's clock by this many milliseconds.
    Takes(u64, Arc<OnceLock<Arc<ManualClock>>>),
}

struct Counted {
    inner: MemoryProvider,
    how: Counting,
}

impl Counted {
    fn new(how: Counting) -> Self {
        Self {
            inner: MemoryProvider::new(store()),
            how,
        }
    }
}

impl MailProvider for Counted {
    fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.inner.search(given)
    }

    fn read(&self, given: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.inner.read(given)
    }

    fn preview(&self, given: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.inner.preview(given)
    }

    fn count(&self, given: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        match &self.how {
            Counting::Store => self.inner.count(given),
            Counting::Is(n) => Ok(ItemCount::new(*n)),
            Counting::Fails(error) => Err(*error),
            Counting::Takes(ms, clock) => {
                clock.get().expect("the clock is set").advance(*ms);
                Ok(ItemCount::new(8))
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------

fn closing(revision: Value, kind: Value, marker: Value, mailboxes: u64) -> Value {
    json!({ "ok": "scope", "revision": revision, "kind": kind, "marker": marker,
            "mailboxes": mailboxes })
}

fn mailbox(alias: &str, account: &str, mailbox: &str, count: Value, why: Value) -> Value {
    json!({ "mailbox": { "alias": alias, "account": account, "mailbox": mailbox,
                         "count": count, "why": why } })
}

/// The lines of the word `scope`.
fn scope_of<P: MailProvider>(rig: &Rig<P>) -> Vec<Value> {
    let mut owner = attached(&rig.service, "example");
    tell(&mut owner, "scope")
}

/// The provider was asked nothing at all.
#[track_caller]
fn untouched<P: MailProvider>(rig: &Rig<P>) {
    let spy = rig.spy();
    assert_eq!((spy.calls(), spy.previews(), spy.counts()), (0, 0, 0));
}

fn of(mailbox: &str, id: &str) -> String {
    read("1", &read_of(mailbox, id))
}

/// A document of `fixtures/scope/` with the effect of its `search` rule replaced.
fn asking_to_search(name: &str) -> String {
    let mut value = support::json(document(name));
    let rule = value["rules"]
        .as_array_mut()
        .expect("rules")
        .iter_mut()
        .find(|rule| rule["id"] == "search")
        .expect("the search rule");
    rule["effect"] = "ask".into();
    value.to_string()
}

fn search_line() -> String {
    search(
        "1",
        r#"{"mailbox":"personal-inbox","subject_contains":"invoice","limit":5}"#,
    )
}

/// The waiting `pending` line of one call, then approves it and gives the reply.
fn waiting_line<P>(rig: &Rig<P>, request: &str) -> (Value, String)
where
    P: MailProvider + Send + Sync + 'static,
{
    let mut owner = attached(&rig.service, "example");
    let waiting = start(&rig.service, 1, request);
    let (id, _) = await_pending(&rig.service, 1).remove(0);
    let events = owner.events();
    assert_eq!(events.len(), 1, "{events:?}");
    let pending = support::json(&events[0])["pending"].clone();
    let mut members: Vec<&str> = pending
        .as_object()
        .expect("a pending object")
        .keys()
        .map(String::as_str)
        .collect();
    members.sort_unstable();
    let mut expected = MEMBERS.to_vec();
    expected.sort_unstable();
    assert_eq!(members, expected);
    tell(&mut owner, &format!("approve {id}"));
    (pending, waiting.reply())
}

/// The three members of spec 015.
fn three(pending: &Value) -> Value {
    json!([
        pending["scope_kind"],
        pending["scope_marker"],
        pending["scope_count"]
    ])
}

// ---------------------------------------------------------------------------------------------
// The leak test, first: the owner sees the marker and the count, and nobody else does
// ---------------------------------------------------------------------------------------------

#[test]
fn sv06_the_marker_and_the_count_are_on_the_owners_endpoint_and_nowhere_a_caller_or_the_log_can_see()
 {
    const COUNT: u64 = 424_242;
    let rig = rig_with(
        document("policy-mark-ask.json"),
        Counted::new(Counting::Is(COUNT)),
    );
    let mut owner = attached(&rig.service, "example");
    let mut replies = Vec::new();
    let mut ask = |request: &str| {
        let reply = line(&send(&rig.service, request)).to_owned();
        replies.push(reply);
    };
    ask(&list("1"));
    ask(&search_line());
    ask(&of("personal-inbox", "hid-01"));
    // The owner's words as MCP methods and tools are refused as `approve` is (VA08).
    for method in ["scope", "approve"] {
        ask(&request("1", method, &harness::default_meta()));
    }
    for name in ["scope", "approve"] {
        ask(&call("1", name, "{}"));
    }
    let codes: Vec<(i64, String)> = replies[3..]
        .iter()
        .map(|reply| harness::protocol_error(&support::json(reply)))
        .collect();
    assert_eq!(codes[0], codes[1], "the method");
    assert_eq!(codes[2], codes[3], "the tool");

    let mut owner_lines = tell(&mut owner, "scope");
    let waiting = start(&rig.service, 2, &of("personal-inbox", "in-07"));
    let (id, _) = await_pending(&rig.service, 1).remove(0);
    owner_lines.extend(owner.events().iter().map(|line| support::json(line)));
    tell(&mut owner, &format!("approve {id}"));
    replies.push(waiting.reply());

    // The positive control: the owner does see both.
    let seen = Value::Array(owner_lines).to_string();
    assert!(seen.contains(&COUNT.to_string()), "{seen}");
    assert!(seen.contains(r#""marker":"ai-ok""#), "{seen}");
    assert!(seen.contains(r#""scope_marker":"ai-ok""#), "{seen}");

    let diagnostics = rig.diagnostics().join("\n");
    let audit = rig.audit.text();
    for (place, text) in replies
        .iter()
        .map(|reply| ("an MCP answer", reply.as_str()))
        .chain([
            ("a diagnostic", diagnostics.as_str()),
            ("the audit log", audit.as_str()),
        ])
    {
        for secret in [
            &COUNT.to_string(),
            "ai-ok",
            "scope_",
            "\"count\"",
            "\"marker\"",
        ] {
            assert!(!text.contains(secret), "{place} holds {secret}: {text}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// SV01, SV02, SV10: the word `scope`
// ---------------------------------------------------------------------------------------------

#[test]
fn sv01_with_no_owner_scope_the_word_says_none_and_asks_no_provider() {
    let rig = rig("policy-none.json");
    assert_eq!(
        scope_of(&rig),
        [closing(json!(1), Value::Null, Value::Null, 0)]
    );
    untouched(&rig);
}

#[test]
fn sv02_the_word_gives_the_scope_and_the_count_of_each_binding() {
    let marked = rig("policy-mark.json");
    assert_eq!(
        scope_of(&marked),
        [
            mailbox("personal-inbox", "personal", "Inbox", json!(8), Value::Null),
            mailbox("work-inbox", "work", "Inbox", json!(1), Value::Null),
            closing(json!(1), json!("mark"), json!("ai-ok"), 2),
        ]
    );
    assert_eq!(marked.spy().counts(), 2);
    assert_eq!((marked.spy().calls(), marked.spy().previews()), (0, 0));

    let kept = rig("policy-container.json");
    assert_eq!(
        scope_of(&kept),
        [
            mailbox("personal-ai", "personal", "AI", json!(3), Value::Null),
            closing(json!(1), json!("container"), json!("AI"), 1),
        ]
    );
}

#[test]
fn sv02_a_count_that_cannot_be_made_says_why_in_a_fixed_word() {
    for (error, why) in [
        (MailError::Unsupported, "unsupported"),
        (MailError::Unavailable, "unavailable"),
        (MailError::ProviderFailure, "unavailable"),
        (MailError::PermissionRequired, "unavailable"),
        (MailError::UnknownMailbox, "unavailable"),
    ] {
        let rig = rig_with(
            document("policy-mark.json"),
            Counted::new(Counting::Fails(error)),
        );
        assert_eq!(
            scope_of(&rig)[0],
            mailbox(
                "personal-inbox",
                "personal",
                "Inbox",
                Value::Null,
                json!(why)
            ),
            "{error:?}"
        );
    }
    // A host that applies no marker is not asked to count.
    let rig = Rig::new(
        scope::engine(document("policy-mark.json")),
        MemoryProvider::new(store()),
        HostWith::ready(),
        Sink::default(),
        WAIT_MS,
    );
    let lines = scope_of(&rig);
    assert_eq!(
        lines[1],
        mailbox(
            "work-inbox",
            "work",
            "Inbox",
            Value::Null,
            json!("unsupported")
        )
    );
    untouched(&rig);
}

#[test]
fn sv10_after_revoke_there_is_no_policy_and_no_count() {
    let rig = rig("policy-mark.json");
    let mut owner = attached(&rig.service, "example");
    tell(&mut owner, "revoke");
    assert_eq!(
        tell(&mut owner, "scope"),
        [closing(Value::Null, Value::Null, Value::Null, 0)]
    );
    untouched(&rig);
}

#[test]
fn sv08_neither_the_word_nor_a_count_is_recorded() {
    let rig = rig("policy-mark-ask.json");
    let mut owner = attached(&rig.service, "example");
    let before = rig.audit.records().len();
    tell(&mut owner, "scope");
    tell(&mut owner, "scope");
    assert_eq!(rig.audit.records().len(), before);
    let waiting = start(&rig.service, 1, &of("personal-inbox", "in-07"));
    let (id, _) = await_pending(&rig.service, 1).remove(0);
    tell(&mut owner, &format!("approve {id}"));
    waiting.reply();
    let events: Vec<String> = rig.audit.records()[before..]
        .iter()
        .map(|record| record["event"].as_str().expect("an event").to_owned())
        .collect();
    assert_eq!(events, ["approval_requested", "approval_answered", "call"]);
}

/// 64 bindings: the most a policy may have.
fn many_bindings() -> String {
    let aliases: Vec<String> = (0..64).map(|n| format!("box-{n}")).collect();
    let mailboxes: Vec<Value> = aliases
        .iter()
        .map(|alias| json!({ "alias": alias, "account": "personal", "mailbox": alias }))
        .collect();
    json!({
        "schema": 1, "revision": 1, "profile": "local",
        "owner_scope": { "kind": "mark", "marker": "ai-ok" },
        "mailboxes": mailboxes,
        "rules": [{ "id": "read", "operation": "mail.read", "effect": "allow" }],
    })
    .to_string()
}

#[test]
fn sv09_no_count_is_started_thirty_seconds_after_the_word() {
    let clock = Arc::new(OnceLock::new());
    let rig = rig_with(
        &many_bindings(),
        Counted::new(Counting::Takes(1_000, Arc::clone(&clock))),
    );
    clock.set(Arc::clone(&rig.clock)).ok().expect("set once");
    let lines = scope_of(&rig);
    assert_eq!(lines.len(), 65);
    // Started at 0, 1, ... 29 seconds; at 30 seconds no more is started.
    for (n, line) in lines[..64].iter().enumerate() {
        let (count, why) = if n < 30 {
            (json!(8), Value::Null)
        } else {
            (Value::Null, json!("not_counted"))
        };
        let name = format!("box-{n}");
        assert_eq!(line, &mailbox(&name, "personal", &name, count, why));
    }
    assert_eq!(rig.spy().counts(), 30);
}

// ---------------------------------------------------------------------------------------------
// SV03 to SV05: an approval
// ---------------------------------------------------------------------------------------------

#[test]
fn sv03_the_pending_object_has_twenty_two_members() {
    let scoped = rig("policy-mark-ask.json");
    let (pending, _) = waiting_line(&scoped, &of("personal-inbox", "in-07"));
    assert_eq!(three(&pending), json!(["mark", "ai-ok", 8]));
    assert_eq!(scoped.spy().counts(), 1);

    // A search that is asked about has the scope and its binding's count too.
    let search = rig_with(
        &asking_to_search("policy-mark.json"),
        MemoryProvider::new(store()),
    );
    let (pending, _) = waiting_line(&search, &search_line());
    assert_eq!(pending["operation"], "mail.search");
    assert_eq!(three(&pending), json!(["mark", "ai-ok", 8]));

    // Without a scope all three are null and nothing is counted.
    let none = rig_with(
        &scope::without_scope(document("policy-mark-ask.json")),
        MemoryProvider::new(store()),
    );
    let (pending, _) = waiting_line(&none, &of("personal-inbox", "in-07"));
    assert_eq!(three(&pending), json!([null, null, null]));
    assert_eq!(none.spy().counts(), 0);
}

#[test]
fn sv04_a_count_that_fails_asks_the_owner_all_the_same_and_the_caller_sees_no_difference() {
    let exchange = |how: Counting| {
        let rig = rig_with(document("policy-mark-ask.json"), Counted::new(how));
        let (pending, reply) = waiting_line(&rig, &of("personal-inbox", "in-07"));
        let records: Vec<Value> = rig
            .audit
            .records()
            .into_iter()
            .map(|mut record| {
                let members = record.as_object_mut().expect("a record");
                members.remove("seq");
                members.remove("time");
                record
            })
            .collect();
        (pending["scope_count"].clone(), reply, records)
    };
    let (count, reply, records) = exchange(Counting::Store);
    assert_eq!(count, 8);
    let (failed, same_reply, same_records) = exchange(Counting::Fails(MailError::Unavailable));
    assert_eq!(failed, Value::Null);
    assert_eq!(reply, same_reply);
    assert_eq!(records, same_records);
}

#[test]
fn sv05_an_out_of_scope_or_unknown_read_causes_no_count() {
    let rig = rig("policy-mark-ask.json");
    let mut owner = attached(&rig.service, "example");
    for id in ["hid-01", "nope-01"] {
        let reply = line(&send(&rig.service, &of("personal-inbox", id))).to_owned();
        assert_eq!(
            harness::tool_error(&support::json(&reply)),
            json!({ "code": "unknown_message" })
        );
    }
    assert!(owner.events().is_empty());
    assert_eq!(rig.spy().previews(), 2);
    assert_eq!(rig.spy().counts(), 0);
}

#[test]
fn sv05_nothing_is_counted_when_nobody_can_be_asked() {
    let rig = rig_with(
        &asking_to_search("policy-mark.json"),
        MemoryProvider::new(store()),
    );
    let reply = line(&send(&rig.service, &search_line())).to_owned();
    assert_eq!(
        harness::tool_error(&support::json(&reply)),
        json!({ "code": "denied" })
    );
    untouched(&rig);
}

/// What an agent can make the mail source do before any approval: one count for each request put
/// before the owner, so for a remote client no more than that bound, and none beyond it.
#[cfg(unix)]
#[test]
fn sv05_a_remote_client_causes_no_more_counts_than_requests_the_owner_is_asked_about() {
    use sammy::limits::ASKED_PER_MINUTE;

    let rules = r#"[{"id": "remote-search", "operation": "mail.search", "effect": "ask",
       "mailboxes": ["personal-inbox"]}]"#;
    let document = document("policy-mark.json").replacen(
        r#""rules": ["#,
        &format!(r#""remote": {{"rules": {rules}}}, "rules": ["#),
        1,
    );
    let remote = harness::remote::Remote::over_host(
        &document,
        harness::process::TempDir::new(),
        MemoryProvider::new(store()),
        scope::host(),
    );
    let token = remote.register("laptop-agent");
    let _owner = remote.owner();
    for n in 1..=ASKED_PER_MINUTE {
        let connection = harness::remote::Connection::send(
            &remote.socket(),
            &harness::remote::frame(&token, search_line().as_bytes()),
        );
        await_pending(remote.service(), 1);
        drop(connection);
        await_pending(remote.service(), 0);
        assert_eq!(remote.rig.spy().counts(), n as u64);
    }
    for _ in 0..3 {
        assert_eq!(remote.call(&token, &search_line()).word, "limit");
    }
    assert_eq!(remote.rig.spy().counts(), ASKED_PER_MINUTE as u64);
    assert_eq!(remote.rig.spy().calls(), 0);
}

// ---------------------------------------------------------------------------------------------
// SV07: what the console shows
// ---------------------------------------------------------------------------------------------

/// The reading end of a pipe in memory.
struct Chunks(Receiver<Vec<u8>>, Vec<u8>);

impl Read for Chunks {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.1.is_empty() {
            self.1 = self.0.recv().unwrap_or_default();
        }
        let count = self.1.len().min(buffer.len());
        buffer[..count].copy_from_slice(&self.1[..count]);
        self.1.drain(..count);
        Ok(count)
    }
}

/// What the owner sees of these lines from the service, after the line that says it is
/// attached.
fn shown(lines: &[Value]) -> String {
    let (sender, chunks): (Sender<Vec<u8>>, _) = channel();
    let hello = json!({ "ok": "hello", "device": "d", "wait_s": 45 });
    for line in std::iter::once(&hello).chain(lines) {
        sender
            .send(format!("{line}\n").into_bytes())
            .expect("a reader");
    }
    let open = Arc::new(Mutex::new(Some(sender)));
    let closing = Arc::clone(&open);
    let mut screen = Vec::new();
    let ended = owner::run(
        io::empty(),
        &mut screen,
        Chunks(chunks, Vec::new()),
        io::sink(),
        move || {
            closing
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
        },
    );
    assert_eq!(ended, Ended::Finished);
    let text = String::from_utf8(screen).expect("UTF-8");
    text.strip_prefix("attached to d; requests wait 45 s\n")
        .expect("attached")
        .to_owned()
}

#[test]
fn sv07_the_console_shows_the_scope_as_the_contract_writes_it() {
    assert_eq!(
        shown(&[closing(json!(7), Value::Null, Value::Null, 0)]),
        "owner scope: none (policy revision 7)\n"
    );
    assert_eq!(
        shown(&[
            mailbox("personal-inbox", "personal", "Inbox", json!(3), Value::Null),
            mailbox(
                "work-inbox",
                "work",
                "Inbox",
                Value::Null,
                json!("unavailable")
            ),
            closing(json!(8), json!("mark"), json!("ai-ok"), 2),
        ]),
        "owner scope: mark \"ai-ok\" (policy revision 8)\n  \
         personal-inbox  3 in scope, counted by the mail source\n  \
         work-inbox      count unavailable\n"
    );
    assert_eq!(
        shown(&[closing(Value::Null, Value::Null, Value::Null, 0)]),
        "owner scope: no policy in force\n"
    );
    // A closing line that does not match its mailbox lines is not believed.
    assert_eq!(
        shown(&[closing(json!(8), json!("mark"), json!("ai-ok"), 2)]),
        "(unreadable line from the service)\n"
    );
}

#[test]
fn sv07_each_approval_shows_the_scope_after_the_rule() {
    let line = |operation: &str, kind: Value, marker: Value, count: Value| {
        let read = operation == "mail.read";
        let when = |value: &str| if read { json!(value) } else { Value::Null };
        json!({ "pending": {
            "id": "a-1", "operation": operation, "caller": "local-1",
            "verified": "local socket, same operating system user",
            "claimed_name": null, "claimed_version": null, "device": "d",
            "alias": "personal-inbox", "account": "personal", "mailbox": "Inbox",
            "rule": "read", "revision": 8,
            "message_id": when("in-07"), "sender_name": when("A"),
            "sender_address": when("a@example.invalid"), "subject": when("S"),
            "received_at": when("2026-11-05T18:30:00Z"),
            "search_text": if read { Value::Null } else { json!("invoice") },
            "limit": if read { Value::Null } else { json!(5) },
            "scope_kind": kind, "scope_marker": marker, "scope_count": count,
        } })
    };
    for (operation, kind, marker, count, expected) in [
        (
            "mail.read",
            json!("mark"),
            json!("ai-ok"),
            json!(3),
            "  owner scope: mark \"ai-ok\"; 3 in scope in this mailbox; this message carries it",
        ),
        (
            "mail.search",
            json!("container"),
            json!("AI"),
            json!(3),
            "  owner scope: container \"AI\"; 3 in scope in this mailbox",
        ),
        (
            "mail.read",
            json!("mark"),
            json!("ai-ok"),
            Value::Null,
            "  owner scope: mark \"ai-ok\"; count unavailable; this message carries it",
        ),
        (
            "mail.read",
            Value::Null,
            Value::Null,
            Value::Null,
            "  owner scope: none",
        ),
    ] {
        let display = shown(&[line(operation, kind, marker, count)]);
        let lines: Vec<&str> = display.lines().collect();
        let rule = lines
            .iter()
            .position(|line| line.starts_with("  rule  "))
            .expect("the rule line");
        assert_eq!(lines[rule + 1], expected, "{display}");
    }
}

/// The word is the owner's alone: a connection that has not given the key is told nothing.
#[test]
fn sv06_the_word_before_the_greeting_tells_nothing() {
    let rig = rig("policy-mark.json");
    let key = harness::owner::key();
    let mut session = Session::new(rig.service.owner_port(), &key, || Err(()));
    let step = session.handle_line(b"scope");
    assert!(step.lines.is_empty());
    assert!(step.close);
    untouched(&rig);
}

#[test]
fn sv07_a_hostile_marker_is_shown_as_inert_text() {
    // Quotes, a reversing override, an escape sequence written out, a forged second line
    // padded by spaces: 256 characters in all, the most a policy accepts.
    let mut marker = "a\"b\\ \u{202e}\u{200b}[31m  owner scope: none".to_owned();
    let filled = marker.chars().count();
    marker.extend(std::iter::repeat_n('x', 256 - filled));
    let mut value = support::json(document("policy-mark.json"));
    value["owner_scope"]["marker"] = marker.clone().into();
    let rig = rig_with(&value.to_string(), MemoryProvider::new(store()));
    let lines = scope_of(&rig);
    assert_eq!(lines[2]["marker"], marker);
    let display = shown(&lines);
    let expected = owner::inert(&marker);
    assert_eq!(display.lines().count(), 3, "{display}");
    assert!(display.starts_with(&format!("owner scope: mark \"{expected}\" (")));
    assert!(!display.contains(['\u{202e}', '\u{200b}', '\u{1b}']));
    assert_eq!(display.matches('"').count(), 2);

    // The same in an approval.
    let mut value = support::json(document("policy-mark-ask.json"));
    value["owner_scope"]["marker"] = marker.clone().into();
    value["rules"]
        .as_array_mut()
        .expect("rules")
        .iter_mut()
        .find(|rule| rule["id"] == "search")
        .expect("the search rule")["effect"] = "ask".into();
    let rig = rig_with(&value.to_string(), MemoryProvider::new(store()));
    let (pending, _) = waiting_line(&rig, &search_line());
    assert_eq!(pending["scope_marker"], marker);
    let display = shown(&[json!({ "pending": pending })]);
    assert!(
        display.contains(&format!("\n  owner scope: mark \"{expected}\"; 0 in scope")),
        "{display}"
    );
    assert!(!display.contains(['\u{202e}', '\u{200b}', '\u{1b}']));
}

#[test]
fn sv_the_owner_types_the_word_and_help_lists_it() {
    let (sender, chunks) = channel::<Vec<u8>>();
    let hello = json!({ "ok": "hello", "device": "d", "wait_s": 45 });
    sender
        .send(format!("{hello}\n").into_bytes())
        .expect("a reader");
    let open = Arc::new(Mutex::new(Some(sender)));
    let closing = Arc::clone(&open);
    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);
    impl Write for Shared {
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
    let (sent, screen) = (Shared::default(), Shared::default());
    let mut shown_on = screen.clone();
    let ended = owner::run(
        io::Cursor::new(b"help\nscope\n".to_vec()),
        &mut shown_on,
        Chunks(chunks, Vec::new()),
        sent.clone(),
        move || {
            closing
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
        },
    );
    assert_eq!(ended, Ended::Finished);
    let text = |shared: &Shared| {
        String::from_utf8(shared.0.lock().expect("not poisoned").clone()).expect("UTF-8")
    };
    assert!(text(&sent).contains("scope\n"), "{}", text(&sent));
    assert!(
        text(&screen).contains("\nreload\nscope\n"),
        "{}",
        text(&screen)
    );
}

/// A `scope` answer can take longer than the service is otherwise given to close: the owner who
/// types `scope` and `quit`, or pipes the word in, still gets it.
#[test]
fn sv_the_console_waits_for_a_slow_scope_answer_after_quit() {
    let (sender, chunks) = channel::<Vec<u8>>();
    let hello = json!({ "ok": "hello", "device": "d", "wait_s": 45 });
    sender
        .send(format!("{hello}\n").into_bytes())
        .expect("a reader");
    let (finished, told) = channel::<()>();
    // The service: it answers six seconds after the owner has finished, and closes.
    let service = std::thread::spawn(move || {
        told.recv().expect("the owner finishes");
        std::thread::sleep(std::time::Duration::from_secs(6));
        let line = closing(json!(7), Value::Null, Value::Null, 0);
        let _ = sender.send(format!("{line}\n").into_bytes());
    });
    let mut screen = Vec::new();
    let ended = owner::run(
        io::Cursor::new(b"scope\nquit\n".to_vec()),
        &mut screen,
        Chunks(chunks, Vec::new()),
        io::sink(),
        move || finished.send(()).expect("the service"),
    );
    service.join().expect("the service");
    assert_eq!(ended, Ended::Finished);
    let screen = String::from_utf8(screen).expect("UTF-8");
    assert!(
        screen.ends_with("owner scope: none (policy revision 7)\n"),
        "{screen}"
    );
}
