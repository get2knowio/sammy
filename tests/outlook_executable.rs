//! `sammy serve --outlook <profile>` through the compiled executable (spec 008,
//! scenario-matrix.md §8). Where the executable can serve, this build cannot reach Outlook, so
//! Outlook is never contacted.

mod harness;
mod support;

use std::ffi::OsString;
use std::path::Path;

use harness::process::{TempDir, audit_beside, policy_path};

#[cfg(unix)]
const SEED: &str = "Prof-SEED-63";

/// The arguments of `serve --outlook <profile>` on `endpoint`.
fn serve_outlook(endpoint: &Path, profile: &str) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec!["serve".into(), "--endpoint".into()];
    arguments.push(endpoint.into());
    arguments.push("--policy".into());
    arguments.push(policy_path().into());
    arguments.push("--audit".into());
    arguments.push(audit_beside(endpoint).into());
    for word in [
        "--outlook",
        profile,
        "--device",
        "demo-device",
        "--exit-when-stdin-closes",
    ] {
        arguments.push(word.into());
    }
    arguments
}

/// X45.
#[cfg(not(unix))]
#[test]
fn x45_the_served_path_is_unsupported() {
    use harness::process::Process;

    let directory = TempDir::new();
    let endpoint = directory.socket();
    let ended = Process::start(serve_outlook(&endpoint, "rc-profile"), &[]).finish();
    assert_eq!(ended.status, 69);
    assert!(ended.stdout.is_empty());
    assert_eq!(ended.stderr, ["sammy: unsupported on this platform"]);
    assert!(!audit_beside(&endpoint).exists());
}

/// X43: usage errors of CL07 against the executable.
#[cfg(unix)]
#[test]
fn x43_usage_errors() {
    use harness::process::Process;

    let directory = TempDir::new();
    let endpoint = directory.socket();
    let good = serve_outlook(&endpoint, "rc-profile");
    let with = |more: &[&str]| {
        let mut arguments = good.clone();
        arguments.extend(more.iter().map(OsString::from));
        arguments
    };
    let at = good
        .iter()
        .position(|a| *a == "--outlook")
        .expect("the option");
    let mut neither = good.clone();
    neither.drain(at..at + 2);
    let profiled = |profile: &str| serve_outlook(&endpoint, profile);
    let mut no_value = neither.clone();
    no_value.push("--outlook".into());
    let mut others = vec![
        with(&["--store", "s"]),
        with(&["--bodies", "b"]),
        with(&["--apple-mail"]),
        with(&["--outlook", "p"]),
        neither,
        no_value,
        profiled(""),
        profiled(&"x".repeat(257)),
        profiled("a\nb"),
    ];
    // A profile that is not Unicode cannot be compared with Outlook's.
    let mut not_unicode = profiled("rc-profile");
    not_unicode[at + 1] = std::os::unix::ffi::OsStringExt::from_vec(vec![b'a', 0xff]);
    others.push(not_unicode);
    for command in [["bridge", "--endpoint"], ["owner", "--control"]] {
        others.push(
            [command[0], command[1], "p", "--outlook", "rc-profile"]
                .map(OsString::from)
                .to_vec(),
        );
    }
    for arguments in others {
        let ended = Process::start(&arguments, &[]).finish();
        assert_eq!(ended.status, 64, "{arguments:?}");
        assert!(ended.stdout.is_empty(), "{arguments:?}");
        assert_eq!(ended.stderr.len(), 1, "{arguments:?}");
        assert!(ended.stderr[0].starts_with("sammy: usage: "));
        assert!(ended.stderr[0].contains("| --apple-mail | --outlook <profile>)"));
    }
    assert!(!endpoint.exists());
    assert!(!audit_beside(&endpoint).exists());
}

/// X41, X42 and X44.
#[cfg(unix)]
#[test]
fn x41_x42_x44_where_outlook_cannot_be_reached_calls_are_unsupported() {
    use harness::process::{Process, through_bridge};
    use harness::{default_read, default_request, tool_error};

    let directory = TempDir::new();
    let endpoint = directory.socket();
    let service = Process::start(serve_outlook(&endpoint, SEED), &[]);
    let mut said = vec![service.diagnostic(), service.diagnostic()];
    assert_eq!(
        said,
        [
            "sammy: outlook unsupported on this platform",
            "sammy: serving"
        ]
    );

    let replies = through_bridge(&endpoint, &[&default_request("3"), &default_read("4")]);
    for reply in &replies {
        assert_eq!(tool_error(&support::json(reply))["code"], "unsupported");
    }
    for _ in &replies {
        said.push(service.diagnostic());
        assert_eq!(
            said.last().map(String::as_str),
            Some("sammy: call outcome=unsupported")
        );
    }
    let audit = std::fs::read_to_string(audit_beside(&endpoint)).expect("the audit file");
    let calls: Vec<serde_json::Value> = audit
        .lines()
        .map(|line| serde_json::from_str(line).expect("a record"))
        .filter(|record: &serde_json::Value| record["event"] == "call")
        .collect();
    assert_eq!(calls.len(), 2, "{audit}");
    assert_eq!(calls[0]["decision"], "deny");
    assert_eq!(calls[0]["reason"], "unsupported");

    let ended = service.finish();
    assert_eq!(ended.status, 0);
    assert_eq!(ended.stderr, ["sammy: stopped provider_calls=0"]);
    said.extend(ended.stderr);
    said.extend(replies);
    for text in said.iter().chain([&audit]) {
        assert!(!text.contains(SEED), "{text}");
    }
}
