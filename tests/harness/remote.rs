//! A client of the remote endpoint and a service with clients, in process (spec 012,
//! contracts/remote-endpoint.md). **Test only**, and only where there is such an endpoint.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use sammy::clients::{Clients, Table};
use sammy::control::Session;
use sammy::endpoint;
use sammy::policy_file;
use sammy::service::Service;
use sammy_core::{Engine, MailProvider, Policy};
use sammy_mail_memory::MemoryProvider;
use serde_json::Value;

use super::owner::{attached, tell};
use super::process::TempDir;
use super::{HostWith, PATIENCE, Rig, Sink, Spy, WAIT_MS, store};
use crate::support;

/// The rules of the example, for remote callers.
pub const LIKE_LOCAL: &str = r#"[
  {"id": "remote-search", "operation": "mail.search", "effect": "allow",
   "mailboxes": ["personal-inbox"]},
  {"id": "remote-read", "operation": "mail.read", "effect": "ask"},
  {"id": "remote-never-send", "operation": "mail.send", "effect": "deny"}
]"#;

/// The example policy with these remote rules.
pub fn with_remote(rules: &str) -> String {
    support::EXAMPLE.replacen(
        r#""rules": ["#,
        &format!(r#""remote": {{"rules": {rules}}}, "rules": ["#),
        1,
    )
}

/// A service whose clients are kept in a file of its own directory, with the remote endpoint
/// served on a thread.
pub struct Remote<P: MailProvider = MemoryProvider> {
    pub rig: Rig<P>,
    pub directory: TempDir,
    /// Makes the next writes of the clients file fail.
    pub store_fails: Arc<AtomicBool>,
}

/// A session of the owner over a [`Remote`].
pub type Owner<'s, P = MemoryProvider> = Session<'s, Spy<P>, HostWith, Reload>;

pub type Reload = Box<dyn Fn() -> Result<Policy, ()> + Send>;

impl Remote {
    /// With the policy of this document, loaded by the product's loader, and no client.
    pub fn start(document: &str) -> Self {
        Self::restart(document, TempDir::new())
    }

    /// As [`Remote::start`], with the clients file already in `directory`.
    pub fn restart(document: &str, directory: TempDir) -> Self {
        Self::over(document, directory, MemoryProvider::new(store()))
    }

    /// The reply to one command of the owner's, which answers with one line.
    pub fn tell(owner: &mut Owner<'_>, line: &str) -> Value {
        let mut lines = tell(owner, line);
        assert_eq!(lines.len(), 1, "{line}");
        lines.remove(0)
    }

    /// Registers a client and gives its token.
    pub fn add(owner: &mut Owner<'_>, name: &str) -> String {
        let reply = Self::tell(owner, &format!("client add {name}"));
        assert_eq!(reply["ok"], "client_added", "{reply}");
        reply["token"].as_str().expect("a token").to_owned()
    }
}

impl<P: MailProvider + Send + Sync + 'static> Remote<P> {
    /// As [`Remote::restart`], over another provider.
    pub fn over(document: &str, directory: TempDir, provider: P) -> Self {
        Self::over_host(document, directory, provider, HostWith::ready())
    }

    /// As [`Remote::over`], on a host in the given state.
    pub fn over_host(document: &str, directory: TempDir, provider: P, host: HostWith) -> Self {
        let path = endpoint::clients_path(&directory.socket());
        let table = match endpoint::private_read(&path, sammy::clients::MAX_FILE_BYTES)
            .expect("a private file")
        {
            Some(bytes) => {
                sammy::clients::load(&String::from_utf8_lossy(&bytes)).expect("a clients file")
            }
            None => Table::default(),
        };
        let store_fails = Arc::new(AtomicBool::new(false));
        let fails = Arc::clone(&store_fails);
        let clients = Clients::new(
            table,
            move |text: &str| {
                !fails.load(Ordering::SeqCst)
                    && endpoint::private_replace(&path, text.as_bytes()).is_ok()
            },
            || {
                endpoint::random_key()
                    .ok()
                    .map(|key| sammy::clients::token_of(key.hex()))
            },
        );
        let policy = policy_file::load(document).expect("the document loads");
        let rig = Rig::with_clients(
            Engine::new(support::device(), policy),
            provider,
            host,
            Sink::default(),
            WAIT_MS,
            Some(clients),
        );
        // The listener is left to the thread, which lives as long as the test's process.
        let listener = endpoint::open(&directory.socket()).expect("the remote socket");
        let service = Arc::clone(&rig.service);
        thread::spawn(move || endpoint::serve_remote(&listener, &service));
        Self {
            rig,
            directory,
            store_fails,
        }
    }

    pub fn socket(&self) -> PathBuf {
        self.directory.socket()
    }

    pub fn clients_file(&self) -> PathBuf {
        endpoint::clients_path(&self.socket())
    }

    pub fn service(&self) -> &Arc<Service<Spy<P>, HostWith>> {
        &self.rig.service
    }

    /// An attached owner's interface.
    pub fn owner(&self) -> Owner<'_, P> {
        let mut session: Owner<'_, P> = Session::new(
            self.rig.service.owner_port(),
            &super::owner::key(),
            Box::new(|| Err(())),
        );
        assert!(!session.handle_line(&super::owner::hello()).close);
        session
    }

    /// Registers a client with an interface that then leaves.
    pub fn register(&self, name: &str) -> String {
        let mut owner = attached(&self.rig.service, "example");
        let reply = tell(&mut owner, &format!("client add {name}"));
        reply[0]["token"].as_str().expect("a token").to_owned()
    }

    /// The reply to `body` sent with `token`.
    pub fn call(&self, token: &str, body: &str) -> Answer {
        Connection::send(&self.socket(), &frame(token, body.as_bytes()))
            .answer()
            .expect("an answer")
    }
}

