//! Every line the mock writes to standard error. The set is closed: fixed text and at most one
//! grant name or outcome class, so that nothing a caller sent can reach a diagnostic.

use std::io::Write;

use crate::grant::Grant;
use crate::mail::CallOutcome;

fn line(text: &str) {
    // Nowhere is left to report a failed diagnostic, so it is dropped.
    let _ = std::io::stderr().lock().write_all(text.as_bytes());
}

pub fn grant(grant: Grant) {
    line(&format!("mock: grant={}\n", grant.name()));
}

pub fn call(outcome: &CallOutcome) {
    line(&format!("mock: call outcome={}\n", outcome.name()));
}

pub fn bad_launch_argument() {
    line("mock: bad launch argument\n");
}

pub fn stopped_before_serving() {
    line("mock: stopped before serving\n");
}

pub fn stopped() {
    line("mock: stopped\n");
}
