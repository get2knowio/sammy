//! The remote endpoint (spec 012, contracts/remote-endpoint.md §8 and scenario-matrix.md §1),
//! through the channel itself, with the provider's own count.

#![cfg(unix)]

mod harness;
mod support;

use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use harness::owner::{await_pending, tell};
use harness::process::TempDir;
use harness::remote::{Answer, Connection, LIKE_LOCAL, Remote, frame, with_remote};
use harness::{
    call, default_meta, default_read, default_request, discover, line, list, request, search, send,
};
use sammy::clients;
use sammy::endpoint::{self, EndpointError};
use support::EXAMPLE;

fn remote() -> Remote {
    Remote::start(&with_remote(LIKE_LOCAL))
}

#[test]
fn re01_a_frame_is_answered_as_the_same_line() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    let other = harness::rig("example");
    for request_line in [
        discover("1"),
        list("2"),
        default_request("3"),
        search(
            "4",
            r#"{"mailbox":"work-inbox","subject_contains":"receipt","limit":5}"#,
        ),
        call("5", "mail.send", "{}"),
        call("6", "shell.exec", "{}"),
        search("7", r#"{"mailbox":"personal-inbox"}"#),
        request("8", "resources/list", &default_meta()),
        // A line feed between members is white space to the reader of a whole frame.
        default_request("9").replacen(',', ",\n", 1),
    ] {
        let local = send(&other.service, &request_line);
        let answered = remote.call(&token, &request_line);
        assert_eq!(answered.word, "reply", "{request_line}");
        assert_eq!(answered.bytes, line(&local).as_bytes(), "{request_line}");
    }
    assert_eq!(remote.rig.spy().calls(), other.spy().calls());
    // A message the strict layer answers nothing to.
    for silent in ["", "not json", r#"{"jsonrpc":"2.0","method":"tools/list"}"#] {
        assert_eq!(remote.call(&token, silent).word, "silent", "{silent}");
    }
}

/// Default deny through the channel: a document without `remote`, a registered client, and
/// nothing is listed, served or asked of the provider (FR-025, FR-028).
#[test]
fn pr01_pr12_without_remote_rules_a_registered_client_gets_nothing() {
    let remote = Remote::start(EXAMPLE);
    let token = remote.register("laptop-agent");
    let listed = remote.call(&token, &list("1")).json();
    assert_eq!(listed["result"]["tools"], serde_json::json!([]), "{listed}");
    for request_line in [default_request("2"), default_read("3")] {
        let reply = remote.call(&token, &request_line).json();
        assert_eq!(reply["error"]["message"], "Unknown tool", "{reply}");
    }
    assert_eq!(remote.rig.spy().calls(), 0);
    let calls = remote.rig.audit.of("call");
    assert_eq!(calls.len(), 2);
    for record in calls {
        assert_eq!(record["caller"], "remote-laptop-agent");
        assert_eq!(record["decision"], "deny");
        assert_eq!(record["outcome"], "refused");
    }
}

#[test]
fn re02_a_token_that_is_no_clients_reaches_nothing() {
    let remote = remote();
    let mut owner = remote.owner();
    let revoked = Remote::add(&mut owner, "gone");
    Remote::tell(&mut owner, "client revoke gone");
    let token = Remote::add(&mut owner, "here");
    let mut last = token.clone();
    let end = if last.pop() == Some('0') { '1' } else { '0' };
    last.push(end);
    let cases = [
        ("unknown", clients::token_of(&"0".repeat(64))),
        ("one digit off", last),
        ("revoked", revoked),
        ("upper case", token.to_uppercase()),
        ("another prefix", token.replacen("sammy1", "sammy2", 1)),
        ("short", token[..token.len() - 1].to_owned()),
        ("long", format!("{token}0")),
    ];
    let before = remote.rig.audit.of("call").len();
    for (label, token) in cases {
        let answer = remote.call(&token, &default_request("1"));
        assert_eq!(
            answer,
            Answer {
                word: "credential".to_owned(),
                bytes: Vec::new()
            },
            "{label}"
        );
    }
    assert_eq!(remote.rig.spy().calls(), 0);
    assert_eq!(remote.rig.audit.of("call").len(), before);
    // The first is recorded at once, with its count.
    let refused = remote.rig.audit.of("credentials_refused");
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert_eq!(refused[0]["caller"], "service");
    assert_eq!(refused[0]["reason"], "unknown_credential");
    assert_eq!(refused[0]["count"], 1);
}

