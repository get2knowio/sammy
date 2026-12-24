//! The `sammy` program: two commands.
//!
//! `sammy serve` is the service the owner starts. It decides every call: it loads the owner's
//! policy and a synthetic store, opens a local endpoint it has restricted and checked, and
//! answers MCP requests there. `sammy bridge` is what an MCP client launches: it copies bytes
//! to and from that endpoint and decides nothing. See `sammy::endpoint` for the boundary,
//! including what is not checked and why Windows is unsupported.

use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

use sammy::cli::{
    self, Command, EXIT_ENDPOINT, EXIT_OK, EXIT_REFUSED, EXIT_UNREADABLE, EXIT_UNSUPPORTED,
    EXIT_USAGE,
};
use sammy::diag::{self, Line};
use sammy::endpoint::{self, EndpointError};
use sammy::service::{MemoryHost, Service};
use sammy::{bridge, policy_file, store_file};
use sammy_core::{DeviceId, Engine};
use sammy_mail_memory::MemoryProvider;

/// A start-up that ends the process: what is said and the status.
type Failure = (Line, u8);

fn main() -> ExitCode {
    ExitCode::from(run())
}

fn run() -> u8 {
    let ended = match cli::parse(std::env::args_os().skip(1)) {
        Err(_) => Err((Line::Usage, EXIT_USAGE)),
        Ok(Command::Bridge { endpoint }) => return bridge::run(&endpoint),
        Ok(Command::Serve {
            endpoint,
            policy,
            store,
            device,
            exit_when_stdin_closes,
        }) => serve(&endpoint, &policy, &store, device, exit_when_stdin_closes),
    };
    match ended {
        Ok(()) => EXIT_OK,
        Err((line, status)) => {
            diag::emit(&line);
            status
        }
    }
}

/// The text of a document of at most 1 MiB.
fn read_document(path: &Path, bound: usize) -> Option<String> {
    let limit = u64::try_from(bound).ok()?.checked_add(1)?;
    let mut text = String::new();
    File::open(path)
        .ok()?
        .take(limit)
        .read_to_string(&mut text)
        .ok()?;
    (text.len() <= bound).then_some(text)
}

/// The start-up order of contracts/cli-and-endpoint.md §4: nothing is opened before both
/// documents are accepted.
fn serve(
    endpoint: &Path,
    policy: &Path,
    store: &Path,
    device: DeviceId,
    exit_when_stdin_closes: bool,
) -> Result<(), Failure> {
    if !endpoint::SUPPORTED {
        return Err((Line::Unsupported, EXIT_UNSUPPORTED));
    }
    let policy = read_document(policy, policy_file::MAX_BYTES)
        .ok_or((Line::PolicyUnreadable, EXIT_UNREADABLE))?;
    let policy = policy_file::load(&policy).map_err(|error| (error.into(), EXIT_REFUSED))?;
    let store = read_document(store, store_file::MAX_BYTES)
        .ok_or((Line::StoreUnreadable, EXIT_UNREADABLE))?;
    let store = store_file::load(&store).map_err(|error| (error.into(), EXIT_REFUSED))?;
    let service = Arc::new(Service::new(
        Engine::new(device, policy),
        MemoryProvider::new(store),
        MemoryHost,
    ));
    let listener = endpoint::open(endpoint).map_err(|error| {
        let line = match error {
            EndpointError::Unsupported => return (Line::Unsupported, EXIT_UNSUPPORTED),
            EndpointError::Exists => Line::EndpointExists,
            EndpointError::NotRestricted => Line::EndpointNotRestricted,
            EndpointError::NotCreated | EndpointError::Unreachable => Line::EndpointNotCreated,
        };
        (line, EXIT_ENDPOINT)
    })?;
    let listener = Arc::new(listener);
    diag::emit(&Line::Serving);

    if !exit_when_stdin_closes {
        endpoint::serve(&listener, &service);
    }
    let accepting = {
        let listener = Arc::clone(&listener);
        let service = Arc::clone(&service);
        thread::Builder::new().spawn(move || endpoint::serve(&listener, &service))
    };
    if accepting.is_err() {
        listener.close();
        return Err((Line::EndpointNotCreated, EXIT_ENDPOINT));
    }
    // What arrives on standard input is not read for meaning; only its end counts.
    let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
    listener.close();
    diag::emit(&Line::Stopped(service.provider().calls()));
    Ok(())
}
