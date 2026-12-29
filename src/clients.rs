//! The clients of the remote endpoint (spec 012, contracts/clients-and-tokens.md): their names,
//! the form of their tokens, the table and its file.
//!
//! **What is kept** is the SHA-256 of each token, never a token. A token is in this program's
//! memory when it is made, until the reply that shows it once is written, and while a request
//! that carries it is checked.
//!
//! **Expiry** (issue #116) is a time of day the owner asked for, or none. Whether a token has
//! expired is judged by the system's clock when it is presented and at each later check, never
//! when the file is read. The time that passes is counted as well, from when this run of the
//! service first had the client, so that a clock set back meanwhile lengthens no life. Once a
//! token has been found expired it stays so until the service is started again; a clock that
//! cannot say the time ends every token that has an end.
//!
//! It opens no file, reads no clock and draws no random byte: [`Clients`] is given the file and
//! the random source by the program, and the time with each question.

use std::cell::Cell;
use std::fmt;

use crate::audit::{timestamp, unix_of};
use crate::policy_file::{self, Node, Object};
use crate::sha256;

/// The most clients at once.
pub const MAX_CLIENTS: usize = 32;

/// The longest clients file, in bytes.
pub const MAX_FILE_BYTES: usize = 16 * 1024;

/// The longest name.
const MAX_NAME: usize = 32;

/// What every token begins with: the name of the format and its version.
const PREFIX: &str = "sammy1-";

/// The longest life of a token that expires, in days.
pub const MAX_EXPIRY_DAYS: u16 = 3650;

/// The time a question about a token is asked at, on both of the service's clocks.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    /// Seconds since 1970 by the system's clock; 0 if it could not say.
    pub unix: u64,
    /// Milliseconds on a clock that never goes back, from whatever moment it counts.
    pub elapsed: u64,
}

/// How long a token is to live, 1 to [`MAX_EXPIRY_DAYS`] days of 86,400 seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpiryDays(u16);

impl ExpiryDays {
    /// The number of days, if the text is one in bounds: digits, no sign, no leading zero.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let plain = !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit());
        let days: u16 = plain.then(|| text.parse().ok())??;
        (1..=MAX_EXPIRY_DAYS).contains(&days).then_some(Self(days))
    }

    /// When a token made at `now`, in seconds since 1970, ends; `None` if the clock could not
    /// say the time or the file's form of a time cannot hold the end.
    pub(crate) fn end(self, now: u64) -> Option<u64> {
        if now == 0 {
            return None;
        }
        let end = now.checked_add(u64::from(self.0) * 86_400)?;
        unix_of(&timestamp(end))
    }
}

impl fmt::Display for ExpiryDays {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A client's name, `[a-z][a-z0-9-]{0,31}`. The owner chose it; no caller can.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClientName {
    /// The name, then zeros.
    bytes: [u8; MAX_NAME],
}

impl ClientName {
    /// The name, if the text is one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let first = text.bytes().next()?;
        let valid = text.len() <= MAX_NAME
            && first.is_ascii_lowercase()
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        valid.then(|| {
            let mut bytes = [0; MAX_NAME];
            bytes[..text.len()].copy_from_slice(text.as_bytes());
            Self { bytes }
        })
    }

    /// The text of the name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        let length = self.bytes.iter().position(|b| *b == 0).unwrap_or(MAX_NAME);
        // Made of ASCII alone, by `parse`.
        std::str::from_utf8(&self.bytes[..length]).unwrap_or_default()
    }
}

impl fmt::Display for ClientName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Debug for ClientName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ClientName({})", self.as_str())
    }
}

/// One registration. The name alone does not tell it: a name can be revoked and registered
/// again, and what was allowed to the first is not allowed to the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientRef {
    /// The owner's name for it.
    pub name: ClientName,
    /// The number of this registration in this run of the service.
    pub serial: u64,
}

/// The token whose random part is these 64 lowercase hex digits.
#[must_use]
pub fn token_of(hex: &str) -> String {
    format!("{PREFIX}{hex}")
}