/// What a frame that is no request comes to: the connection is closed with no answer.
fn refused(remote: &Remote, label: &str, bytes: &[u8], half_close: bool) {
    // Read before anything is sent: the service may count it before this thread goes on.
    let before = remote.service().remote_port().bad_frames();
    let mut connection = Connection::send(&remote.socket(), bytes);
    if half_close {
        connection.half_close();
    }
    assert_eq!(connection.answer(), None, "{label}");
    let started = Instant::now();
    while remote.service().remote_port().bad_frames() == before {
        // The count is kept by the connection's thread, around the moment it closes.
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{label}: not counted"
        );
        std::thread::yield_now();
    }
}

#[test]
fn re03_a_bad_frame_is_closed_counted_and_reaches_nothing() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    let body = default_request("1");
    let length = body.len();
    let header = |text: String| [text.as_bytes(), b"\n", body.as_bytes()].concat();
    let cases: Vec<(&str, Vec<u8>)> = vec![
        (
            "another version",
            header(format!("sammy-remote 2 {token} {length}")),
        ),
        (
            "another word",
            header(format!("sammy-local 1 {token} {length}")),
        ),
        ("no length", header(format!("sammy-remote 1 {token}"))),
        (
            "a signed length",
            header(format!("sammy-remote 1 {token} +{length}")),
        ),
        (
            "a leading zero",
            header(format!("sammy-remote 1 {token} 0{length}")),
        ),
        ("not a number", header(format!("sammy-remote 1 {token} x"))),
        (
            "over the bound",
            header(format!("sammy-remote 1 {token} 1048577")),
        ),
        (
            "two spaces",
            header(format!("sammy-remote 1  {token} {length}")),
        ),
        (
            "a member more",
            header(format!("sammy-remote 1 {token} {length} x")),
        ),
        (
            "a long header",
            header(format!("sammy-remote 1 {} {length}", "a".repeat(128))),
        ),
        (
            "a number no integer holds",
            header(format!("sammy-remote 1 {token} {}", "9".repeat(30))),
        ),
        (
            "a carriage return",
            header(format!("sammy-remote 1 {token} {length}\r")),
        ),
        ("a tab", header(format!("sammy-remote 1 {token}\t{length}"))),
        ("no token", header(format!("sammy-remote 1  {length}"))),
        ("not UTF-8", b"sammy-remote 1 \xff\xfe 1\nx".to_vec()),
        ("a control word", b"client list\n".to_vec()),
    ];
    for (label, bytes) in cases {
        refused(&remote, label, &bytes, false);
    }
    // A body that ends before its length.
    let short = frame(&token, body.as_bytes());
    refused(&remote, "a short body", &short[..short.len() - 1], true);
    refused(&remote, "no line feed", b"sammy-remote 1", true);
    refused(&remote, "nothing", b"", true);
    assert_eq!(remote.rig.spy().calls(), 0);
    assert!(remote.rig.audit.of("call").is_empty());
}

#[test]
fn re03_a_slow_sender_is_given_five_seconds_for_each_part() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    let body = default_request("1");
    let whole = frame(&token, body.as_bytes());
    // The header never ends.
    let started = Instant::now();
    refused(&remote, "a slow header", &whole[..10], false);
    let taken = started.elapsed();
    assert!(
        taken >= Duration::from_millis(4500) && taken < Duration::from_secs(15),
        "{taken:?}"
    );
    // The body never ends, and one byte now and then does not extend the time.
    let started = Instant::now();
    let mut connection = Connection::send(&remote.socket(), &whole[..whole.len() - 20]);
    for byte in &whole[whole.len() - 20..whole.len() - 14] {
        std::thread::sleep(Duration::from_secs(1));
        connection.write(&[*byte]);
    }
    assert_eq!(connection.answer(), None);
    let taken = started.elapsed();
    assert!(taken < Duration::from_millis(9000), "{taken:?}");
    assert_eq!(remote.rig.spy().calls(), 0);
}

