//! The MCP surface: one request line in, at most one reply line out
//! (contracts/mcp-surface.md). It knows the [`Service`], and no socket, thread, file or
//! process.
//!
//! [`preflight`] is public so that the HTTP program can refuse, in HTTP's words, what this
//! surface refuses (specs/012-http-access, contracts/http-surface.md §2). It reads the same
//! bytes with the same code and reaches neither the service nor the policy.

mod reply;
mod schema;
mod wire;

use std::fmt;

use sammy_core::{Caller, ClaimedMetadata, Field, MailProvider, Operation, RawArguments, RawValue};
use serde_json::Value;

use crate::service::{Arguments, CallReply, CallerPort, CallerTag, Host, Presence, Present};
use wire::{Node, Shape};

const PROTOCOL_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const CLIENT_KEY: &str = "io.modelcontextprotocol/clientInfo";

/// The argument names of a tool, in the order a repeated one is named.
fn argument_names(operation: Operation) -> &'static [(&'static str, Field)] {
    match operation {
        Operation::MailRead => &[("mailbox", Field::Mailbox), ("id", Field::Id)],
        _ => &[
            ("mailbox", Field::Mailbox),
            ("subject_contains", Field::SubjectContains),
            ("limit", Field::Limit),
        ],
    }
}

/// The three methods.
#[derive(Clone, Copy)]
enum Method {
    Discover,
    List,
    Call,
}

/// The one revision served.
pub const PROTOCOL_VERSION: &str = "2026-07-28";

/// The bound on a request line, in bytes, not counting its line feed.
pub const MAX_LINE_BYTES: usize = 1 << 20;

/// What the checks that ask no provider and no policy say of one request line: the finding of
/// [`preflight`]. A program that carries requests over another transport uses it to answer a
/// refusal in that transport's words; the service makes the same checks again on what it is
/// sent.
pub enum Finding {
    /// Not one JSON value, or empty. No line is due.
    Unreadable,
    /// A notification or a response. No line is due.
    NoAnswer,
    /// Refused: the protocol error's code, and the line that answers it.
    Refused {
        /// The JSON-RPC error code.
        code: i64,
        /// The reply line.
        line: String,
    },
    /// A request the server dispatches.
    Request {
        /// The id to echo: a string or a number.
        id: Value,
        /// One of the three methods served.
        method: &'static str,
        /// The tool a call names, which need not exist.
        tool: Option<String>,
    },
}

/// The id, the name and the line can each hold what a caller sent, so none is printed.
impl fmt::Debug for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable => f.write_str("Unreadable"),
            Self::NoAnswer => f.write_str("NoAnswer"),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::Request { method, .. } => write!(f, "Request({method})"),
        }
    }
}

/// The finding for one line, without its line feed. These are the checks
/// [`Server::handle_line`] makes before it dispatches, run by the same code.
#[must_use]
pub fn preflight(line: &[u8]) -> Finding {
    let tree = match read(line) {
        Ok(tree) => tree,
        Err(finding) => return finding,
    };
    match check(&tree) {
        Ok(passed) => Finding::Request {
            method: passed.method(),
            tool: passed.call.map(|(name, _)| name.to_owned()),
            id: passed.id,
        },
        Err(finding) => finding,
    }
}

/// The line as one JSON value, after its bound.
fn read(line: &[u8]) -> Result<Node, Finding> {
    if line.len() > MAX_LINE_BYTES {
        return Err(refusal(None, reply::INVALID_REQUEST));
    }
    if line.is_empty() {
        return Err(Finding::Unreadable);
    }
    wire::parse(line).ok_or(Finding::Unreadable)
}

fn refusal(id: Option<&Value>, error: reply::Error) -> Finding {
    Finding::Refused {
        code: i64::from(error.code()),
        line: reply::error(id, error),
    }
}

fn other_revision(id: &Value, requested: &str) -> Finding {
    Finding::Refused {
        code: i64::from(reply::UNSUPPORTED_VERSION.code()),
        line: reply::unsupported_version(id, requested),
    }
}

/// A request that passed, borrowing what the dispatch reads from its tree.
struct Passed<'t> {
    id: Value,
    method: Method,
    meta: &'t Node,
    /// The name and the arguments of a call.
    call: Option<(&'t str, &'t [(String, Node)])>,
}

impl Passed<'_> {
    fn method(&self) -> &'static str {
        match self.method {
            Method::Discover => "server/discover",
            Method::List => "tools/list",
            Method::Call => "tools/call",
        }
    }
}

