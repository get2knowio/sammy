//! Clients and tokens (spec 012, contracts/clients-and-tokens.md §6): through the owner's
//! session and the remote channel, with synthetic data and tokens made by the run itself.

#![cfg(unix)]

mod harness;
mod support;

use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use harness::clock::START_UNIX;
use harness::owner::{await_pending, start};
use harness::process::{Process, TempDir, serve_arguments, store_path};
use harness::remote::{Connection, LIKE_LOCAL, Owner, Remote, files_of, frame, with_remote};
use harness::{default_meta, default_read, default_request, request};
use sammy::clients::{self, MAX_CLIENTS, Table};
use sammy::endpoint::{self, EndpointError};
use serde_json::json;

fn remote() -> Remote {
    Remote::start(&with_remote(LIKE_LOCAL))
}

#[test]
fn ct01_add_list_revoke() {
    let remote = remote();
    let mut owner = remote.owner();
    assert_eq!(
        Remote::tell(&mut owner, "client list"),
        json!({ "ok": "clients", "clients": [] })
    );
    let second = Remote::add(&mut owner, "second");
    let first = Remote::add(&mut owner, "first");
    for token in [&first, &second] {
        assert!(clients::is_token(token));
        assert_eq!(token.len(), 71);
        assert!(token.starts_with("sammy1-"));
    }
    assert_ne!(first, second);
    let listed = Remote::tell(&mut owner, "client list");
    assert_eq!(
        listed,
        json!({ "ok": "clients", "clients": [
            { "name": "first", "registered_at": "2026-12-24T10:00:00Z",
              "expires_at": "never", "last_used": "not since start" },
            { "name": "second", "registered_at": "2026-12-24T10:00:00Z",
              "expires_at": "never", "last_used": "not since start" },
        ] })
    );
    assert_eq!(
        Remote::tell(&mut owner, "client revoke first"),
        json!({ "ok": "client_revoked", "name": "first", "closed": 0 })
    );
    let listed = Remote::tell(&mut owner, "client list");
    assert_eq!(listed["clients"].as_array().map(Vec::len), Some(1));
}

#[test]
fn ct02_the_token_is_shown_once_and_kept_nowhere() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "laptop-agent");
    assert_eq!(remote.call(&token, &default_request("1")).word, "reply");
    let listed = Remote::tell(&mut owner, "client list").to_string();
    let revoked = Remote::tell(&mut owner, "client revoke laptop-agent").to_string();
    assert_eq!(
        remote.call(&token, &default_request("2")).word,
        "credential"
    );
    let secret = token.strip_prefix("sammy1-").expect("the prefix");
    let written = [
        String::from_utf8_lossy(&files_of(remote.directory.path())).into_owned(),
        remote.rig.audit.text(),
        remote.rig.diagnostics().concat(),
        listed,
        revoked,
    ]
    .concat();
    // Neither the token nor any eight characters of it (SC-011).
    for start in 0..=secret.len() - 8 {
        assert!(!written.contains(&secret[start..start + 8]), "at {start}");
    }
    // What is kept is the hash.
    let file = std::fs::read_to_string(remote.clients_file()).expect("the clients file");
    assert_eq!(file, "{\"schema\":1,\"clients\":[]}\n");
}

#[test]
fn ct02_the_file_holds_the_hash() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    let file = std::fs::read_to_string(remote.clients_file()).expect("the clients file");
    let hash: String = sammy::sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(
        file,
        format!(
            "{{\"schema\":1,\"clients\":[{{\"name\":\"laptop-agent\",\
             \"registered_at\":\"2026-12-24T10:00:00Z\",\"token_sha256\":\"{hash}\"}}]}}\n"
        )
    );
    let mode = std::fs::metadata(remote.clients_file())
        .expect("metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn ct03_each_refusal_word() {
    let remote = remote();
    let mut owner = remote.owner();
    let error = |word: &str| json!({ "error": word });
    for line in [
        "client add Upper",
        "client add 1st",
        "client add -a",
        "client add a_b",
        &format!("client add {}", "a".repeat(33)),
        "client revoke Upper",
    ] {
        assert_eq!(Remote::tell(&mut owner, line), error("bad_name"), "{line}");
    }
    assert_eq!(
        Remote::tell(&mut owner, "client revoke nobody"),
        error("no_such_client")
    );
    Remote::add(&mut owner, &"a".repeat(32));
    Remote::add(&mut owner, "once");
    assert_eq!(
        Remote::tell(&mut owner, "client add once"),
        error("name_taken")
    );
    for n in 2..MAX_CLIENTS {
        Remote::add(&mut owner, &format!("c{n}"));
    }
    assert_eq!(
        Remote::tell(&mut owner, "client add one-more"),
        error("too_many_clients")
    );
    // A file that cannot be written: nothing changes.
    let before = std::fs::read_to_string(remote.clients_file()).expect("the file");
    remote
        .store_fails
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        Remote::tell(&mut owner, "client revoke once"),
        error("store_failed")
    );
    assert_eq!(
        std::fs::read_to_string(remote.clients_file()).expect("the file"),
        before
    );
    let listed = Remote::tell(&mut owner, "client list");
    assert_eq!(
        listed["clients"].as_array().map(Vec::len),
        Some(MAX_CLIENTS)
    );
}

/// A revocation whose file cannot be written still stops the client at once; the owner is told
/// that it is not on disk, and can repeat it.
#[test]
fn ct03_a_revocation_that_cannot_be_stored_stops_the_client_for_this_run() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "leaver");
    let stays = Remote::add(&mut owner, "stays");
    let mut waiting = Connection::send(
        &remote.socket(),
        &frame(&token, default_read("1").as_bytes()),
    );
    await_pending(remote.service(), 1);
    let fails = |fail| {
        remote
            .store_fails
            .store(fail, std::sync::atomic::Ordering::SeqCst);
    };
    fails(true);
    let said = harness::owner::tell(&mut owner, "client revoke leaver");
    assert_eq!(said[0], json!({ "error": "store_failed" }));
    assert_eq!(waiting.answer().expect("an answer").word, "reply");
    assert_eq!(remote.rig.spy().reads(), 0);
    assert_eq!(
        remote.call(&token, &default_request("2")).word,
        "credential"
    );
    assert_eq!(remote.call(&stays, &default_request("3")).word, "reply");
    let on_disk = || std::fs::read_to_string(remote.clients_file()).expect("the file");
    assert!(on_disk().contains("leaver"));
    let listed = Remote::tell(&mut owner, "client list");
    assert_eq!(listed["clients"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        Remote::tell(&mut owner, "client add leaver"),
        json!({ "error": "name_taken" })
    );
    fails(false);
    assert_eq!(
        Remote::tell(&mut owner, "client revoke leaver")["ok"],
        "client_revoked"
    );
    assert!(!on_disk().contains("leaver") && on_disk().contains("stays"));
    assert_eq!(
        Remote::tell(&mut owner, "client revoke leaver"),
        json!({ "error": "no_such_client" })
    );
}

