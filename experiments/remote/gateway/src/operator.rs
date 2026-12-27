//! The program: it opens the state, binds two loopback listeners and obeys the operator's
//! lines on standard input (contracts/programs.md §2). There is no network interface for any
//! command. The end of standard input stops it.

use std::ffi::OsString;
use std::io::BufRead;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde_json::json;
use tokio::net::TcpListener;
use tokio::sync::mpsc;

use crate::cli::{self, Options};
use crate::diag::{self, Line};
use crate::links::{self, Applied, Gateway, tell_operator};
use crate::mcp;
use crate::registry::PairingId;
use crate::state::{State, StateError};

const EXIT_OK: u8 = 0;
const EXIT_USAGE: u8 = 64;
const EXIT_MALFORMED: u8 = 66;
const EXIT_STATE: u8 = 73;
const EXIT_BIND: u8 = 74;

/// Runs the gateway to its exit status.
pub fn run(arguments: impl IntoIterator<Item = OsString>) -> u8 {
    let Ok(options) = cli::parse(arguments) else {
        diag::emit(Line::Usage);
        return EXIT_USAGE;
    };
    let Ok(runtime) = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    else {
        diag::emit(Line::CannotBind);
        return EXIT_BIND;
    };
    let status = runtime.block_on(serve(options));
    runtime.shutdown_timeout(Duration::from_secs(1));
    status
}

async fn serve(options: Options) -> u8 {
    let (state, identity, registry) = match State::open(&options.state) {
        Ok(opened) => opened,
        Err(StateError::NotRestricted) => {
            diag::emit(Line::StateNotRestricted);
            return EXIT_STATE;
        }
        Err(StateError::Failed) => {
            diag::emit(Line::StateNotUsable);
            return EXIT_STATE;
        }
        Err(StateError::Malformed) => {
            diag::emit(Line::StateNotUsable);
            return EXIT_MALFORMED;
        }
    };
    // Loopback addresses alone reach here (`cli`).
    let bound = async {
        let http = TcpListener::bind(options.http).await?;
        let link = TcpListener::bind(options.link).await?;
        let addresses = (http.local_addr()?, link.local_addr()?);
        Ok::<_, std::io::Error>((http, link, addresses))
    };
    let Ok((http, link, (http_address, link_address))) = bound.await else {
        diag::emit(Line::CannotBind);
        return EXIT_BIND;
    };
    let gateway = Arc::new(Gateway::new(
        state,
        identity,
        registry,
        Duration::from_secs(options.deadline_s),
    ));
    tokio::spawn(links::serve(link, Arc::clone(&gateway)));
    let router = mcp::router(Arc::clone(&gateway));
    tokio::spawn(async move {
        let _ = axum::serve(http, router).await;
    });
    diag::emit(Line::Serving);
    let (_, fingerprint) = gateway.certificate();
    tell_operator(&json!({ "ready": {
        "http": http_address.to_string(),
        "link": link_address.to_string(),
        "fingerprint": fingerprint,
    } }));

    let mut commands = input_lines();
    while let Some(line) = commands.recv().await {
        obey(&gateway, link_address, &line);
    }
    gateway.close();
    diag::emit(Line::Stopped {
        requests: gateway.requests.load(Ordering::SeqCst),
        connections: gateway.connections.load(Ordering::SeqCst),
        frames: gateway.frames.load(Ordering::SeqCst),
    });
    EXIT_OK
}

/// Standard input, line by line, read on a thread of its own so that nothing waits on it.
fn input_lines() -> mpsc::UnboundedReceiver<String> {
    let (sender, receiver) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    receiver
}

/// Applies one command and answers it.
fn obey(gateway: &Gateway, link_address: std::net::SocketAddr, line: &str) {
    let invalid = || json!({ "error": "invalid" });
    let unknown = || json!({ "error": "unknown_pairing" });
    let applied = |applied: Applied, command: &str, pairing: &str| match applied {
        Applied::Stored => json!({ "ok": command, "pairing": pairing }),
        Applied::NotStored => json!({ "error": "not_stored" }),
        Applied::Unknown => unknown(),
    };
    let words: Vec<&str> = line.split(' ').collect();
    let answer = match words.as_slice() {
        ["offer"] => gateway.offer(link_address).unwrap_or_else(invalid),
        ["list"] => gateway.list(),
        ["allow", pairing, names] => {
            let allow = match *names {
                "*" => Some(None),
                names => Some(Some(
                    names.split(',').map(str::to_owned).collect::<Vec<_>>(),
                ))
                .filter(|allow| allow.iter().flatten().all(|name| !name.is_empty())),
            };
            match (PairingId::parse(pairing), allow) {
                (_, None) => invalid(),
                (Some(id), Some(allow)) => applied(gateway.set_allow(id, allow), "allow", pairing),
                (None, Some(_)) => unknown(),
            }
        }
        ["retire", pairing] => match PairingId::parse(pairing) {
            Some(id) => applied(gateway.retire(id), "retire", pairing),
            None => unknown(),
        },
        _ => invalid(),
    };
    tell_operator(&answer);
}
