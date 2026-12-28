//! The `sammy` program: three commands.
//!
//! `sammy serve` is the service the owner starts. It decides every call: it loads the owner's
//! policy and, with `--store`, a synthetic store, or, with `--apple-mail` or `--outlook`, takes
//! Apple Mail or classic Outlook as its provider without asking either anything; it opens a local
//! endpoint it has restricted and checked, and answers MCP requests there. `sammy bridge` is
//! what an MCP client launches: it copies bytes to and from that endpoint and decides nothing.
//! `sammy owner` is what the owner runs in a terminal to approve, deny, revoke and reload; it is
//! the only place the terminal is checked.
//! See `sammy::endpoint` for the boundary,
//! including what is not checked and why Windows is unsupported.

use std::fs::File;
use std::io::{self, BufReader, IsTerminal, Read, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

use sammy::audit::{AnyWriter, AuditLog};
use sammy::cli::{
    self, Command, EXIT_ENDPOINT, EXIT_OK, EXIT_OWNER, EXIT_REFUSED, EXIT_SERVICE, EXIT_UNREADABLE,
    EXIT_UNSUPPORTED, EXIT_USAGE, Serve, Source,
};
use sammy::clients::{self, Clients, Table};
use sammy::clock::SystemClock;
use sammy::diag::{self, Line};
use sammy::endpoint::{self, EndpointError, Listener, PrivateFile};
use sammy::owner::{self, Ended};
use sammy::provider::{AppleMailHost, OutlookHost, Provider, ProviderHost};
use sammy::service::{MemoryHost, Service, Setup};
use sammy::{bodies_file, bridge, policy_file, store_file};
use sammy_core::Engine;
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
        Ok(Command::Serve(command)) => serve(*command),
        Ok(Command::Owner { control }) => owner(&control),
    };
    match ended {
        Ok(status) => status,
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

/// The provider over the synthetic documents, and its host.
fn memory(store: &Path, bodies: Option<&Path>) -> Result<(Provider, ProviderHost), Failure> {
    let store = read_document(store, store_file::MAX_BYTES)
        .ok_or((Line::StoreUnreadable, EXIT_UNREADABLE))?;
    let mut store = store_file::load(&store).map_err(|error| (error.into(), EXIT_REFUSED))?;
    if let Some(bodies) = bodies {
        let bodies = read_document(bodies, store_file::MAX_BYTES)
            .ok_or((Line::BodiesUnreadable, EXIT_UNREADABLE))?;
        store = bodies_file::load(&bodies, &store)
            .map_err(|error| (Line::BodiesRefused(error.defect, error.at), EXIT_REFUSED))?;
    }
    let reads = store.has_bodies();
    Ok((
        Provider::Memory(MemoryProvider::new(store)),
        ProviderHost::Memory(MemoryHost::new(reads)),
    ))
}

/// The clients of the remote endpoint at `path`, from the file beside it. A file that cannot be
/// read whole, or that others can access, stops the start.
fn remote_clients(path: &Path) -> Result<Clients, Failure> {
    let file = endpoint::clients_path(path);
    let found = endpoint::private_read(&file, clients::MAX_FILE_BYTES).map_err(|error| {
        endpoint_failure(
            error,
            [
                Line::ClientsUnreadable,
                Line::ClientsNotRestricted,
                Line::ClientsUnreadable,
            ],
        )
    })?;
    let table = match found {
        Some(bytes) => std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| clients::load(text).ok())
            .ok_or((Line::ClientsRefused, EXIT_ENDPOINT))?,
        None => Table::default(),
    };
    Ok(Clients::new(
        table,
        move |text: &str| endpoint::private_replace(&file, text.as_bytes()).is_ok(),
        // The same source as the owner's key.
        || {
            endpoint::random_key()
                .ok()
                .map(|key| clients::token_of(key.hex()))
        },
    ))
}

/// The diagnostic of an endpoint that could not be opened.
fn endpoint_failure(error: EndpointError, lines: [Line; 3]) -> Failure {
    let [exists, not_restricted, not_created] = lines;
    let line = match error {
        EndpointError::Unsupported => return (Line::Unsupported, EXIT_UNSUPPORTED),
        EndpointError::Exists => exists,
        EndpointError::NotRestricted => not_restricted,
        EndpointError::NotCreated | EndpointError::Unreachable => not_created,
    };
    (line, EXIT_ENDPOINT)
}

