//! Request lines (D03 §6 "Methods") and reply readers. The suite writes its own requests.

use serde_json::{Value, json};

use super::expect;

/// What a client says it is. The protocol calls it unverified.
#[derive(Clone, Copy)]
pub struct Client {
    pub name: &'static str,
    pub version: &'static str,
}

pub const CLIENT: Client = Client {
    name: "rc-client",
    version: "1",
};

/// The three members every request carries.
pub fn meta(client: Client) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": expect::REVISION,
        "io.modelcontextprotocol/clientInfo": {"name": client.name, "version": client.version},
        "io.modelcontextprotocol/clientCapabilities": {},
    })
}

/// One request line. `params` is an object; `_meta` members in it are added to the three.
pub fn request(id: u64, client: Client, method: &str, mut params: Value) -> String {
    let mut all = meta(client);
    if let Some(extra) = params.get("_meta").and_then(Value::as_object) {
        for (key, value) in extra {
            all[key.as_str()] = value.clone();
        }
    }
    params["_meta"] = all;
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

/// Whether the line is a `tools/call` that names a tool and gives an object of arguments: the
/// calls AUD §4 records.
pub fn is_recorded_call(line: &str) -> bool {
    serde_json::from_str::<Value>(line).is_ok_and(|request| {
        request["method"] == "tools/call"
            && request["params"]["name"].is_string()
            && request["params"]["arguments"].is_object()
    })
}

/// One reply line.
#[derive(Debug)]
pub struct Reply {
    pub id: u64,
    pub line: String,
    pub value: Value,
}

impl Reply {
    pub fn new(id: u64, line: String) -> Self {
        let value: Value = serde_json::from_str(&line).expect("a reply is JSON");
        assert_eq!(value["jsonrpc"], "2.0", "{line}");
        assert_eq!(value["id"], id, "{line}");
        Self { id, line, value }
    }

    /// A protocol error, or a tool result with `isError`.
    pub fn is_error(&self) -> bool {
        self.value.get("error").is_some() || self.value["result"]["isError"] == true
    }

    /// The bytes with the request identifier replaced, for "byte-identical apart from `id`".
    pub fn normalized(&self) -> String {
        let id = format!("\"id\":{}", self.id);
        assert!(self.line.contains(&id), "{}", self.line);
        self.line.replacen(&id, "\"id\":0", 1)
    }

    /// The `structuredContent` of a tool result, after the check of D03 §6 that the one text
    /// block is its JSON serialization.
    pub fn content(&self) -> &Value {
        let result = &self.value["result"];
        let structured = &result["structuredContent"];
        let blocks = result["content"]
            .as_array()
            .expect("a tool result has content");
        assert_eq!(blocks.len(), 1, "{}", self.line);
        assert_eq!(blocks[0]["type"], "text", "{}", self.line);
        let text = blocks[0]["text"].as_str().expect("a text block");
        let parsed: Value = serde_json::from_str(text).expect("the text block is JSON");
        assert_eq!(&parsed, structured, "{}", self.line);
        structured
    }

    /// A tool error with exactly this `structuredContent`.
    #[track_caller]
    pub fn refused_with(&self, expected: Value) {
        assert_eq!(self.value["result"]["isError"], true, "{}", self.line);
        assert_eq!(self.content(), &expected, "{}", self.line);
    }

    /// A protocol error with exactly this object.
    #[track_caller]
    pub fn protocol_error(&self, expected: Value) {
        assert_eq!(self.value["error"], expected, "{}", self.line);
        assert!(self.value.get("result").is_none(), "{}", self.line);
    }

    /// A served result.
    #[track_caller]
    pub fn served(&self) -> &Value {
        assert_eq!(self.value["result"]["isError"], false, "{}", self.line);
        self.content()
    }

    /// The identifiers of a served search, in order.
    #[track_caller]
    pub fn ids(&self) -> Vec<String> {
        self.served()["messages"]
            .as_array()
            .expect("messages")
            .iter()
            .map(|m| m["id"].as_str().expect("an identifier").to_owned())
            .collect()
    }

    /// The names of the listed tools.
    #[track_caller]
    pub fn tool_names(&self) -> Vec<String> {
        self.value["result"]["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .map(|t| t["name"].as_str().expect("a name").to_owned())
            .collect()
    }
}

pub fn search(mailbox: &str, subject_contains: &str, limit: u64) -> Value {
    json!({"name": "mail.search", "arguments": {
        "mailbox": mailbox, "subject_contains": subject_contains, "limit": limit}})
}

pub fn read(mailbox: &str, id: &str) -> Value {
    json!({"name": "mail.read", "arguments": {"mailbox": mailbox, "id": id}})
}

pub fn call(name: &str, arguments: Value) -> Value {
    json!({"name": name, "arguments": arguments})
}
