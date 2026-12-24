//! The failing example stays reproducible: the SDK repeats a caller's value in a protocol error
//! produced before any server code runs. If a later SDK stops doing so, this fails and the
//! scrubber is reconsidered.

mod common;

use std::path::Path;

use common::{SDK_ECHO, TestResult, committed};
use sammy_mcp_probe::capture_sdk_echo;

#[test]
fn the_sdk_still_repeats_the_callers_value() -> TestResult {
    // The capture itself fails unless the marker comes back.
    let capture = capture_sdk_echo(Path::new(SDK_ECHO))?;
    assert_eq!(
        capture.transcript,
        String::from_utf8(committed("sdk-echo.txt")?)?
    );
    Ok(())
}
