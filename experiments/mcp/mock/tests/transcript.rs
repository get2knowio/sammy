//! The committed transcript is reproduced byte for byte, twice, and holds nothing that differs
//! between machines or comes from the work account (checks T1 to T6 of the transcript
//! contract).

mod common;

use std::collections::BTreeSet;
use std::path::Path;

use common::{MOCK, STORE, TestResult, committed, expected};
use sammy_mcp_probe::{
    Capture, PROTOCOL_VERSION, capture_local_stdio, expected_input_schema, expected_output_schema,
};
use serde_json::Value;

fn capture() -> Result<Capture, Box<dyn std::error::Error>> {
    Ok(capture_local_stdio(Path::new(MOCK), &expected()?)?)
}

/// The first line at which two texts differ, for a message that stays readable.
fn first_difference(left: &str, right: &str) -> Option<usize> {
    let (left, right): (Vec<&str>, Vec<&str>) =
        (left.split('\n').collect(), right.split('\n').collect());
    (0..left.len().max(right.len())).find(|&i| left.get(i) != right.get(i))
}

#[test]
fn a_fresh_capture_equals_the_committed_transcript_twice() -> TestResult {
    let committed = String::from_utf8(committed("local-stdio.txt")?)?;
    let first = capture()?.transcript;
    let second = capture()?.transcript;
    // T1
    assert_eq!(
        first_difference(&committed, &first).map(|i| i + 1),
        None,
        "the capture differs from the committed transcript at this line"
    );
    assert!(first.as_bytes() == committed.as_bytes());
    // T2
    assert!(first == second, "two captures differ");
    Ok(())
}

/// Every value of the work account's fixtures.
fn work_values() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let store: Value = serde_json::from_str(STORE)?;
    let mut found = Vec::new();
    for message in store["messages"].as_array().ok_or("no messages")? {
        if message["account"] == "work" {
            found.extend(
                [
                    &message["id"],
                    &message["subject"],
                    &message["sender"]["name"],
                    &message["sender"]["address"],
                ]
                .into_iter()
                .filter_map(Value::as_str)
                .map(str::to_owned),
            );
        }
    }
    for account in store["accounts"].as_array().ok_or("no accounts")? {
        if account["key"] == "work" {
            found.extend(account["address"].as_str().map(str::to_owned));
        }
    }
    assert!(
        found.len() >= 5,
        "the work account's fixtures were not found"
    );
    Ok(found)
}

/// The whole runs of digits in a text.
fn numbers(text: &str) -> BTreeSet<&str> {
    text.split(|c: char| !c.is_ascii_digit())
        .filter(|run| !run.is_empty())
        .collect()
}

/// Every `dddd-dd-ddT…` value in a text.
fn clock_readings(text: &str) -> Vec<&str> {
    let shape = b"dddd-dd-ddTdd:dd:dd";
    text.as_bytes()
        .windows(shape.len())
        .enumerate()
        .filter(|(_, window)| {
            window.iter().zip(shape).all(|(c, s)| match s {
                b'd' => c.is_ascii_digit(),
                _ => c == s,
            })
        })
        .filter_map(|(at, _)| text.get(at..at + shape.len() + 1))
        .collect()
}

/// The last part of the home directory, which as a rule is the user's name. It is looked for as
/// a whole word: a user called `bill` must not be found in `billing`.
fn user_name() -> Option<String> {
    let home = std::env::home_dir()?;
    let name = home.file_name()?.to_string_lossy().into_owned();
    (name.len() >= 3).then_some(name)
}

/// Forbidden paths that depend on the machine.
fn host_values() -> Vec<String> {
    let mut paths = vec![
        std::env::temp_dir(),
        Path::new(MOCK).to_path_buf(),
        Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf(),
    ];
    paths.extend(Path::new(MOCK).parent().map(Path::to_path_buf));
    paths.extend(std::env::home_dir());
    let mut values: Vec<String> = paths
        .iter()
        .map(|path| {
            path.to_string_lossy()
                .trim_end_matches(['/', '\\'])
                .to_owned()
        })
        .collect();
    // As a JSON string would spell a Windows path.
    let escaped: Vec<String> = values.iter().map(|v| v.replace('\\', "\\\\")).collect();
    values.extend(escaped);
    values.retain(|value| value.len() >= 3);
    values
}

