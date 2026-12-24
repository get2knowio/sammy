//! The owner's side in process, and calls that wait for it. A test learns that a call is
//! waiting from the registry's change signal, never from a delay. **Test only**.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Instant;

use sammy::approvals::{ApprovalId, Shown};
use sammy::control::Session;
use sammy::endpoint::Key;
use sammy::service::{Host, Service};
use sammy_core::{MailProvider, Policy};
use serde_json::Value;

use super::{PATIENCE, send_as};

/// The key of the tests' sessions.
pub fn key() -> Key {
    Key::from_bytes([0xab; 32])
}

pub fn hello() -> Vec<u8> {
    format!("hello 1 {}", key().hex()).into_bytes()
}

/// A reload function that gives the named test policy, or a failure for `None`.
pub fn reload_of(name: &'static str) -> impl Fn() -> Result<Policy, ()> + Clone + Send {
    move || crate::support::named(name).ok_or(())
}

/// A greeted session over `service`.
pub fn attached<'s, P: MailProvider, H: Host>(
    service: &'s Service<P, H>,
    reload: &'static str,
) -> Session<'s, P, H, impl Fn() -> Result<Policy, ()> + Clone + Send + use<P, H>> {
    let mut session = Session::new(service.owner_port(), &key(), reload_of(reload));
    let step = session.handle_line(&hello());
    assert!(!step.close, "the greeting was refused");
    session
}

/// The lines of one command, parsed.
pub fn tell<P, H, R>(session: &mut Session<'_, P, H, R>, line: &str) -> Vec<Value>
where
    P: MailProvider,
    H: Host,
    R: Fn() -> Result<Policy, ()>,
{
    session
        .handle_line(line.as_bytes())
        .lines
        .iter()
        .map(|line| crate::support::json(line))
        .collect()
}

/// Waits until exactly `count` requests are waiting, and gives them, oldest first.
pub fn await_pending<P: MailProvider, H: Host>(
    service: &Service<P, H>,
    count: usize,
) -> Vec<(ApprovalId, Shown)> {
    let port = service.owner_port();
    let started = Instant::now();
    let mut seen = 0;
    loop {
        let waiting = port.pending();
        if waiting.len() == count {
            return waiting;
        }
        assert!(
            started.elapsed() < PATIENCE,
            "{} waiting, {count} expected",
            waiting.len()
        );
        seen = port.changes(seen);
    }
}

/// A call on a thread of its own.
pub struct Waiting(Receiver<String>);

impl Waiting {
    /// The reply line, when the call has ended.
    pub fn reply(&self) -> String {
        self.0.recv_timeout(PATIENCE).expect("the call ends")
    }

    pub fn json(&self) -> Value {
        crate::support::json(&self.reply())
    }

    /// Whether the call has not ended.
    pub fn still_waiting(&self) -> bool {
        matches!(self.0.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty))
    }
}

/// Sends `line` as the connection `tag` on a new thread.
pub fn start<P, H>(service: &Arc<Service<P, H>>, tag: u64, line: &str) -> Waiting
where
    P: MailProvider + Send + Sync + 'static,
    H: Host + Send + Sync + 'static,
{
    let (sender, receiver) = channel();
    let (service, line) = (Arc::clone(service), line.to_owned());
    thread::spawn(move || {
        let reply = send_as(&service, tag, &line);
        let _ = sender.send(reply.line.expect("a reply was due"));
    });
    Waiting(receiver)
}
