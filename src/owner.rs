//! The owner's side of the owner's endpoint (contracts/owner-interface.md §6): the lines sent,
//! the lines read, and what the owner sees. Every value a caller or a message wrote is shown as
//! inert text.
//!
//! [`run`] makes no check of who is at the other end of its input. `sammy owner` requires a
//! terminal before it calls this, in `main`.

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use sammy_core::{MessageId, ReceivedAt};
use serde_json::{Map, Value};

use crate::approvals::ApprovalId;
use crate::clients::{ClientName, ClientRefusal, ExpiryDays, is_token};
use crate::control::{NEVER, NOT_USED, VERIFIED, VERIFIED_REMOTE};

/// The most characters of one value as shown.
const MAX_SHOWN_CHARS: usize = 320;

/// How long after the owner has finished the service is given to close its end.
const CLOSING: Duration = Duration::from_secs(5);

/// The same while an answer to `scope` is due: no count is started after the service's budget of
/// 30 seconds, and the last one started has 30 seconds of its own with Apple Mail.
const CLOSING_COUNTING: Duration = Duration::from_secs(90);

const HELP: &str = "list\napprove <id>\ndeny <id>\nrevoke\nreload\nscope\n\
                    client add <name> [expires=<days>]\nclient list\n\
                    client revoke <name>\nquit\nhelp\n";

/// What the owner can tell the service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Send every waiting request again.
    List,
    /// Approve a waiting request.
    Approve(ApprovalId),
    /// Deny a waiting request.
    Deny(ApprovalId),
    /// Leave no policy in force.
    Revoke,
    /// Read the policy file again.
    Reload,
    /// Show the owner scope in force and a count of what it holds (spec 015).
    Scope,
    /// Register a client of the remote endpoint and be shown its token once. The token does
    /// not expire unless a number of days is given.
    ClientAdd(ClientName, Option<ExpiryDays>),
    /// Send the registered clients.
    ClientList,
    /// Take a client's token out of use.
    ClientRevoke(ClientName),
}

/// The line of a command, without its line feed.
pub fn encode(command: Command) -> String {
    match command {
        Command::List => "list".to_owned(),
        Command::Approve(id) => format!("approve {id}"),
        Command::Deny(id) => format!("deny {id}"),
        Command::Revoke => "revoke".to_owned(),
        Command::Reload => "reload".to_owned(),
        Command::Scope => "scope".to_owned(),
        Command::ClientAdd(name, None) => format!("client add {name}"),
        Command::ClientAdd(name, Some(days)) => format!("client add {name} expires={days}"),
        Command::ClientList => "client list".to_owned(),
        Command::ClientRevoke(name) => format!("client revoke {name}"),
    }
}

/// The greeting, without its line feed. `key` is the content of the key file.
pub fn greeting(key: &str) -> String {
    format!("hello 1 {key}")
}

/// `text` as it can be shown between double quotes: nothing in it can end a line, move the
/// cursor, override the direction of text, close the quotes or make a gap of two spaces, which a
/// terminal's line wrapping could turn into the start of a forged line. A letter or digit of
/// any script, a space and ASCII punctuation but `"` and `\` are kept; everything else, a space
/// that follows a space, the six letters that are drawn blank and the two drawn as a double
/// quote are written `\u{H}`. Cut to 320 characters, with `...` added where it was cut.
///
/// Letters of a script written from right to left are kept, so a terminal that reorders such
/// text can show a value, and what stands between two such values, in another order.
pub fn inert(text: &str) -> String {
    let mut out = String::new();
    let mut length = 0;
    let mut after_space = false;
    for character in text.chars() {
        let kept = match character {
            '"' | '\\' => false,
            // Letters that are drawn as nothing, which would pad as spaces do.
            '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}' | '\u{13441}' | '\u{13442}' => false,
            // Letters that are drawn as a closing double quote.
            '\u{2ba}' | '\u{2ee}' => false,
            ' ' => !after_space,
            c => c.is_ascii_punctuation() || c.is_alphanumeric(),
        };
        after_space = character == ' ';
        let piece = if kept {
            character.to_string()
        } else {
            format!("\\u{{{:x}}}", u32::from(character))
        };
        for c in piece.chars() {
            if length == MAX_SHOWN_CHARS {
                out.push_str("...");
                return out;
            }
            out.push(c);
            length += 1;
        }
    }
    out
}

