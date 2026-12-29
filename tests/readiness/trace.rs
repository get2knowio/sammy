//! The system-call trace checker (spec 013, `contracts/network-trace.md` §2 to §4). Text and
//! the program's path in, findings out: it reads no process and no network, so that its
//! self-test (VX04) runs on every platform; only row VC11 needs Linux.

use std::collections::{BTreeMap, VecDeque};
use std::net::SocketAddr;
use std::path::Path;

/// **The allowed-sockets table** (network-trace.md §3): per command of the program, the families
/// it may create and name. Any other argument list may create and name nothing. A change here
/// comes with a change to that table, to row VC11, to row VC05 and to `SECURITY.md`.
pub const ALLOWED: [(&str, &[&str]); 4] = [
    ("serve", &["AF_UNIX", "AF_LOCAL"]),
    ("bridge", &["AF_UNIX", "AF_LOCAL"]),
    ("owner", &["AF_UNIX", "AF_LOCAL"]),
    // Another program, judged by its path (spec 012): one listener at the address it was given,
    // loopback peers, and otherwise only Unix sockets. See `http_call`.
    (HTTP, &["AF_UNIX", "AF_LOCAL", "AF_INET", "AF_INET6"]),
];

const HTTP: &str = "sammy-http";

/// The families no command may leave (F1, F2).
const LOCAL: [&str; 2] = ["AF_UNIX", "AF_LOCAL"];

/// The commands and sources of mail that judged processes must have been seen to run.
const COVERAGE: [(&str, &[&str]); 5] = [
    ("serve --store", &["serve", "--store"]),
    ("serve --apple-mail", &["serve", "--apple-mail"]),
    ("serve --outlook", &["serve", "--outlook"]),
    ("bridge", &["bridge"]),
    ("owner", &["owner"]),
];

/// The starts that the trace of a run of the HTTP program's suite must hold. Its tests speak to
/// the owner's endpoint themselves, so no `owner` is among them.
const HTTP_COVERAGE: [(&str, &[&str]); 3] = [
    (HTTP, &["--listen", "--service"]),
    ("serve --store", &["serve", "--store"]),
    ("serve --http-endpoint", &["serve", "--http-endpoint"]),
];

/// One finding of §4: its key, the process or thread number and the line, from 1.
#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub key: &'static str,
    pub number: u32,
    pub line: usize,
}

/// What a trace came to.
#[derive(Debug, Default)]
pub struct Report {
    pub findings: Vec<Finding>,
    /// The two lines of the suite's own TCP listener, if both were seen.
    pub control: Vec<String>,
    /// The words of §4 rule 3 that no judged process was seen started with.
    pub uncovered: Vec<&'static str>,
    /// The number of starts of the program.
    pub judged: usize,
    /// Those starts by command; `other` for a usage error.
    pub commands: BTreeMap<String, usize>,
    /// Sockets created by judged processes and threads, by family.
    pub sockets: BTreeMap<String, usize>,
    /// Addresses named by judged processes and threads, by family.
    pub addresses: BTreeMap<String, usize>,
    /// Calls of judged threads that the tracer lost while the process was ending: not findings.
    pub lost_at_exit: usize,
    /// The first number, which is the traced command itself, has its end line: the trace is not
    /// cut short.
    pub whole: bool,
}

impl Report {
    /// Every rule of §4 that the trace does not meet, in words.
    pub fn failures(&self) -> Vec<String> {
        let mut failures: Vec<String> = self
            .findings
            .iter()
            .map(|f| format!("{} by number {} at line {}", f.key, f.number, f.line))
            .collect();
        if self.control.is_empty() {
            failures.push(
                "the control: no unjudged AF_INET listener on 127.0.0.1 is in the trace".into(),
            );
        }
        for missing in &self.uncovered {
            failures.push(format!(
                "the coverage: no judged process was started with `{missing}`"
            ));
        }
        if !self.whole {
            failures
                .push("the trace is empty or cut short: the traced command has no end line".into());
        }
        if self.judged == 0 {
            failures.push("no judged process is in the trace".into());
        }
        failures
    }

    pub fn passes(&self) -> bool {
        self.failures().is_empty()
    }

    /// The summary of §4.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn summary(&self) -> String {
        let counts = |map: &BTreeMap<String, usize>| {
            map.iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut text = format!(
            "judged_processes: {} ({})\nsockets_created: {}\naddresses_named: {}\n",
            self.judged,
            counts(&self.commands),
            counts(&self.sockets),
            counts(&self.addresses)
        );
        text.push_str(&format!("calls_lost_at_exit: {}\n", self.lost_at_exit));
        for line in &self.control {
            text.push_str(&format!("control: {line}\n"));
        }
        text.push_str(&format!("findings: {}\n", self.findings.len()));
        for failure in self.failures() {
            text.push_str(&format!("failure: {failure}\n"));
        }
        text
    }
}