/// Whether the text has the form of a token: the prefix and 64 lowercase hex digits.
#[must_use]
pub fn is_token(text: &str) -> bool {
    text.strip_prefix(PREFIX).is_some_and(is_hex_digest)
}

fn is_hex_digest(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_time(text: &str) -> bool {
    const FORM: &[u8] = b"0000-00-00T00:00:00Z";
    text.len() == FORM.len()
        && text.bytes().zip(FORM).all(|(b, form)| {
            if *form == b'0' {
                b.is_ascii_digit()
            } else {
                b == *form
            }
        })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Whether two byte strings are the same, taking the same time wherever they differ. Only the
/// length of `expected` shows.
pub(crate) fn same_bytes(expected: &[u8], given: &[u8]) -> bool {
    let mut difference = u8::from(given.len() != expected.len());
    for (index, byte) in expected.iter().enumerate() {
        difference |= byte ^ given.get(index).copied().unwrap_or(0);
    }
    std::hint::black_box(difference) == 0
}

/// One client of the table.
#[derive(Clone)]
pub struct Client {
    /// Which registration it is.
    pub id: ClientRef,
    /// When it was registered, `YYYY-MM-DDTHH:MM:SSZ`.
    pub registered_at: String,
    /// The SHA-256 of its token's bytes, in lowercase hex.
    token_sha256: String,
    /// When its token ends, in seconds since 1970; `None` for one that does not.
    pub expires_at: Option<u64>,
    /// When its token ends on the clock that never goes back, reckoned by [`Table::start`].
    outlived_at: Option<u64>,
    /// Whether its token has been found expired by this run of the service.
    lapsed: Cell<bool>,
    /// Revoked, but still in the file, which could not be written: its token is no client's,
    /// and it stays in the list so that the owner can revoke it again.
    stopped: bool,
}

impl Client {
    /// Whether its token has ended by either clock.
    fn expired(&self, now: Now) -> bool {
        let Some(end) = self.expires_at else {
            return false;
        };
        let outlived = self.outlived_at.is_some_and(|at| now.elapsed >= at);
        if now.unix == 0 || now.unix >= end || outlived {
            self.lapsed.set(true);
        }
        self.lapsed.get()
    }
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Client({})", self.id.name)
    }
}

/// How a registration stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// In use.
    Good,
    /// Revoked, or never there.
    Revoked,
    /// Its token has expired.
    Expired,
}

/// What a token was found to be.
#[derive(Clone, Copy, Debug)]
pub struct Verified {
    /// The client it is, if it is one's and has not expired.
    pub client: Option<ClientRef>,
    /// The client it was, if its token has expired. The caller is told nothing of it: it is
    /// for the record alone.
    pub expired: Option<ClientRef>,
    /// How many stored hashes it was compared with: all of them, whatever the answer.
    pub compared: usize,
}

/// The registered clients, by name.
#[derive(Clone, Debug, Default)]
pub struct Table {
    clients: Vec<Client>,
    /// The number of the last registration.
    last: u64,
}

impl Table {
    /// The clients, in the order of their names.
    pub fn iter(&self) -> impl Iterator<Item = &Client> {
        self.clients.iter()
    }

