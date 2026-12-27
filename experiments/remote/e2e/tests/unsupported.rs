//! RS07: where the served path does not exist, both programs say so, with status 69, before
//! they read or create anything.

#![cfg(not(unix))]

use std::process::{Command, Stdio};

use sammy_remote_e2e::build::programs;

#[test]
fn rs07_both_programs_do_nothing() {
    let directory = std::env::temp_dir().join(format!("sr-unsupported-{}", std::process::id()));
    let state = directory.to_str().expect("a UTF-8 path");
    let programs = programs();
    for (program, name, arguments) in [
        (
            &programs.gateway,
            "sammy-remote-gateway",
            vec![
                "--state",
                state,
                "--http",
                "127.0.0.1:0",
                "--link",
                "127.0.0.1:0",
            ],
        ),
        (
            &programs.device,
            "sammy-remote-device",
            vec!["unpair", "--state", state],
        ),
        (&programs.device, "sammy-remote-device", Vec::new()),
    ] {
        let output = Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .output()
            .expect("the program runs");
        assert_eq!(output.status.code(), Some(69));
        assert!(output.stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            format!("{name}: unsupported on this platform\n")
        );
    }
    assert!(!directory.exists());
}