/// The frame of one request.
pub fn frame(token: &str, body: &[u8]) -> Vec<u8> {
    let mut frame = format!("sammy-remote 1 {token} {}\n", body.len()).into_bytes();
    frame.extend_from_slice(body);
    frame
}

/// What the endpoint answered.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub word: String,
    pub bytes: Vec<u8>,
}

impl Answer {
    pub fn json(&self) -> Value {
        assert_eq!(self.word, "reply", "{self:?}");
        crate::support::json(std::str::from_utf8(&self.bytes).expect("text"))
    }
}

/// One connection that has sent what it had to send.
pub struct Connection(UnixStream);

impl Connection {
    pub fn open(path: &Path) -> Self {
        let stream = UnixStream::connect(path).expect("the endpoint accepts");
        // A guard against a hang. The service may already have answered `busy` and closed,
        // and macOS then refuses to set a time limit on the socket (`Invalid argument`, seen
        // in CI run 52407862592); a socket whose other end has gone cannot hang a read, so
        // that one refusal is let pass.
        if let Err(e) = stream.set_read_timeout(Some(PATIENCE)) {
            assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput, "a guard: {e}");
        }
        Self(stream)
    }

    pub fn write(&mut self, bytes: &[u8]) {
        // The service may close before it has taken everything, which shows in the answer.
        let _ = self.0.write_all(bytes);
    }

    pub fn send(path: &Path, bytes: &[u8]) -> Self {
        let mut connection = Self::open(path);
        connection.write(bytes);
        connection
    }

    /// Says that nothing more will be written.
    pub fn half_close(&self) {
        let _ = self.0.shutdown(std::net::Shutdown::Write);
    }

    /// The answer, or `None` if the connection was closed without one. Anything that is not
    /// an answer of the contract's form fails the test.
    pub fn answer(&mut self) -> Option<Answer> {
        let mut all = Vec::new();
        let mut chunk = [0; 4096];
        loop {
            match self.0.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => all.extend_from_slice(&chunk[..read]),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                // Closed with something unread: what was sent before has arrived.
                Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => break,
                Err(error) => panic!("no answer and no end: {error}"),
            }
        }
        if all.is_empty() {
            return None;
        }
        let end = all
            .iter()
            .position(|byte| *byte == b'\n')
            .expect("a header");
        let header = std::str::from_utf8(&all[..end]).expect("text");
        let (word, length) = header.split_once(' ').expect("a word and a length");
        assert!(
            ["reply", "silent", "credential", "limit", "busy"].contains(&word),
            "{word}"
        );
        let bytes = all[end + 1..].to_vec();
        assert_eq!(length.parse::<usize>().ok(), Some(bytes.len()), "{header}");
        Some(Answer {
            word: word.to_owned(),
            bytes,
        })
    }
}

/// Every byte of every file in `directory`, sockets left out.
pub fn files_of(directory: &Path) -> Vec<u8> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(directory).expect("readable") {
        let path = entry.expect("an entry").path();
        if path.is_file() {
            all.extend(std::fs::read(path).expect("readable"));
        }
    }
    all
}
