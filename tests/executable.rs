//! The two commands, the endpoint and the bridge, through the compiled executable
//! (scenario-matrix.md §5).

mod harness;
mod support;

use harness::process::Process;

/// X01.
#[test]
fn x01_a_command_line_that_is_not_understood() {
    const USAGE: &str = "sammy: usage: sammy serve --endpoint <path> --policy <file> (--store <file> [--bodies <file>] | --apple-mail | --outlook <profile>) --device <id> --audit <file> [--control <path>] [--approval-wait <seconds>] [--exit-when-stdin-closes] [--http-endpoint <path>] | sammy bridge --endpoint <path> | sammy owner --control <path>";
    let serve = [
        "serve",
        "--endpoint",
        "e",
        "--policy",
        "p",
        "--store",
        "s",
        "--device",
        "d",
        "--audit",
        "a",
    ];
    let mut cases: Vec<Vec<&str>> = vec![vec![], vec!["run"], vec!["bridge"]];
    // An option missing, repeated, unknown or without a value.
    cases.push(serve[..7].to_vec());
    cases.push(serve[..9].to_vec());
    cases.push([&serve[..], &["--policy", "p"]].concat());
    cases.push([&serve[..], &["--port", "1"]].concat());
    cases.push([&serve[..], &["--device"]].concat());
    cases.push(serve[..8].to_vec());
    cases.push(vec!["bridge", "--endpoint", "e", "--policy", "p"]);
    cases.push([&serve[..8], &["Not A Device"], &serve[9..]].concat());
    for arguments in cases {
        let ended = Process::start(&arguments, &[]).finish();
        assert_eq!(ended.status, 64, "{arguments:?}");
        assert!(ended.stdout.is_empty(), "{arguments:?}");
        assert_eq!(ended.stderr, [USAGE], "{arguments:?}");
    }
}

/// X14: without a served path both commands say so before reading any file.
#[cfg(not(unix))]
#[test]
fn x14_the_served_path_is_unsupported() {
    use harness::process::{TempDir, policy_path, serve_arguments, spawn_bridge, store_path};

    let directory = TempDir::new();
    let endpoint = directory.socket();
    let missing = directory.path().join("no-such-policy.json");
    let processes = [
        Process::start(
            serve_arguments(&endpoint, &policy_path(), &store_path()),
            &[],
        ),
        Process::start(serve_arguments(&endpoint, &missing, &store_path()), &[]),
        spawn_bridge(&endpoint, &[]),
    ];
    for process in processes {
        let ended = process.finish();
        assert_eq!(ended.status, 69);
        assert!(ended.stdout.is_empty());
        assert_eq!(ended.stderr, ["sammy: unsupported on this platform"]);
    }
}

#[cfg(unix)]
mod unix {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;
    use std::path::Path;
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use crate::harness::process::{
        Ended, Process, TempDir, policy_path, serve_arguments, spawn_bridge, spawn_serve,
        store_path, through_bridge,
    };
    use crate::harness::{
        MARKER, arguments, default_request, five, ids, line, search, send, service,
    };

    /// A service that must refuse to start: its status and its one diagnostic.
    fn refused(endpoint: &Path, policy: &Path, store: &Path) -> (i32, String) {
        let Ended {
            status,
            stdout,
            mut stderr,
        } = Process::start(serve_arguments(endpoint, policy, store), &[]).finish();
        assert!(stdout.is_empty());
        assert_eq!(stderr.len(), 1, "{stderr:?}");
        (status, stderr.remove(0))
    }

    fn missing(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_err()
    }

    /// The default request and the denied one, `A08`'s.
    fn two_requests() -> [String; 2] {
        [
            default_request("3"),
            search("8", &arguments("work-inbox", "5")),
        ]
    }

    fn in_process(request: &str) -> String {
        line(&send(&service("example"), request)).to_owned()
    }

    #[test]
    fn x02_a_file_that_cannot_be_read() {
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let absent = directory.path().join("absent.json");
        assert_eq!(
            refused(&endpoint, &absent, &store_path()),
            (66, "sammy: policy file cannot be read".to_owned())
        );
        assert_eq!(
            refused(&endpoint, &policy_path(), &absent),
            (66, "sammy: store file cannot be read".to_owned())
        );
        // One byte over the bound, and otherwise only spaces.
        let large = directory.path().join("large.json");
        std::fs::write(&large, vec![b' '; (1 << 20) + 1]).expect("written");
        assert_eq!(
            refused(&endpoint, &large, &store_path()),
            (66, "sammy: policy file cannot be read".to_owned())
        );
        assert_eq!(
            refused(&endpoint, &policy_path(), &large),
            (66, "sammy: store file cannot be read".to_owned())
        );
        assert!(missing(&endpoint));
    }

