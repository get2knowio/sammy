//! The harness of the end-to-end tests (contracts/scenario-matrix.md §1). **Test only.**
//!
//! It runs the real `sammy` and the two prototype programs as processes on loopback, speaks the
//! owner's protocol itself, and reads what each process writes. Nothing sleeps for a fixed
//! time before it goes on: every wait is for a line, with a guard against a hang. Every child is
//! killed when it is dropped.

#![allow(clippy::unwrap_used)]

#[cfg(unix)]
mod harness;
#[cfg(unix)]
pub mod peers;

#[cfg(unix)]
pub use harness::*;

pub mod build;
