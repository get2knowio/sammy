//! What is checked of a request before the service is asked anything, the one MCP line made
//! from it, and what a reply must be (contracts/link-protocol.md §5 and §7). Plain values: no
//! socket, process or clock. Nothing here reads a tool's name or an argument to decide: the
//! service decides about those.

use std::collections::HashSet;
use std::fmt;

use sammy_remote_link::frame::Why;
use serde_json::{Value, json};

use crate::bridge::MAX_LINE_BYTES;

/// The most requests in flight on a link.
pub const MAX_IN_FLIGHT: usize = 4;
/// The most request identifiers one link takes.
pub const MAX_IDENTIFIERS: usize = 65_536;

/// What a request is answered with before anything is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Ask the service.
    Accept,
    /// Refuse it.
    Refuse(Why),
    /// The link has used up its identifiers.
    CloseLink,
}

/// What one link remembers.
pub struct LinkState {
    connection: String,
    device: String,
    seen: HashSet<String>,
}

impl fmt::Debug for LinkState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LinkState(..)")
    }
}

impl LinkState {
    /// A new link of `device` with the gateway's connection value.
    pub fn new(connection: String, device: String) -> Self {
        Self {
            connection,
            device,
            seen: HashSet::new(),
        }
    }

    /// The link's connection value.
    pub fn connection(&self) -> &str {
        &self.connection
    }

    /// The checks, in their order. `paired` is whether the pairing record still exists, and
    /// `in_flight` how many requests of this link are running.
    pub fn check(
        &mut self,
        connection: &str,
        device: &str,
        id: &str,
        paired: bool,
        in_flight: usize,
    ) -> Verdict {
        if connection != self.connection {
            return Verdict::Refuse(Why::WrongConnection);
        }
        if device != self.device {
            return Verdict::Refuse(Why::WrongDevice);
        }
        if self.seen.contains(id) {
            return Verdict::Refuse(Why::Replayed);
        }
        if self.seen.len() >= MAX_IDENTIFIERS {
            return Verdict::CloseLink;
        }
        // Remembered whatever happens next.
        self.seen.insert(id.to_owned());
        if !paired {
            return Verdict::Refuse(Why::Retired);
        }
        if in_flight >= MAX_IN_FLIGHT {
            return Verdict::Refuse(Why::Busy);
        }
        Verdict::Accept
    }
}

/// The one line sent to the service: a tool listing, or a call of `tool` with `arguments`.
/// The method, the identifier and the client metadata are the connector's own; nothing else of
/// a frame reaches it. `None` if the service would not take so long a line.
pub fn mcp_line(call: Option<(&str, &Value)>) -> Option<String> {
    let mut params = json!({ "_meta": {
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo":
            { "name": "sammy-remote-device", "version": env!("CARGO_PKG_VERSION") },
    } });
    let method = match call {
        Some((tool, arguments)) => {
            params["name"] = Value::from(tool);
            params["arguments"] = arguments.clone();
            "tools/call"
        }
        None => "tools/list",
    };
    let line = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
    (line.len() <= MAX_LINE_BYTES).then_some(line)
}

/// The `result` or `error` member of the service's reply, alone in an object. `None` if the
/// line is not a reply to the line sent.
pub fn parse_reply(line: &[u8]) -> Option<Value> {
    let Value::Object(mut reply) = serde_json::from_slice(line).ok()? else {
        return None;
    };
    if reply.get("jsonrpc") != Some(&json!("2.0")) || reply.get("id") != Some(&json!(1)) {
        return None;
    }
    let member = match (reply.remove("result"), reply.remove("error")) {
        (Some(result), None) => ("result", result),
        (None, Some(error)) => ("error", error),
        _ => return None,
    };
    Some(Value::Object(
        [(member.0.to_owned(), member.1)].into_iter().collect(),
    ))
}

#[cfg(test)]
mod tests {
    use sammy_remote_link::frame::Why;
    use serde_json::{Value, json};

    use super::{LinkState, MAX_IDENTIFIERS, MAX_LINE_BYTES, Verdict, mcp_line, parse_reply};

    fn link() -> LinkState {
        LinkState::new("c".to_owned(), "d".to_owned())
    }