#[test]
fn ct03_a_failed_write_registers_nothing() {
    let remote = remote();
    let mut owner = remote.owner();
    remote
        .store_fails
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let reply = Remote::tell(&mut owner, "client add never");
    assert_eq!(reply, json!({ "error": "store_failed" }));
    assert_eq!(
        Remote::tell(&mut owner, "client list"),
        json!({ "ok": "clients", "clients": [] })
    );
    assert!(remote.rig.audit.of("client_registered").is_empty());
}

#[test]
fn ct03_http_off() {
    let rig = harness::rig("example");
    let mut owner = harness::owner::attached(&rig.service, "example");
    for line in ["client add a", "client list", "client revoke a"] {
        assert_eq!(
            harness::owner::tell(&mut owner, line),
            [json!({ "error": "http_off" })],
            "{line}"
        );
    }
}

#[test]
fn ct04_a_revoked_token_is_refused_at_the_next_request() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "leaver");
    let stays = Remote::add(&mut owner, "stays");
    assert_eq!(remote.call(&token, &default_request("1")).word, "reply");
    let before = remote.rig.spy().calls();
    Remote::tell(&mut owner, "client revoke leaver");
    assert_eq!(
        remote.call(&token, &default_request("2")).word,
        "credential"
    );
    assert_eq!(remote.rig.spy().calls(), before);
    assert_eq!(remote.call(&stays, &default_request("3")).word, "reply");
    // The same name again is another client: the old token stays refused.
    let again = Remote::add(&mut owner, "leaver");
    assert_eq!(
        remote.call(&token, &default_request("4")).word,
        "credential"
    );
    assert_eq!(remote.call(&again, &default_request("5")).word, "reply");
}

#[test]
fn ct05_revoking_closes_that_clients_waiting_requests_and_no_other() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "leaver");
    let other = Remote::add(&mut owner, "stays");
    let socket = remote.socket();
    let mut waiting = Connection::send(&socket, &frame(&token, default_read("1").as_bytes()));
    await_pending(remote.service(), 1);
    let mut others = Connection::send(&socket, &frame(&other, default_read("2").as_bytes()));
    await_pending(remote.service(), 2);
    let local = start(remote.service(), 7, &default_read("3"));
    await_pending(remote.service(), 3);

    let asked = Instant::now();
    let replies = harness::owner::tell(&mut owner, "client revoke leaver");
    assert_eq!(
        replies,
        [json!({ "ok": "client_revoked", "name": "leaver", "closed": 1 })]
    );
    let answer = waiting.answer().expect("an answer");
    assert!(
        asked.elapsed() < Duration::from_secs(1),
        "{:?}",
        asked.elapsed()
    );
    assert_eq!(
        answer.json()["result"]["structuredContent"]["error"]["code"],
        "denied"
    );
    let left = await_pending(remote.service(), 2);
    assert!(local.still_waiting());
    assert_eq!(remote.rig.spy().reads(), 0);
    let ids: Vec<String> = left.iter().map(|(id, _)| id.to_string()).collect();
    assert_eq!(ids, ["a-2", "a-3"]);
    let told = owner.events();
    assert!(
        told.iter()
            .any(|line| line.contains(r#""why":"client_revoked""#)),
        "{told:?}"
    );
    harness::owner::tell(&mut owner, "approve a-2");
    assert_eq!(others.answer().expect("an answer").word, "reply");
    harness::owner::tell(&mut owner, "deny a-3");
    local.reply();
}

/// An approval typed after the revocation finds nothing waiting.
#[test]
fn ct05_a_request_of_a_revoked_client_cannot_be_approved() {
    let remote = remote();
    let mut owner = remote.owner();
    let mut reads = 0;
    for n in 0..20 {
        // A client of its own each time, so that no bound of one is reached.
        let name = format!("leaver-{n}");
        let token = Remote::add(&mut owner, &name);
        let mut connection = Connection::send(
            &remote.socket(),
            &frame(&token, default_read("1").as_bytes()),
        );
        let id = await_pending(remote.service(), 1)[0].0;
        harness::owner::tell(&mut owner, &format!("client revoke {name}"));
        harness::owner::tell(&mut owner, &format!("approve {id}"));
        connection.answer();
        reads = remote.rig.spy().reads();
    }
    assert_eq!(reads, 0);
}

/// A caller that is always there, during whose last look, the one between an approval and the
/// read, the owner revokes its client.
struct RevokedAtTheLastLook<'s> {
    remote: &'s Remote,
    approved: bool,
}

impl sammy::service::Presence for RevokedAtTheLastLook<'_> {
    fn gone(&mut self) -> bool {
        let port = self.remote.service().owner_port();
        if self.approved {
            // The registry is asked again after each look, so the one that finds the request
            // no longer listed is the last.
            port.client_revoke("leaver").expect("revoked");
        } else if let Some((id, _)) = port.pending().first() {
            self.approved = port.approve(*id);
        }
        false
    }
}

/// An approval given before the revocation, and not yet redeemed, does not outlive the client.
#[test]
fn ct05_an_approval_does_not_outlive_the_client() {
    use sammy::service::Admission;

    let remote = remote();
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "leaver");
    let Admission::Client(tag) = remote.service().remote_port().admit(1, &token) else {
        panic!("a registered client");
    };
    let mut presence = RevokedAtTheLastLook {
        remote: &remote,
        approved: false,
    };
    let reply = sammy::mcp::Server::new(remote.service().caller_port(), tag).handle_line_watching(
        &sammy_core::Caller::Verified(sammy_core::VerifiedCaller::remote_endpoint()),
        default_read("1").as_bytes(),
        &mut presence,
    );
    assert!(presence.approved);
    assert_eq!(
        harness::tool_error(&harness::json(&reply)),
        json!({ "code": "denied" })
    );
    assert_eq!(remote.rig.spy().reads(), 0);
    let records = remote.rig.audit.of("call");
    assert_eq!(records[0]["reason"], "client_revoked");
    assert_eq!(records[0]["outcome"], "abandoned");
}

/// What the provider was still looking up when the client was revoked is not released to it, as
/// after the owner's `revoke` (specs/006, rows RV03 and RV04).
#[test]
fn ct05_what_a_provider_finds_for_a_client_revoked_meanwhile_is_dropped() {
    use harness::{Gate, Gated, MARKER};

    for reads in [false, true] {
        let gate = Gate::default();
        let remote = Remote::over(
            &with_remote(
                r#"[{"id": "remote-search", "operation": "mail.search", "effect": "allow",
                     "mailboxes": ["personal-inbox"]},
                    {"id": "remote-read", "operation": "mail.read", "effect": "allow"}]"#,
            ),
            TempDir::new(),
            Gated {
                inner: sammy_mail_memory::MemoryProvider::new(harness::store()),
                gate: gate.clone(),
                reads,
                searches: !reads,
                previews: false,
            },
        );
        let token = remote.register("leaver");
        let body = if reads {
            default_read("1")
        } else {
            default_request("1")
        };
        let mut connection = Connection::send(&remote.socket(), &frame(&token, body.as_bytes()));
        gate.await_entered();
        remote
            .service()
            .owner_port()
            .client_revoke("leaver")
            .expect("the revocation does not wait for the provider");
        gate.open();
        let reply = connection.answer().expect("an answer").json();
        assert_eq!(harness::tool_error(&reply), json!({ "code": "denied" }));
        assert!(!reply.to_string().contains(MARKER));
        assert_eq!(remote.rig.spy().calls(), 1);
        let records = remote.rig.audit.records();
        let last = &records[records.len() - 2..];
        assert_eq!(last[0]["event"], "client_revoked");
        assert_eq!(last[1]["event"], "call");
        assert_eq!(last[1]["outcome"], "suppressed");
        assert_eq!(last[1]["reason"], "allowed_by_rule");
    }
}