/// One line, or two halves of one call joined.
enum Event {
    /// A call's text, without the number; `entered` is the line it began on.
    Call {
        text: String,
        entered: usize,
    },
    /// The process or thread ended.
    End,
    Signal,
    /// `???( <unfinished ...>`, or a `clone3` with its flags unread, as the last thing before the
    /// end of its number.
    Lost,
    /// `starts` if the text names an `execve`: what the number then runs is not known.
    Unreadable {
        starts: bool,
    },
}

struct Read {
    /// The line the event was complete on, from 1.
    line: usize,
    number: Option<u32>,
    event: Event,
}

/// A call's text, for the question what it returned. `None` for a call whose result is not
/// there (never resumed).
fn result_of(text: &str) -> Option<&str> {
    text.rmatch_indices(" = ")
        .find(|(at, _)| text[..*at].trim_end().ends_with(')'))
        .map(|(at, _)| text[at + 3..].trim())
}

fn name_of(text: &str) -> &str {
    text.split('(').next().unwrap_or_default()
}

fn is_call(text: &str) -> bool {
    text.split_once('(').is_some_and(|(name, _)| {
        !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    })
}

/// A `clone3` of which `strace` could write only where its flags were: their memory was gone, as
/// the process was ending. Whether it asked for a thread is then not known.
fn flags_unread(half: &str) -> bool {
    half.strip_prefix("clone3(0x")
        .and_then(|rest| rest.split_once(", "))
        .is_some_and(|(at, size)| {
            at.bytes().all(|b| b.is_ascii_hexdigit()) && size.bytes().all(|b| b.is_ascii_digit())
        })
}

/// The lines of a trace as events, with `<unfinished ...>` and `<... resumed>` joined per number.
fn events(trace: &str) -> Vec<Read> {
    let mut events = Vec::new();
    let mut open: BTreeMap<u32, (String, usize)> = BTreeMap::new();
    let mut lost: BTreeMap<u32, usize> = BTreeMap::new();
    for (raw, line) in trace.lines().zip(1..) {
        let digits = raw.len() - raw.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let number: Option<u32> = raw[..digits].parse().ok();
        let text = raw[digits..].trim_start();
        let unreadable = || Event::Unreadable {
            starts: text.contains("execve"),
        };
        let Some(number) = number else {
            events.push(Read {
                line,
                number: None,
                event: unreadable(),
            });
            continue;
        };
        let call = |text: String, entered| {
            if is_call(&text) && result_of(&text).is_some() {
                Event::Call { text, entered }
            } else {
                unreadable()
            }
        };
        let ended = text.starts_with("+++ ") && text.ends_with(" +++");
        // `strace` writes this for a thread it could no longer read because the process was
        // ending; its end line follows. Anywhere else it is a line that cannot be read.
        if let Some(at) = lost.remove(&number) {
            events.push(Read {
                line: at,
                number: Some(number),
                event: if ended { Event::Lost } else { unreadable() },
            });
        }
        if matches!(text, "???( <unfinished ...>" | "????( <unfinished ...>") {
            lost.insert(number, line);
            continue;
        }
        let mut push = |event| {
            events.push(Read {
                line,
                number: Some(number),
                event,
            });
        };
        if ended {
            // A call never resumed is judged on what it was entered with.
            if let Some((half, entered)) = open.remove(&number) {
                push(if flags_unread(&half) {
                    Event::Lost
                } else {
                    Event::Call {
                        text: half,
                        entered,
                    }
                });
            }
            push(Event::End);
        } else if text.starts_with("--- ") && text.ends_with(" ---") {
            push(Event::Signal);
        } else if let Some(rest) = text.strip_prefix("<... ") {
            let resumed = rest.split_once(" resumed>");
            match (resumed, open.remove(&number)) {
                (Some((name, tail)), Some((half, entered))) if name_of(&half) == name => {
                    push(call(format!("{half}{tail}"), entered));
                }
                _ => push(unreadable()),
            }
        } else if let Some(half) = text.strip_suffix(" <unfinished ...>") {
            if is_call(half) && open.insert(number, (half.to_owned(), line)).is_none() {
                continue;
            }
            push(unreadable());
        } else {
            push(call(text.to_owned(), line));
        }
    }
    // Calls left unfinished at the end of the trace are unreadable (F7).
    let left = open
        .into_iter()
        .map(|(number, (half, line))| (number, line, half.contains("execve")));
    for (number, line, starts) in left.chain(lost.into_iter().map(|(n, line)| (n, line, false))) {
        events.push(Read {
            line,
            number: Some(number),
            event: Event::Unreadable { starts },
        });
    }
    events
}