/// A lowercase name with digits and hyphens, as identifiers the owner wrote are.
fn is_name(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A value shown between quotes, or `(none)`.
fn quoted(value: &Value) -> String {
    match value {
        Value::String(text) => format!("\"{}\"", inert(text)),
        Value::Null => "(none)".to_owned(),
        _ => "(invalid)".to_owned(),
    }
}

/// A value shown bare, only if it is of its grammar.
fn bare(value: &Value, valid: impl Fn(&str) -> bool) -> String {
    match value {
        Value::String(text) if valid(text) => text.clone(),
        Value::Null => "(none)".to_owned(),
        _ => "(invalid)".to_owned(),
    }
}

fn number(value: &Value) -> String {
    value
        .as_u64()
        .map_or_else(|| "(invalid)".to_owned(), |n| n.to_string())
}

fn is_approval(text: &str) -> bool {
    ApprovalId::parse(text).is_some()
}

/// The object, if it has exactly these members.
fn exactly<'a>(value: &'a Value, members: &[&str]) -> Option<&'a Map<String, Value>> {
    value.as_object().filter(|object| {
        object.len() == members.len() && members.iter().all(|m| object.contains_key(*m))
    })
}

const PENDING_MEMBERS: [&str; 22] = [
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

/// The most `mailbox` lines of one `scope` answer: a policy binds no more mailboxes.
const MAX_MAILBOXES: usize = 64;

/// A marker's kind, if it is one of the two words a policy writes.
fn is_kind(text: &str) -> bool {
    matches!(text, "container" | "mark")
}

/// The line of an approval that says under which owner scope the request was decided.
fn scope_line(value: &Value, read: bool) -> String {
    let (kind, marker) = (&value["scope_kind"], &value["scope_marker"]);
    if kind.is_null() && marker.is_null() {
        return "  owner scope: none".to_owned();
    }
    let counted = match value["scope_count"].as_u64() {
        Some(count) => format!("{count} in scope in this mailbox"),
        None if value["scope_count"].is_null() => "count unavailable".to_owned(),
        None => "(invalid)".to_owned(),
    };
    // True by construction: a read waits only because its preview passed the core's recheck.
    let carries = if read {
        "; this message carries it"
    } else {
        ""
    };
    format!(
        "  owner scope: {} {}; {counted}{carries}",
        bare(kind, is_kind),
        quoted(marker)
    )
}

/// The `mailbox` object of one line of a `scope` answer, as a line of the display, with its
/// alias for the alignment.
fn mailbox_line(value: &Value) -> Option<(String, String)> {
    exactly(value, &["alias", "account", "mailbox", "count", "why"])?;
    let alias = bare(&value["alias"], is_name);
    let counted = match value["count"].as_u64() {
        Some(count) if value["why"].is_null() => {
            format!("{count} in scope, counted by the mail source")
        }
        None if value["count"].is_null()
            && matches!(
                value["why"].as_str(),
                Some("unsupported" | "unavailable" | "not_counted")
            ) =>
        {
            "count unavailable".to_owned()
        }
        _ => return None,
    };
    Some((alias, counted))
}

/// The closing line of a `scope` answer with the `mailbox` lines that came before it.
fn scope_answer(value: &Value, mailboxes: &[(String, String)]) -> Option<String> {
    exactly(value, &["ok", "revision", "kind", "marker", "mailboxes"])?;
    if value["mailboxes"].as_u64() != Some(mailboxes.len() as u64) {
        return None;
    }
    let (revision, kind, marker) = (&value["revision"], &value["kind"], &value["marker"]);
    if kind.is_null() && marker.is_null() {
        if !mailboxes.is_empty() {
            return None;
        }
        return Some(match revision.as_u64() {
            Some(revision) => format!("owner scope: none (policy revision {revision})\n"),
            None if revision.is_null() => "owner scope: no policy in force\n".to_owned(),
            None => return None,
        });
    }
    let mut out = format!(
        "owner scope: {} {} (policy revision {})\n",
        bare(kind, is_kind),
        quoted(marker),
        number(revision)
    );
    let width = mailboxes.iter().map(|(alias, _)| alias.len()).max();
    let width = width.unwrap_or_default();
    for (alias, counted) in mailboxes {
        // Writing to a `String` cannot fail.
        let _ = writeln!(out, "  {alias:<width$}  {counted}");
    }
    Some(out)
}

/// The display of one waiting request.
fn pending(value: &Value, wait_s: Option<u64>) -> Option<String> {
    exactly(value, &PENDING_MEMBERS)?;
    let operation = value["operation"]
        .as_str()
        .filter(|o| matches!(*o, "mail.read" | "mail.search"))?;
    let id = bare(&value["id"], is_approval);
    // Who asks and how that was verified go together: each origin has its own words.
    let remote = value["caller"]
        .as_str()
        .and_then(|text| text.strip_prefix("remote-"))
        .and_then(ClientName::parse);
    let caller = bare(&value["caller"], |text| {
        remote.is_some()
            || text
                .strip_prefix("local-")
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    });
    let origin = if remote.is_some() {
        VERIFIED_REMOTE
    } else {
        VERIFIED
    };
    let verified = bare(&value["verified"], |text| text == origin);
    let caller = match remote {
        Some(name) => format!("{caller}  remote client {name}"),
        None => caller,
    };
    let wait = wait_s.map_or_else(|| "(invalid)".to_owned(), |s| s.to_string());
    let mut out = String::new();
    // Writing to a `String` cannot fail.
    let _ = writeln!(out, "approval {id}  {operation}");
    let _ = writeln!(out, "  caller    {caller}  (verified: {verified})");
    let _ = writeln!(
        out,
        "  claims    name {}  version {}  (unverified, written by the caller)",
        quoted(&value["claimed_name"]),
        quoted(&value["claimed_version"])
    );
    let _ = writeln!(out, "  device    {}", bare(&value["device"], is_name));
    let _ = writeln!(
        out,
        "  mailbox   {} -> account {}, mailbox {}",
        bare(&value["alias"], is_name),
        quoted(&value["account"]),
        quoted(&value["mailbox"])
    );
    let _ = writeln!(
        out,
        "  rule      {}  (policy revision {})",
        bare(&value["rule"], is_name),
        number(&value["revision"])
    );
    let _ = writeln!(out, "{}", scope_line(value, operation == "mail.read"));
    if operation == "mail.read" {
        let _ = writeln!(
            out,
            "  message   {}  received {}",
            bare(&value["message_id"], |t| MessageId::parse(t).is_some()),
            bare(&value["received_at"], |t| ReceivedAt::parse(t).is_some())
        );
        let _ = writeln!(
            out,
            "  from      {} <{}>",
            quoted(&value["sender_name"]),
            quoted(&value["sender_address"])
        );
        let _ = writeln!(out, "  subject   {}", quoted(&value["subject"]));
    } else {
        let _ = writeln!(
            out,
            "  search    text {}  limit {}",
            quoted(&value["search_text"]),
            number(&value["limit"])
        );
    }
    let _ = writeln!(
        out,
        "  answer    approve {id} | deny {id}   (waits {wait} s)"
    );
    Some(out)
}

/// What one line from the service says.
enum Heard {
    /// The greeting was accepted: the line that says so, and how long a request waits.
    Hello(String, Option<u64>),
    Busy,
    Show(String),
    /// The whole answer to `scope`.
    Scope(String),
    /// A line kept until the one that closes its answer.
    Kept,
}

fn hear(line: &[u8], wait_s: Option<u64>, mailboxes: &mut Vec<(String, String)>) -> Heard {
    let shown = serde_json::from_slice::<Value>(line)
        .ok()
        .and_then(|value| {
            if exactly(&value, &["ok", "device", "wait_s"]).is_some() && value["ok"] == "hello" {
                let wait = value["wait_s"].as_u64();
                let said = format!(
                    "attached to {}; requests wait {} s\n",
                    bare(&value["device"], is_name),
                    wait.map_or_else(|| "(invalid)".to_owned(), |s| s.to_string())
                );
                return Some(Heard::Hello(said, wait));
            }
            if exactly(&value, &["pending"]).is_some() {
                return pending(&value["pending"], wait_s).map(Heard::Show);
            }
            if exactly(&value, &["mailbox"]).is_some() {
                if mailboxes.len() == MAX_MAILBOXES {
                    return None;
                }
                mailboxes.push(mailbox_line(&value["mailbox"])?);
                return Some(Heard::Kept);
            }
            if value["ok"] == "scope" {
                let shown = scope_answer(&value, mailboxes);
                mailboxes.clear();
                return shown.map(Heard::Scope);
            }
            if exactly(&value, &["closed"]).is_some() {
                let closed = &value["closed"];
                exactly(closed, &["id", "why"])?;
                let why = closed["why"].as_str().filter(|why| {
                    [
                        "approved",
                        "denied_by_owner",
                        "approval_timeout",
                        "revoked",
                        "policy_changed",
                        "caller_gone",
                        "client_revoked",
                        "credential_expired",
                    ]
                    .contains(why)
                })?;
                let id = bare(&closed["id"], is_approval);
                return Some(Heard::Show(format!("closed {id}: {why}\n")));
            }
            if exactly(&value, &["error"]).is_some() {
                return match value["error"].as_str()? {
                    "busy" => Some(Heard::Busy),
                    "not_pending" => Some(Heard::Show("not waiting\n".to_owned())),
                    "invalid" => Some(Heard::Show("not understood by the service\n".to_owned())),
                    word => ClientRefusal::ALL
                        .iter()
                        .find(|refusal| refusal.name() == word)
                        .map(|refusal| Heard::Show(refused(*refusal))),
                };
            }
            let text = match value["ok"].as_str()? {
                "approve" | "deny" => {
                    exactly(&value, &["ok", "id"])?;
                    let word = if value["ok"] == "approve" {
                        "approved"
                    } else {
                        "denied"
                    };
                    format!("{word} {}\n", bare(&value["id"], is_approval))
                }
                "revoke" => {
                    exactly(&value, &["ok"])?;
                    "revoked: no policy in force\n".to_owned()
                }
                "reload" => {
                    exactly(&value, &["ok", "result"])?;
                    match value["result"].as_str()? {
                        "installed" => "reload: installed\n".to_owned(),
                        "unchanged" => "reload: unchanged\n".to_owned(),
                        "locked" => "reload: no policy in force\n".to_owned(),
                        _ => return None,
                    }
                }
                "list" => {
                    exactly(&value, &["ok", "count"])?;
                    format!("{} waiting\n", value["count"].as_u64()?)
                }
                "client_added" => client_added(&value)?,
                "clients" => client_list(&value)?,
                "client_revoked" => {
                    exactly(&value, &["ok", "name", "closed"])?;
                    let name = ClientName::parse(value["name"].as_str()?)?;
                    let closed = value["closed"].as_u64()?;
                    format!("client {name} revoked; waiting requests closed: {closed}\n")
                }
                _ => return None,
            };
            Some(Heard::Show(text))
        });
    shown.unwrap_or_else(|| Heard::Show("(unreadable line from the service)\n".to_owned()))
}

fn refused(refusal: ClientRefusal) -> String {
    format!("client refused: {}\n", refusal.name())
}

/// The one time a token is shown. It is shown only if it has the form of one.
fn client_added(value: &Value) -> Option<String> {
    exactly(value, &["ok", "name", "token"])?;
    let name = ClientName::parse(value["name"].as_str()?)?;
    let token = value["token"].as_str().filter(|token| is_token(token))?;
    Some(format!(
        "client {name} added\n{token}\nshown once; it cannot be shown again\n"
    ))
}

/// The table of `client list`: when each was registered, when its token ends or `never`, and
/// when a request with it was last accepted since the service started, or `not since start`.
/// The last is not kept across a restart and says nothing of what the request asked or got.
fn client_list(value: &Value) -> Option<String> {
    exactly(value, &["ok", "clients"])?;
    let clients = value["clients"].as_array()?;
    if clients.is_empty() {
        return Some("no clients\n".to_owned());
    }
    let mut out = String::new();
    for client in clients {
        exactly(
            client,
            &["name", "registered_at", "expires_at", "last_used"],
        )?;
        let name = ClientName::parse(client["name"].as_str()?)?;
        let time = |t: &str| ReceivedAt::parse(t).is_some();
        let at = bare(&client["registered_at"], time);
        let expires = bare(&client["expires_at"], |t| t == NEVER || time(t));
        let used = bare(&client["last_used"], |t| t == NOT_USED || time(t));
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            out,
            "{name}  registered {at}  expires {expires}  last used {used}"
        );
    }
    Some(out)
}

