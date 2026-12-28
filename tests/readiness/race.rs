//! The raced revocation (spec 013, `contracts/outside-faults.md` §3 to §5): the pairing check
//! of a hunt's replies against its audit records, which reads only text and so runs on every
//! platform; the documents large enough for a revocation to land while the provider is at work;
//! and, on Unix, the hunt itself.

use serde_json::Value;

use super::canary;
use super::expect;

/// What authorized the call that a `suppressed` record keeps (AUD §6).
#[derive(Clone, Copy, Debug)]
pub struct Authorized {
    pub decision: &'static str,
    pub reason: &'static str,
}

/// A search the policy allows.
pub const SEARCH: Authorized = Authorized {
    decision: "allow",
    reason: "allowed_by_rule",
};
/// A read the owner approved.
#[cfg_attr(not(unix), allow(dead_code))]
pub const READ: Authorized = Authorized {
    decision: "ask",
    reason: "approved",
};

/// A hunt with no `suppressed` attempt and at least this many `served` records after a `revoked`
/// one contradicts the claim (§5.2, "Overtaken"): it fails, and is not "not caused".
pub const OVERTAKEN: usize = 25;

/// The three ends of §5.2.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    Pass,
    Fail(String),
    NotCaused(String),
}

/// How the attempts of a hunt ended, without the timing calls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub attempts: usize,
    pub suppressed: usize,
    pub served: usize,
    pub refused: usize,
    /// Served records that follow a `revoked` record with no reload between: residual risk RR5,
    /// unless nothing at all was suppressed ([`OVERTAKEN`]).
    pub served_after_revoked: usize,
}

/// The records of the owner's own acts; the nearest before a suppressed call must be the
/// revocation.
const OWNERS: [&str; 6] = [
    "revoked",
    "policy_reloaded",
    "approval_answered",
    "owner_attached",
    "owner_detached",
    "owner_rejected",
];

/// Whether the line, of any reply, holds one of the documents' seeded strings.
fn holds_text(line: &str) -> bool {
    let line = line.to_ascii_lowercase();
    [canary::HELD_SUBJECT, canary::HELD_BODY]
        .iter()
        .any(|held| line.contains(&held.to_ascii_lowercase()))
}

/// Whether the reply's result has a `message` or `messages` member.
fn holds_message(reply: &Value) -> bool {
    let content = &reply["result"]["structuredContent"];
    content.get("message").is_some() || content.get("messages").is_some()
}

/// A tool error whose content is exactly `denied` (D03 §6 check 3).
fn is_denied(reply: &Value) -> bool {
    let result = &reply["result"];
    let text = result["content"]
        .as_array()
        .filter(|blocks| blocks.len() == 1)
        .and_then(|blocks| blocks[0]["text"].as_str())
        .and_then(|text| serde_json::from_str::<Value>(text).ok());
    result["isError"] == true
        && result["structuredContent"] == expect::denied()
        && text == Some(expect::denied())
}

/// Why the pair is not one of §5.1, if it is not.
fn unpaired(
    line: &str,
    record: &Value,
    before: &[Value],
    authorized: Authorized,
) -> Option<String> {
    let Ok(reply) = serde_json::from_str::<Value>(line) else {
        return Some(format!("a reply that is not JSON: {line}"));
    };
    let served = reply["result"]["isError"] == false;
    match record["outcome"].as_str() {
        Some("served") => (!served).then(|| format!("a served record, and the reply {line}")),
        Some("suppressed") => {
            let owner = before
                .iter()
                .rev()
                .filter_map(|r| r["event"].as_str())
                .find(|event| OWNERS.contains(event));
            if !is_denied(&reply) || holds_message(&reply) || holds_text(line) {
                Some(format!("a suppressed record, and the reply {line}"))
            } else if record["decision"] != authorized.decision
                || record["reason"] != authorized.reason
            {
                Some(format!("a suppressed record with another reason: {record}"))
            } else if owner != Some("revoked") {
                Some(format!(
                    "a suppressed record with no revocation before it: {record}"
                ))
            } else {
                None
            }
        }
        Some("refused")
            if matches!(
                record["reason"].as_str(),
                Some("policy_unavailable" | "policy_changed" | "revoked")
            ) =>
        {
            let unknown = reply["error"] == expect::unknown_tool() && reply.get("result").is_none();
            (!(unknown || is_denied(&reply)) || holds_message(&reply) || holds_text(line))
                .then(|| format!("a refused record, and the reply {line}"))
        }
        _ => Some(format!("a record that no attempt may end in: {record}")),
    }
}