/// The shape of the message, the older handshake, the method, the parameters and the revision,
/// in the order of contracts/mcp-surface.md §6.
fn check(tree: &Node) -> Result<Passed<'_>, Finding> {
    let (id, method, tree) = match wire::classify(tree) {
        Shape::Notification | Shape::Response => return Err(Finding::NoAnswer),
        Shape::Invalid { id } => return Err(refusal(id.as_ref(), reply::INVALID_REQUEST)),
        Shape::Request { id, method, tree } => (id, method, tree),
    };
    let params = tree.get("params");
    let invalid = |id: &Value| refusal(Some(id), reply::INVALID_PARAMS);
    let method = match method {
        // The older handshake: there is none here, so it asks for another revision.
        "initialize" => {
            return Err(
                match params
                    .and_then(|p| p.get("protocolVersion"))
                    .and_then(Node::text)
                {
                    Some(requested) => other_revision(&id, requested),
                    None => invalid(&id),
                },
            );
        }
        "server/discover" => Method::Discover,
        "tools/list" => Method::List,
        "tools/call" => Method::Call,
        _ => return Err(refusal(Some(&id), reply::METHOD_NOT_FOUND)),
    };

    // A missing or non-object `params` or `_meta` has no member to find.
    let Some(meta) = params.and_then(|p| p.get("_meta")) else {
        return Err(invalid(&id));
    };
    let revision = meta.get(PROTOCOL_KEY).and_then(Node::text);
    let capabilities = meta.get(CAPABILITIES_KEY).and_then(Node::members);
    let (Some(revision), Some(_)) = (revision, capabilities) else {
        return Err(invalid(&id));
    };
    let call = match method {
        Method::Call => {
            let name = params.and_then(|p| p.get("name")).and_then(Node::text);
            let arguments = params
                .and_then(|p| p.get("arguments"))
                .and_then(Node::members);
            match (name, arguments) {
                (Some(name), Some(arguments)) => Some((name, arguments)),
                _ => return Err(invalid(&id)),
            }
        }
        Method::Discover | Method::List => None,
    };
    if revision != PROTOCOL_VERSION {
        return Err(other_revision(&id, revision));
    }
    Ok(Passed {
        id,
        method,
        meta,
        call,
    })
}

/// Answers request lines for one connection. It holds a caller's port and the connection's
/// tag, and nothing else: it has no way to the owner's side.
pub struct Server<'s, P, H> {
    port: CallerPort<'s, P, H>,
    tag: CallerTag,
}

/// What one line is answered with. The line can hold what a provider returned, so it prints
/// nothing of it.
pub struct Reply {
    /// The reply line, without its line feed, if one is due.
    pub line: Option<String>,
    /// What to note on standard error for a `tools/call`; `None` for everything else.
    pub outcome: Option<CallClass>,
}

impl fmt::Debug for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reply")
            .field("outcome", &self.outcome)
            .finish_non_exhaustive()
    }
}

/// What a caller was told about one call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallClass {
    /// Served.
    Served,
    /// As for a tool that does not exist.
    UnknownTool,
    /// The arguments fail the contract.
    InvalidRequest,
    /// Denied.
    Denied,
    /// Unsupported.
    Unsupported,
    /// A permission of the operating system is missing.
    PermissionRequired,
    /// The provider cannot resolve the binding.
    UnknownMailbox,
    /// The provider did not answer.
    Unavailable,
    /// Any other provider failure.
    ProviderFailure,
    /// The mailbox has no message with the identifier.
    UnknownMessage,
}

impl CallClass {
    /// Every class.
    pub const ALL: [CallClass; 10] = [
        Self::Served,
        Self::UnknownTool,
        Self::InvalidRequest,
        Self::Denied,
        Self::Unsupported,
        Self::PermissionRequired,
        Self::UnknownMailbox,
        Self::Unavailable,
        Self::ProviderFailure,
        Self::UnknownMessage,
    ];

    /// The name a diagnostic prints.
    pub fn name(self) -> &'static str {
        match self {
            Self::Served => "served",
            Self::UnknownTool => "unknown_tool",
            Self::InvalidRequest => "invalid_request",
            Self::Denied => "denied",
            Self::Unsupported => "unsupported",
            Self::PermissionRequired => "permission_required",
            Self::UnknownMailbox => "unknown_mailbox",
            Self::Unavailable => "unavailable",
            Self::ProviderFailure => "provider_failure",
            Self::UnknownMessage => "unknown_message",
        }
    }
}

