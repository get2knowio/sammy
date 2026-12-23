//! The exchanges of the committed transcript, what each reply must be, and the transcript's
//! text. Every request line is fixed text; nothing in one is computed from the environment.

use std::path::Path;

use serde_json::{Value, json};

use crate::schema::{expected_input_schema, expected_output_schema, validate};
use crate::wire::{PROTOCOL_VERSION, Server, call_line, canonical, request_line, request_meta};

const HEADER: &str = "# sammy MCP interoperability transcript, format 1\n";

/// An obviously synthetic value, so that a reply or a diagnostic that repeats it is easy to see.
pub const MARKER: &str = "synthetic-marker-7f3a";

/// The request of the recorded case `five-personal-receipts`.
pub const SEARCH_ARGUMENTS: &str =
    r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}"#;

/// The recorded cases whose expected IDs the transcript checks.
pub const FIVE_RESULT_CASE: &str = "five-personal-receipts";
pub const LIMIT_ONE_CASE: &str = "limit-one";

/// The expected IDs, read by the caller from the fixture cases and never written here.
pub struct Expected {
    pub five: Vec<String>,
    pub one: Vec<String>,
}

/// One capture of a whole transcript.
pub struct Capture {
    pub transcript: String,
    /// Every line read from a server's standard output, as read.
    pub replies: Vec<String>,
    /// Every line a server wrote to standard error.
    pub diagnostics: Vec<String>,
    /// The process IDs of the servers that were started.
    pub processes: Vec<u32>,
}

/// One launch: a server process and its part of the transcript.
struct Launch<'a> {
    server: Server,
    capture: &'a mut Capture,
}

impl<'a> Launch<'a> {
    fn start(
        capture: &'a mut Capture,
        program: &Path,
        heading: &str,
        arguments: &[&str],
    ) -> Result<Self, String> {
        let server = Server::start(program, arguments)?;
        capture.processes.push(server.id());
        capture.transcript += &format!("== launch {heading}\n");
        Ok(Self { server, capture })
    }

    fn send(&mut self, label: &str, line: &str) -> Result<(), String> {
        self.capture.transcript += &format!("-- {label}\n> {line}\n");
        self.server
            .send(line)
            .map_err(|error| format!("{label}: {error}"))
    }

    fn reply(&mut self, label: &str) -> Result<Value, String> {
        let (raw, value) = self
            .server
            .read()
            .map_err(|error| format!("{label}: {error}"))?;
        self.capture.replies.push(raw);
        Ok(value)
    }

    fn record(&mut self, reply: &Value) {
        self.capture.transcript += &format!("< {}\n", canonical(reply));
    }

    fn exchange(&mut self, label: &str, line: &str) -> Result<Value, String> {
        self.send(label, line)?;
        let reply = self.reply(label)?;
        self.record(&reply);
        Ok(reply)
    }

    fn stop(self, heading: &str, expected_status: i32) -> Result<(), String> {
        let stopped = self
            .server
            .stop()
            .map_err(|error| format!("launch {heading}: {error}"))?;
        if !stopped.unread.is_empty() {
            return Err(format!("launch {heading}: unexpected standard output"));
        }
        self.capture.transcript += "== stderr\n";
        for line in &stopped.stderr {
            self.capture.transcript += &format!("! {line}\n");
        }
        self.capture.transcript += &format!("== exit {}\n", stopped.status);
        self.capture.diagnostics.extend(stopped.stderr);
        if stopped.status != expected_status {
            return Err(format!("launch {heading}: unexpected exit status"));
        }
        Ok(())
    }
}

fn check(label: &str, what: &str, holds: bool) -> Result<(), String> {
    if holds {
        Ok(())
    } else {
        Err(format!("{label}: {what}"))
    }
}