    #[test]
    fn the_checks_are_made_in_their_order() {
        let refuse = Verdict::Refuse;
        let mut link = link();
        // Everything wrong at once: the connection value is named first.
        assert_eq!(
            link.check("x", "y", "1", false, 9),
            refuse(Why::WrongConnection)
        );
        assert_eq!(
            link.check("c", "y", "1", false, 9),
            refuse(Why::WrongDevice)
        );
        // Neither of those used the identifier up.
        assert_eq!(link.check("c", "d", "1", true, 0), Verdict::Accept);
        assert_eq!(link.check("c", "d", "1", false, 9), refuse(Why::Replayed));
        assert_eq!(link.check("c", "d", "2", false, 9), refuse(Why::Retired));
        assert_eq!(link.check("c", "d", "3", true, 4), refuse(Why::Busy));
        // A refused identifier is remembered too.
        assert_eq!(link.check("c", "d", "2", true, 0), refuse(Why::Replayed));
        assert_eq!(link.check("c", "d", "3", true, 0), refuse(Why::Replayed));
        assert_eq!(link.check("c", "d", "4", true, 3), Verdict::Accept);
    }

    #[test]
    fn a_link_takes_a_bounded_number_of_identifiers() {
        let mut link = link();
        for n in 0..MAX_IDENTIFIERS {
            assert_eq!(
                link.check("c", "d", &n.to_string(), true, 0),
                Verdict::Accept
            );
        }
        assert_eq!(link.check("c", "d", "more", true, 0), Verdict::CloseLink);
        assert_eq!(
            link.check("c", "d", "0", true, 0),
            Verdict::Refuse(Why::Replayed)
        );
    }

    #[test]
    fn the_line_holds_the_tool_the_arguments_and_nothing_else_of_a_frame() {
        let meta = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {},
            "io.modelcontextprotocol/clientInfo":
                { "name": "sammy-remote-device", "version": env!("CARGO_PKG_VERSION") },
        });
        let parsed = |line: Option<String>| -> Value {
            let line = line.expect("a line");
            assert!(!line.contains('\n'));
            serde_json::from_str(&line).expect("JSON")
        };
        assert_eq!(
            parsed(mcp_line(None)),
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list",
                "params": { "_meta": meta } })
        );
        let arguments = json!({ "_meta": { "x": 1 }, "method": "approve", "a": "\n" });
        assert_eq!(
            parsed(mcp_line(Some(("approve", &arguments)))),
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "_meta": meta, "name": "approve", "arguments": arguments } })
        );
        let of = |length: usize| {
            mcp_line(Some(("t", &json!({ "a": "a".repeat(length) })))).map(|line| line.len())
        };
        let base = of(0).expect("a short line");
        assert_eq!(of(MAX_LINE_BYTES - base), Some(MAX_LINE_BYTES));
        assert_eq!(of(MAX_LINE_BYTES - base + 1), None);
    }

    #[test]
    fn only_a_reply_to_the_line_sent_is_taken() {
        let parse = |value: &Value| parse_reply(value.to_string().as_bytes());
        assert_eq!(
            parse(&json!({ "jsonrpc": "2.0", "id": 1, "result": { "a": 1 } })),
            Some(json!({ "result": { "a": 1 } }))
        );
        assert_eq!(
            parse(&json!({ "jsonrpc": "2.0", "id": 1, "error": { "code": 1 }, "x": 2 })),
            Some(json!({ "error": { "code": 1 } }))
        );
        for bad in [
            json!({ "jsonrpc": "1.0", "id": 1, "result": {} }),
            json!({ "jsonrpc": "2.0", "id": 2, "result": {} }),
            json!({ "jsonrpc": "2.0", "id": "1", "result": {} }),
            json!({ "jsonrpc": "2.0", "result": {} }),
            json!({ "jsonrpc": "2.0", "id": 1 }),
            json!({ "jsonrpc": "2.0", "id": 1, "result": {}, "error": {} }),
            json!([1]),
        ] {
            assert_eq!(parse(&bad), None, "{bad}");
        }
        assert_eq!(parse_reply(b"not json"), None);
    }
}
