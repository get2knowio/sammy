//! The service's side of the owner's endpoint (contracts/owner-interface.md §5): lines in,
//! lines out. It knows no socket; [`crate::endpoint`] feeds it.
//!
//! A session does nothing until its first line is the greeting with this run's key. A greeted
//! session is the one attached interface; when it is dropped, every waiting request is closed.
//! What the key proves is that its holder could read the key file: any process of the owner's
//! account can (issue #6).

use std::fmt;

use sammy_core::{MailProvider, MarkerKind, Policy, Replacement};
use serde_json::{Value, json};

use crate::approvals::{ApprovalId, Event, Shown};
use crate::audit::Actor;
use crate::clients::{ClientRefusal, ExpiryDays, same_bytes};
use crate::endpoint::Key;
use crate::service::{Host, OwnerPort, Uncounted};

/// The longest line read from the owner's side, in bytes, not counting its line feed.
pub const MAX_LINE_BYTES: usize = 256;

/// The one verified origin, as the owner is told it.
pub const VERIFIED: &str = "local endpoint, shared local profile";

/// The verified origin of a request of the remote endpoint.
pub const VERIFIED_REMOTE: &str = "remote endpoint, remote profile, client token";

/// `expires_at` of a client whose token does not expire.
pub const NEVER: &str = "never";

/// `last_used` of a client with no request accepted since the service started. It is kept in
/// memory alone, so a restart says this again.
pub const NOT_USED: &str = "not since start";

/// What one line is answered with.
#[derive(Default)]
pub struct Step {
    /// The lines to send, without line feeds. They can hold message text.
    pub lines: Vec<String>,
    /// Whether to close the connection after sending them.
    pub close: bool,
}

impl Step {
    fn send(line: Value) -> Self {
        Self {
            lines: vec![line.to_string()],
            close: false,
        }
    }

    fn close() -> Self {
        Self {
            lines: Vec::new(),
            close: true,
        }
    }
}

impl fmt::Debug for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Step")
            .field("lines", &self.lines.len())
            .field("close", &self.close)
            .finish()
    }
}

/// One connection to the owner's endpoint.
pub struct Session<'s, P: MailProvider, H: Host, R> {
    port: OwnerPort<'s, P, H>,
    /// The greeting that attaches: it holds the key.
    greeting: String,
    reload: R,
    greeted: bool,
    over: bool,
}