fn control_failure(error: EndpointError) -> Failure {
    endpoint_failure(
        error,
        [
            Line::ControlExists,
            Line::ControlNotRestricted,
            Line::ControlNotCreated,
        ],
    )
}

/// What `serve` made and takes away again. Dropping it removes it; the audit file stays.
#[derive(Default)]
struct Made {
    listener: Option<Arc<Listener>>,
    control: Option<Arc<Listener>>,
    key_file: Option<PrivateFile>,
    remote: Option<Arc<Listener>>,
}

impl Drop for Made {
    fn drop(&mut self) {
        if let Some(key_file) = &self.key_file {
            key_file.remove();
        }
        if let Some(control) = &self.control {
            control.close();
        }
        if let Some(remote) = &self.remote {
            remote.close();
        }
        if let Some(listener) = &self.listener {
            listener.close();
        }
    }
}

/// The start-up order of contracts/owner-interface.md §4: nothing is opened before the
/// documents are accepted.
fn serve(command: Serve) -> Result<u8, Failure> {
    if !endpoint::SUPPORTED {
        return Err((Line::Unsupported, EXIT_UNSUPPORTED));
    }
    let policy_path = command.policy.clone();
    let load_policy = move || {
        let text = read_document(&policy_path, policy_file::MAX_BYTES).ok_or(())?;
        policy_file::load(&text).map_err(|_| ())
    };
    let policy = read_document(&command.policy, policy_file::MAX_BYTES)
        .ok_or((Line::PolicyUnreadable, EXIT_UNREADABLE))?;
    let policy = policy_file::load(&policy).map_err(|error| (error.into(), EXIT_REFUSED))?;
    let (provider, host) = match &command.source {
        Source::Synthetic { store, bodies } => memory(store, bodies.as_deref())?,
        // Mail is not asked anything until a search is authorized.
        Source::AppleMail => (
            Provider::apple_mail(),
            ProviderHost::AppleMail(AppleMailHost),
        ),
        // Nor is Outlook. The command line has applied the profile's rule already.
        Source::Outlook { profile } => (
            Provider::outlook(profile).ok_or((Line::Usage, EXIT_USAGE))?,
            ProviderHost::Outlook(OutlookHost),
        ),
    };

    let audit = endpoint::private_append(&command.audit).map_err(|error| {
        endpoint_failure(
            error,
            [
                Line::AuditNotOpened,
                Line::AuditNotRestricted,
                Line::AuditNotOpened,
            ],
        )
    })?;

    let mut made = Made::default();
    let listener = endpoint::open(&command.endpoint).map_err(|error| {
        endpoint_failure(
            error,
            [
                Line::EndpointExists,
                Line::EndpointNotRestricted,
                Line::EndpointNotCreated,
            ],
        )
    })?;
    let listener = Arc::new(listener);
    made.listener = Some(Arc::clone(&listener));

    let mut owners = None;
    if let Some(path) = &command.control {
        let key_path = endpoint::key_path(path);
        if key_path.symlink_metadata().is_ok() {
            return Err((Line::ControlExists, EXIT_ENDPOINT));
        }
        let control = Arc::new(endpoint::open(path).map_err(control_failure)?);
        made.control = Some(Arc::clone(&control));
        let key = endpoint::random_key().map_err(control_failure)?;
        let content = format!("{}\n", key.hex());
        made.key_file =
            Some(endpoint::private_new(&key_path, content.as_bytes()).map_err(control_failure)?);
        owners = Some((control, Arc::new(key)));
    }

    let mut remote = None;
    let mut clients = None;
    if let Some(path) = &command.http_endpoint {
        let listener = Arc::new(endpoint::open(path).map_err(|error| {
            endpoint_failure(
                error,
                [
                    Line::HttpEndpointExists,
                    Line::HttpEndpointNotRestricted,
                    Line::HttpEndpointNotCreated,
                ],
            )
        })?);
        made.remote = Some(Arc::clone(&listener));
        clients = Some(remote_clients(path)?);
        remote = Some(listener);
    }

    let service = Service::new(
        Engine::new(command.device, policy),
        provider,
        host,
        Setup {
            clock: Arc::new(SystemClock::new()),
            audit: AuditLog::new(Box::new(audit) as AnyWriter),
            approval_wait_ms: u64::from(command.approval_wait_s) * 1_000,
        },
    );
    let service = Arc::new(match clients {
        Some(clients) => service.with_clients(clients),
        None => service,
    });
    // A service that cannot record does not serve. It has said why.
    if !service.started() {
        return Ok(EXIT_ENDPOINT);
    }
    if matches!(command.source, Source::AppleMail) && !sammy_mail_apple::SUPPORTED {
        diag::emit(&Line::AppleMailUnsupported);
    }
    if matches!(command.source, Source::Outlook { .. }) && !sammy_mail_outlook::SUPPORTED {
        diag::emit(&Line::OutlookUnsupported);
    }
    if let Some(listener) = remote {
        let service = Arc::clone(&service);
        let spawned =
            thread::Builder::new().spawn(move || endpoint::serve_remote(&listener, &service));
        if spawned.is_err() {
            return Err((Line::HttpEndpointNotCreated, EXIT_ENDPOINT));
        }
    }
    diag::emit(&Line::Serving);

    if let Some((control, key)) = owners {
        let service = Arc::clone(&service);
        let spawned = thread::Builder::new()
            .spawn(move || endpoint::serve_control(&control, &service, &key, &load_policy));
        if spawned.is_err() {
            return Err((Line::ControlNotCreated, EXIT_ENDPOINT));
        }
    }
    if !command.exit_when_stdin_closes {
        endpoint::serve(&listener, &service);
    }
    let accepting = {
        let listener = Arc::clone(&listener);
        let service = Arc::clone(&service);
        thread::Builder::new().spawn(move || endpoint::serve(&listener, &service))
    };
    if accepting.is_err() {
        return Err((Line::EndpointNotCreated, EXIT_ENDPOINT));
    }
    // What arrives on standard input is not read for meaning; only its end counts.
    let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
    drop(made);
    service.stopped();
    diag::emit(&Line::Stopped(service.provider().calls()));
    Ok(EXIT_OK)
}

