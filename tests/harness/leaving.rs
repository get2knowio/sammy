//! Callers that leave (spec 011): a presence the test controls, a call that uses it, and an
//! audit writer that can act on a line before it is kept. **Test only**.

use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use sammy::mcp::Server;
use sammy::service::{CallerTag, Host, Presence, Service};
use sammy_core::MailProvider;

use super::{Sink, verified};

/// The presence of a caller the test controls. Cloning shares it.
#[derive(Clone, Default)]
pub struct Leaver {
    left: Arc<AtomicBool>,
    asked: Arc<AtomicUsize>,
}

impl Leaver {
    pub fn leave(&self) {
        self.left.store(true, Ordering::SeqCst);
    }

    /// How often the service has asked.
    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

impl Presence for Leaver {
    fn gone(&mut self) -> bool {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.left.load(Ordering::SeqCst)
    }
}

/// A call of `request` on a thread of its own, by the connection `tag` and this caller. Gives
/// the reply line when the call has ended.
pub fn start_leaving<P, H>(
    service: &Arc<Service<P, H>>,
    tag: u64,
    caller: &Leaver,
    request: &str,
) -> Receiver<String>
where
    P: MailProvider + Send + Sync + 'static,
    H: Host + Send + Sync + 'static,
{
    let (sender, receiver) = channel();
    let service = Arc::clone(service);
    let mut caller = caller.clone();
    let request = request.to_owned();
    thread::spawn(move || {
        let reply = Server::new(service.caller_port(), CallerTag::new(tag)).handle_line_watching(
            &verified(),
            request.as_bytes(),
            &mut caller,
        );
        let _ = sender.send(reply.line.expect("a reply was due"));
    });
    receiver
}

/// An audit writer that shows each line to a hook before it keeps it; a hook that fails makes
/// the write fail.
pub struct Hooked<F> {
    pub sink: Sink,
    pub hook: F,
}

impl<F: FnMut(&str) -> io::Result<()>> Write for Hooked<F> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        (self.hook)(&String::from_utf8_lossy(bytes))?;
        self.sink.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
