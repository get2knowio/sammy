//! The MCP surface: one request line in, at most one reply line out
//! (contracts/mcp-surface.md). It knows the [`Service`], and no socket, thread, file or
//! process.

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
        if line.len() > MAX_LINE_BYTES {
            return answer(reply::error(None, reply::INVALID_REQUEST));
        }
        if line.is_empty() {
            return silence();
        }
        let Some(tree) = wire::parse(line) else {
            return silence();
        };
        match wire::classify(&tree) {
            Shape::Notification | Shape::Response => silence(),
            Shape::Invalid { id } => answer(reply::error(id.as_ref(), reply::INVALID_REQUEST)),
            Shape::Request { id, method, tree } => {
                self.request(caller, &id, method, tree, presence)
            }
        }
    }

    fn request(
        &self,
        caller: &Caller,
        id: &Value,
        method: &str,
        tree: &Node,
        presence: &mut dyn Presence,
    ) -> Reply {
        let params = tree.get("params");
        let invalid = || answer(reply::error(Some(id), reply::INVALID_PARAMS));
        let method = match method {
            // The older handshake: there is none here, so it asks for another revision.
            "initialize" => {
                return match params
                    .and_then(|p| p.get("protocolVersion"))
                    .and_then(Node::text)
                {
                    Some(requested) => answer(reply::unsupported_version(id, requested)),
                    None => invalid(),
                };
            }
            "server/discover" => Method::Discover,
            "tools/list" => Method::List,
            "tools/call" => Method::Call,
            _ => return answer(reply::error(Some(id), reply::METHOD_NOT_FOUND)),
        };

        // A missing or non-object `params` or `_meta` has no member to find.
        let Some(meta) = params.and_then(|p| p.get("_meta")) else {
            return invalid();
        };
        let revision = meta.get(PROTOCOL_KEY).and_then(Node::text);
        let capabilities = meta.get(CAPABILITIES_KEY).and_then(Node::members);
        let (Some(revision), Some(_)) = (revision, capabilities) else {
            return invalid();
        };
        let call = match method {
            Method::Call => {
                let name = params.and_then(|p| p.get("name")).and_then(Node::text);
                let arguments = params
                    .and_then(|p| p.get("arguments"))
                    .and_then(Node::members);
                match (name, arguments) {
                    (Some(name), Some(arguments)) => Some((name, arguments)),
                    _ => return invalid(),
                }
            }
            Method::Discover | Method::List => None,
        };
        if revision != PROTOCOL_VERSION {
            return answer(reply::unsupported_version(id, revision));
        }

        match (method, call) {
            (Method::Discover, _) => answer(reply::discover(id)),
            (Method::Call, Some((name, arguments))) => {
                let outcome = self.call(caller, &claimed(meta), name, arguments, presence);
                let (line, class) = reply::call(id, &outcome);
                Reply {
                    line: Some(line),
                    outcome: Some(class),
                }
            }
            (Method::List | Method::Call, _) => answer(reply::tool_list(
                id,
                schema::tools(&self.port.visible(caller)),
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