    #[test]
    fn x03_a_refused_document_is_not_quoted() {
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let edit = |source: &Path, name: &str| {
            let text = std::fs::read_to_string(source).expect("a fixture");
            let edited = text.replacen('{', &format!("{{\"{MARKER}\": 1,"), 1);
            let path = directory.path().join(name);
            std::fs::write(&path, edited).expect("written");
            path
        };
        let policy = edit(&policy_path(), "policy.json");
        let store = edit(&store_path(), "store.json");
        for (policy, store, start) in [
            (&policy, &store_path(), "sammy: policy refused: "),
            (&policy_path(), &store, "sammy: store refused: "),
        ] {
            let (status, diagnostic) = refused(&endpoint, policy, store);
            assert_eq!(status, 65);
            assert!(diagnostic.starts_with(start), "{diagnostic}");
            assert!(diagnostic.contains(" at "), "{diagnostic}");
            assert!(!diagnostic.contains(MARKER));
        }
        assert!(missing(&endpoint));
    }

    fn mode(path: &std::path::Path) -> u32 {
        std::fs::symlink_metadata(path)
            .expect("it exists")
            .permissions()
            .mode()
            & 0o777
    }

    #[test]
    fn x04_a_parent_is_created_owner_only() {
        let directory = TempDir::new();
        let parent = directory.path().join("p");
        let endpoint = parent.join("s");
        let service = spawn_serve(&endpoint, &[]);
        assert_eq!(mode(&parent), 0o700);
        assert_eq!(mode(&endpoint), 0o600);
        let ended = service.finish();
        assert_eq!(ended.status, 0);
        assert!(ended.stdout.is_empty());
    }