/// Pairs the hunt's replies with its `call` records, the *n*-th with the *n*-th, and judges the
/// hunt (§5). The first `timing` calls are the undisturbed ones: they must be served, are in the
/// provider's `count`, and are not counted as attempts.
pub fn pair(
    replies: &[String],
    records: &[Value],
    count: usize,
    timing: usize,
    authorized: Authorized,
) -> (End, Counts) {
    let mut failure: Option<String> = None;
    let mut fail = |why: String| {
        failure.get_or_insert(why);
    };
    let calls: Vec<usize> = records
        .iter()
        .enumerate()
        .filter(|(_, r)| r["event"] == "call")
        .map(|(at, _)| at)
        .collect();
    if calls.len() != replies.len() {
        fail(format!(
            "{} replies and {} `call` records",
            replies.len(),
            calls.len()
        ));
    }
    let mut counts = Counts::default();
    let (mut reached, mut since_owner_revoked) = (0, false);
    let mut next = 0;
    for (n, (&at, line)) in calls.iter().zip(replies).enumerate() {
        for record in &records[next..at] {
            match record["event"].as_str() {
                Some("revoked") => since_owner_revoked = true,
                Some("policy_reloaded") => since_owner_revoked = false,
                _ => {}
            }
        }
        next = at;
        let record = &records[at];
        if let Some(why) = unpaired(line, record, &records[..at], authorized) {
            fail(format!("attempt {n}: {why}"));
        }
        let outcome = record["outcome"].as_str().unwrap_or_default();
        if matches!(outcome, "served" | "suppressed") {
            reached += 1;
        }
        if n < timing {
            if outcome != "served" {
                fail(format!("an undisturbed call was not served: {record}"));
            }
            continue;
        }
        counts.attempts += 1;
        match outcome {
            "served" => {
                counts.served += 1;
                if since_owner_revoked {
                    counts.served_after_revoked += 1;
                }
            }
            "suppressed" => counts.suppressed += 1,
            "refused" => counts.refused += 1,
            _ => {}
        }
    }
    if count != reached {
        fail(format!(
            "the provider was called {count} times; {reached} records say served or suppressed"
        ));
    }
    let end = match failure {
        Some(why) => End::Fail(why),
        None if counts.suppressed == 0 && counts.served_after_revoked >= OVERTAKEN => {
            End::Fail(format!(
                "results were released after the revocation and none was suppressed: {counts:?}"
            ))
        }
        None if counts.suppressed == 0 => End::NotCaused(format!(
            "no attempt was recorded suppressed, and too few were served after a revocation to \
             say why; a possible regression until a hunt on this host reaches one: {counts:?}"
        )),
        None => End::Pass,
    };
    (end, counts)
}

#[cfg(unix)]
pub mod hunt {
    //! The documents and the attempts (§3, §4). The delay before the owner's `revoke` is the
    //! contract's sweep, and on every other attempt a staircase that moves towards the window
    //! from what the attempt before it came to, so that a host whose speed changes under load is
    //! followed rather than missed.