/// A caller without a token is answered as soon as its header is there: it does not get the
/// time, or the memory, of a body.
#[test]
fn re02_an_unknown_token_is_refused_before_its_body() {
    let remote = remote();
    let unknown = clients::token_of(&"0".repeat(64));
    let started = Instant::now();
    let header = format!("sammy-remote 1 {unknown} 1048576\n");
    let mut connection = Connection::send(&remote.socket(), header.as_bytes());
    assert_eq!(connection.answer().expect("an answer").word, "credential");
    assert!(
        started.elapsed() < Duration::from_secs(4),
        "{:?}",
        started.elapsed()
    );
    // One that sends the whole of it still reads the answer.
    let mut connection = Connection::send(&remote.socket(), &frame(&unknown, &[b'x'; 1 << 20]));
    assert_eq!(connection.answer().expect("an answer").word, "credential");
    // A client revoked while its body is on the way is refused at the end of it.
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "leaver");
    let whole = frame(&token, default_request("1").as_bytes());
    let mut connection = Connection::send(&remote.socket(), &whole[..whole.len() - 1]);
    std::thread::sleep(Duration::from_millis(100));
    Remote::tell(&mut owner, "client revoke leaver");
    connection.write(&whole[whole.len() - 1..]);
    assert_eq!(connection.answer().expect("an answer").word, "credential");
    assert_eq!(remote.rig.spy().calls(), 0);
}

/// The time to take an answer is five seconds for all of it: a caller that takes nothing, or a
/// little now and then, does not keep its place. The answer is larger than a socket holds,
/// because it repeats the request's long `id`.
#[test]
fn re03_an_answer_is_given_five_seconds_to_be_taken() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;

    let remote = remote();
    let token = remote.register("laptop-agent");
    let body = list(&format!("\"{}\"", "i".repeat(1_000_000)));
    for dripping in [false, true] {
        let mut stream = UnixStream::connect(remote.socket()).expect("a connection");
        // The guard is set while the service still holds the connection: macOS refuses to set
        // it on a socket whose other end has gone (seen in CI run 52369169898).
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("a guard");
        stream
            .write_all(&frame(&token, body.as_bytes()))
            .expect("sent");
        let started = Instant::now();
        let mut taken = 0;
        while started.elapsed() < Duration::from_millis(7_500) {
            std::thread::sleep(Duration::from_millis(250));
            if dripping {
                taken += match stream.read(&mut [0; 16 * 1024]) {
                    Ok(count) => count,
                    Err(e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                        ) =>
                    {
                        0
                    }
                    Err(e) => panic!("taken: {e}"),
                };
            }
        }
        // Whatever the socket still held, and then the end: the rest was given up.
        let mut rest = Vec::new();
        stream
            .read_to_end(&mut rest)
            .expect("the service closed it");
        taken += rest.len();
        assert!(
            taken > 0 && taken < 1_000_000,
            "dripping {dripping}: {taken}"
        );
    }
    assert_eq!(remote.call(&token, &default_request("1")).word, "reply");
}

#[test]
fn re06_a_control_word_as_a_body_changes_nothing() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    for word in ["revoke", "reload", "approve a-1", "deny a-1", "list"] {
        let answer = remote.call(&token, word);
        assert_eq!(answer.word, "silent", "{word}");
        assert!(answer.bytes.is_empty());
    }
    assert!(remote.rig.audit.of("revoked").is_empty());
    assert!(remote.rig.audit.of("policy_reloaded").is_empty());
    let served = remote.call(&token, &default_request("1"));
    assert_eq!(served.json()["result"]["isError"], false);
}

#[test]
fn re07_without_clients_nothing_is_remote() {
    let rig = harness::rig("example");
    assert!(rig.service.remote_port().off());
}

#[test]
fn re09_a_socket_others_could_reach_is_refused() {
    let directory = TempDir::new();
    let open = directory.path().join("open");
    std::fs::create_dir(&open).expect("a directory");
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o755)).expect("set");
    assert_eq!(
        endpoint::open(&open.join("s")).map(|_| ()),
        Err(EndpointError::NotRestricted)
    );
    assert!(!open.join("s").exists());
}

