//! HU01: where there is no Unix socket the program says so and makes nothing.

#![cfg(not(unix))]

use std::process::Command;

#[test]
fn hu01_the_program_reports_unsupported_and_creates_nothing() {
    let directory = std::env::temp_dir().join(format!("sh-unsupported-{}", std::process::id()));
    std::fs::create_dir(&directory).expect("a directory");
    for arguments in [
        &[][..],
        &["--listen", "127.0.0.1:0", "--service", "s"],
        &["--listen", "0.0.0.0:0", "--service", "s"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_sammy-http"))
            .args(arguments)
            .current_dir(&directory)
            .output()
            .expect("the program runs");
        assert_eq!(output.status.code(), Some(69), "{arguments:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stderr).trim_end(),
            "sammy-http: unsupported on this platform"
        );
        assert!(output.stdout.is_empty());
    }
    assert_eq!(std::fs::read_dir(&directory).expect("readable").count(), 0);
    std::fs::remove_dir(&directory).expect("removed");
}