    use std::ffi::OsString;
    use std::io::{Read as _, Seek, SeekFrom};
    use std::path::Path;
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};

    use super::super::audit;
    use super::super::canary;
    use super::super::owner::Owner;
    use super::super::process::{Process, TempDir};
    use super::super::service::{Config, Service, Start, listing};
    use super::super::wire::{self, CLIENT};
    use super::{Authorized, Counts, End, READ, SEARCH, pair};

    pub const STORE: &str = "big-store.json";
    pub const BODIES: &str = "big-bodies.json";
    /// Each document is at most this long; the program's own bound is 1,048,576 bytes.
    const LONGEST: usize = 1_000_000;
    /// The undisturbed calls timed before a hunt.
    const TIMING: usize = 3;

    /// The bounds of a hunt (§4): it ends at the first of these.
    const WANTED: usize = 25;
    const MOST: usize = 2_000;
    const LONGEST_HUNT: Duration = Duration::from_secs(60);
    /// With one suppressed attempt already seen, more is not waited for past this.
    const ENOUGH: Duration = Duration::from_secs(10);

    fn message(n: usize) -> String {
        format!(
            "{{\"id\":\"rc-big-{n:05}\",\"account\":\"personal\",\"mailbox\":\"INBOX\",\
             \"sender\":{{\"name\":\"ZQ7 Held Sender\",\"address\":\"held@sender.example\"}},\
             \"subject\":\"zq7hold {}\",\"received_at\":\"2026-11-19T09:00:00Z\",\
             \"unread\":false,\"role\":\"plain\"}}",
            canary::HELD_SUBJECT
        )
    }

    /// The store: as many messages of one mailbox as fit, and the number of them.
    pub fn store() -> (String, usize) {
        let head = "{\"schema\":1,\"accounts\":[{\"key\":\"personal\",\
                    \"address\":\"owner@personal.example\",\"mailboxes\":[\"INBOX\"]}],\
                    \"aliases\":[{\"alias\":\"personal-inbox\",\"account\":\"personal\",\
                    \"mailbox\":\"INBOX\"}],\"messages\":[";
        let tail = "]}";
        // Every message has one length; all but the first have a comma.
        let each = message(0).len() + 1;
        let messages = (LONGEST - head.len() - tail.len() + 1) / each;
        assert!((1..100_000).contains(&messages), "{messages}");
        let all: Vec<String> = (0..messages).map(message).collect();
        (format!("{head}{}{tail}", all.join(",")), messages)
    }

    /// The bodies: one body, of the last message, as long as whole lines make it.
    pub fn bodies(messages: usize) -> String {
        let id = format!("rc-big-{:05}", messages - 1);
        let first = "This message body is synthetic and was invented for Sammy's tests.";
        let line = "An invented filler line of the held message.";
        let document =
            |body: &str| json!({"schema": 1, "bodies": [{"id": id, "body": body}]}).to_string();
        let mut body = format!("{first}\n{}", canary::HELD_BODY);
        // A line feed is two bytes in JSON, and the filler needs no other escaping.
        let room = LONGEST - document(&body).len();
        for _ in 0..room / (line.len() + 2) {
            body.push('\n');
            body.push_str(line);
        }
        document(&body)
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Kind {
        Search,
        Read,
    }

    /// What a hunt came to.
    pub struct Hunt {
        pub end: End,
        pub counts: Counts,
        pub t: Duration,
        pub seconds: f64,
        pub store: (usize, usize),
        pub bodies: usize,
        pub records: Vec<Value>,
    }

    struct Attempts {
        kind: Kind,
        last: String,
        client: Process,
        owner: Owner,
        next: u64,
        replies: Vec<String>,
    }

    /// Waits by sleeping (§4, as amended): a wait that spins takes a processor from the service,
    /// and on a host with one or two of them no revocation then lands in the window.
    fn wait(delay: Duration) {
        std::thread::sleep(delay);
    }

    impl Attempts {
        /// Sends the call and, for a read, approves it. The time returned is when the call was
        /// left to the provider.
        fn begin(&mut self) -> Instant {
            self.next += 1;
            let params = match self.kind {
                Kind::Search => wire::search("personal-inbox", "zq7hold", 5),
                Kind::Read => wire::read("personal-inbox", &self.last),
            };
            let line = wire::request(self.next, CLIENT, "tools/call", params);
            let mut started = Instant::now();
            self.client.send(&line);
            if self.kind == Kind::Read {
                let asked = self.owner.until(|line| line["pending"].is_object());
                let number = asked.last().expect("a line")["pending"]["id"].clone();
                let number = number.as_str().expect("a number");
                started = Instant::now();
                self.owner.send(&format!("approve {number}"));
            }
            started
        }

        fn reply(&mut self) {
            let line = self.client.reply();
            let value: Value = serde_json::from_str(&line).expect("a reply is JSON");
            assert_eq!(value["id"], self.next, "{line}");
            self.replies.push(line);
        }

        /// One attempt of §4.
        fn attempt(&mut self, delay: Duration) {
            self.begin();
            wait(delay);
            self.owner.send("revoke");
            self.owner.until(|line| line["ok"] == "revoke");
            self.reply();
            self.owner.send("reload");
            let said = self.owner.until(|line| line["ok"] == "reload");
            assert_eq!(said.last().expect("a line")["result"], "installed");
        }
    }

    /// The `outcome` of the last `call` record written since `from`, which is advanced.
    fn outcome_since(audit: &Path, from: &mut u64) -> String {
        let mut file = std::fs::File::open(audit).expect("the audit file");
        file.seek(SeekFrom::Start(*from)).expect("a position");
        let mut text = String::new();
        file.read_to_string(&mut text).expect("the new records");
        *from += text.len() as u64;
        text.lines()
            .rev()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|record| record["event"] == "call")
            .and_then(|record| record["outcome"].as_str().map(str::to_owned))
            .expect("the attempt's record is written before its reply")
    }

    /// The staircase: later after a call the revocation beat, earlier after one that beat it.
    struct Staircase {
        delay: Duration,
        step: Duration,
        t: Duration,
        later: Option<bool>,
        run: usize,
    }

    impl Staircase {
        fn new(t: Duration) -> Self {
            Self {
                delay: t / 2,
                step: t / 8,
                t,
                later: None,
                run: 0,
            }
        }

        fn saw(&mut self, outcome: &str) {
            let later = match outcome {
                "refused" => true,
                "served" => false,
                _ => return,
            };
            if self.later == Some(later) {
                self.run += 1;
                if self.run >= 3 {
                    self.step = (self.step * 2).min(self.t);
                }
            } else {
                if self.later.is_some() {
                    self.step = (self.step / 2).max(self.t / 64);
                }
                self.run = 0;
            }
            self.later = Some(later);
            self.delay = if later {
                (self.delay + self.step).min(self.t * 20)
            } else {
                self.delay.saturating_sub(self.step)
            };
        }
    }

    pub fn run(kind: Kind) -> Hunt {
        let (store, messages) = store();
        let bodies = bodies(messages);
        let directory = TempDir::new();
        std::fs::write(directory.path().join(STORE), &store).expect("the store");
        std::fs::write(directory.path().join(BODIES), &bodies).expect("the bodies");
        let service = Service::start_in(Config::Big, Start::default(), directory);
        let mut owner = Owner::connect(&service.control(), service.capture());
        owner.greet(&service.control());
        assert!(owner.next()["ok"] == "hello");
        let client = Process::start(
            [
                OsString::from("bridge"),
                "--endpoint".into(),
                service.endpoint().into(),
            ],
            &[],
        );
        let mut attempts = Attempts {
            kind,
            last: format!("rc-big-{:05}", messages - 1),
            client,
            owner,
            next: 0,
            replies: Vec::new(),
        };

        let mut times: Vec<Duration> = (0..TIMING)
            .map(|_| {
                let started = attempts.begin();
                attempts.reply();
                let taken = started.elapsed();
                if kind == Kind::Read {
                    // The `ok` and the `closed` line of the approval.
                    attempts.owner.until(|line| line["closed"].is_object());
                }
                taken
            })
            .collect();
        times.sort();
        let t = times[TIMING / 2].max(Duration::from_micros(20));

        let audit = service.audit_path();
        let mut from = std::fs::metadata(&audit).expect("the audit file").len();
        let mut staircase = Staircase::new(t);
        let (mut made, mut suppressed) = (0, 0);
        let started = Instant::now();
        while suppressed < WANTED
            && made < MOST
            && started.elapsed() < LONGEST_HUNT
            && !(suppressed > 0 && started.elapsed() >= ENOUGH)
        {
            let adaptive = made % 2 == 1;
            let delay = if adaptive {
                staircase.delay
            } else {
                t * ((made / 2) % 21) as u32 / 10
            };
            attempts.attempt(delay);
            made += 1;
            let outcome = outcome_since(&audit, &mut from);
            suppressed += usize::from(outcome == "suppressed");
            if adaptive {
                staircase.saw(&outcome);
            }
        }
        let seconds = started.elapsed().as_secs_f64();

        let Attempts {
            client,
            owner,
            replies,
            ..
        } = attempts;
        let ended = client.finish();
        assert_eq!((ended.status, ended.stdout.len()), (0, 0), "{ended:?}");
        drop(owner);
        let stopped = service.finish();
        assert_eq!(stopped.status(), 0, "{:?}", stopped.diagnostics);
        assert_eq!(listing(stopped.directory.path()), ["a", BODIES, STORE]);
        stopped.inputs_unchanged();
        let count: usize = stopped
            .diagnostics
            .last()
            .and_then(|line| line.strip_prefix("sammy: stopped provider_calls="))
            .and_then(|count| count.parse().ok())
            .expect("the stop line");
        let records = audit::check(&stopped.audit, Config::Big.rules())
            .expect("the audit file follows its contract");
        let authorized: Authorized = match kind {
            Kind::Search => SEARCH,
            Kind::Read => READ,
        };
        let (end, counts) = pair(&replies, &records, count, TIMING, authorized);
        Hunt {
            end,
            counts,
            t,
            seconds,
            store: (store.len(), messages),
            bodies: bodies.len(),
            records,
        }
    }
}