/// How a remote request waits for the owner, up to the answer.
fn waiting(remote: &Remote, token: &str, id: &str) -> Connection {
    let connection = Connection::send(&remote.socket(), &frame(token, default_read(id).as_bytes()));
    await_pending(remote.service(), 1);
    connection
}

#[test]
fn re05_closing_the_connection_closes_the_request() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    let mut owner = remote.owner();
    for half in [false, true] {
        let connection = waiting(&remote, &token, "1");
        let id = remote.service().owner_port().pending()[0].0;
        let left = Instant::now();
        let mut kept = None;
        if half {
            connection.half_close();
            kept = Some(connection);
        } else {
            drop(connection);
        }
        await_pending(remote.service(), 0);
        assert!(
            left.elapsed() < Duration::from_secs(1),
            "{:?}",
            left.elapsed()
        );
        assert_eq!(
            tell(&mut owner, &format!("approve {id}")),
            [serde_json::json!({ "error": "not_pending" })]
        );
        drop(kept);
    }
    let start = Instant::now();
    while remote.rig.audit.of("call").len() < 2 {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::yield_now();
    }
    for record in remote.rig.audit.of("call") {
        assert_eq!(record["caller"], "remote-laptop-agent");
        assert_eq!(record["reason"], "caller_gone");
        assert_eq!(record["outcome"], "abandoned");
    }
    assert_eq!(remote.rig.spy().reads(), 0);
}

/// Waits for the record of the call that was number `n`.
fn call_record(remote: &Remote, n: usize) -> serde_json::Value {
    let start = Instant::now();
    loop {
        if let Some(record) = remote.rig.audit.of("call").get(n) {
            return record.clone();
        }
        assert!(start.elapsed() < Duration::from_secs(60), "record {n}");
        std::thread::yield_now();
    }
}

/// SC-005: an approval and a departure at the same moment, 200 times. Whenever the record says
/// the departure was noticed, nothing was read for it.
#[test]
fn rd01_approval_raced_with_departure() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "racer");
    let (mut abandoned, mut served) = (0, 0);
    for n in 0..200 {
        // One client would pass its bound of six asks a minute: the minute is moved on.
        remote.rig.clock.advance(61_000);
        let connection = waiting(&remote, &token, "1");
        let id = remote.service().owner_port().pending()[0].0;
        let reads = remote.rig.spy().reads();
        let service = remote.service();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                if n % 2 == 0 {
                    std::thread::yield_now();
                }
                drop(connection);
            });
            service.owner_port().approve(id);
        });
        let record = call_record(&remote, n);
        await_pending(remote.service(), 0);
        let read = remote.rig.spy().reads() - reads;
        if record["outcome"] == "abandoned" {
            abandoned += 1;
            assert_eq!(read, 0, "repetition {n}: {record}");
        } else {
            served += 1;
            assert_eq!(read, 1, "repetition {n}: {record}");
        }
    }
    assert_eq!(abandoned + served, 200);
    println!("rd01: {abandoned} abandoned, {served} served");
}

#[test]
fn rd02_the_waiting_time_ends_a_remote_request() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    let _owner = remote.owner();
    let mut connection = waiting(&remote, &token, "1");
    remote.rig.clock.advance(harness::WAIT_MS);
    let answer = connection.answer().expect("an answer");
    assert_eq!(
        answer.json()["result"]["structuredContent"]["error"]["code"],
        "denied"
    );
    let record = call_record(&remote, 0);
    assert_eq!(record["reason"], "approval_timeout");
    assert_eq!(record["outcome"], "refused");
    assert_eq!(remote.rig.spy().reads(), 0);
}

#[test]
fn fr034_the_owner_is_told_which_client_asks() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    let mut owner = remote.owner();
    let _connection = waiting(&remote, &token, "1");
    let lines = tell(&mut owner, "list");
    assert_eq!(lines[0]["pending"]["caller"], "remote-laptop-agent");
    assert_eq!(
        lines[0]["pending"]["verified"],
        "remote endpoint, remote profile, client token"
    );
}