impl<'s, P, H, R> Session<'s, P, H, R>
where
    P: MailProvider,
    H: Host,
    R: Fn() -> Result<Policy, ()>,
{
    /// A session that has not greeted. `reload` reads the policy file named at start.
    pub fn new(port: OwnerPort<'s, P, H>, key: &Key, reload: R) -> Self {
        Self {
            port,
            greeting: format!("hello 1 {}", key.hex()),
            reload,
            greeted: false,
            over: false,
        }
    }

    /// One line from the owner's side, without its line feed.
    pub fn handle_line(&mut self, line: &[u8]) -> Step {
        if self.over {
            return Step::close();
        }
        if !self.greeted {
            return self.greet(line);
        }
        if line.len() > MAX_LINE_BYTES {
            self.over = true;
            return Step::close();
        }
        let words: Vec<&str> = std::str::from_utf8(line)
            .map(|line| line.split(' ').collect())
            .unwrap_or_default();
        match words.as_slice() {
            ["list"] => self.list(),
            ["scope"] => self.scope(),
            ["approve", id] => self.answer("approve", id, |id| self.port.approve(id)),
            ["deny", id] => self.answer("deny", id, |id| self.port.deny(id)),
            ["revoke"] => {
                self.port.revoke();
                Step::send(json!({ "ok": "revoke" }))
            }
            ["reload"] => {
                let result = match self.port.replace((self.reload)()) {
                    Replacement::Installed(_) => "installed",
                    Replacement::Unchanged => "unchanged",
                    Replacement::Locked => "locked",
                };
                Step::send(json!({ "ok": "reload", "result": result }))
            }
            ["client", "add", name] => self.add_client(name, None),
            ["client", "add", name, option] => match option.strip_prefix("expires=") {
                None => invalid(),
                Some(days) => match ExpiryDays::parse(days) {
                    Some(days) => self.add_client(name, Some(days)),
                    None => refused(ClientRefusal::BadExpiry),
                },
            },
            ["client", "list"] => match self.port.client_list() {
                Ok(clients) => {
                    let clients: Vec<Value> = clients
                        .into_iter()
                        .map(|client| {
                            json!({
                                "name": client.name.as_str(),
                                "registered_at": client.registered_at,
                                "expires_at": client.expires_at.as_deref().unwrap_or(NEVER),
                                "last_used": client.last_used.as_deref().unwrap_or(NOT_USED),
                            })
                        })
                        .collect();
                    Step::send(json!({ "ok": "clients", "clients": clients }))
                }
                Err(refusal) => refused(refusal),
            },
            ["client", "revoke", name] => match self.port.client_revoke(name) {
                Ok((name, closed)) => Step::send(json!({
                    "ok": "client_revoked",
                    "name": name.as_str(),
                    "closed": closed,
                })),
                Err(refusal) => refused(refusal),
            },
            _ => invalid(),
        }
    }

    fn add_client(&self, name: &str, expiry: Option<ExpiryDays>) -> Step {
        match self.port.client_add(name, expiry) {
            // The only line that carries a token.
            Ok((name, token)) => Step::send(json!({
                "ok": "client_added",
                "name": name.as_str(),
                "token": token,
            })),
            Err(refusal) => refused(refusal),
        }
    }

    fn greet(&mut self, line: &[u8]) -> Step {
        // Compared over the whole length, wherever the first difference is.
        if !same_bytes(self.greeting.as_bytes(), line) {
            self.over = true;
            self.port.rejected();
            return Step::close();
        }
        if !self.port.attach() {
            self.over = true;
            return Step {
                close: true,
                ..Step::send(json!({ "error": "busy" }))
            };
        }
        self.greeted = true;
        Step::send(json!({
            "ok": "hello",
            "device": self.port.device(),
            "wait_s": self.port.wait_s(),
        }))
    }

    fn list(&self) -> Step {
        let mut lines: Vec<String> = self
            .port
            .pending()
            .iter()
            .map(|(id, shown)| pending(*id, shown))
            .collect();
        lines.push(json!({ "ok": "list", "count": lines.len() }).to_string());
        Step {
            lines,
            close: false,
        }
    }

    /// One `mailbox` line per binding, in the policy's order, then the closing line.
    fn scope(&self) -> Step {
        let view = self.port.scope();
        let mut lines: Vec<String> = view
            .mailboxes
            .iter()
            .map(|counted| {
                json!({ "mailbox": {
                    "alias": counted.alias,
                    "account": counted.account,
                    "mailbox": counted.mailbox,
                    "count": counted.count.ok(),
                    "why": counted.count.err().map(Uncounted::word),
                } })
                .to_string()
            })
            .collect();
        lines.push(
            json!({
                "ok": "scope",
                "revision": view.revision.and_then(|r| r.to_string().parse::<u64>().ok()),
                "kind": view.scope.as_ref().map(|scope| scope.kind().code()),
                "marker": view.scope.as_ref().map(|scope| scope.marker().as_str()),
                "mailboxes": view.mailboxes.len(),
            })
            .to_string(),
        );
        Step {
            lines,
            close: false,
        }
    }

    fn answer(&self, word: &str, id: &str, apply: impl Fn(ApprovalId) -> bool) -> Step {
        match ApprovalId::parse(id) {
            None => invalid(),
            Some(id) if apply(id) => Step::send(json!({ "ok": word, "id": id.to_string() })),
            Some(_) => Step::send(json!({ "error": "not_pending" })),
        }
    }

    /// The `pending` and `closed` lines that became due since the last call.
    pub fn events(&mut self) -> Vec<String> {
        if !self.greeted || self.over {
            return Vec::new();
        }
        self.port
            .events()
            .into_iter()
            .map(|event| match event {
                Event::Pending(id, shown) => pending(id, &shown),
                Event::Approved(id) => closed(id, "approved"),
                Event::Closed(id, why) => closed(id, why.name()),
            })
            .collect()
    }
}

impl<P: MailProvider, H: Host, R> Drop for Session<'_, P, H, R> {
    fn drop(&mut self) {
        if self.greeted {
            self.port.detach();
        }
    }
}

impl<P: MailProvider, H: Host, R> fmt::Debug for Session<'_, P, H, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Session(..)")
    }
}

fn refused(refusal: ClientRefusal) -> Step {
    Step::send(json!({ "error": refusal.name() }))
}

fn invalid() -> Step {
    Step::send(json!({ "error": "invalid" }))
}

fn closed(id: ApprovalId, why: &str) -> String {
    json!({ "closed": { "id": id.to_string(), "why": why } }).to_string()
}

/// The `pending` line: exactly the members of the contract; `null` where one does not apply.
fn pending(id: ApprovalId, shown: &Shown) -> String {
    let message = shown.message.as_ref();
    let search = shown.search.as_ref();
    json!({ "pending": {
        "id": id.to_string(),
        "operation": shown.operation.name(),
        "caller": match shown.client {
            Some(client) => Actor::Remote(client.name).to_string(),
            None => Actor::Local(shown.caller).to_string(),
        },
        "verified": if shown.client.is_some() { VERIFIED_REMOTE } else { VERIFIED },
        "claimed_name": shown.claimed_name,
        "claimed_version": shown.claimed_version,
        "device": shown.device,
        "alias": shown.alias,
        "account": shown.account,
        "mailbox": shown.mailbox,
        "rule": shown.rule.to_string(),
        "revision": shown.revision.to_string().parse::<u64>().ok(),
        "message_id": message.map(|m| m.id().as_str()),
        "sender_name": message.and_then(|m| m.sender().name()),
        "sender_address": message.and_then(|m| m.sender().address()),
        "subject": message.map(|m| m.subject()),
        "received_at": message.map(|m| m.received_at().as_str()),
        "search_text": search.map(|(text, _)| text),
        "limit": search.map(|(_, limit)| limit),
        "scope_kind": shown.scope_kind.map(MarkerKind::code),
        "scope_marker": shown.scope_marker,
        "scope_count": shown.scope_count,
    } })
    .to_string()
}