/// The number a successful clone, fork or vfork returned.
fn born(text: &str) -> Option<u32> {
    if !matches!(name_of(text), "clone" | "clone3" | "fork" | "vfork") {
        return None;
    }
    result_of(text)?.split(' ').next()?.parse().ok()
}

/// A string literal as `strace` writes one, from its opening quote: the text, whether it was cut
/// short (`"..."...`), and what follows.
fn literal(text: &str) -> Option<(String, bool, &str)> {
    let mut chars = text.strip_prefix('"')?.char_indices();
    let mut value = String::new();
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => value.push(chars.next()?.1),
            '"' => {
                let rest = &text[at + 2..];
                return Some(match rest.strip_prefix("...") {
                    Some(rest) => (value, true, rest),
                    None => (value, false, rest),
                });
            }
            c => value.push(c),
        }
    }
    None
}

/// The path and the whole argument words of an `execve` or `execveat`. `None` if the path cannot
/// be read or, for a program started from a descriptor, is empty. Words that cannot be read are
/// none.
fn exec_of(text: &str) -> Option<(String, Vec<Option<String>>)> {
    let path = match text.strip_prefix("execveat(") {
        Some(rest) => rest.split_once(", ")?.1,
        None => text.strip_prefix("execve(")?,
    };
    let (path, cut, rest) = literal(path)?;
    if path.is_empty() || cut {
        return None;
    }
    let mut words = Vec::new();
    let Some(mut rest) = rest.strip_prefix(", [") else {
        return Some((path, words));
    };
    while let Some((word, cut, after)) = literal(rest) {
        words.push((!cut).then_some(word));
        rest = after.strip_prefix(", ").unwrap_or(after);
    }
    Some((path, words))
}

/// What a number is running.
#[derive(Clone, Default)]
struct Traced {
    judged: bool,
    /// The command of the program while judged: its first argument, or `other`.
    command: String,
    /// The number and the line of the start that made it judged; its threads have the same.
    process: (u32, usize),
    /// The address the HTTP program was told to listen on, if it could be read.
    listen: Option<SocketAddr>,
    /// It appeared without a known birth, so that it may be a thread of the program. Until it
    /// starts a program itself, it is held to F1 to F3.
    orphan: bool,
}

/// The HTTP program's socket of the network: who made it, where, and whether a `bind`
/// named an address for it and worked.
struct NetworkSocket {
    number: u32,
    line: usize,
    named: bool,
    bound: bool,
}

fn command_of(words: &[Option<String>]) -> &'static str {
    let first = words.get(1).cloned().flatten();
    ALLOWED
        .iter()
        .map(|(command, _)| *command)
        .filter(|command| *command != HTTP)
        .find(|command| first.as_deref() == Some(*command))
        .unwrap_or("other")
}

fn families(text: &str) -> impl Iterator<Item = &str> {
    text.split("sa_family=").skip(1).map(|rest| {
        rest.split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
            .next()
            .unwrap_or_default()
    })
}

/// The first argument of `socket` or `socketpair`.
fn first_argument(text: &str) -> &str {
    let arguments = text.split_once('(').map_or("", |(_, rest)| rest);
    arguments
        .split([',', ')'])
        .next()
        .unwrap_or_default()
        .trim()
}

/// The word after `--listen`, if it was printed whole and is an address.
fn listen_of(words: &[Option<String>]) -> Option<SocketAddr> {
    let at = words
        .iter()
        .position(|word| word.as_deref() == Some("--listen"))?;
    words.get(at + 1)?.as_deref()?.parse().ok()
}

/// What a call of the HTTP program that names an address of the network may be: the `bind` of
/// the address it was given, or the `accept` of a peer on loopback.
fn http_address_allowed(name: &str, text: &str, listen: Option<SocketAddr>) -> bool {
    match name {
        "bind" => listen.is_some_and(|address| {
            let port = address.port();
            let ip = address.ip();
            match address {
                SocketAddr::V4(_) => text.contains(&format!(
                    "sin_port=htons({port}), sin_addr=inet_addr(\"{ip}\")"
                )),
                SocketAddr::V6(_) => {
                    text.contains(&format!("sin6_port=htons({port}),"))
                        && text.contains(&format!("inet_pton(AF_INET6, \"{ip}\","))
                }
            }
        }),
        "accept" | "accept4" => {
            text.contains("sin_addr=inet_addr(\"127.")
                || text.contains("inet_pton(AF_INET6, \"::1\",")
        }
        _ => false,
    }
}