fn result_reply(id: u32, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn protocol_error(id: u32, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn unsupported_version(id: u32, requested: &str) -> Value {
    let mut reply = protocol_error(id, -32022, "Unsupported protocol version");
    reply["error"]["data"] = json!({ "requested": requested, "supported": [PROTOCOL_VERSION] });
    reply
}

/// The checks every tool result must pass; returns its structured content.
fn tool_result(label: &str, id: u32, reply: &Value, is_error: bool) -> Result<Value, String> {
    check(label, "the reply has another id", reply["id"] == id)?;
    let result = &reply["result"];
    check(
        label,
        "the result is not complete",
        result["resultType"] == "complete",
    )?;
    check(label, "isError differs", result["isError"] == is_error)?;
    let structured = result["structuredContent"].clone();
    validate(&structured, &expected_output_schema())
        .map_err(|error| format!("{label}: {error}"))?;
    let content = result["content"].as_array().map_or(&[][..], Vec::as_slice);
    check(
        label,
        "the content is not one text block",
        content.len() == 1 && content[0]["type"] == "text",
    )?;
    let text = content[0]["text"].as_str().unwrap_or_default();
    check(
        label,
        "the text is not the structured content",
        serde_json::from_str::<Value>(text).is_ok_and(|value| value == structured),
    )?;
    check(
        label,
        "the result has another member",
        result.as_object().is_some_and(|members| members.len() == 4),
    )?;
    Ok(structured)
}

fn served(label: &str, id: u32, reply: &Value, expected: &[String]) -> Result<(), String> {
    let structured = tool_result(label, id, reply, false)?;
    let ids: Vec<&str> = structured["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|message| message["id"].as_str())
        .collect();
    check(label, "the message IDs differ", ids == expected)
}

fn refused(label: &str, id: u32, reply: &Value, error: Value) -> Result<(), String> {
    let structured = tool_result(label, id, reply, true)?;
    check(
        label,
        "the error differs",
        structured == json!({ "error": error }),
    )
}

fn exactly(label: &str, reply: &Value, expected: &Value) -> Result<(), String> {
    check(
        label,
        "the reply differs from the required one",
        reply == expected,
    )
}

fn meta() -> Value {
    request_meta(PROTOCOL_VERSION, Some(("sammy-mcp-probe", "0.1.0")))
}

fn search(id: u32, arguments: &str) -> String {
    call_line(id, "mail.search", arguments, &meta())
}

fn launch_a(capture: &mut Capture, program: &Path, expected: &Expected) -> Result<Value, String> {
    let heading = "A grant=personal";
    let mut launch = Launch::start(capture, program, heading, &["--grant", "personal"])?;

    let label = "A01 discover";
    let reply = launch.exchange(label, &request_line(1, "server/discover", &meta()))?;
    exactly(
        label,
        &reply,
        &result_reply(
            1,
            json!({
                "resultType": "complete",
                "supportedVersions": [PROTOCOL_VERSION],
                "capabilities": { "tools": {} },
                "ttlMs": 0,
                "cacheScope": "private",
                "_meta": { "io.modelcontextprotocol/serverInfo":
                    { "name": "sammy-mcp-mock", "version": "0.1.0" } }
            }),
        ),
    )?;

    let label = "A02 list-tools";
    let reply = launch.exchange(label, &request_line(2, "tools/list", &meta()))?;
    check(label, "the reply has another id", reply["id"] == 2)?;
    let result = &reply["result"];
    check(
        label,
        "the result is not complete",
        result["resultType"] == "complete",
    )?;
    check(
        label,
        "the caching hints differ",
        result["ttlMs"] == 0 && result["cacheScope"] == "private",
    )?;
    let tools = result["tools"].as_array().map_or(&[][..], Vec::as_slice);
    check(
        label,
        "the list is not exactly mail.search",
        tools.len() == 1 && tools[0]["name"] == "mail.search",
    )?;
    check(
        label,
        "the input schema differs",
        tools[0]["inputSchema"] == expected_input_schema(),
    )?;
    check(
        label,
        "the output schema differs",
        tools[0]["outputSchema"] == expected_output_schema(),
    )?;

    let label = "A03 valid-search";
    let valid = launch.exchange(label, &search(3, SEARCH_ARGUMENTS))?;
    served(label, 3, &valid, &expected.five)?;
    let messages = valid["result"]["structuredContent"]["messages"].clone();
    check(
        label,
        "a message does not have exactly four fields",
        messages
            .as_array()
            .into_iter()
            .flatten()
            .all(|m| m.as_object().is_some_and(|m| m.len() == 4)),
    )?;

    let label = "A04 unknown-tool";
    let unknown = launch.exchange(label, &call_line(4, "mail.send", SEARCH_ARGUMENTS, &meta()))?;
    exactly(label, &unknown, &protocol_error(4, -32602, "Unknown tool"))?;

    let label = "A05 malformed-limit";
    let reply = launch.exchange(
        label,
        &search(
            5,
            r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":"5"}"#,
        ),
    )?;
    refused(
        label,
        5,
        &reply,
        json!({ "code": "invalid_request", "field": "limit" }),
    )?;

    let label = "A06 forbidden-mailbox";
    let forbidden = launch.exchange(
        label,
        &search(
            6,
            r#"{"mailbox":"work-inbox","subject_contains":"receipt","limit":5}"#,
        ),
    )?;
    refused(label, 6, &forbidden, json!({ "code": "denied" }))?;

    let label = "A07 forbidden-unbound-alias";
    let reply = launch.exchange(
        label,
        &search(
            6,
            r#"{"mailbox":"finance-inbox","subject_contains":"receipt","limit":5}"#,
        ),
    )?;
    check(label, "the reply differs from A06", reply == forbidden)?;

    let label = "A08 missing-metadata";
    let reply = launch.exchange(label, r#"{"jsonrpc":"2.0","id":8,"method":"tools/list"}"#)?;
    exactly(label, &reply, &protocol_error(8, -32602, "Invalid params"))?;

    let label = "A09 arguments-not-an-object";
    let reply = launch.exchange(label, &search(9, &format!(r#""{MARKER}""#)))?;
    exactly(label, &reply, &protocol_error(9, -32602, "Invalid params"))?;

    let label = "A10 unknown-method";
    let reply = launch.exchange(label, &request_line(10, &format!("mail/{MARKER}"), &meta()))?;
    exactly(
        label,
        &reply,
        &protocol_error(10, -32601, "Method not found"),
    )?;

    // No reply is due. That is established by order, not by waiting: the next line the server
    // writes must answer the following request.
    launch.send("A11 not-json", &format!("{MARKER} is not json"))?;
    launch.capture.transcript += "< no reply\n";

    let label = "A12 repeated-key";
    let reply = launch.exchange(
        label,
        &search(
            12,
            r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":9,"limit":1}"#,
        ),
    )?;
    served(label, 12, &reply, &expected.one)?;

    let label = "A13 repeated-key-reversed";
    let reply = launch.exchange(
        label,
        &search(
            13,
            r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":1,"limit":9}"#,
        ),
    )?;
    refused(
        label,
        13,
        &reply,
        json!({ "code": "invalid_request", "field": "limit" }),
    )?;

    // Last in its launch: see the decision document for what the server does afterwards.
    let label = "A14 other-revision";
    let other = request_meta("1900-01-01", Some(("sammy-mcp-probe", "0.1.0")));
    let reply = launch.exchange(label, &request_line(14, "tools/list", &other))?;
    exactly(label, &reply, &unsupported_version(14, "1900-01-01"))?;

    launch.stop(heading, 0)?;
    Ok(json!({ "valid": valid, "unknown": unknown }))
}

/// Captures the eighteen exchanges of the transcript against the mock server.
pub fn capture_local_stdio(program: &Path, expected: &Expected) -> Result<Capture, String> {
    let mut capture = Capture {
        transcript: HEADER.to_owned(),
        replies: Vec::new(),
        diagnostics: Vec::new(),
        processes: Vec::new(),
    };
    let from_a = launch_a(&mut capture, program, expected)?;

    let heading = "B grant=none";
    let mut launch = Launch::start(&mut capture, program, heading, &["--grant", "none"])?;
    let label = "B01 list-tools-empty";
    let reply = launch.exchange(label, &request_line(2, "tools/list", &meta()))?;
    exactly(
        label,
        &reply,
        &result_reply(
            2,
            json!({ "resultType": "complete", "tools": [], "ttlMs": 0,
                    "cacheScope": "private" }),
        ),
    )?;
    let label = "B02 call-hidden-tool";
    let reply = launch.exchange(label, &search(4, SEARCH_ARGUMENTS))?;
    check(
        label,
        "the reply differs from A04",
        reply == from_a["unknown"],
    )?;
    launch.stop(heading, 0)?;

    let heading = "C grant=personal";
    let mut launch = Launch::start(&mut capture, program, heading, &["--grant", "personal"])?;
    let label = "C01 cold-call";
    let reply = launch.exchange(label, &search(3, SEARCH_ARGUMENTS))?;
    check(
        label,
        "the reply differs from A03",
        reply == from_a["valid"],
    )?;
    launch.stop(heading, 0)?;

    let heading = "D grant=personal";
    let mut launch = Launch::start(&mut capture, program, heading, &["--grant", "personal"])?;
    let label = "D01 older-handshake";
    let reply = launch.exchange(
        label,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"sammy-mcp-probe","version":"0.1.0"}}}"#,
    )?;
    exactly(label, &reply, &unsupported_version(1, "2025-11-25"))?;
    launch.stop(heading, 2)?;

    Ok(capture)
}

/// Captures the one exchange that shows the SDK repeating caller input.
pub fn capture_sdk_echo(program: &Path) -> Result<Capture, String> {
    let mut capture = Capture {
        transcript: HEADER.to_owned(),
        replies: Vec::new(),
        diagnostics: Vec::new(),
        processes: Vec::new(),
    };
    let heading = "E sdk_echo";
    let mut launch = Launch::start(&mut capture, program, heading, &[])?;
    let label = "E01 arguments-not-an-object";
    let reply = launch.exchange(label, &search(9, &format!(r#""{MARKER}""#)))?;
    check(label, "the reply has another id", reply["id"] == 9)?;
    check(
        label,
        "the reply is not an error that repeats the marker",
        reply.get("error").is_some() && canonical(&reply["error"]).contains(MARKER),
    )?;
    launch.stop(heading, 0)?;
    Ok(capture)
}
