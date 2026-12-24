//! `sammy-mcp-probe [--scenario local-stdio|sdk-echo|sammy-local] --server <path> [--cases <path>]
//! [--endpoint <path>] [--server-version <version>]`
//!
//! Captures a transcript and writes it to standard output. The paths given never appear in it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sammy_mcp_probe::{
    Expected, FIVE_RESULT_CASE, LIMIT_ONE_CASE, capture_local_stdio, capture_sammy_local,
    capture_sdk_echo,
};
use serde_json::Value;

const USAGE: &str = "usage: sammy-mcp-probe --server <path> --cases <path>\n       \
                     sammy-mcp-probe --scenario sdk-echo --server <path>\n       \
                     sammy-mcp-probe --scenario sammy-local --server <path> --cases <path> \
                     --endpoint <path> --server-version <version>";

fn expected(path: &Path) -> Result<Expected, String> {
    let text = std::fs::read_to_string(path).map_err(|_| "the cases file cannot be read")?;
    let file: Value = serde_json::from_str(&text).map_err(|_| "the cases file is not JSON")?;
    let ids = |label: &str| -> Result<Vec<String>, String> {
        file["cases"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|case| case["label"] == label)
            .and_then(|case| case["expect"]["ids"].as_array())
            .and_then(|ids| {
                ids.iter()
                    .map(|id| id.as_str().map(str::to_owned))
                    .collect()
            })
            .ok_or_else(|| "the cases file lacks a case the transcript needs".to_owned())
    };
    Ok(Expected {
        five: ids(FIVE_RESULT_CASE)?,
        one: ids(LIMIT_ONE_CASE)?,
    })
}

fn run() -> Result<String, String> {
    let (mut scenario, mut server, mut cases) = (None, None, None);
    let (mut endpoint, mut version) = (None, None);
    let mut arguments = std::env::args_os().skip(1);
    while let Some(flag) = arguments.next() {
        let slot = match flag.to_str() {
            Some("--scenario") => &mut scenario,
            Some("--server") => &mut server,
            Some("--cases") => &mut cases,
            Some("--endpoint") => &mut endpoint,
            Some("--server-version") => &mut version,
            _ => return Err(USAGE.to_owned()),
        };
        let value = arguments.next().ok_or(USAGE)?;
        if slot.replace(value).is_some() {
            return Err(USAGE.to_owned());
        }
    }
    let server = PathBuf::from(server.ok_or(USAGE)?);
    let scenario = scenario.unwrap_or_else(|| "local-stdio".into());
    let capture = match (scenario.to_str(), cases, endpoint, version) {
        (Some("local-stdio"), Some(cases), None, None) => {
            capture_local_stdio(&server, &expected(Path::new(&cases))?)?
        }
        (Some("sdk-echo"), None, None, None) => capture_sdk_echo(&server)?,
        (Some("sammy-local"), Some(cases), Some(endpoint), Some(version)) => capture_sammy_local(
            &server,
            Path::new(&endpoint),
            &expected(Path::new(&cases))?.five,
            version.to_str().ok_or(USAGE)?,
        )?,
        _ => return Err(USAGE.to_owned()),
    };
    Ok(capture.transcript)
}

fn main() -> ExitCode {
    let written = run().and_then(|transcript| {
        std::io::stdout()
            .lock()
            .write_all(transcript.as_bytes())
            .map_err(|_| "the transcript cannot be written".to_owned())
    });
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Nowhere is left to report a failed diagnostic.
            let _ = writeln!(std::io::stderr().lock(), "probe: {error}");
            ExitCode::FAILURE
        }
    }
}