/// What the owner typed.
enum Typed {
    Send(Command),
    Help,
    Quit,
    Unknown,
    /// A client command with a name that is not of the form: it is not sent.
    BadName,
    /// A client to be added with a number of days that is not in bounds: it is not sent.
    BadExpiry,
}

fn typed(line: &str) -> Typed {
    let words: Vec<&str> = line.split_whitespace().collect();
    let with = |id: &str, make: fn(ApprovalId) -> Command| {
        ApprovalId::parse(id).map_or(Typed::Unknown, |id| Typed::Send(make(id)))
    };
    let named = |name: &str, make: fn(ClientName) -> Command| {
        ClientName::parse(name).map_or(Typed::BadName, |name| Typed::Send(make(name)))
    };
    match words.as_slice() {
        ["list"] => Typed::Send(Command::List),
        ["approve", id] => with(id, Command::Approve),
        ["deny", id] => with(id, Command::Deny),
        ["revoke"] => Typed::Send(Command::Revoke),
        ["reload"] => Typed::Send(Command::Reload),
        ["scope"] => Typed::Send(Command::Scope),
        ["client", "add", name] => ClientName::parse(name).map_or(Typed::BadName, |name| {
            Typed::Send(Command::ClientAdd(name, None))
        }),
        ["client", "add", name, option] if option.starts_with("expires=") => {
            match (
                ClientName::parse(name),
                option.strip_prefix("expires=").and_then(ExpiryDays::parse),
            ) {
                (None, _) => Typed::BadName,
                (_, None) => Typed::BadExpiry,
                (Some(name), days) => Typed::Send(Command::ClientAdd(name, days)),
            }
        }
        ["client", "list"] => Typed::Send(Command::ClientList),
        ["client", "revoke", name] => named(name, Command::ClientRevoke),
        ["help"] => Typed::Help,
        ["quit"] => Typed::Quit,
        _ => Typed::Unknown,
    }
}

