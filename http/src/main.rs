//! `sammy-http`: Sammy's HTTP access point (spec 012).
//!
//! It listens on one loopback address the owner gives, refuses at the HTTP level what Sammy
//! refuses, and passes each remaining request, as the caller sent it, to the service's remote
//! endpoint. **The service decides.** This program reads no policy and no clients file, keeps no
//! answer and stores no token.
//!
//! The platform is chosen in this file and nowhere else. Where there is no Unix socket the
//! program reports itself unsupported and makes nothing.

#![forbid(unsafe_code)]

// Where the program is unsupported it reads no argument and says one thing.
#[cfg_attr(not(unix), allow(dead_code))]
mod cli;
#[cfg_attr(not(unix), allow(dead_code))]
mod diag;

#[cfg(unix)]
mod answer;
#[cfg(unix)]
mod channel;
#[cfg(unix)]
mod gate;
#[cfg(unix)]
mod handler;
#[cfg(unix)]
mod listen;
#[cfg(not(unix))]
mod unsupported;

use std::process::ExitCode;

fn main() -> ExitCode {
    #[cfg(unix)]
    let status = listen::run(std::env::args_os().skip(1));
    #[cfg(not(unix))]
    let status = unsupported::run();
    ExitCode::from(status)
}