    #[test]
    fn x08_bytes_are_carried_and_a_line_that_is_not_json_gets_no_reply() {
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let running = spawn_serve(&endpoint, &[]);
        let in_process = send(&service("example"), &default_request("3"));
        let mut bridge = spawn_bridge(&endpoint, &[]);
        bridge.send(&default_request("3"));
        assert_eq!(bridge.reply(), line(&in_process));
        bridge.send("this is not json");
        bridge.send(&default_request("\"again\""));
        assert!(bridge.reply().contains(r#""id":"again""#));
        let ended = bridge.finish();
        assert_eq!(
            (ended.status, ended.stdout, ended.stderr),
            (0, Vec::new(), Vec::new())
        );
        assert_eq!(running.finish().status, 0);
    }

    #[test]
    fn x09_closing_the_services_input_stops_it() {
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let running = spawn_serve(&endpoint, &[]);
        let mut bridge = spawn_bridge(&endpoint, &[]);
        bridge.send(&default_request("3"));
        bridge.reply();
        assert_eq!(bridge.finish().status, 0);
        let ended = running.finish();
        assert_eq!(ended.status, 0);
        assert!(ended.stdout.is_empty());
        assert_eq!(
            ended.stderr,
            [
                "sammy: call outcome=served",
                "sammy: stopped provider_calls=1"
            ]
        );
        assert!(std::fs::symlink_metadata(&endpoint).is_err());
    }

    #[test]
    fn x05_a_parent_others_can_enter_is_refused() {
        let directory = TempDir::new();
        let parent = directory.path().join("open");
        std::fs::create_dir(&parent).expect("a directory");
        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).expect("a mode");
        let endpoint = parent.join("s");
        assert_eq!(
            refused(&endpoint, &policy_path(), &store_path()),
            (73, "sammy: endpoint not restricted".to_owned())
        );
        assert!(missing(&endpoint));
        assert_eq!(mode(&parent), 0o755);
        // The directory is checked first, before anything is looked for or bound in it.
        std::fs::write(&endpoint, b"owner's file").expect("written");
        assert_eq!(
            refused(&endpoint, &policy_path(), &store_path()),
            (73, "sammy: endpoint not restricted".to_owned())
        );
    }

    #[test]
    fn x05_a_parent_that_is_a_link_is_refused() {
        let directory = TempDir::new();
        // The link leads to a directory that would pass by itself.
        let real = directory.path().join("real");
        std::fs::create_dir(&real).expect("a directory");
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o700)).expect("a mode");
        let link = directory.path().join("link");
        std::os::unix::fs::symlink(&real, &link).expect("a link");
        assert_eq!(
            refused(&link.join("s"), &policy_path(), &store_path()),
            (73, "sammy: endpoint not restricted".to_owned())
        );
        assert!(missing(&real.join("s")));
    }

    #[test]
    fn x09_a_file_the_service_did_not_create_is_left() {
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let running = spawn_serve(&endpoint, &[]);
        // Moved, not removed, so that its inode cannot be given to the new file.
        std::fs::rename(&endpoint, directory.path().join("moved")).expect("moved");
        std::fs::write(&endpoint, b"owner's file").expect("written");
        assert_eq!(running.finish().status, 0);
        assert_eq!(
            std::fs::read(&endpoint).expect("still there"),
            b"owner's file"
        );
    }

    #[test]
    fn x06_a_path_that_exists_is_left_alone() {
        let directory = TempDir::new();
        let taken = (73, "sammy: endpoint path exists".to_owned());

        let file = directory.path().join("f");
        std::fs::write(&file, b"owner's file").expect("written");
        assert_eq!(refused(&file, &policy_path(), &store_path()), taken);
        assert_eq!(std::fs::read(&file).expect("still there"), b"owner's file");

        let endpoint = directory.socket();
        let first = spawn_serve(&endpoint, &[]);
        assert_eq!(refused(&endpoint, &policy_path(), &store_path()), taken);
        let request = default_request("3");
        assert_eq!(
            through_bridge(&endpoint, &[&request]),
            [in_process(&request)]
        );
        assert_eq!(first.finish().status, 0);
    }

    #[test]
    fn x07_a_bridge_without_a_service() {
        let directory = TempDir::new();
        let parent = directory.path().join("none");
        let ended = spawn_bridge(&parent.join("s"), &[]).finish();
        assert_eq!(ended.status, 74);
        assert!(ended.stdout.is_empty());
        assert_eq!(ended.stderr, ["sammy: service not reachable"]);
        assert!(missing(&parent));
    }

    #[test]
    fn x10_the_service_stops_under_an_open_bridge() {
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let running = spawn_serve(&endpoint, &[]);
        let mut bridge = spawn_bridge(&endpoint, &[]);
        bridge.send(&default_request("3"));
        bridge.reply();
        assert_eq!(running.finish().status, 0);
        // The bridge's input is still open.
        let ended = bridge.wait();
        assert_eq!(ended.status, 74);
        assert!(ended.stdout.is_empty());
        assert_eq!(ended.stderr, ["sammy: service connection closed"]);
    }

    #[test]
    fn x11_two_bridges_at_once() {
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let running = spawn_serve(&endpoint, &[]);
        let requests = two_requests();
        let expected = [in_process(&requests[0]), in_process(&requests[1])];
        let mut bridges = [spawn_bridge(&endpoint, &[]), spawn_bridge(&endpoint, &[])];
        for _ in 0..5 {
            for (request, expected) in requests.iter().zip(&expected) {
                for bridge in &mut bridges {
                    bridge.send(request);
                }
                for bridge in &bridges {
                    assert_eq!(&bridge.reply(), expected);
                }
            }
        }
        for bridge in bridges {
            assert_eq!(bridge.finish().status, 0);
        }
        let ended = running.finish();
        assert_eq!(
            ended.stderr.last().map(String::as_str),
            Some("sammy: stopped provider_calls=10")
        );
    }

    /// Sends one request on a connection and reads until a line or the end.
    fn exchange(stream: &mut UnixStream, request: &str) -> String {
        // A connection that was closed may refuse the write.
        let _ = stream.write_all(format!("{request}\n").as_bytes());
        let mut reply = String::new();
        let mut reader = BufReader::new(&mut *stream);
        match reader.read_line(&mut reply) {
            Ok(_) => reply,
            Err(error) => {
                assert_eq!(error.kind(), std::io::ErrorKind::ConnectionReset, "{error}");
                String::new()
            }
        }
    }

    #[test]
    fn x12_the_seventeenth_connection_is_closed() {
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let running = spawn_serve(&endpoint, &[]);
        let request = default_request("3");
        let connect = || {
            let stream = UnixStream::connect(&endpoint).expect("a connection");
            // Only a guard against a hang. Not checked: macOS refuses to set it once the
            // service has closed the connection, as it does with the seventeenth, and then a
            // read cannot hang.
            let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
            stream
        };
        // Each is answered before the next is made, so all sixteen are being served.
        let mut held: Vec<UnixStream> = (0..16)
            .map(|_| {
                let mut stream = connect();
                assert!(exchange(&mut stream, &request).contains(&five()[0]));
                stream
            })
            .collect();
        assert_eq!(exchange(&mut connect(), &request), "");
        // The sixteen are unharmed.
        for stream in &mut held {
            let reply = exchange(stream, &request);
            assert_eq!(ids(&support_json(&reply)), five());
        }
        drop(held);
        // Their places are given back, each when its thread has seen the end.
        let started = Instant::now();
        while exchange(&mut connect(), &request).is_empty() {
            assert!(started.elapsed() < Duration::from_secs(60), "no place");
            sleep(Duration::from_millis(5));
        }
        assert_eq!(running.finish().status, 0);
    }

    fn support_json(reply: &str) -> serde_json::Value {
        crate::support::json(reply.trim_end())
    }

    #[test]
    fn x13_the_environment_selects_nothing() {
        let environment = [
            ("SAMMY_POLICY", MARKER),
            ("SAMMY_STORE", MARKER),
            ("SAMMY_PROFILE", MARKER),
            ("SAMMY_ENDPOINT", MARKER),
        ];
        let directory = TempDir::new();
        let endpoint = directory.socket();
        let running = spawn_serve(&endpoint, &environment);
        let mut bridge = spawn_bridge(&endpoint, &environment);
        for request in two_requests() {
            bridge.send(&request);
            assert_eq!(bridge.reply(), in_process(&request));
        }
        assert_eq!(bridge.finish().status, 0);
        assert_eq!(running.finish().status, 0);
    }
}
