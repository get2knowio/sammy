//! The remote endpoint through the real program (spec 012, rows RE07 and RE08, and FR-029).

mod harness;
mod support;

/// RE08: where there is no restricted endpoint, the option is unsupported and nothing is made.
#[cfg(not(unix))]
#[test]
fn re08_the_option_is_unsupported_and_creates_nothing() {
    use harness::process::{Process, TempDir, serve_arguments, store_path};

    let directory = TempDir::new();
    let mut arguments = serve_arguments(
        &directory.path().join("local"),
        &harness::process::policy_path(),
        &store_path(),
    );
    arguments.push("--http-endpoint".into());
    arguments.push(directory.socket().into());
    let ended = Process::start(arguments, &[]).finish();
    assert_eq!(ended.status, 69, "{ended:?}");
    assert_eq!(ended.stderr, ["sammy: unsupported on this platform"]);
    assert_eq!(
        std::fs::read_dir(directory.path())
            .expect("readable")
            .count(),
        0
    );
}

#[cfg(unix)]
mod unix {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::fs::{FileTypeExt, PermissionsExt};
    use std::os::unix::net::UnixStream;
    use std::path::Path;

    use serde_json::{Value, json};

    use crate::harness::process::{
        Process, TempDir, policy_path, serve_arguments, store_path, through_bridge,
    };
    use crate::harness::remote::{Connection, LIKE_LOCAL, files_of, frame, with_remote};
    use crate::harness::{PATIENCE, default_request};

    /// The names of the sockets in `directory`, sorted.
    fn sockets(directory: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(directory)
            .expect("readable")
            .map(|entry| entry.expect("an entry"))
            .filter(|entry| entry.file_type().expect("a type").is_socket())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    struct Run {
        directory: TempDir,
        service: Process,
    }

    fn run(remote: bool) -> Run {
        let directory = TempDir::new();
        let policy = directory.path().join("policy");
        let document = if remote {
            with_remote(LIKE_LOCAL)
        } else {
            std::fs::read_to_string(policy_path()).expect("the example")
        };
        std::fs::write(&policy, document).expect("written");
        let mut arguments =
            serve_arguments(&directory.path().join("local"), &policy, &store_path());
        arguments.push("--control".into());
        arguments.push(directory.path().join("control").into());
        if remote {
            arguments.push("--http-endpoint".into());
            arguments.push(directory.socket().into());
        }
        let service = Process::start(arguments, &[]);
        assert_eq!(service.diagnostic(), "sammy: serving");
        Run { directory, service }
    }

    /// The owner's side of the control socket, greeted.
    struct Owner(UnixStream, BufReader<UnixStream>);

    impl Owner {
        fn greet(directory: &Path) -> Self {
            let key = std::fs::read_to_string(directory.join("control.key")).expect("the key");
            let stream = UnixStream::connect(directory.join("control")).expect("a connection");
            stream.set_read_timeout(Some(PATIENCE)).expect("a guard");
            let reader = BufReader::new(stream.try_clone().expect("a second handle"));
            let mut owner = Self(stream, reader);
            let reply = owner.tell(&sammy::owner::greeting(key.trim_end()));
            assert_eq!(reply["ok"], "hello");
            owner
        }

        fn tell(&mut self, line: &str) -> Value {
            self.0
                .write_all(format!("{line}\n").as_bytes())
                .expect("written");
            let mut reply = String::new();
            self.1.read_line(&mut reply).expect("a reply");
            crate::support::json(&reply)
        }
    }

    #[test]
    fn re07_without_the_option_there_is_no_second_socket() {
        let run = run(false);
        assert_eq!(sockets(run.directory.path()), ["control", "local"]);
        let mut owner = Owner::greet(run.directory.path());
        assert_eq!(owner.tell("client add a"), json!({ "error": "http_off" }));
        let ended = run.service.finish();
        assert_eq!(ended.status, 0, "{ended:?}");
        assert!(!run.directory.socket().exists());
    }

    #[test]
    fn a_client_is_registered_served_and_stopped_through_the_program() {
        let run = run(true);
        let directory = run.directory.path().to_owned();
        assert_eq!(sockets(&directory), ["control", "local", "s"]);
        let mode = std::fs::metadata(run.directory.socket())
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        let mut owner = Owner::greet(&directory);
        let added = owner.tell("client add laptop-agent");
        let token = added["token"].as_str().expect("a token").to_owned();
        let search = |id: &str| {
            Connection::send(
                &run.directory.socket(),
                &frame(&token, default_request(id).as_bytes()),
            )
            .answer()
            .expect("an answer")
        };
        assert_eq!(search("1").json()["result"]["isError"], false);
        let local = &directory.join("local");
        let replies = through_bridge(local, &[&default_request("2")]);
        assert!(replies[0].contains(r#""isError":false"#), "{}", replies[0]);

        // FR-029: the owner's `revoke` of the policy stops both paths.
        assert_eq!(owner.tell("revoke"), json!({ "ok": "revoke" }));
        assert_eq!(search("3").json()["error"]["message"], "Unknown tool");
        let replies = through_bridge(local, &[&default_request("4")]);
        assert!(replies[0].contains("Unknown tool"), "{}", replies[0]);

        drop(owner);
        let ended = run.service.finish();
        assert_eq!(ended.status, 0, "{ended:?}");
        // The endpoints are removed; the clients file stays, with no token in it or elsewhere.
        assert!(sockets(&directory).is_empty());
        assert!(directory.join("s.clients").is_file());
        let written = [
            String::from_utf8_lossy(&files_of(&directory)).into_owned(),
            ended.stderr.concat(),
            ended.stdout.concat(),
        ]
        .concat();
        let secret = token.strip_prefix("sammy1-").expect("the prefix");
        assert!(!written.contains(secret));
        assert!(written.contains("remote-laptop-agent"));
    }

    #[test]
    fn a_path_in_the_way_refuses_the_start() {
        let directory = TempDir::new();
        std::fs::write(directory.socket(), "mine").expect("written");
        let mut arguments = serve_arguments(
            &directory.path().join("local"),
            &policy_path(),
            &store_path(),
        );
        arguments.push("--http-endpoint".into());
        arguments.push(directory.socket().into());
        let ended = Process::start(arguments, &[]).finish();
        assert_eq!(ended.status, 73, "{ended:?}");
        assert_eq!(ended.stderr, ["sammy: http endpoint path exists"]);
        assert_eq!(std::fs::read(directory.socket()).expect("kept"), b"mine");
        assert!(!directory.path().join("local").exists());
    }
}