    /// How many clients there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.clients.len()
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.clients.is_empty()
    }

    /// The client of this name.
    #[must_use]
    pub fn named(&self, name: ClientName) -> Option<&Client> {
        self.clients.iter().find(|client| client.id.name == name)
    }

    /// Reckons, for each client that has not been reckoned yet, when its token ends on the
    /// clock that never goes back.
    pub(crate) fn start(&mut self, now: Now) {
        for client in &mut self.clients {
            if let (Some(end), None) = (client.expires_at, client.outlived_at) {
                let left = end.saturating_sub(now.unix).saturating_mul(1_000);
                client.outlived_at = Some(now.elapsed.saturating_add(left));
            }
        }
    }

    /// How this registration stands at `now`.
    #[must_use]
    pub fn standing(&self, id: ClientRef, now: Now) -> Standing {
        match self
            .clients
            .iter()
            .find(|client| client.id == id && !client.stopped)
        {
            None => Standing::Revoked,
            Some(client) if client.expired(now) => Standing::Expired,
            Some(_) => Standing::Good,
        }
    }

    /// Whose token this is at `now`. Its hash is compared with every
    /// stored hash, each over its whole length, without stopping at a match and whether or not
    /// the entry has expired; expiry is looked at for the match alone, afterwards.
    #[must_use]
    pub fn verify(&self, token: &str, now: Now) -> Verified {
        let presented = hex(&sha256::digest(token.as_bytes()));
        let mut compared = 0;
        let mut matched = None;
        for client in &self.clients {
            compared += 1;
            let same = same_bytes(client.token_sha256.as_bytes(), presented.as_bytes());
            if same && !client.stopped {
                matched = Some(client);
            }
        }
        let expired = matched.is_some_and(|client| client.expired(now));
        let id = matched.map(|client| client.id);
        Verified {
            client: id.filter(|_| !expired),
            expired: id.filter(|_| expired),
            compared,
        }
    }

    /// Adds a client with this token. The caller has seen that the name is free and that there
    /// is room.
    pub(crate) fn add(
        &mut self,
        name: ClientName,
        registered_at: String,
        expires_at: Option<u64>,
        token: &str,
    ) {
        let hash = hex(&sha256::digest(token.as_bytes()));
        self.insert(name, registered_at, expires_at, hash);
    }

    fn insert(
        &mut self,
        name: ClientName,
        registered_at: String,
        expires_at: Option<u64>,
        token_sha256: String,
    ) {
        self.last += 1;
        let client = Client {
            id: ClientRef {
                name,
                serial: self.last,
            },
            registered_at,
            token_sha256,
            expires_at,
            outlived_at: None,
            lapsed: Cell::new(false),
            stopped: false,
        };
        let at = self.clients.partition_point(|other| other.id.name < name);
        self.clients.insert(at, client);
    }

    /// Takes a client's token out of use. The client leaves the table with
    /// [`Table::drop_stopped`].
    pub(crate) fn stop(&mut self, id: ClientRef) {
        for client in self.clients.iter_mut().filter(|client| client.id == id) {
            client.stopped = true;
        }
    }

    /// Forgets the stopped clients. To be done to what is about to be written.
    pub(crate) fn drop_stopped(&mut self) {
        self.clients.retain(|client| !client.stopped);
    }

    /// The text of the clients file (data-model.md §3). Every value is of a grammar that needs
    /// no escaping. It is of schema 2 only if a client has an end to say: a file without one is
    /// what an older program wrote and still reads.
    #[must_use]
    pub fn text(&self) -> String {
        let clients: Vec<String> = self
            .clients
            .iter()
            .map(|client| {
                let expires = client.expires_at.map_or_else(String::new, |end| {
                    format!(r#""expires_at":"{}","#, timestamp(end))
                });
                format!(
                    r#"{{"name":"{}","registered_at":"{}",{expires}"token_sha256":"{}"}}"#,
                    client.id.name, client.registered_at, client.token_sha256
                )
            })
            .collect();
        let expiring = self.clients.iter().any(|c| c.expires_at.is_some());
        let schema = if expiring { 2 } else { 1 };
        format!(
            "{{\"schema\":{schema},\"clients\":[{}]}}\n",
            clients.join(",")
        )
    }
}

/// The clients file is not one. It says nothing of the content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("clients file refused")
    }
}

impl std::error::Error for Refused {}

