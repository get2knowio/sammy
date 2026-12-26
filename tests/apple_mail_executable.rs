//! `sammy serve --apple-mail` through the compiled executable (spec 007, scenario-matrix.md §8).
//! **No test here sends a `tools/call` where Mail could be reached**, so Mail is never
//! contacted.

mod harness;
mod support;

use std::ffi::OsString;
use std::path::Path;

use harness::process::{TempDir, audit_beside, policy_path};

/// The arguments of `serve --apple-mail` on `endpoint`.
fn serve_apple_mail(endpoint: &Path) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec!["serve".into(), "--endpoint".into()];
    arguments.push(endpoint.into());
    arguments.push("--policy".into());
    arguments.push(policy_path().into());
    arguments.push("--audit".into());
    arguments.push(audit_beside(endpoint).into());
    for word in [
        "--apple-mail",
        "--device",
        "demo-device",
        "--exit-when-stdin-closes",
    ] {
        arguments.push(word.into());
    }
    arguments
}

/// X35.
#[cfg(not(unix))]
#[test]
fn x35_the_served_path_is_unsupported() {
    use harness::process::Process;

    let directory = TempDir::new();
    let ended = Process::start(serve_apple_mail(&directory.socket()), &[]).finish();
    assert_eq!(ended.status, 69);
    assert!(ended.stdout.is_empty());
    assert_eq!(ended.stderr, ["sammy: unsupported on this platform"]);
}

/// X33: usage errors of CL03 against the executable.
#[cfg(unix)]
#[test]
fn x33_two_sources_or_none_is_a_usage_error() {
    use harness::process::Process;

    let directory = TempDir::new();
    let endpoint = directory.socket();
    let good = serve_apple_mail(&endpoint);
    let with = |more: &[&str]| {
        let mut arguments = good.clone();
        arguments.extend(more.iter().map(OsString::from));
        arguments
    };
    let neither: Vec<OsString> = good
        .iter()
        .filter(|a| *a != "--apple-mail")
        .cloned()
        .collect();
    for arguments in [
        with(&["--store", "s"]),
        with(&["--bodies", "b"]),
        with(&["--apple-mail"]),
        with(&["value"]),
        neither,
        vec![
            "bridge".into(),
            "--endpoint".into(),
            "e".into(),
            "--apple-mail".into(),
        ],
        vec![
            "owner".into(),
            "--control".into(),
            "c".into(),
            "--apple-mail".into(),
        ],
    ] {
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

/// X31 and X32.
#[cfg(target_os = "linux")]
#[test]
fn x31_x32_where_mail_cannot_be_reached_calls_are_unsupported() {
    use harness::process::{Process, through_bridge};
    use harness::{default_read, default_request, tool_error};

    let directory = TempDir::new();
    let endpoint = directory.socket();
    let service = Process::start(serve_apple_mail(&endpoint), &[]);
    assert_eq!(
        service.diagnostic(),
        "sammy: apple mail unsupported on this platform"
    );
    assert_eq!(service.diagnostic(), "sammy: serving");

    let replies = through_bridge(&endpoint, &[&default_request("3"), &default_read("4")]);
    for reply in &replies {
        assert_eq!(tool_error(&support::json(reply))["code"], "unsupported");
    }
    for _ in &replies {
        assert_eq!(service.diagnostic(), "sammy: call outcome=unsupported");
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
}

/// X34: the service starts and lists its tools. No `tools/call` is sent.
#[cfg(target_os = "macos")]
#[test]
fn x34_on_macos_the_service_serves_and_stops() {
    use harness::list;
    use harness::process::{Process, through_bridge};

    let directory = TempDir::new();
    let endpoint = directory.socket();
    let service = Process::start(serve_apple_mail(&endpoint), &[]);
    assert_eq!(service.diagnostic(), "sammy: serving");
    let replies = through_bridge(&endpoint, &[&list("3")]);
    let reply = support::json(&replies[0]);
    let names: Vec<&str> = reply["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(names.contains(&"mail.search"), "{names:?}");
    let ended = service.finish();
    assert_eq!(ended.status, 0);
    assert_eq!(ended.stderr, ["sammy: stopped provider_calls=0"]);
}