#[test]
fn ct06_the_clients_survive_a_restart() {
    let first = remote();
    let token = first.register("laptop-agent");
    let kept = TempDir::new();
    std::fs::copy(first.clients_file(), endpoint::clients_path(&kept.socket())).expect("copied");
    let second = Remote::restart(&with_remote(LIKE_LOCAL), kept);
    assert_eq!(second.call(&token, &default_request("1")).word, "reply");
}

/// A clients file with these entries.
fn file_of(entries: &[String]) -> String {
    format!(r#"{{"schema":1,"clients":[{}]}}"#, entries.join(","))
}

fn entry(name: &str) -> String {
    format!(
        r#"{{"name":"{name}","registered_at":"2026-12-24T10:00:00Z","token_sha256":"{}"}}"#,
        "0".repeat(64)
    )
}

fn defects() -> Vec<(&'static str, String)> {
    let good = entry("a");
    let many: Vec<String> = (0..=MAX_CLIENTS)
        .map(|n| entry(&format!("c{n}")).replacen(&"0".repeat(64), &format!("{n:064}"), 1))
        .collect();
    assert!(clients::load(&file_of(&many[1..])).is_ok());
    let edit = |from: &str, to: &str| file_of(&[good.replacen(from, to, 1)]);
    vec![
        ("not JSON", "{".to_owned()),
        ("not an object", "[]".to_owned()),
        ("no schema", r#"{"clients":[]}"#.to_owned()),
        ("another schema", r#"{"schema":3,"clients":[]}"#.to_owned()),
        ("no clients", r#"{"schema":1}"#.to_owned()),
        (
            "an unknown member",
            r#"{"schema":1,"clients":[],"x":0}"#.to_owned(),
        ),
        (
            "a repeated key",
            r#"{"schema":1,"schema":1,"clients":[]}"#.to_owned(),
        ),
        (
            "clients not a list",
            r#"{"schema":1,"clients":{}}"#.to_owned(),
        ),
        (
            "an unknown member of a client",
            edit("{", r#"{"expires_at":"x","#),
        ),
        ("a repeated key of a client", edit("{", r#"{"name":"a","#)),
        ("a bad name", edit(r#""name":"a""#, r#""name":"A""#)),
        (
            "a name of another type",
            edit(r#""name":"a""#, r#""name":1"#),
        ),
        ("a bad time", edit("2026-12-24T10:00:00Z", "yesterday")),
        ("a short hash", edit(&"0".repeat(64), &"0".repeat(63))),
        ("an upper-case hash", edit(&"0".repeat(64), &"A".repeat(64))),
        ("no hash", edit(r#","token_sha256""#, r#","other""#)),
        ("a repeated name", file_of(&[good.clone(), good.clone()])),
        (
            "one token for two names",
            file_of(&[good.clone(), good.replacen(r#""a""#, r#""b""#, 1)]),
        ),
        ("too many clients", file_of(&many)),
        (
            "too large",
            format!("{}{}", file_of(&[]), " ".repeat(16 * 1024)),
        ),
    ]
}

#[test]
fn ct07_each_defect_refuses_the_whole_file() {
    let other = entry("b").replacen(&"0".repeat(64), &"1".repeat(64), 1);
    assert!(clients::load(&file_of(&[entry("a"), other])).is_ok());
    assert!(clients::load(&file_of(&[])).is_ok());
    for (label, text) in defects() {
        assert!(clients::load(&text).is_err(), "{label}");
    }
}

/// The time the table is asked with where no expiry is in play.
const NOW: clients::Now = clients::Now {
    unix: START_UNIX,
    elapsed: 0,
};

/// The service's arguments with the remote endpoint in `directory`.
fn arguments(directory: &TempDir) -> Vec<std::ffi::OsString> {
    let mut arguments = serve_arguments(
        &directory.path().join("local"),
        &harness::process::policy_path(),
        &store_path(),
    );
    arguments.push("--http-endpoint".into());
    arguments.push(directory.socket().into());
    arguments
}

#[test]
fn ct07_a_defective_file_refuses_the_start() {
    for (label, text) in [
        ("a repeated name", file_of(&[entry("a"), entry("a")])),
        (
            "too large",
            format!("{}{}", file_of(&[]), " ".repeat(16 * 1024)),
        ),
    ] {
        let directory = TempDir::new();
        let path = endpoint::clients_path(&directory.socket());
        endpoint::private_replace(&path, text.as_bytes()).expect("written");
        let ended = Process::start(arguments(&directory), &[]).finish();
        assert_eq!(ended.status, 73, "{label}: {ended:?}");
        assert_eq!(ended.stderr, ["sammy: clients file refused"], "{label}");
        assert!(!directory.socket().exists(), "{label}");
        assert!(!directory.path().join("local").exists(), "{label}");
    }
}

#[test]
fn ct08_a_file_others_can_access_is_refused() {
    let directory = TempDir::new();
    let path = endpoint::clients_path(&directory.socket());
    std::fs::write(&path, file_of(&[])).expect("written");
    for mode in [0o644, 0o660, 0o604] {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("set");
        assert_eq!(
            endpoint::private_read(&path, clients::MAX_FILE_BYTES),
            Err(EndpointError::NotRestricted),
            "{mode:o}"
        );
        let ended = Process::start(arguments(&directory), &[]).finish();
        assert_eq!(ended.status, 73, "{ended:?}");
        assert_eq!(ended.stderr, ["sammy: clients file not restricted"]);
        assert!(!directory.socket().exists());
    }
    // A link to an owner-only file is not the file.
    std::fs::remove_file(&path).expect("removed");
    let elsewhere = directory.path().join("elsewhere");
    endpoint::private_replace(&elsewhere, file_of(&[]).as_bytes()).expect("written");
    std::os::unix::fs::symlink(&elsewhere, &path).expect("a link");
    assert_eq!(
        endpoint::private_read(&path, clients::MAX_FILE_BYTES),
        Err(EndpointError::NotRestricted)
    );
}

#[test]
fn ct09_every_comparison_visits_every_entry() {
    let tokens: Vec<String> = (0..5)
        .map(|n| clients::token_of(&format!("{n:064}")))
        .collect();
    let entries: Vec<String> = tokens
        .iter()
        .enumerate()
        .map(|(n, token)| {
            let hash: String = sammy::sha256::digest(token.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            entry(&format!("c{n}")).replacen(&"0".repeat(64), &hash, 1)
        })
        .collect();
    let table: Table = clients::load(&file_of(&entries)).expect("a table");
    for (n, token) in tokens.iter().enumerate() {
        let verified = table.verify(token, NOW);
        assert_eq!(verified.compared, 5);
        assert_eq!(
            verified.client.map(|c| c.name.to_string()),
            Some(format!("c{n}"))
        );
    }
    let unknown = clients::token_of(&"f".repeat(64));
    let verified = table.verify(&unknown, NOW);
    assert_eq!((verified.compared, verified.client.is_none()), (5, true));
    assert!(table.verify("", NOW).client.is_none());

    // An expired entry is compared like any other, wherever it stands, and whether it has
    // expired is decided after the match.
    let entries: Vec<String> = entries
        .iter()
        .map(|e| with_expiry(e, "2000-01-01T00:00:00Z"))
        .collect();
    let table = clients::load(&file_of_2(&entries)).expect("a table");
    for (n, token) in tokens.iter().enumerate() {
        let verified = table.verify(token, NOW);
        assert_eq!(verified.compared, 5);
        assert!(verified.client.is_none());
        assert_eq!(
            verified.expired.map(|c| c.name.to_string()),
            Some(format!("c{n}"))
        );
    }
    let verified = table.verify(&unknown, NOW);
    assert_eq!((verified.compared, verified.expired.is_none()), (5, true));
}

#[test]
fn ct10_the_records_of_the_owners_acts() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "laptop-agent");
    let mut waiting = Connection::send(
        &remote.socket(),
        &frame(&token, default_read("1").as_bytes()),
    );
    await_pending(remote.service(), 1);
    Remote::tell(&mut owner, "client revoke laptop-agent");
    waiting.answer();
    let said: Vec<_> = remote
        .rig
        .audit
        .records()
        .into_iter()
        .map(|r| {
            assert!(r.get("count").is_none());
            (
                r["event"].clone(),
                r["caller"].clone(),
                r["reason"].clone(),
                r["outcome"].clone(),
            )
        })
        .collect();
    let row = |event: &str, caller: &str, reason: &str, outcome: Option<&str>| {
        (json!(event), json!(caller), json!(reason), json!(outcome))
    };
    let name = "remote-laptop-agent";
    assert_eq!(
        said,
        [
            row("owner_attached", "owner", "attached", None),
            row("client_registered", name, "registered", None),
            row("approval_requested", name, "awaiting_owner", None),
            row("client_revoked", name, "client_revoked", None),
            row("call", name, "client_revoked", Some("abandoned")),
        ]
    );
}

#[test]
fn ct10_a_client_is_not_registered_if_it_cannot_be_recorded() {
    let remote = remote();
    let mut owner = remote.owner();
    remote.rig.audit.fail();
    assert_eq!(
        Remote::tell(&mut owner, "client add never"),
        json!({ "error": "store_failed" })
    );
    assert_eq!(
        Remote::tell(&mut owner, "client list"),
        json!({ "ok": "clients", "clients": [] })
    );
    let file = std::fs::read_to_string(remote.clients_file()).unwrap_or_default();
    assert!(!file.contains("never"), "{file}");
}

/// The other way round for a revocation: like the owner's `revoke`, it makes things safe, so it
/// stands without a record.
#[test]
fn ct10_a_client_is_revoked_even_if_it_cannot_be_recorded() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = Remote::add(&mut owner, "leaver");
    remote.rig.audit.fail();
    assert_eq!(
        Remote::tell(&mut owner, "client revoke leaver"),
        json!({ "ok": "client_revoked", "name": "leaver", "closed": 0 })
    );
    let file = std::fs::read_to_string(remote.clients_file()).expect("the file");
    assert!(!file.contains("leaver"), "{file}");
    assert_eq!(
        remote.call(&token, &default_request("1")).word,
        "credential"
    );
    assert_eq!(remote.rig.spy().calls(), 0);
}

#[test]
fn ct11_nothing_a_caller_sends_reaches_the_commands() {
    let remote = remote();
    let token = remote.register("laptop-agent");
    let before = std::fs::read_to_string(remote.clients_file()).expect("the file");
    for body in [
        "client add intruder",
        "client list",
        "client revoke laptop-agent",
    ] {
        assert_eq!(remote.call(&token, body).word, "silent", "{body}");
        assert_eq!(harness::send(remote.service(), body).line, None);
    }
    for (name, arguments) in [
        ("client.add", r#"{"name":"intruder"}"#),
        ("client_revoke", r#"{"name":"laptop-agent"}"#),
    ] {
        let reply = remote.call(&token, &harness::call("1", name, arguments));
        assert_eq!(reply.json()["error"]["message"], "Unknown tool");
    }
    let reply = remote.call(&token, &request("2", "client/add", &default_meta()));
    assert_eq!(reply.json()["error"]["code"], -32601);
    assert_eq!(
        std::fs::read_to_string(remote.clients_file()).expect("the file"),
        before
    );
    assert!(remote.rig.audit.of("client_revoked").is_empty());
    assert_eq!(remote.rig.audit.of("client_registered").len(), 1);
}

// ---------------------------------------------------------------------------------------------
// Expiry and "last used" (spec 012, contracts/follow-on.md §3, issue #116)
// ---------------------------------------------------------------------------------------------

const DAY: u64 = 86_400;
/// When a client added at the clock's start with `expires=30` ends: 2027-01-23T10:00:00Z.
const END: u64 = START_UNIX + 30 * DAY;

/// Registers a client with an expiry and gives its token.
fn add_for(owner: &mut Owner<'_>, name: &str, days: u16) -> String {
    let reply = Remote::tell(owner, &format!("client add {name} expires={days}"));
    assert_eq!(reply["ok"], "client_added", "{reply}");
    reply["token"].as_str().expect("a token").to_owned()
}

fn with_expiry(entry: &str, expires_at: &str) -> String {
    entry.replacen('{', &format!(r#"{{"expires_at":"{expires_at}","#), 1)
}

fn file_of_2(entries: &[String]) -> String {
    format!(r#"{{"schema":2,"clients":[{}]}}"#, entries.join(","))
}

fn hash_of(token: &str) -> String {
    sammy::sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn on_disk(remote: &Remote) -> String {
    std::fs::read_to_string(remote.clients_file()).expect("the clients file")
}

fn listed(owner: &mut Owner<'_>, name: &str) -> serde_json::Value {
    let reply = Remote::tell(owner, "client list");
    reply["clients"]
        .as_array()
        .and_then(|all| all.iter().find(|c| c["name"] == name))
        .cloned()
        .unwrap_or_else(|| panic!("{name} in {reply}"))
}

/// The reason and the outcome of the last record of a call.
fn last_call(remote: &Remote) -> (serde_json::Value, serde_json::Value) {
    let start = Instant::now();
    loop {
        if let Some(record) = remote.rig.audit.of("call").last() {
            return (record["reason"].clone(), record["outcome"].clone());
        }
        assert!(start.elapsed() < Duration::from_secs(60), "no record");
        std::thread::yield_now();
    }
}

#[test]
fn ct13_the_file_is_schema_2_only_while_a_client_expires() {
    let remote = remote();
    let mut owner = remote.owner();
    let plain = Remote::add(&mut owner, "plain");
    assert!(on_disk(&remote).starts_with(r#"{"schema":1,"#));
    let timed = add_for(&mut owner, "timed", 30);
    assert_eq!(
        on_disk(&remote),
        format!(
            "{{\"schema\":2,\"clients\":[\
             {{\"name\":\"plain\",\"registered_at\":\"2026-12-24T10:00:00Z\",\
             \"token_sha256\":\"{}\"}},\
             {{\"name\":\"timed\",\"registered_at\":\"2026-12-24T10:00:00Z\",\
             \"expires_at\":\"2027-01-23T10:00:00Z\",\"token_sha256\":\"{}\"}}]}}\n",
            hash_of(&plain),
            hash_of(&timed)
        )
    );
    let mode = std::fs::metadata(remote.clients_file())
        .expect("metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    // What was written is read again.
    let table = clients::load(&on_disk(&remote)).expect("loads");
    assert_eq!(table.len(), 2);
    Remote::tell(&mut owner, "client revoke timed");
    assert!(on_disk(&remote).starts_with(r#"{"schema":1,"#));
}

#[test]
fn ct13_a_schema_1_file_means_what_it_did_and_is_not_rewritten_by_reading() {
    use std::os::unix::fs::MetadataExt;

    let token = clients::token_of(&"7".repeat(64));
    let text = file_of(&[entry("old").replacen(&"0".repeat(64), &hash_of(&token), 1)]);
    let directory = TempDir::new();
    let path = endpoint::clients_path(&directory.socket());
    endpoint::private_replace(&path, text.as_bytes()).expect("written");
    let before = std::fs::metadata(&path).expect("metadata").ino();
    let remote = Remote::restart(&with_remote(LIKE_LOCAL), directory);
    let mut owner = remote.owner();
    assert_eq!(remote.call(&token, &default_request("1")).word, "reply");
    remote.rig.clock.set_unix(START_UNIX + 10_000 * DAY);
    assert_eq!(remote.call(&token, &default_request("2")).word, "reply");
    assert_eq!(listed(&mut owner, "old")["expires_at"], "never");
    assert_eq!(on_disk(&remote), text);
    assert_eq!(std::fs::metadata(&path).expect("metadata").ino(), before);
}

#[test]
fn ct14_the_bounds_of_expires() {
    let remote = remote();
    let mut owner = remote.owner();
    for days in [
        "0",
        "3651",
        "65537",
        "99999999999999999999",
        "",
        "-1",
        "+1",
        "01",
        "1.5",
        "1d",
        "never",
    ] {
        assert_eq!(
            Remote::tell(&mut owner, &format!("client add a expires={days}")),
            json!({ "error": "bad_expiry" }),
            "{days:?}"
        );
    }
    for line in [
        "client add a 30",
        "client add a days=30",
        "client add a expires=1 expires=2",
        "client add expires=1 a",
    ] {
        assert_eq!(
            Remote::tell(&mut owner, line),
            json!({ "error": "invalid" }),
            "{line}"
        );
    }
    assert_eq!(
        Remote::tell(&mut owner, "client list"),
        json!({ "ok": "clients", "clients": [] })
    );
    add_for(&mut owner, "shortest", 1);
    add_for(&mut owner, &"a".repeat(32), 3650);
    assert_eq!(
        listed(&mut owner, "shortest")["expires_at"],
        "2026-12-25T10:00:00Z"
    );
    assert_eq!(
        listed(&mut owner, &"a".repeat(32))["expires_at"],
        "2036-12-21T10:00:00Z"
    );
}

#[test]
fn ct15_an_expired_token_is_refused_like_an_unknown_one() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = add_for(&mut owner, "timed", 30);
    let stays = Remote::add(&mut owner, "stays");
    remote.rig.clock.set_unix(END - 1);
    assert_eq!(remote.call(&token, &default_request("1")).word, "reply");
    let calls = remote.rig.spy().calls();
    let records = remote.rig.audit.of("call").len();

    remote.rig.clock.set_unix(END);
    let expired = remote.call(&token, &default_request("2"));
    let unknown = remote.call(&clients::token_of(&"0".repeat(64)), &default_request("2"));
    assert_eq!(expired, unknown);
    assert_eq!(expired.word, "credential");
    // Refused at the header: nothing waits for a body.
    let header = format!("sammy-remote 1 {token} 1048576\n");
    let mut connection = Connection::send(&remote.socket(), header.as_bytes());
    assert_eq!(connection.answer().expect("an answer"), unknown);
    assert_eq!(remote.rig.spy().calls(), calls);
    assert_eq!(remote.rig.audit.of("call").len(), records);

    let said: Vec<_> = remote
        .rig
        .audit
        .of("credentials_refused")
        .into_iter()
        .map(|r| (r["caller"].clone(), r["reason"].clone(), r["count"].clone()))
        .collect();
    assert_eq!(
        said,
        [
            (json!("remote-timed"), json!("credential_expired"), json!(1)),
            (json!("service"), json!("unknown_credential"), json!(1)),
        ]
    );
    // One record more at the minute's end, with the count of the minute.
    remote.rig.clock.advance(60_000);
    remote.service().remote_port().tick();
    let start = Instant::now();
    loop {
        let found = remote.rig.audit.of("credentials_refused");
        if let Some(record) = found
            .iter()
            .find(|r| r["reason"] == "credential_expired" && r["count"] != 1)
        {
            assert_eq!(record["count"], 2);
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "{found:?}");
        std::thread::yield_now();
    }

    assert_eq!(remote.call(&stays, &default_request("3")).word, "reply");
    // It stays in the list, with its name, until the owner revokes it.
    assert_eq!(
        listed(&mut owner, "timed")["expires_at"],
        "2027-01-23T10:00:00Z"
    );
    assert_eq!(
        Remote::tell(&mut owner, "client add timed"),
        json!({ "error": "name_taken" })
    );
    assert_eq!(
        Remote::tell(&mut owner, "client revoke timed")["ok"],
        "client_revoked"
    );
    let again = Remote::add(&mut owner, "timed");
    assert_eq!(remote.call(&again, &default_request("4")).word, "reply");
}

/// The check after the body: the token was good when the header arrived.
#[test]
fn ct16_a_token_that_expires_before_the_body_is_refused() {
    use sammy::service::Admission;

    let remote = remote();
    let mut owner = remote.owner();
    let token = add_for(&mut owner, "timed", 30);
    let port = remote.service().remote_port();
    remote.rig.clock.set_unix(END - 1);
    assert!(port.recognizes(&token));
    remote.rig.clock.set_unix(END);
    assert_eq!(port.admit(1, &token), Admission::Unknown);
    assert_eq!(
        remote.rig.audit.of("credentials_refused")[0]["reason"],
        "credential_expired"
    );
}

/// The check before the engine decides: the call was admitted in time.
#[test]
fn ct17_a_token_that_expires_before_the_decision_gets_nothing() {
    use sammy::service::Admission;

    let remote = remote();
    let mut owner = remote.owner();
    let token = add_for(&mut owner, "timed", 30);
    // A search, which would be allowed, and a read, which would be asked about. Each has a
    // client of its own, so that neither finds what the other has already found out.
    let other = add_for(&mut owner, "other", 30);
    let port = remote.service().remote_port();
    let admitted: Vec<_> = [(token, default_request("1")), (other, default_read("2"))]
        .into_iter()
        .map(|(token, body)| match port.admit(1, &token) {
            Admission::Client(tag) => (tag, body),
            admission => panic!("{admission:?}"),
        })
        .collect();
    remote.rig.clock.set_unix(END);
    for (tag, body) in admitted {
        let reply = sammy::mcp::Server::new(remote.service().caller_port(), tag).handle_line(
            &sammy_core::Caller::Verified(sammy_core::VerifiedCaller::remote_endpoint()),
            body.as_bytes(),
        );
        assert_eq!(
            harness::tool_error(&harness::json(&reply)),
            json!({ "code": "denied" })
        );
        assert_eq!(
            last_call(&remote),
            (json!("credential_expired"), json!("abandoned"))
        );
    }
    assert_eq!(remote.rig.audit.of("call").len(), 2);
    assert_eq!(remote.rig.spy().calls(), 0);
    assert_eq!(remote.rig.spy().previews(), 0);
}

#[test]
fn ct18_the_waiting_requests_of_an_expiring_client_are_closed() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = add_for(&mut owner, "timed", 30);
    let other = add_for(&mut owner, "stays", 31);
    let socket = remote.socket();
    let mut waiting = Connection::send(&socket, &frame(&token, default_read("1").as_bytes()));
    await_pending(remote.service(), 1);
    let mut others = Connection::send(&socket, &frame(&other, default_read("2").as_bytes()));
    await_pending(remote.service(), 2);
    let local = start(remote.service(), 7, &default_read("3"));
    await_pending(remote.service(), 3);

    remote.rig.clock.set_unix(END);
    let answer = waiting.answer().expect("an answer");
    assert_eq!(
        answer.json()["result"]["structuredContent"]["error"]["code"],
        "denied"
    );
    assert_eq!(
        last_call(&remote),
        (json!("credential_expired"), json!("abandoned"))
    );
    await_pending(remote.service(), 2);
    assert!(local.still_waiting());
    assert_eq!(remote.rig.spy().reads(), 0);
    let told = owner.events();
    assert!(
        told.iter()
            .any(|line| line.contains(r#""why":"credential_expired""#)),
        "{told:?}"
    );
    assert_eq!(
        harness::owner::tell(&mut owner, "approve a-1"),
        [json!({ "error": "not_pending" })]
    );
    harness::owner::tell(&mut owner, "approve a-2");
    assert_eq!(others.answer().expect("an answer").word, "reply");
    harness::owner::tell(&mut owner, "deny a-3");
    local.reply();
}

/// A caller that is always there, during whose last look, the one between an approval and the
/// read, its client's token expires.
struct ExpiredAtTheLastLook<'s> {
    remote: &'s Remote,
    approved: bool,
    expired: bool,
}

impl sammy::service::Presence for ExpiredAtTheLastLook<'_> {
    fn gone(&mut self) -> bool {
        let port = self.remote.service().owner_port();
        if self.approved {
            self.remote.rig.clock.set_unix(END);
            self.expired = true;
        } else if let Some((id, _)) = port.pending().first() {
            self.approved = port.approve(*id);
        }
        false
    }
}

/// The check after an approval: an approval given in time is not redeemed afterwards.
#[test]
fn ct19_an_approval_does_not_outlive_the_token() {
    use sammy::service::Admission;

    let remote = remote();
    let mut owner = remote.owner();
    let token = add_for(&mut owner, "timed", 30);
    let Admission::Client(tag) = remote.service().remote_port().admit(1, &token) else {
        panic!("a registered client");
    };
    let mut presence = ExpiredAtTheLastLook {
        remote: &remote,
        approved: false,
        expired: false,
    };
    let reply = sammy::mcp::Server::new(remote.service().caller_port(), tag).handle_line_watching(
        &sammy_core::Caller::Verified(sammy_core::VerifiedCaller::remote_endpoint()),
        default_read("1").as_bytes(),
        &mut presence,
    );
    assert!(presence.approved && presence.expired);
    assert_eq!(
        harness::tool_error(&harness::json(&reply)),
        json!({ "code": "denied" })
    );
    assert_eq!(remote.rig.spy().reads(), 0);
    assert_eq!(
        last_call(&remote),
        (json!("credential_expired"), json!("abandoned"))
    );
}

/// The check before release: what the provider was still looking up when the token expired.
#[test]
fn ct20_what_a_provider_finds_for_an_expired_client_is_dropped() {
    use harness::{Gate, Gated, MARKER};

    for reads in [false, true] {
        let gate = Gate::default();
        let remote = Remote::over(
            &with_remote(
                r#"[{"id": "remote-search", "operation": "mail.search", "effect": "allow",
                     "mailboxes": ["personal-inbox"]},
                    {"id": "remote-read", "operation": "mail.read", "effect": "allow"}]"#,
            ),
            TempDir::new(),
            Gated {
                inner: sammy_mail_memory::MemoryProvider::new(harness::store()),
                gate: gate.clone(),
                reads,
                searches: !reads,
                previews: false,
            },
        );
        let token = {
            let mut owner = remote.owner();
            let reply = harness::owner::tell(&mut owner, "client add timed expires=30");
            reply[0]["token"].as_str().expect("a token").to_owned()
        };
        let body = if reads {
            default_read("1")
        } else {
            default_request("1")
        };
        let mut connection = Connection::send(&remote.socket(), &frame(&token, body.as_bytes()));
        gate.await_entered();
        remote.rig.clock.set_unix(END);
        gate.open();
        let reply = connection.answer().expect("an answer").json();
        assert_eq!(harness::tool_error(&reply), json!({ "code": "denied" }));
        assert!(!reply.to_string().contains(MARKER));
        assert_eq!(remote.rig.spy().calls(), 1);
        let records = remote.rig.audit.of("call");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["decision"], "allow");
        assert_eq!(records[0]["reason"], "credential_expired");
        assert_eq!(records[0]["outcome"], "suppressed");
    }
}

/// The check before the owner is asked: the token expired while the preview was looked up.
#[test]
fn ct21_the_owner_is_not_asked_for_a_token_that_expired_meanwhile() {
    use harness::{Gate, Gated};

    let gate = Gate::default();
    let remote = Remote::over(
        &with_remote(LIKE_LOCAL),
        TempDir::new(),
        Gated {
            inner: sammy_mail_memory::MemoryProvider::new(harness::store()),
            gate: gate.clone(),
            reads: false,
            searches: false,
            previews: true,
        },
    );
    let mut owner = remote.owner();
    let reply = harness::owner::tell(&mut owner, "client add timed expires=30");
    let token = reply[0]["token"].as_str().expect("a token").to_owned();
    let mut connection = Connection::send(
        &remote.socket(),
        &frame(&token, default_read("1").as_bytes()),
    );
    gate.await_entered();
    remote.rig.clock.set_unix(END);
    gate.open();
    let reply = connection.answer().expect("an answer").json();
    assert_eq!(harness::tool_error(&reply), json!({ "code": "denied" }));
    assert!(remote.rig.audit.of("approval_requested").is_empty());
    assert_eq!(remote.rig.spy().reads(), 0);
    assert_eq!(
        remote.rig.audit.of("call")[0]["reason"],
        "credential_expired"
    );
}

/// A clock that is set back does not give a refused token its life back while the service
/// runs, and a clock that cannot say what time it is ends every token that has an end.
#[test]
fn ct22_the_clock_does_not_extend_a_token() {
    let remote = remote();
    let mut owner = remote.owner();
    let timed = add_for(&mut owner, "timed", 30);
    let unseen = add_for(&mut owner, "unseen", 30);
    let forever = Remote::add(&mut owner, "forever");
    remote.rig.clock.set_unix(END + 5 * DAY);
    assert_eq!(
        remote.call(&timed, &default_request("1")).word,
        "credential"
    );
    remote.rig.clock.set_unix(START_UNIX);
    assert_eq!(
        remote.call(&timed, &default_request("2")).word,
        "credential"
    );
    // One that was not presented meanwhile is judged by the clock as it is.
    assert_eq!(remote.call(&unseen, &default_request("3")).word, "reply");
    // The system clock gives 0 for a time it cannot say.
    remote.rig.clock.set_unix(0);
    assert_eq!(
        remote.call(&unseen, &default_request("4")).word,
        "credential"
    );
    assert_eq!(remote.call(&forever, &default_request("5")).word, "reply");
}

/// An end that the file's form of a time cannot hold is not written: the next start would
/// refuse the file.
#[test]
fn ct22_an_expiry_that_cannot_be_written_registers_nothing() {
    let remote = remote();
    let mut owner = remote.owner();
    for unix in [253_402_300_000, u64::MAX] {
        remote.rig.clock.set_unix(unix);
        assert_eq!(
            Remote::tell(&mut owner, "client add late expires=3650"),
            json!({ "error": "store_failed" }),
            "{unix}"
        );
    }
    assert!(remote.rig.audit.of("client_registered").is_empty());
}

#[test]
fn ct23_schema_2_is_read_strictly() {
    let good = entry("a");
    let timed = with_expiry(&good, "2027-01-23T10:00:00Z");
    let other = entry("b").replacen(&"0".repeat(64), &"1".repeat(64), 1);
    for text in [
        file_of_2(&[]),
        file_of_2(&[timed.clone(), other.clone()]),
        // One that has ended loads: it is refused when presented.
        file_of_2(&[with_expiry(&good, "2000-02-29T00:00:00Z")]),
    ] {
        assert!(clients::load(&text).is_ok(), "{text}");
    }
    for bad in [
        "",
        "never",
        "2027-01-23",
        "2027-13-01T00:00:00Z",
        "2027-00-01T00:00:00Z",
        "2027-02-29T00:00:00Z",
        "2027-01-00T00:00:00Z",
        "2027-01-01T24:00:00Z",
        "2027-01-01T00:60:00Z",
        "2027-01-01T00:00:60Z",
        "1969-12-31T23:59:59Z",
        "2027-01-01T00:00:00+00:00",
    ] {
        let text = file_of_2(&[with_expiry(&good, bad)]);
        assert!(clients::load(&text).is_err(), "{bad:?}");
    }
    for (label, text) in [
        (
            "an expiry in schema 1",
            file_of(std::slice::from_ref(&timed)),
        ),
        (
            "a number",
            file_of_2(&[good.replacen('{', r#"{"expires_at":1,"#, 1)]),
        ),
        (
            "null",
            file_of_2(&[good.replacen('{', r#"{"expires_at":null,"#, 1)]),
        ),
        (
            "written twice",
            file_of_2(&[with_expiry(&timed, "2027-01-23T10:00:00Z")]),
        ),
        (
            "an unknown member",
            file_of_2(&[good.replacen('{', r#"{"profile":"x","#, 1)]),
        ),
    ] {
        assert!(clients::load(&text).is_err(), "{label}");
    }
}

#[test]
fn ct23_a_bad_expiry_refuses_the_start() {
    let directory = TempDir::new();
    let path = endpoint::clients_path(&directory.socket());
    let text = file_of_2(&[with_expiry(&entry("a"), "soon")]);
    endpoint::private_replace(&path, text.as_bytes()).expect("written");
    let ended = Process::start(arguments(&directory), &[]).finish();
    assert_eq!(ended.status, 73, "{ended:?}");
    assert_eq!(ended.stderr, ["sammy: clients file refused"]);
}

#[test]
fn ct24_last_used_is_the_last_accepted_request_and_is_not_kept() {
    let remote = remote();
    let mut owner = remote.owner();
    let token = add_for(&mut owner, "timed", 30);
    let used = |owner: &mut Owner<'_>| listed(owner, "timed")["last_used"].clone();
    assert_eq!(used(&mut owner), "not since start");
    let written = on_disk(&remote);
    remote.rig.clock.set_unix(START_UNIX + 61);
    assert_eq!(remote.call(&token, &default_request("1")).word, "reply");
    assert_eq!(used(&mut owner), "2026-12-24T10:01:01Z");
    // A request the policy refuses was still accepted with its token.
    remote.rig.clock.set_unix(START_UNIX + 120);
    remote.call(&token, &harness::call("2", "mail.send", "{}"));
    assert_eq!(used(&mut owner), "2026-12-24T10:02:00Z");
    assert_eq!(on_disk(&remote), written, "no write for a request");
    // Neither a call over the bound nor an expired token is an accepted request.
    for _ in 2..sammy::limits::CALLS_PER_MINUTE {
        remote.call(&token, &harness::list("3"));
    }
    remote.rig.clock.set_unix(START_UNIX + 180);
    assert_eq!(remote.call(&token, &default_request("4")).word, "limit");
    remote.rig.clock.set_unix(END);
    assert_eq!(
        remote.call(&token, &default_request("5")).word,
        "credential"
    );
    assert_eq!(used(&mut owner), "2026-12-24T10:02:00Z");

    let kept = TempDir::new();
    std::fs::copy(
        remote.clients_file(),
        endpoint::clients_path(&kept.socket()),
    )
    .expect("copied");
    let second = Remote::restart(&with_remote(LIKE_LOCAL), kept);
    let mut owner = second.owner();
    assert_eq!(used(&mut owner), "not since start");
    assert_eq!(
        listed(&mut owner, "timed")["expires_at"],
        "2027-01-23T10:00:00Z"
    );
}

/// How a client comes to its end while a request of its is on the way.
#[derive(Clone, Copy, Debug)]
enum End {
    Expired,
    Revoked,
}

impl End {
    fn come<P: sammy_core::MailProvider + Send + Sync + 'static>(self, remote: &Remote<P>) {
        match self {
            Self::Expired => remote.rig.clock.set_unix(END),
            Self::Revoked => {
                let port = remote.service().owner_port();
                port.client_revoke("timed").expect("revoked");
            }
        }
    }

    fn reason(self) -> &'static str {
        match self {
            Self::Expired => "credential_expired",
            Self::Revoked => "client_revoked",
        }
    }
}

/// A provider's failure is an answer too: "no such message" says what the mailbox holds. It is
/// dropped like a result, whichever way the client ended.
#[test]
fn ct25_what_a_provider_fails_with_is_dropped_too() {
    use harness::{Gate, Gated};

    let rules = r#"[{"id": "remote-read", "operation": "mail.read", "effect": "allow"}]"#;
    // Read outright, and a preview for an owner who would be asked.
    for previews in [false, true] {
        for end in [End::Expired, End::Revoked] {
            let gate = Gate::default();
            let remote = Remote::over(
                &with_remote(if previews { LIKE_LOCAL } else { rules }),
                TempDir::new(),
                Gated {
                    inner: sammy_mail_memory::MemoryProvider::new(harness::store()),
                    gate: gate.clone(),
                    reads: !previews,
                    searches: false,
                    previews,
                },
            );
            let mut owner = remote.owner();
            let reply = harness::owner::tell(&mut owner, "client add timed expires=30");
            let token = reply[0]["token"].as_str().expect("a token").to_owned();
            let body = harness::read("1", &harness::read_of("personal-inbox", "p-none-99"));
            let mut connection =
                Connection::send(&remote.socket(), &frame(&token, body.as_bytes()));
            gate.await_entered();
            end.come(&remote);
            gate.open();
            let reply = connection.answer().expect("an answer").json();
            assert_eq!(
                harness::tool_error(&reply),
                json!({ "code": "denied" }),
                "{end:?}, previews: {previews}"
            );
            let records = remote.rig.audit.of("call");
            assert_eq!(records.len(), 1);
            let outcome = if previews { "abandoned" } else { "suppressed" };
            assert_eq!(records[0]["outcome"], outcome);
            assert!(records[0]["error"].is_null());
            if previews {
                assert_eq!(records[0]["reason"], end.reason());
            }
        }
    }
}

/// A call with a repeated argument is answered by field, which tells that the operation is
/// granted: not to a client that ended after it was admitted.
#[test]
fn ct26_a_repeated_argument_tells_an_ended_client_nothing() {
    use sammy::service::Admission;

    for end in [End::Expired, End::Revoked] {
        let remote = remote();
        let mut owner = remote.owner();
        let token = add_for(&mut owner, "timed", 30);
        let Admission::Client(tag) = remote.service().remote_port().admit(1, &token) else {
            panic!("a registered client");
        };
        end.come(&remote);
        let body = harness::search(
            "1",
            r#"{"mailbox":"personal-inbox","mailbox":"x","subject_contains":"receipt","limit":1}"#,
        );
        let reply = sammy::mcp::Server::new(remote.service().caller_port(), tag).handle_line(
            &sammy_core::Caller::Verified(sammy_core::VerifiedCaller::remote_endpoint()),
            body.as_bytes(),
        );
        assert_eq!(
            harness::tool_error(&harness::json(&reply)),
            json!({ "code": "denied" }),
            "{end:?}"
        );
        assert_eq!(
            last_call(&remote),
            (json!(end.reason()), json!("abandoned"))
        );
        let caller = sammy_core::Caller::Verified(sammy_core::VerifiedCaller::remote_endpoint());
        assert!(
            remote
                .service()
                .caller_port()
                .visible(tag, &caller)
                .is_empty()
        );
    }
}

/// Setting the system's clock back while the service runs does not lengthen a life: the time
/// that passes is counted apart from what the clock says, for a client added in this run and
/// for one read from the file.
#[test]
fn ct27_a_clock_set_back_does_not_lengthen_a_life() {
    let first = remote();
    let token = {
        let mut owner = first.owner();
        add_for(&mut owner, "timed", 1)
    };
    let kept = TempDir::new();
    std::fs::copy(first.clients_file(), endpoint::clients_path(&kept.socket())).expect("copied");
    let second = Remote::restart(&with_remote(LIKE_LOCAL), kept);
    for remote in [&first, &second] {
        remote.rig.clock.set_unix(START_UNIX - 7 * DAY);
        remote.rig.clock.advance(DAY * 1_000 - 1);
        assert_eq!(remote.call(&token, &default_request("1")).word, "reply");
        remote.rig.clock.advance(1);
        assert_eq!(
            remote.call(&token, &default_request("2")).word,
            "credential"
        );
    }
}

/// A clock that cannot say the time cannot say when a token is to end.
#[test]
fn ct28_no_expiring_token_is_made_without_the_time() {
    let remote = remote();
    let mut owner = remote.owner();
    remote.rig.clock.set_unix(0);
    assert_eq!(
        Remote::tell(&mut owner, "client add late expires=30"),
        json!({ "error": "store_failed" })
    );
    assert!(remote.rig.audit.of("client_registered").is_empty());
}

/// The largest table there can be is written, read again at a start, and listed.
#[test]
fn ct29_a_full_table_of_expiring_clients_is_read_again() {
    let remote = remote();
    let mut owner = remote.owner();
    for n in 0..MAX_CLIENTS {
        add_for(&mut owner, &format!("{}-{n:02}", "a".repeat(29)), 3650);
    }
    let text = on_disk(&remote);
    assert!(text.len() <= clients::MAX_FILE_BYTES);
    assert_eq!(clients::load(&text).expect("loads").len(), MAX_CLIENTS);
}

/// What was found expired, and what was revoked, stays out while the file cannot be written.
#[test]
fn ct30_an_unwritable_file_does_not_keep_an_expired_token_in_use() {
    use std::sync::atomic::Ordering;

    let remote = remote();
    let mut owner = remote.owner();
    let timed = add_for(&mut owner, "timed", 30);
    let stays = add_for(&mut owner, "stays", 31);
    remote.store_fails.store(true, Ordering::SeqCst);
    remote.rig.clock.set_unix(END);
    assert_eq!(
        remote.call(&timed, &default_request("1")).word,
        "credential"
    );
    assert_eq!(remote.call(&stays, &default_request("2")).word, "reply");
    remote.rig.clock.set_unix(START_UNIX);
    assert_eq!(
        remote.call(&timed, &default_request("3")).word,
        "credential"
    );
    for line in ["client revoke timed", "client add more expires=1"] {
        assert_eq!(
            Remote::tell(&mut owner, line),
            json!({ "error": "store_failed" })
        );
    }
    assert_eq!(
        remote.call(&timed, &default_request("4")).word,
        "credential"
    );
}