/// Reads a whole trace and judges it; `program` is the canonical path of the program under test.
pub fn check(trace: &str, program: &Path) -> Report {
    judge(trace, program, None, &COVERAGE)
}

/// The same for a run of the HTTP program's suite: `program` is the service it was run with,
/// `http` the HTTP program.
pub fn check_http(trace: &str, program: &Path, http: &Path) -> Report {
    judge(trace, program, Some(http), &HTTP_COVERAGE)
}

fn judge(
    trace: &str,
    program: &Path,
    http: Option<&Path>,
    coverage: &[(&'static str, &[&str])],
) -> Report {
    let events = events(trace);
    // Each birth, in the order the clone began: a child's first line can stand before the
    // line on which its parent's clone returns.
    let mut births: BTreeMap<u32, VecDeque<(usize, usize, u32)>> = BTreeMap::new();
    for (at, read) in events.iter().enumerate() {
        let (Event::Call { text, entered }, Some(parent)) = (&read.event, read.number) else {
            continue;
        };
        if let Some(child) = born(text) {
            births
                .entry(child)
                .or_default()
                .push_back((*entered, at, parent));
        }
    }
    let canonical = |path: &str| std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
    // The HTTP program's one socket of the network, per process.
    let mut listening: BTreeMap<(u32, usize), NetworkSocket> = BTreeMap::new();
    let mut report = Report::default();
    let mut alive: BTreeMap<u32, Traced> = BTreeMap::new();
    // The unjudged numbers' control: the socket line and the bind line.
    let mut listeners: BTreeMap<u32, (Option<String>, Option<String>)> = BTreeMap::new();
    let mut argument_lists: Vec<Vec<Option<String>>> = Vec::new();
    let root = events.first().and_then(|read| read.number);
    // Per process of the program: the threads lost, and the last line a call was begun on.
    let mut losses: BTreeMap<(u32, usize), Vec<(u32, usize)>> = BTreeMap::new();
    let mut last_begun: BTreeMap<(u32, usize), usize> = BTreeMap::new();
    for (at, read) in events.iter().enumerate() {
        let line = read.line;
        let Some(number) = read.number else {
            report.findings.push(Finding {
                key: "F7",
                number: 0,
                line,
            });
            continue;
        };
        // A number seen for the first time takes what its parent is running.
        if !alive.contains_key(&number) {
            let inherited = births
                .get_mut(&number)
                .and_then(|queue| {
                    queue
                        .front()
                        .is_some_and(|(entered, _, _)| *entered <= line)
                        .then(|| queue.pop_front())
                        .flatten()
                })
                .and_then(|(_, _, parent)| alive.get(&parent).cloned())
                .unwrap_or(Traced {
                    orphan: at > 0,
                    ..Traced::default()
                });
            alive.insert(number, inherited);
        }
        let traced = alive.get(&number).cloned().unwrap_or_default();
        let mut finding = |key, line| report.findings.push(Finding { key, number, line });
        match &read.event {
            Event::Signal => {}
            Event::Lost => {
                if traced.judged {
                    report.lost_at_exit += 1;
                    losses
                        .entry(traced.process)
                        .or_default()
                        .push((number, line));
                }
            }
            Event::End => {
                report.whole |= Some(number) == root;
                alive.remove(&number);
            }
            Event::Unreadable { starts } => {
                if traced.judged || *starts {
                    finding("F7", line);
                }
            }
            Event::Call { text, entered } => {
                let name = name_of(text);
                if traced.judged {
                    let last = last_begun.entry(traced.process).or_default();
                    *last = (*last).max(*entered);
                }
                if matches!(name, "execve" | "execveat") {
                    if traced.judged {
                        finding("F4", *entered);
                    } else if result_of(text) == Some("0") {
                        let mut now = Traced::default();
                        match exec_of(text) {
                            // What was started cannot be told, so it cannot be judged.
                            None => finding("F7", *entered),
                            Some((path, words))
                                if canonical(&path) == program
                                    || http.is_some_and(|http| canonical(&path) == http) =>
                            {
                                let command = if canonical(&path) == program {
                                    command_of(&words)
                                } else {
                                    now.listen = listen_of(&words);
                                    HTTP
                                };
                                report.judged += 1;
                                *report.commands.entry(command.to_owned()).or_default() += 1;
                                argument_lists.push(words);
                                now.judged = true;
                                now.command = command.to_owned();
                                now.process = (number, line);
                            }
                            Some(_) => {}
                        }
                        alive.insert(number, now);
                    }
                } else if traced.judged || traced.orphan {
                    match name {
                        "socket" | "socketpair" => {
                            let family = first_argument(text);
                            *report.sockets.entry(family.to_owned()).or_default() += 1;
                            let allowed = if traced.command == HTTP {
                                let stream = text.contains("SOCK_STREAM");
                                let network = matches!(family, "AF_INET" | "AF_INET6");
                                if network && stream && name == "socket" {
                                    let first = !listening.contains_key(&traced.process);
                                    listening.entry(traced.process).or_insert(NetworkSocket {
                                        number,
                                        line: *entered,
                                        named: false,
                                        bound: false,
                                    });
                                    first
                                } else {
                                    stream && LOCAL.contains(&family)
                                }
                            } else {
                                LOCAL.contains(&family)
                            };
                            if !allowed {
                                finding("F1", *entered);
                            }
                            if traced.command == "other" {
                                finding("F6", *entered);
                            }
                        }
                        // To its own address, or F2 says so below.
                        "bind" if families(text).any(|f| !LOCAL.contains(&f)) => {
                            if let Some(socket) = listening.get_mut(&traced.process) {
                                socket.named = true;
                                socket.bound |= result_of(text) == Some("0");
                            }
                        }
                        // Without a `bind` that worked, the system listens on every address.
                        "listen"
                            if listening
                                .get(&traced.process)
                                .is_some_and(|socket| !socket.bound) =>
                        {
                            finding("F1", *entered);
                        }
                        "io_uring_setup" => finding("F3", *entered),
                        "fork" | "vfork" if traced.judged => finding("F5", *entered),
                        "clone" | "clone3" if traced.judged && !text.contains("CLONE_THREAD") => {
                            finding("F5", *entered);
                        }
                        _ => {}
                    }
                    for family in families(text) {
                        *report.addresses.entry(family.to_owned()).or_default() += 1;
                        let http_may = traced.command == HTTP
                            && matches!(family, "AF_INET" | "AF_INET6")
                            && http_address_allowed(name, text, traced.listen);
                        if !LOCAL.contains(&family) && !http_may {
                            finding("F2", *entered);
                        }
                    }
                } else if name == "socket" && text.contains("(AF_INET, SOCK_STREAM") {
                    listeners.entry(number).or_default().0 = Some(text.clone());
                } else if name == "bind"
                    && families(text).any(|f| f == "AF_INET")
                    && text.contains("inet_addr(\"127.0.0.1\")")
                {
                    listeners.entry(number).or_default().1 = Some(text.clone());
                }
            }
        }
    }
    // The HTTP program's socket of the network is its listener and nothing else. One for which
    // no address was ever given can have connected by a call that is not traced (`sendto`).
    for socket in listening.into_values().filter(|socket| !socket.named) {
        report.findings.push(Finding {
            key: "F1",
            number: socket.number,
            line: socket.line,
        });
    }
    // A call is lost only as its whole process ends: one that goes on to call hides something.
    for (process, lost) in losses {
        for (number, line) in lost {
            if last_begun.get(&process).is_some_and(|&last| last > line) {
                report.findings.push(Finding {
                    key: "F7",
                    number,
                    line,
                });
            }
        }
    }
    // Clone calls of judged numbers whose child was never seen: it has no end line.
    for queue in births.into_values() {
        for (_, at, parent) in queue {
            let Event::Call { text, .. } = &events[at].event else {
                continue;
            };
            let judged = alive.get(&parent).is_some_and(|p| p.judged);
            if let Some(child) = born(text).filter(|_| judged) {
                report.findings.push(Finding {
                    key: "F8",
                    number: child,
                    line: events[at].line,
                });
            }
        }
    }
    for (number, traced) in &alive {
        if traced.judged {
            report.findings.push(Finding {
                key: "F8",
                number: *number,
                line: 0,
            });
        }
    }
    if let Some((socket, bind)) = listeners
        .into_values()
        .find_map(|(socket, bind)| socket.zip(bind))
    {
        report.control = vec![socket, bind];
    }
    for &(name, words) in coverage {
        let seen = argument_lists.iter().any(|list| {
            words
                .iter()
                .all(|word| list.iter().any(|w| w.as_deref() == Some(word)))
        });
        if !seen {
            report.uncovered.push(name);
        }
    }
    report
}
