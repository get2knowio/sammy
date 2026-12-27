//! Approvals through the compiled executable (scenario-matrix.md §9). The owner's side is
//! spoken by the test over the real owner's endpoint with the real key file.

mod harness;
mod support;

/// X30: without an endpoint both commands say so.
#[cfg(not(unix))]
#[test]
fn x30_approvals_are_unsupported() {
    use harness::process::{Process, TempDir, policy_path, serve_arguments, store_path};

    let directory = TempDir::new();
    let endpoint = directory.socket();
    let control = directory.path().join("c");
    let mut serve = serve_arguments(&endpoint, &policy_path(), &store_path());
    serve.push("--control".into());
    serve.push(control.clone().into());
    let owner = vec!["owner".into(), "--control".into(), control.into_os_string()];
    for arguments in [serve, owner] {
        let ended = Process::start(arguments, &[]).finish();
        assert_eq!(ended.status, 69);
        assert!(ended.stdout.is_empty());
        assert_eq!(ended.stderr, ["sammy: unsupported on this platform"]);
    }
}

#[cfg(unix)]
mod unix {
    use std::ffi::OsString;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;
    use std::path::{Path, PathBuf};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use sammy::approvals::ApprovalId;
    use sammy::owner::{self, Command};
    use serde_json::{Value, json};

    use crate::harness::process::{
        Ended, Process, TempDir, audit_beside, fixture, policy_path, serve_arguments, spawn_bridge,
        store_path, through_bridge,
    };
    use crate::harness::{
        MARKER, PATIENCE, default_read, default_request, five, ids, list, read, read_of,
    };

    struct Paths {
        directory: TempDir,
        endpoint: PathBuf,
        control: PathBuf,
        key: PathBuf,
        audit: PathBuf,
    }

    impl Paths {
        fn new() -> Self {
            let directory = TempDir::new();
            let endpoint = directory.socket();
            let control = directory.path().join("c");
            let key = directory.path().join("c.key");
            let audit = audit_beside(&endpoint);
            Self {
                directory,
                endpoint,
                control,
                key,
                audit,
            }
        }

        fn arguments(&self, policy: &Path, extra: &[&str]) -> Vec<OsString> {
            let mut arguments = serve_arguments(&self.endpoint, policy, &store_path());
            arguments.push("--bodies".into());
            arguments.push(fixture("mail/bodies.json").into());
            arguments.push("--control".into());
            arguments.push(self.control.clone().into());
            arguments.extend(extra.iter().map(OsString::from));
            arguments
        }

        fn serve_with(&self, policy: &Path, extra: &[&str]) -> Process {
            let service = Process::start(self.arguments(policy, extra), &[]);
            assert_eq!(service.diagnostic(), "sammy: serving");
            service
        }

        fn serve(&self) -> Process {
            self.serve_with(&policy_path(), &[])
        }

        fn records(&self) -> Vec<Value> {
            std::fs::read_to_string(&self.audit)
                .expect("the audit file")
                .lines()
                .map(crate::support::json)
                .collect()
        }

        fn events(&self, event: &str) -> usize {
            self.records()
                .iter()
                .filter(|record| record["event"] == event)
                .count()
        }
    }

    /// The owner's side over the real endpoint.
    struct Owner {
        stream: UnixStream,
        lines: BufReader<UnixStream>,
    }

    impl Owner {
        fn greet(paths: &Paths) -> Self {
            let key = std::fs::read_to_string(&paths.key).expect("the key file");
            let stream = UnixStream::connect(&paths.control).expect("a connection");
            stream
                .set_read_timeout(Some(PATIENCE))
                .expect("a guard against a hang");
            let lines = BufReader::new(stream.try_clone().expect("a second handle"));
            let mut owner = Self { stream, lines };
            owner.send(&owner::greeting(key.trim_end()));
            assert_eq!(owner.line()["ok"], "hello");
            owner
        }

        fn send(&mut self, line: &str) {
            self.stream
                .write_all(format!("{line}\n").as_bytes())
                .expect("written");
        }

        fn line(&mut self) -> Value {
            let mut line = String::new();
            self.lines.read_line(&mut line).expect("a line arrives");
            crate::support::json(line.trim_end())
        }

