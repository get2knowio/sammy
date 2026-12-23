//! What the mock's integration tests share: the built binaries, the committed files and the
//! expected IDs of the recorded cases.

// Each test binary uses its own part of this module.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use sammy_mcp_probe::{Expected, FIVE_RESULT_CASE, LIMIT_ONE_CASE, PROTOCOL_VERSION, Server};
use serde_json::{Value, json};

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

pub const MOCK: &str = env!("CARGO_BIN_EXE_sammy-mcp-mock");
pub const SDK_ECHO: &str = env!("CARGO_BIN_EXE_sdk_echo");
pub const CASES: &str = include_str!("../../../../../fixtures/mail/cases.json");
pub const STORE: &str = include_str!("../../../../../fixtures/mail/store.json");

/// A committed transcript, read as bytes so that nothing about it is converted.
pub fn committed(name: &str) -> Result<Vec<u8>, std::io::Error> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("transcripts")
        .join(name);
    std::fs::read(path)
}

pub fn cases() -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let file: Value = serde_json::from_str(CASES)?;
    Ok(file["cases"].as_array().ok_or("no cases")?.clone())
}

pub fn expected() -> Result<Expected, Box<dyn std::error::Error>> {
    let cases = cases()?;
    let ids = |label: &str| -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let case = cases
            .iter()
            .find(|case| case["label"] == label)
            .ok_or("a case is missing")?;
        Ok(serde_json::from_value(case["expect"]["ids"].clone())?)
    };
    Ok(Expected {
        five: ids(FIVE_RESULT_CASE)?,
        one: ids(LIMIT_ONE_CASE)?,
    })
}

/// A running mock under one grant.
pub fn start(grant: &str) -> Result<Server, String> {
    launch(&["--grant", grant])
}

/// A running mock with exactly these launch arguments.
pub fn launch(arguments: &[&str]) -> Result<Server, String> {
    Server::start(Path::new(MOCK), arguments)
}

pub fn meta() -> Value {
    sammy_mcp_probe::request_meta(PROTOCOL_VERSION, Some(("sammy-mcp-probe", "0.1.0")))
}

/// Sends one line and reads the next reply.
pub fn ask(server: &mut Server, line: &str) -> Result<Value, String> {
    server.send(line)?;
    Ok(server.read()?.1)
}

pub fn arguments(mailbox: &str, subject: &str, limit: Value) -> Value {
    json!({ "mailbox": mailbox, "subject_contains": subject, "limit": limit })
}

pub fn search(id: u32, arguments: &str) -> String {
    sammy_mcp_probe::call_line(id, "mail.search", arguments, &meta())
}
