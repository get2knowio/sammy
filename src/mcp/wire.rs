//! Reads one request line: a JSON tree that keeps every member of every object, in order, so
//! that a repeated key can be seen, and the shape of the message
//! (contracts/mcp-surface.md §6).
//!
//! The tree holds what a caller sent, so nothing here prints it.

use std::collections::HashSet;
use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Number, Value};

/// Beyond this magnitude a fractional representation no longer names one whole number.
const EXACT_FLOAT: f64 = 9_007_199_254_740_992.0;

/// One JSON value as sent.
#[derive(PartialEq)]
pub(crate) enum Node {
    Null,
    Flag,
    Number {
        value: f64,
        /// The number as it can be written back, where nothing was lost.
        exact: Option<Number>,
    },
    Text(String),
    List(Vec<Node>),
    Object(Vec<(String, Node)>),
}

impl Node {
    /// The first member with this name.
    pub(crate) fn get(&self, name: &str) -> Option<&Node> {
        match self {
            Self::Object(members) => members
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    pub(crate) fn members(&self) -> Option<&[(String, Node)]> {
        match self {
            Self::Object(members) => Some(members),
            _ => None,
        }
    }
}

struct NodeVisitor;

impl<'de> Visitor<'de> for NodeVisitor {
    type Value = Node;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_bool<E>(self, _: bool) -> Result<Node, E> {
        Ok(Node::Flag)
    }

    fn visit_i64<E>(self, value: i64) -> Result<Node, E> {
        Ok(Node::Number {
            value: value as f64,
            exact: Some(Number::from(value)),
        })
    }

    fn visit_u64<E>(self, value: u64) -> Result<Node, E> {
        Ok(Node::Number {
            value: value as f64,
            exact: Some(Number::from(value)),
        })
    }

    fn visit_f64<E>(self, value: f64) -> Result<Node, E> {
        let exact = (value.abs() < EXACT_FLOAT)
            .then(|| Number::from_f64(value))
            .flatten();
        Ok(Node::Number { value, exact })
    }

    fn visit_str<E>(self, value: &str) -> Result<Node, E> {
        Ok(Node::Text(value.to_owned()))
    }

    fn visit_unit<E>(self) -> Result<Node, E> {
        Ok(Node::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Node, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = list.next_element()? {
            items.push(item);
        }
        Ok(Node::List(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<Node, A::Error> {
        let mut members = Vec::new();
        while let Some(member) = object.next_entry()? {
            members.push(member);
        }
        Ok(Node::Object(members))
    }
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(NodeVisitor)
    }
}

/// The one JSON value of a line; `None` if the line is not UTF-8 or not one JSON value. The
/// parser's own message is discarded: it can quote the line.
pub(crate) fn parse(line: &[u8]) -> Option<Node> {
    let text = std::str::from_utf8(line).ok()?;
    serde_json::from_str(text).ok()
}

/// The keys that appear more than once in this object, in order of their second appearance.
pub(crate) fn repeated_keys(members: &[(String, Node)]) -> Vec<&str> {
    let mut seen = HashSet::new();
    // A set, not a search of `repeated`: a line can hold tens of thousands of repeated keys.
    let mut named = HashSet::new();
    members
        .iter()
        .map(|(key, _)| key.as_str())
        .filter(|key| !seen.insert(*key) && named.insert(*key))
        .collect()
}

/// Whether some object in the tree repeats a key. With `skip_arguments`, what lies under
/// `params.arguments` is not looked at: a repeated argument has its own reply.
pub(crate) fn has_repeated_key(tree: &Node, skip_arguments: bool) -> bool {
    /// Where a node lies: the message, its `params`, or anywhere else.
    #[derive(Clone, Copy)]
    enum At {
        Message,
        Params,
        Elsewhere,
    }
    fn walk(node: &Node, at: At, skip_arguments: bool) -> bool {
        match node {
            Node::Object(members) => {
                !repeated_keys(members).is_empty()
                    || members.iter().any(|(key, value)| {
                        let next = match (at, key.as_str()) {
                            (At::Message, "params") => At::Params,
                            (At::Params, "arguments") if skip_arguments => return false,
                            _ => At::Elsewhere,
                        };
                        walk(value, next, skip_arguments)
                    })
            }
            Node::List(items) => items
                .iter()
                .any(|item| walk(item, At::Elsewhere, skip_arguments)),
            _ => false,
        }
    }
    walk(tree, At::Message, skip_arguments)
}

/// What one JSON value is, as a message.
pub(crate) enum Shape<'a> {
    Request {
        id: Value,
        method: &'a str,
        tree: &'a Node,
    },
    /// No reply is due.
    Notification,
    /// No reply is due.
    Response,
    /// `-32600`, with the `id` if it could be read.
    Invalid { id: Option<Value> },
}

/// The `id` to echo: a string, or a number with no fractional part that can be written back
/// without loss.
fn id_of(node: &Node) -> Option<Value> {
    match node {
        Node::Text(text) => Some(Value::from(text.as_str())),
        Node::Number {
            value,
            exact: Some(number),
        } if value.fract() == 0.0 => Some(Value::Number(number.clone())),
        _ => None,
    }
}

pub(crate) fn classify(tree: &Node) -> Shape<'_> {
    let Some(members) = tree.members() else {
        return Shape::Invalid { id: None };
    };
    let repeated = repeated_keys(members);
    let id_member = tree.get("id");
    let id = if repeated.contains(&"id") {
        None
    } else {
        id_member.and_then(id_of)
    };
    let method = tree.get("method").and_then(Node::text);
    // Only a call of a tool has arguments of its own.
    if has_repeated_key(tree, method == Some("tools/call")) {
        return Shape::Invalid { id };
    }
    if tree.get("method").is_none() && (tree.get("result").is_some() || tree.get("error").is_some())
    {
        return Shape::Response;
    }
    if tree.get("jsonrpc").and_then(Node::text) != Some("2.0") {
        return Shape::Invalid { id };
    }
    let Some(method) = method else {
        return Shape::Invalid { id };
    };
    match (id_member, id) {
        (None, _) => Shape::Notification,
        (Some(_), None) => Shape::Invalid { id: None },
        (Some(_), Some(id)) => Shape::Request { id, method, tree },
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Node, Shape, classify, has_repeated_key, parse, repeated_keys};

    fn kind(line: &str) -> (&'static str, Option<Value>) {
        let tree = parse(line.as_bytes()).expect("a JSON value");
        match classify(&tree) {
            Shape::Request { id, .. } => ("request", Some(id)),
            Shape::Notification => ("notification", None),
            Shape::Response => ("response", None),
            Shape::Invalid { id } => ("invalid", id),
        }
    }

    #[test]
    fn each_shape() {
        let request = r#"{"jsonrpc":"2.0","id":1,"method":"m"}"#;
        assert_eq!(kind(request), ("request", Some(json!(1))));
        assert_eq!(
            kind(r#"{"jsonrpc":"2.0","method":"m"}"#),
            ("notification", None)
        );
        for response in [
            r#"{"jsonrpc":"2.0","id":1,"result":{}}"#,
            r#"{"jsonrpc":"2.0","id":1,"error":{}}"#,
        ] {
            assert_eq!(kind(response), ("response", None));
        }
        for not_an_object in ["[]", "1", "\"x\"", "null", r#"[{"jsonrpc":"2.0"}]"#] {
            assert_eq!(kind(not_an_object), ("invalid", None), "{not_an_object}");
        }
        for with_id in [
            r#"{"id":1,"method":"m"}"#,
            r#"{"jsonrpc":"1.0","id":1,"method":"m"}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":5}"#,
            r#"{"jsonrpc":"2.0","id":1}"#,
        ] {
            assert_eq!(kind(with_id), ("invalid", Some(json!(1))), "{with_id}");
        }
        assert_eq!(kind(r#"{"jsonrpc":"2.0","method":5}"#), ("invalid", None));
    }

    #[test]
    fn identifiers() {
        let line = |id: &str| format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"m"}}"#);
        for (id, echoed) in [
            ("0", json!(0)),
            ("-7", json!(-7)),
            ("\"request-7\"", json!("request-7")),
            (
                "18446744073709551615",
                json!(18_446_744_073_709_551_615_u64),
            ),
            ("2.0", json!(2.0)),
        ] {
            assert_eq!(kind(&line(id)), ("request", Some(echoed)), "{id}");
        }
        for id in ["1.5", "null", "true", "[1]", "{}", "18446744073709551616"] {
            assert_eq!(kind(&line(id)), ("invalid", None), "{id}");
        }
    }

    /// The work grows with the line, not with its square: comparing every repeated key with
    /// every other took over a minute here. The bound only tells the two apart.
    #[test]
    fn many_repeated_keys_are_found_in_linear_time() {
        const KEYS: usize = 200_000;
        let members: Vec<(String, Node)> = (0..2 * KEYS)
            .map(|n| ((n % KEYS).to_string(), Node::Null))
            .collect();
        let started = std::time::Instant::now();
        assert_eq!(repeated_keys(&members).len(), KEYS);
        assert!(started.elapsed() < std::time::Duration::from_secs(15));
    }

    #[test]
    fn repeated_keys_are_seen_at_every_depth() {
        for line in [
            r#"{"jsonrpc":"2.0","id":1,"method":"m","method":"m"}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"m","params":{"a":1,"a":1}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"m","params":{"l":[{"b":{"a":1,"a":2}}]}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"arguments":{},"arguments":{}}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"m","params":{"arguments":{"a":1,"a":1}}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","arguments":{"a":1,"a":1}}"#,
        ] {
            assert_eq!(kind(line), ("invalid", Some(json!(1))), "{line}");
        }
        assert_eq!(
            kind(r#"{"jsonrpc":"2.0","id":1,"id":1,"method":"m"}"#),
            ("invalid", None)
        );
        let arguments = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"arguments":{"a":1,"b":2,"a":3,"a":4}}}"#;
        assert_eq!(kind(arguments), ("request", Some(json!(1))));
        let tree = parse(arguments.as_bytes()).expect("JSON");
        assert!(has_repeated_key(&tree, false));
        assert!(!has_repeated_key(&tree, true));
        let members = tree
            .get("params")
            .and_then(|p| p.get("arguments"))
            .and_then(Node::members)
            .expect("an object");
        assert_eq!(repeated_keys(members), ["a"]);
    }

    #[test]
    fn what_is_not_one_value_is_not_read() {
        for line in [&b""[..], b"x", b"{} {}", b"\xff", b"{\"a\":1e400}"] {
            assert!(parse(line).is_none());
        }
        let deep = "[".repeat(100_000);
        assert!(parse(deep.as_bytes()).is_none());
    }
}