#[test]
fn nothing_captured_is_forbidden() -> TestResult {
    let capture = capture()?;
    let everything = [capture.transcript.clone(), capture.diagnostics.join("\n")].join("\n");

    // T3: no work data, no host-specific value.
    for value in work_values()?.iter().chain(&host_values()) {
        assert!(!everything.contains(value.as_str()), "found {value}");
    }
    if let Some(user) = user_name() {
        let mut words = everything.split(|c: char| !c.is_alphanumeric());
        assert!(!words.any(|word| word == user), "found the user's name");
    }
    for fragment in ["/home/", "/Users/", "/root/", "/tmp/", "/var/"] {
        assert!(!everything.contains(fragment), "found {fragment}");
    }
    let drive = everything
        .as_bytes()
        .windows(3)
        .any(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && w[2] == b'\\');
    assert!(!drive, "found a drive letter and a path separator");
    for reading in clock_readings(&everything) {
        assert!(
            STORE.contains(&format!("\"{reading}\"")),
            "a time that is not a fixture's: {reading}"
        );
    }
    // A process ID that happens to equal a fixed number of the fixtures or the protocol cannot
    // be told from it, so those are left out.
    let requests: String = capture
        .transcript
        .lines()
        .filter(|line| line.starts_with("> "))
        .collect();
    let schemas = format!("{} {}", expected_input_schema(), expected_output_schema());
    let fixed = [STORE, &requests, &schemas, "32022 32600 32601 32602"].join(" ");
    let fixed = numbers(&fixed);
    let found = numbers(&everything);
    for process in &capture.processes {
        let process = process.to_string();
        assert!(
            fixed.contains(process.as_str()) || !found.contains(process.as_str()),
            "found the process ID {process}"
        );
    }
    assert_eq!(capture.processes.len(), 4);
    Ok(())
}

#[test]
fn output_diagnostics_and_metadata_have_their_forms() -> TestResult {
    let capture = capture()?;

    // T4: the probe refuses any line that is not one object and any unread output.
    assert_eq!(capture.replies.len(), 17);
    for reply in &capture.replies {
        assert!(serde_json::from_str::<Value>(reply)?.is_object());
        assert!(!reply.contains(['\n', '\r']));
    }

    // T5
    let mut forms = vec![
        "mock: bad launch argument".to_owned(),
        "mock: stopped before serving".to_owned(),
        "mock: stopped".to_owned(),
    ];
    forms.extend(["none", "personal", "all"].map(|g| format!("mock: grant={g}")));
    forms.extend(
        [
            "unknown_tool",
            "invalid_request",
            "denied",
            "unknown_mailbox",
            "served",
        ]
        .map(|o| format!("mock: call outcome={o}")),
    );
    for line in &capture.diagnostics {
        assert!(forms.contains(line), "an unknown diagnostic line: {line}");
    }

    // T6
    let mut label = "";
    let mut exchanges = 0;
    for line in capture.transcript.lines() {
        if let Some(rest) = line.strip_prefix("-- ") {
            label = rest.split(' ').next().unwrap_or_default();
            exchanges += 1;
        }
        let Some(request) = line.strip_prefix("> ") else {
            continue;
        };
        if ["A08", "A11", "A14", "D01"].contains(&label) {
            continue;
        }
        let request: Value = serde_json::from_str(request)?;
        let meta = &request["params"]["_meta"];
        assert_eq!(
            meta["io.modelcontextprotocol/protocolVersion"], PROTOCOL_VERSION,
            "{label}"
        );
        assert!(
            meta["io.modelcontextprotocol/clientCapabilities"].is_object(),
            "{label}"
        );
        if label == "A01" {
            assert_eq!(request["method"], "server/discover");
        }
    }
    assert_eq!(exchanges, 18);
    Ok(())
}