        /// The identifier of the next request that starts waiting.
        fn pending(&mut self) -> ApprovalId {
            let line = self.line();
            let id = line["pending"]["id"].as_str().expect("a pending line");
            ApprovalId::parse(id).expect("an identifier")
        }

        fn tell(&mut self, command: Command) -> Value {
            self.send(&owner::encode(command));
            self.line()
        }

        /// The next line, which says `id` closed with `why`.
        fn closed(&mut self, id: ApprovalId, why: &str) {
            assert_eq!(
                self.line(),
                json!({ "closed": { "id": id.to_string(), "why": why } })
            );
        }
    }

    fn missing(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_err()
    }

    fn mode(path: &Path) -> u32 {
        std::fs::symlink_metadata(path)
            .expect("it exists")
            .permissions()
            .mode()
    }

    fn denied(reply: &str) {
        let reply = crate::support::json(reply);
        assert_eq!(
            reply["result"]["structuredContent"]["error"],
            json!({ "code": "denied" }),
            "{reply}"
        );
    }

    fn served_read(reply: &str) {
        let reply = crate::support::json(reply);
        assert_eq!(
            reply["result"]["structuredContent"]["message"]["id"], "p-receipt-06",
            "{reply}"
        );
    }

    fn stopped(service: Process) -> Vec<String> {
        let Ended {
            status,
            stdout,
            stderr,
        } = service.finish();
        assert_eq!(status, 0, "{stderr:?}");
        assert!(stdout.is_empty());
        stderr
    }

    fn calls_counted(stderr: &[String], count: u64) {
        assert_eq!(
            stderr.last(),
            Some(&format!("sammy: stopped provider_calls={count}"))
        );
    }

    #[test]
    fn x16_the_start_and_x27_the_stop() {
        let paths = Paths::new();
        let service = paths.serve();
        for path in [&paths.endpoint, &paths.control, &paths.key, &paths.audit] {
            assert_eq!(mode(path) & 0o077, 0, "{path:?}");
        }
        let key = std::fs::read_to_string(&paths.key).expect("the key file");
        assert_eq!(key.len(), 65);
        assert!(
            key.trim_end()
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        );
        assert_eq!(paths.events("service_started"), 1);
        // Another run draws another key.
        let other = Paths::new();
        let beside = other.serve();
        assert_ne!(std::fs::read_to_string(&other.key).expect("its key"), key);
        stopped(beside);
        stopped(service);
        for path in [&paths.endpoint, &paths.control, &paths.key] {
            assert!(missing(path), "{path:?}");
        }
        let records = paths.records();
        assert_eq!(
            records.last().map(|r| &r["event"]),
            Some(&json!("service_stopped"))
        );
    }