impl<'s, P: MailProvider, H: Host> Server<'s, P, H> {
    /// A server for the connection `tag`, calling through `port`.
    #[must_use]
    pub fn new(port: CallerPort<'s, P, H>, tag: CallerTag) -> Self {
        Self { port, tag }
    }

    /// One line in, at most one line out. `caller` is what the connection established; nothing
    /// in `line` can change it.
    ///
    /// The checks are made in the order of contracts/mcp-surface.md §6: the line's bound, an
    /// empty line, JSON, the shape of the message, the older handshake, the method, the
    /// parameters, the revision.
    pub fn handle_line(&self, caller: &Caller, line: &[u8]) -> Reply {
        self.handle_line_watching(caller, line, &mut Present)
    }

    /// As [`Server::handle_line`], for a caller that may leave while its call waits.
    pub fn handle_line_watching(
        &self,
        caller: &Caller,
        line: &[u8],
        presence: &mut dyn Presence,
    ) -> Reply {
        // The same reading and the same checks as `preflight`.
        let tree = match read(line) {
            Ok(tree) => tree,
            Err(finding) => return unserved(finding),
        };
        match check(&tree) {
            Ok(passed) => self.dispatch(caller, passed, presence),
            Err(finding) => unserved(finding),
        }
    }

    fn dispatch(&self, caller: &Caller, passed: Passed<'_>, presence: &mut dyn Presence) -> Reply {
        let id = &passed.id;
        match (passed.method, passed.call) {
            (Method::Discover, _) => answer(reply::discover(id)),
            (Method::Call, Some((name, arguments))) => {
                let claimed = claimed(passed.meta);
                let outcome = self.call(caller, &claimed, name, arguments, presence);
                let (line, class) = reply::call(id, &outcome);
                Reply {
                    line: Some(line),
                    outcome: Some(class),
                }
            }
            (Method::List | Method::Call, _) => answer(reply::tool_list(
                id,
                schema::tools(&self.port.visible(self.tag, caller)),
            )),
        }
    }

    fn call(
        &self,
        caller: &Caller,
        claimed: &ClaimedMetadata,
        name: &str,
        arguments: &[(String, Node)],
        presence: &mut dyn Presence,
    ) -> CallReply {
        let repeated = wire::repeated_keys(arguments);
        let mut call = |written| {
            self.port
                .call_watching(self.tag, caller, claimed, name, written, presence)
        };
        if !repeated.is_empty() {
            // Neither occurrence is used and the core is not asked to decide what was sent.
            let names = argument_names(Operation::parse(name).unwrap_or(Operation::MailSearch));
            let known = |key: &String| names.iter().any(|(name, _)| name == key);
            let field = if arguments.iter().all(|(key, _)| known(key)) {
                names
                    .iter()
                    .find(|(name, _)| repeated.contains(name))
                    .map_or(Field::UnknownField, |(_, field)| *field)
            } else {
                Field::UnknownField
            };
            return call(Arguments::Repeated(field));
        }
        let mut raw = RawArguments::new();
        for (key, value) in arguments {
            let value = match value {
                Node::Text(text) => RawValue::Text(text.clone()),
                Node::Number { value, .. } => RawValue::Number(*value),
                _ => RawValue::Other,
            };
            raw.insert(key.clone(), value);
        }
        call(Arguments::Written(&raw))
    }
}

/// What the caller says it is, carried beside the call and read by no decision.
fn claimed(meta: &Node) -> ClaimedMetadata {
    let text = |name: &str| {
        meta.get(CLIENT_KEY)
            .and_then(|client| client.get(name))
            .and_then(Node::text)
            .map(str::to_owned)
    };
    ClaimedMetadata::new(text("name"), text("version"))
}

/// The reply to a line that is not dispatched.
fn unserved(finding: Finding) -> Reply {
    match finding {
        Finding::Refused { line, .. } => answer(line),
        Finding::Unreadable | Finding::NoAnswer | Finding::Request { .. } => silence(),
    }
}

fn answer(line: String) -> Reply {
    Reply {
        line: Some(line),
        outcome: None,
    }
}

fn silence() -> Reply {
    Reply {
        line: None,
        outcome: None,
    }
}

impl<P, H> fmt::Debug for Server<'_, P, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Server(..)")
    }
}