/// Why [`run`] returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The owner typed `quit`, or their input ended.
    Finished,
    /// The service closed the connection without accepting the greeting.
    KeyRefused,
    /// Another interface is attached.
    Busy,
    /// The service's end closed first.
    ServiceClosed,
}

enum Message {
    Typed(Option<String>),
    Service(Option<Vec<u8>>),
}

/// Sends each line of `source` until it ends or fails, then `None`.
fn pump(
    mut source: impl BufRead + Send + 'static,
    to: mpsc::SyncSender<Message>,
    wrap: fn(Option<Vec<u8>>) -> Message,
) -> bool {
    thread::Builder::new()
        .spawn(move || {
            loop {
                let mut line = Vec::new();
                match source.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if line.last() == Some(&b'\n') {
                            line.pop();
                        }
                        if to.send(wrap(Some(line))).is_err() {
                            return;
                        }
                    }
                }
            }
            let _ = to.send(wrap(None));
        })
        .is_ok()
}

/// Shows what the service sends and sends what the owner types, over a connection on which the
/// greeting has been sent. `finish` tells the service that nothing more will be written.
///
/// Its two reading threads are not waited for: one may be blocked on the owner's terminal
/// when the service goes.
pub fn run(
    input: impl BufRead + Send + 'static,
    output: &mut impl Write,
    from_service: impl Read + Send + 'static,
    mut to_service: impl Write,
    finish: impl FnOnce(),
) -> Ended {
    let (sender, receiver) = mpsc::sync_channel(16);
    let typed_line = |line: Option<Vec<u8>>| {
        Message::Typed(line.map(|line| String::from_utf8_lossy(&line).into_owned()))
    };
    if !pump(
        BufReader::new(from_service),
        sender.clone(),
        Message::Service,
    ) || !pump(input, sender, typed_line)
    {
        return Ended::ServiceClosed;
    }
    // Output that cannot be written is dropped: the service decides, not the display.
    let mut show = |text: &str| {
        let _ = output.write_all(text.as_bytes());
        let _ = output.flush();
    };
    let mut wait_s = None;
    let mut mailboxes = Vec::new();
    // The `scope` words sent and not yet answered.
    let mut counting = 0_usize;
    let mut greeted = false;
    let mut finish = Some(finish);
    loop {
        let message = if finish.is_some() {
            receiver.recv().ok()
        } else {
            receiver
                .recv_timeout(if counting > 0 {
                    CLOSING_COUNTING
                } else {
                    CLOSING
                })
                .ok()
        };
        let over = |greeted, finished: bool| match (greeted, finished) {
            (false, _) => Ended::KeyRefused,
            (true, true) => Ended::Finished,
            (true, false) => Ended::ServiceClosed,
        };
        match message {
            None => return over(greeted, finish.is_none()),
            Some(Message::Service(None)) => return over(greeted, finish.is_none()),
            Some(Message::Service(Some(line))) => match hear(&line, wait_s, &mut mailboxes) {
                Heard::Hello(said, seconds) => {
                    show(&said);
                    greeted = true;
                    wait_s = seconds;
                }
                Heard::Busy => {
                    show("another owner interface is attached\n");
                    return Ended::Busy;
                }
                Heard::Show(text) => show(&text),
                Heard::Scope(text) => {
                    counting = counting.saturating_sub(1);
                    show(&text);
                }
                Heard::Kept => {}
            },
            Some(Message::Typed(line)) => {
                if finish.is_none() {
                    continue;
                }
                let action = line.as_deref().map_or(Typed::Quit, typed);
                match action {
                    Typed::Send(command) => {
                        counting += usize::from(command == Command::Scope);
                        let line = format!("{}\n", encode(command));
                        // A failed write is followed by the end of the service's side.
                        let _ = to_service.write_all(line.as_bytes());
                        let _ = to_service.flush();
                    }
                    Typed::Help => show(HELP),
                    Typed::Unknown => show("not a command; type help\n"),
                    Typed::BadName => show(&refused(ClientRefusal::BadName)),
                    Typed::BadExpiry => show(&refused(ClientRefusal::BadExpiry)),
                    Typed::Quit => {
                        if let Some(finish) = finish.take() {
                            finish();
                        }
                    }
                }
            }
        }
    }
}