/// The most bytes of a key file: 64 characters and a line feed.
const KEY_FILE_BYTES: usize = 65;

/// The owner's interface (contracts/owner-interface.md §6). The terminal is required before
/// anything is opened.
fn owner(control: &Path) -> Result<u8, Failure> {
    if !endpoint::SUPPORTED {
        return Err((Line::Unsupported, EXIT_UNSUPPORTED));
    }
    if !io::stdin().is_terminal() {
        return Err((Line::OwnerTerminalRequired, EXIT_OWNER));
    }
    let refused = || (Line::OwnerKeyRefused, EXIT_OWNER);
    let key = read_document(&endpoint::key_path(control), KEY_FILE_BYTES).ok_or_else(refused)?;
    let stream =
        endpoint::connect(control).map_err(|_| (Line::ServiceNotReachable, EXIT_SERVICE))?;
    let greeting = format!("{}\n", owner::greeting(key.trim_end_matches('\n')));
    let stream = Arc::new(stream);
    // A connection that fails here ends the run below, before a greeting is answered.
    let _ = (&*stream).write_all(greeting.as_bytes());
    let ended = owner::run(
        BufReader::new(io::stdin()),
        &mut io::stdout(),
        Shared(Arc::clone(&stream)),
        Shared(Arc::clone(&stream)),
        || endpoint::half_close(&stream),
    );
    match ended {
        Ended::Finished => Ok(EXIT_OK),
        Ended::KeyRefused => Err(refused()),
        // Already said on standard output.
        Ended::Busy => Ok(EXIT_SERVICE),
        Ended::ServiceClosed => Err((Line::ServiceConnectionClosed, EXIT_SERVICE)),
    }
}

/// One connection, read on one thread and written on another.
struct Shared(Arc<endpoint::Stream>);

impl Read for Shared {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        (&*self.0).read(buffer)
    }
}

impl Write for Shared {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        (&*self.0).write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&*self.0).flush()
    }
}