/// Reads the whole clients file, or none of it: strict as the policy document is.
pub fn load(text: &str) -> Result<Table, Refused> {
    if text.len() > MAX_FILE_BYTES {
        return Err(Refused);
    }
    let tree: Node = serde_json::from_str(text).map_err(|_| Refused)?;
    let document = Object::new(&tree, "", &["schema", "clients"]).map_err(|_| Refused)?;
    // Schema 2 adds one optional member to a client; schema 1 has no place for it.
    let members: &[&str] = match document.whole("schema") {
        Ok(1) => &["name", "registered_at", "token_sha256"],
        Ok(2) => &["name", "registered_at", "expires_at", "token_sha256"],
        _ => return Err(Refused),
    };
    let entries = document.required("clients").map_err(|_| Refused)?;
    let entries = policy_file::list_of(entries, "/clients", |node, path| {
        let object = Object::new(node, path, members)?;
        let expires_at = match object.optional("expires_at") {
            Some(_) => Some(object.text("expires_at")?),
            None => None,
        };
        Ok((
            object.text("name")?,
            object.text("registered_at")?,
            expires_at,
            object.text("token_sha256")?,
        ))
    })
    .map_err(|_| Refused)?;
    if entries.len() > MAX_CLIENTS {
        return Err(Refused);
    }
    let mut table = Table::default();
    for (name, registered_at, expires_at, token_sha256) in entries {
        let name = ClientName::parse(&name).ok_or(Refused)?;
        // One token is one client's: under a second name it would outlive a revocation.
        let token_taken = table.iter().any(|c| c.token_sha256 == token_sha256);
        if table.named(name).is_some()
            || token_taken
            || !is_time(&registered_at)
            || !is_hex_digest(&token_sha256)
        {
            return Err(Refused);
        }
        // An end that cannot be read is never taken for none.
        let expires_at = match expires_at {
            Some(text) => Some(unix_of(&text).ok_or(Refused)?),
            None => None,
        };
        table.insert(name, registered_at, expires_at, token_sha256);
    }
    Ok(table)
}

/// Writes the whole text of the clients file in place of the old one. False if it could not,
/// in which case the old one is as it was.
type Save = Box<dyn Fn(&str) -> bool + Send + Sync>;

/// A new token from the system's random source.
type NewToken = Box<dyn Fn() -> Option<String> + Send + Sync>;

/// The table of a service that was started with the remote endpoint, with what it needs from
/// the program that started it.
pub struct Clients {
    pub(crate) table: Table,
    pub(crate) save: Save,
    pub(crate) new_token: NewToken,
}

impl Clients {
    /// The clients of `table`, kept by `save`, their tokens made by `new_token`.
    pub fn new(
        table: Table,
        save: impl Fn(&str) -> bool + Send + Sync + 'static,
        new_token: impl Fn() -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            table,
            save: Box::new(save),
            new_token: Box::new(new_token),
        }
    }
}

impl fmt::Debug for Clients {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Clients(..)")
    }
}

/// Why a command about clients was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientRefusal {
    /// The name is not of the form.
    BadName,
    /// A client has that name.
    NameTaken,
    /// There are [`MAX_CLIENTS`] already.
    TooManyClients,
    /// No client has that name.
    NoSuchClient,
    /// The service was started without the remote endpoint.
    HttpOff,
    /// What follows `expires=` is not a number of days in bounds.
    BadExpiry,
    /// The file or the record could not be written; nothing changed, except that a client that
    /// was to be revoked is out of use for as long as this service runs.
    StoreFailed,
}

impl ClientRefusal {
    /// Every value.
    pub const ALL: [Self; 7] = [
        Self::BadName,
        Self::NameTaken,
        Self::TooManyClients,
        Self::NoSuchClient,
        Self::HttpOff,
        Self::BadExpiry,
        Self::StoreFailed,
    ];

    /// The fixed word the owner is told.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::BadName => "bad_name",
            Self::NameTaken => "name_taken",
            Self::TooManyClients => "too_many_clients",
            Self::NoSuchClient => "no_such_client",
            Self::HttpOff => "http_off",
            Self::BadExpiry => "bad_expiry",
            Self::StoreFailed => "store_failed",
        }
    }
}
