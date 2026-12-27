//! A prototype device connector (spec 009): it opens an authenticated connection outward to
//! one paired gateway and turns each accepted request into one exchange with the owner's
//! `sammy serve` through `sammy bridge`. **Not part of Sammy.** It listens on nothing, and it
//! has no way to the owner's side of the service.

pub mod cli;
pub mod diag;

#[cfg(unix)]
pub mod bridge;
#[cfg(unix)]
pub mod describe;
#[cfg(unix)]
pub mod pair;
#[cfg(unix)]
pub mod request;
#[cfg(unix)]
pub mod run;
#[cfg(unix)]
pub mod state;

#[cfg(not(unix))]
pub mod unsupported;
