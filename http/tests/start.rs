//! How `sammy-http` starts, and every way it refuses to (contracts/http-surface.md §1).

#![cfg(unix)]

mod harness;

use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use harness::{Http, Process, SAMMY_HTTP, Service, TempDir, World, search};

const USAGE: &str = "sammy-http: usage: sammy-http --listen <ip>:<port> --service <path> \
                     [--host <name[:port]>]...";

fn refused(arguments: &[&str], status: i32) -> String {
    let arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    let mut process = Process::start(Path::new(SAMMY_HTTP), &arguments);
    assert_eq!(process.wait(), status, "{arguments:?}");
    let stderr = process.stderr.drain();
    assert_eq!(stderr.len(), 1, "{stderr:?}");
    assert!(process.stdout.drain().is_empty());
    stderr.concat()
}

#[test]
fn a_loopback_address_is_listened_on_and_the_port_it_got_is_printed() {
    let world = World::start();
    assert!(world.http.address.ip().is_loopback());
    assert_ne!(world.http.address.port(), 0);
    assert_eq!(world.send(&search()).status, 200);
}

#[test]
fn any_other_address_is_refused_with_the_reason() {
    let service = Service::start(None);
    let path = service.remote.to_str().expect("text");
    for listen in [
        "0.0.0.0:0",
        "[::]:0",
        "localhost:0",
        "192.0.2.1:0",
        "[::ffff:127.0.0.1]:0",
        "127.0.0.1",
        "",
    ] {
        let line = refused(&["--listen", listen, "--service", path], 64);
        assert!(line.contains("loopback"), "{listen}: {line}");
        assert!(line.contains("plain HTTP"), "{listen}: {line}");
    }
}

#[test]
fn the_other_loopback_addresses_are_accepted() {
    let service = Service::start(None);
    for listen in ["127.0.0.2:0", "[::1]:0"] {
        // Only where the machine has the address.
        if std::net::TcpListener::bind(listen).is_err() {
            continue;
        }
        let http = Http::launch(&[
            "--listen".into(),
            listen.into(),
            "--service".into(),
            service.remote.clone().into(),
        ]);
        assert!(http.address.ip().is_loopback(), "{listen}");
    }
}

#[test]
fn arguments_that_are_not_the_usage_print_it() {
    for arguments in [
        &[][..],
        &["--listen", "127.0.0.1:0"],
        &["--service", "/x"],
        &["--listen"],
        &[
            "--listen",
            "127.0.0.1:0",
            "--service",
            "/x",
            "--verbose",
            "1",
        ],
        &[
            "--listen",
            "127.0.0.1:0",
            "--listen",
            "127.0.0.1:0",
            "--service",
            "/x",
        ],
        &["--listen", "127.0.0.1:0", "--service", "/x", "--host", "*"],
        &[
            "--listen",
            "127.0.0.1:0",
            "--service",
            "/x",
            "--host",
            "a,b",
        ],
        &["--listen", "127.0.0.1:0", "--service", "/x", "--host", ""],
        &[
            "--listen",
            "127.0.0.1:0",
            "--service",
            "/x",
            "--certificate",
            "c",
        ],
    ] {
        assert_eq!(refused(arguments, 64), USAGE, "{arguments:?}");
    }
}

#[test]
fn a_service_socket_that_is_missing_or_not_the_owners_alone_stops_the_start() {
    let directory = TempDir::new();
    let start = |path: &Path| {
        let line = refused(
            &[
                "--listen",
                "127.0.0.1:0",
                "--service",
                path.to_str().expect("text"),
            ],
            73,
        );
        assert_eq!(
            line,
            "sammy-http: the service's socket is missing or is not restricted to its owner"
        );
    };
    start(&directory.join("none"));
    let file = directory.join("file");
    std::fs::write(&file, "x").expect("written");
    start(&file);
    let open = directory.join("open");
    let _listener = std::os::unix::net::UnixListener::bind(&open).expect("a socket");
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o666)).expect("open to all");
    start(&open);
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o600)).expect("restricted");
    std::fs::set_permissions(directory.path(), std::fs::Permissions::from_mode(0o755))
        .expect("an open directory");
    start(&open);
}

#[test]
fn an_address_in_use_is_said_and_ends() {
    let service = Service::start(None);
    let taken = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    let address = taken.local_addr().expect("an address").to_string();
    let line = refused(
        &[
            "--listen",
            &address,
            "--service",
            service.remote.to_str().expect("text"),
        ],
        73,
    );
    assert_eq!(line, "sammy-http: could not listen on that address");
}
