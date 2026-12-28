//! The modules of the release-claims suite (`tests/release_claims.rs`, spec 010).
//!
//! The suite drives the compiled program from outside and links none of its code. Its only
//! crates are `std` and `serde_json`. One file of the existing tests is reused as plumbing:
//! it starts processes, drains their output and removes temporary directories, and holds no
//! expected behaviour of the product beyond fixed diagnostics it waits for.

// The reused file carries no `allow` of its own and the suite uses only part of it.
#[allow(dead_code)]
#[path = "../harness/process.rs"]
pub mod process;

pub mod audit;
pub mod canary;
pub mod evidence;
pub mod expect;
// The pairing check and the trace checker read text, so every platform runs their self-tests.
pub mod race;
pub mod trace;
// The owner's endpoint, the client and the service exist only where the served path does.
#[cfg(unix)]
pub mod limit;
#[cfg(unix)]
pub mod owner;
#[cfg(unix)]
pub mod service;
#[cfg(unix)]
pub mod wire;