    #[test]
    fn x17_the_approved_read() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let mut bridge = spawn_bridge(&paths.endpoint, &[]);
        bridge.send(&default_read("17"));
        let id = owner.pending();
        assert_eq!(owner.tell(Command::Approve(id))["ok"], "approve");
        served_read(&bridge.reply());
        assert_eq!(owner.line()["closed"]["why"], "approved");
        assert_eq!(bridge.finish().status, 0);
        calls_counted(&stopped(service), 1);
        // J3: serving a read changed no fixture file.
        for (name, committed) in [
            ("fixtures/mail/store.json", crate::support::STORE),
            ("fixtures/mail/bodies.json", crate::harness::BODIES),
            (
                "fixtures/policy/example-owner-policy.json",
                crate::support::EXAMPLE,
            ),
        ] {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
            let now = std::fs::read_to_string(path).expect("a fixture");
            assert!(now == committed, "{name} changed");
        }
    }

    #[test]
    fn x18_nobody_answers() {
        let paths = Paths::new();
        let service = paths.serve_with(&policy_path(), &["--approval-wait", "1"]);
        let mut owner = Owner::greet(&paths);
        let mut bridge = spawn_bridge(&paths.endpoint, &[]);
        bridge.send(&default_read("18"));
        owner.pending();
        denied(&bridge.reply());
        assert_eq!(owner.line()["closed"]["why"], "approval_timeout");
        assert_eq!(bridge.finish().status, 0);
        calls_counted(&stopped(service), 0);
    }

    #[test]
    fn x19_revoke() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let mut bridge = spawn_bridge(&paths.endpoint, &[]);
        bridge.send(&default_request("3"));
        assert_eq!(ids(&crate::support::json(&bridge.reply())), five());
        assert_eq!(owner.tell(Command::Revoke), json!({ "ok": "revoke" }));
        bridge.send(&default_request("3"));
        assert_eq!(
            crate::support::json(&bridge.reply())["error"]["code"],
            -32602
        );
        assert_eq!(paths.events("revoked"), 1);
        assert_eq!(bridge.finish().status, 0);
        stopped(service);
    }

    fn listed(endpoint: &Path) -> Vec<String> {
        let reply = through_bridge(endpoint, &[&list("2")]).remove(0);
        crate::support::json(&reply)["result"]["tools"]
            .as_array()
            .expect("a list")
            .iter()
            .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
            .collect()
    }

    #[test]
    fn x20_reload() {
        let paths = Paths::new();
        let policy = paths.directory.path().join("policy.json");
        std::fs::copy(policy_path(), &policy).expect("a copy");
        let service = paths.serve_with(&policy, &[]);
        let mut owner = Owner::greet(&paths);
        assert_eq!(listed(&paths.endpoint), ["mail.search", "mail.read"]);
        let text = std::fs::read_to_string(&policy).expect("the copy");
        let mut document = crate::support::json(&text);
        document["revision"] = 2.into();
        document["rules"]
            .as_array_mut()
            .expect("rules")
            .retain(|rule| rule["operation"] != "mail.read");
        std::fs::write(&policy, document.to_string()).expect("rewritten");
        assert_eq!(
            owner.tell(Command::Reload),
            json!({ "ok": "reload", "result": "installed" })
        );
        assert_eq!(listed(&paths.endpoint), ["mail.search"]);
        std::fs::remove_file(&policy).expect("removed");
        assert_eq!(
            owner.tell(Command::Reload),
            json!({ "ok": "reload", "result": "locked" })
        );
        assert!(listed(&paths.endpoint).is_empty());
        stopped(service);
    }

    #[test]
    fn x21_the_audit_file_and_x23_a_restart() {
        let paths = Paths::new();
        let service = paths.serve();
        let requests = [
            default_request("1"),
            read("2", &read_of("personal-inbox", MARKER)),
            default_read("3"),
        ];
        through_bridge(
            &paths.endpoint,
            &requests.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        stopped(service);
        let first = std::fs::read_to_string(&paths.audit).expect("the audit file");
        assert!(!first.contains(MARKER));
        assert_eq!(paths.events("call"), 3);

        stopped(paths.serve());
        let both = std::fs::read_to_string(&paths.audit).expect("the audit file");
        assert!(both.starts_with(&first));
        assert_eq!(paths.events("service_started"), 2);
    }

    /// A line cut short, as a full disk leaves one, does not take the next run's first record
    /// with it.
    #[test]
    fn x23_a_restart_after_a_torn_line() {
        let paths = Paths::new();
        let torn = r#"{"v":1,"seq":9,"ti"#;
        std::fs::write(&paths.audit, torn).expect("written");
        std::fs::set_permissions(&paths.audit, std::fs::Permissions::from_mode(0o600))
            .expect("a mode");
        for run in 1..=2 {
            stopped(paths.serve());
            let text = std::fs::read_to_string(&paths.audit).expect("the audit file");
            let mut lines = text.lines();
            assert_eq!(lines.next(), Some(torn));
            let events: Vec<Value> = lines
                .map(|line| crate::support::json(line)["event"].clone())
                .collect();
            assert_eq!(events, ["service_started", "service_stopped"].repeat(run));
        }
    }

    /// A service that must refuse to start.
    fn refused(arguments: Vec<OsString>) -> (i32, Vec<String>) {
        let ended = Process::start(arguments, &[]).finish();
        assert!(ended.stdout.is_empty());
        (ended.status, ended.stderr)
    }

    #[test]
    fn x22_a_bad_audit_file() {
        let paths = Paths::new();
        std::fs::write(&paths.audit, b"held\n").expect("written");
        std::fs::set_permissions(&paths.audit, std::fs::Permissions::from_mode(0o640))
            .expect("a mode");
        let arguments = paths.arguments(&policy_path(), &[]);
        assert_eq!(
            refused(arguments.clone()),
            (73, vec!["sammy: audit file not restricted".to_owned()])
        );
        assert_eq!(std::fs::read(&paths.audit).expect("kept"), b"held\n");
        assert_eq!(mode(&paths.audit) & 0o777, 0o640);
        std::fs::remove_file(&paths.audit).expect("removed");

        // A link to a file that would pass by itself.
        let real = paths.directory.path().join("real");
        std::fs::write(&real, b"").expect("written");
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).expect("a mode");
        std::os::unix::fs::symlink(&real, &paths.audit).expect("a link");
        assert_eq!(
            refused(arguments.clone()),
            (73, vec!["sammy: audit file not restricted".to_owned()])
        );
        std::fs::remove_file(&paths.audit).expect("removed");

        std::fs::create_dir(&paths.audit).expect("a directory");
        assert_eq!(
            refused(arguments.clone()),
            (73, vec!["sammy: audit file cannot be opened".to_owned()])
        );
        assert!(missing(&paths.endpoint) && missing(&paths.control) && missing(&paths.key));

        let at = arguments
            .iter()
            .position(|a| a == "--audit")
            .expect("the option");
        let mut without = arguments;
        without.drain(at..at + 2);
        assert_eq!(refused(without).0, 64);
    }

    #[test]
    fn x24_no_terminal_no_owner() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut command = Process::start(
            [
                OsString::from("owner"),
                "--control".into(),
                paths.control.clone().into(),
            ],
            &[],
        );
        command.send("approve a-1");
        let ended = command.finish();
        assert_eq!(ended.status, 77);
        assert!(ended.stdout.is_empty());
        assert_eq!(ended.stderr, ["sammy: owner terminal required"]);
        stopped(service);
        assert_eq!(paths.events("owner_attached"), 0);
        assert_eq!(paths.events("owner_rejected"), 0);
    }

    #[test]
    fn x25_the_bridge_is_not_an_owner() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let mut bridge = spawn_bridge(&paths.endpoint, &[]);
        bridge.send(&default_read("25"));
        let id = owner.pending();

        let mut wrong = spawn_bridge(&paths.control, &[]);
        wrong.send("approve a-1");
        wrong.send(&default_read("26"));
        // The service closes the connection at the first line.
        let ended = wrong.wait();
        assert!(ended.stdout.is_empty(), "{:?}", ended.stdout);
        assert_eq!(ended.status, 74);
        assert_eq!(paths.events("owner_rejected"), 1);
        assert_eq!(paths.events("approval_answered"), 0);

        assert_eq!(owner.tell(Command::Approve(id))["ok"], "approve");
        served_read(&bridge.reply());
        assert_eq!(bridge.finish().status, 0);
        stopped(service);
    }

    #[test]
    fn x26_paths_in_the_way() {
        let taken = (73, vec!["sammy: control endpoint path exists".to_owned()]);
        for in_the_way in ["c", "c.key"] {
            let paths = Paths::new();
            let file = paths.directory.path().join(in_the_way);
            std::fs::write(&file, b"owner's file").expect("written");
            assert_eq!(refused(paths.arguments(&policy_path(), &[])), taken);
            assert_eq!(std::fs::read(&file).expect("kept"), b"owner's file");
            assert!(missing(&paths.endpoint));
        }
        let paths = Paths::new();
        let mut arguments = serve_arguments(&paths.endpoint, &policy_path(), &store_path());
        arguments.push("--control".into());
        arguments.push(paths.endpoint.clone().into());
        assert_eq!(refused(arguments).0, 64);
    }

    #[test]
    fn x28_usage() {
        let paths = Paths::new();
        for extra in [
            &["--approval-wait", "0"][..],
            &["--approval-wait", "601"],
            &["--approval-wait", "abc"],
            &["--approval-wait", "5", "--approval-wait", "5"],
        ] {
            assert_eq!(refused(paths.arguments(&policy_path(), extra)).0, 64);
        }
        for arguments in [
            &["owner"][..],
            &["owner", "--control", "c", "stray"],
            &["owner", "--control", "c", "approve", "a-1"],
            &["owner", "--control", "c", "--endpoint", "e"],
        ] {
            assert_eq!(
                refused(arguments.iter().map(OsString::from).collect()).0,
                64,
                "{arguments:?}"
            );
        }
        assert!(missing(&paths.endpoint));
    }

    /// Amended by spec 011: before it, the request stayed waiting and the approval was
    /// accepted and read for nobody.
    #[test]
    fn x29_a_caller_that_leaves() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let mut bridge = spawn_bridge(&paths.endpoint, &[]);
        bridge.send(&default_read("29"));
        let id = owner.pending();
        // Killed and reaped.
        drop(bridge);
        owner.closed(id, "caller_gone");
        assert_eq!(
            owner.tell(Command::List),
            json!({ "ok": "list", "count": 0 })
        );
        assert_eq!(
            owner.tell(Command::Approve(id)),
            json!({ "error": "not_pending" })
        );
        let reply = through_bridge(&paths.endpoint, &[&default_request("3")]).remove(0);
        assert_eq!(ids(&crate::support::json(&reply)), five());
        calls_counted(&stopped(service), 1);

        let records = paths.records();
        let of_the_read: Vec<[&str; 4]> = records
            .iter()
            .filter(|record| record["approval"] == "a-1")
            .map(|record| {
                ["event", "decision", "reason", "outcome"]
                    .map(|member| record[member].as_str().unwrap_or("-"))
            })
            .collect();
        assert_eq!(
            of_the_read,
            [
                ["approval_requested", "ask", "awaiting_owner", "-"],
                ["call", "ask", "caller_gone", "abandoned"],
            ]
        );
        assert_eq!(paths.events("approval_answered"), 0);
        assert!(
            !records
                .iter()
                .any(|r| r["tool"] == "mail.read" && r["outcome"] == "served")
        );
    }

    /// Spec 011: the approval sent at once, without waiting to be told.
    #[test]
    fn cg40_the_approval_at_once() {
        const ROUNDS: usize = 50;
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let (mut accepted, mut refused) = (0, 0);
        for round in 0..ROUNDS {
            let mut bridge = spawn_bridge(&paths.endpoint, &[]);
            bridge.send(&default_read("40"));
            let id = owner.pending();
            drop(bridge);
            owner.send(&owner::encode(Command::Approve(id)));
            // The answer and the `closed` line arrive in either order.
            let (mut ok, mut why) = (None, None);
            while ok.is_none() || why.is_none() {
                let line = owner.line();
                if line["ok"] == "approve" {
                    ok = Some(true);
                } else if line["error"] == "not_pending" {
                    ok = Some(false);
                } else {
                    assert_eq!(line["closed"]["id"], id.to_string(), "{line}");
                    why = line["closed"]["why"].as_str().map(str::to_owned);
                }
            }
            let expected = if ok == Some(true) {
                accepted += 1;
                "approved"
            } else {
                refused += 1;
                "caller_gone"
            };
            assert_eq!(why.as_deref(), Some(expected), "round {round}");
        }
        println!("CG40: {ROUNDS} rounds, ok {accepted}, not_pending {refused}");
        // Each call's record is written by its own thread.
        let started = Instant::now();
        while paths.events("call") < ROUNDS {
            assert!(started.elapsed() < PATIENCE, "{}", paths.events("call"));
            sleep(Duration::from_millis(5));
        }
        calls_counted(&stopped(service), 0);
        let records = paths.records();
        assert!(!records.iter().any(|record| record["outcome"] == "served"));
        let abandoned = records
            .iter()
            .filter(|record| record["outcome"] == "abandoned")
            .count();
        assert_eq!(abandoned, ROUNDS);
    }

    /// Spec 011: a caller that ends its input and goes on reading is treated as gone.
    #[test]
    fn cg41_input_ended_still_reading() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let mut bridge = spawn_bridge(&paths.endpoint, &[]);
        bridge.send(&default_read("41"));
        bridge.close_input();
        let ended = bridge.wait();
        assert_eq!(ended.status, 0, "{:?}", ended.stderr);
        assert_eq!(ended.stdout.len(), 1);
        denied(&ended.stdout[0]);
        owner.send(&owner::encode(Command::List));
        loop {
            let line = owner.line();
            if line["ok"] == "list" {
                assert_eq!(line["count"], 0);
                break;
            }
            assert!(
                line["pending"].is_object() || line["closed"]["why"] == "caller_gone",
                "{line}"
            );
        }
        calls_counted(&stopped(service), 0);
    }

    /// Spec 011: a request behind the waiting one, and the caller killed. The read is closed;
    /// its reply cannot be written, which ends the connection (contracts/
    /// abandoned-requests.md §2), so the search behind it is not run for a caller that has
    /// gone.
    #[test]
    fn cg42_the_next_request_behind_it() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let mut bridge = spawn_bridge(&paths.endpoint, &[]);
        bridge.send(&default_read("42"));
        bridge.send(&default_request("43"));
        let id = owner.pending();
        drop(bridge);
        owner.closed(id, "caller_gone");
        let reply = through_bridge(&paths.endpoint, &[&default_request("3")]).remove(0);
        assert_eq!(ids(&crate::support::json(&reply)), five());
        calls_counted(&stopped(service), 1);
        let calls: Vec<Value> = paths
            .records()
            .into_iter()
            .filter(|record| record["event"] == "call")
            .collect();
        assert_eq!(calls.len(), 2, "{calls:?}");
        assert_eq!(calls[0]["outcome"], "abandoned");
        assert_eq!(calls[1]["caller"], "local-2");
    }

    /// Spec 011: what a caller that stays sends behind its waiting read, half a line included,
    /// is answered after it, in order and once.
    #[test]
    fn cg44_what_is_sent_meanwhile_is_served_once() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let mut caller = UnixStream::connect(&paths.endpoint).expect("a connection");
        caller.set_read_timeout(Some(PATIENCE)).expect("a guard");
        let mut lines = BufReader::new(caller.try_clone().expect("a second handle"));
        writeln!(caller, "{}", default_read("1")).expect("written");
        let id = owner.pending();
        writeln!(caller, "{}", default_request("2")).expect("written");
        writeln!(caller, "{}", default_request("3")).expect("written");
        let last = default_request("4");
        let (head, tail) = last.split_at(40);
        caller.write_all(head.as_bytes()).expect("written");
        // Several steps of the wait, each of which reads ahead.
        sleep(Duration::from_millis(100));
        assert_eq!(owner.tell(Command::Approve(id))["ok"], "approve");
        writeln!(caller, "{tail}").expect("written");
        let mut reply = || {
            let mut line = String::new();
            lines.read_line(&mut line).expect("a reply");
            line
        };
        served_read(&reply());
        for id in 2..=4 {
            let reply = crate::support::json(&reply());
            assert_eq!(reply["id"], id);
            assert_eq!(ids(&reply), five());
        }
        caller.shutdown(std::net::Shutdown::Write).expect("ended");
        assert_eq!(reply(), "", "nothing more");
        calls_counted(&stopped(service), 4);
    }

    /// Spec 011: sixteen callers wait and all leave; their places are free again.
    #[test]
    fn cg43_all_sixteen() {
        let paths = Paths::new();
        let service = paths.serve();
        let mut owner = Owner::greet(&paths);
        let mut bridges = Vec::new();
        for _ in 0..16 {
            let mut bridge = spawn_bridge(&paths.endpoint, &[]);
            bridge.send(&default_read("43"));
            owner.pending();
            bridges.push(bridge);
        }
        drop(bridges);
        let mut closed: Vec<String> = (0..16)
            .map(|_| {
                let line = owner.line();
                assert_eq!(line["closed"]["why"], "caller_gone", "{line}");
                line["closed"]["id"].to_string()
            })
            .collect();
        closed.sort();
        closed.dedup();
        assert_eq!(closed.len(), 16);
        // A place is given back a moment after the request is closed; until then a new
        // connection is closed without a reply.
        let started = Instant::now();
        let reply = loop {
            let mut bridge = spawn_bridge(&paths.endpoint, &[]);
            bridge.send(&default_request("44"));
            let mut ended = bridge.finish();
            if let Some(reply) = ended.stdout.pop() {
                break reply;
            }
            assert!(started.elapsed() < PATIENCE, "no place was given back");
        };
        assert_eq!(ids(&crate::support::json(&reply)), five());
        stopped(service);
    }
}
