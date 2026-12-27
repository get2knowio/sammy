//! RQ: a remote call answers as a local one does (contracts/scenario-matrix.md §3).

#![cfg(unix)]

use rmcp::model::{CallToolRequestParams, ProtocolVersion};
use rmcp::service::{ClientLifecycleMode, ClientServiceExt};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use sammy_remote_e2e::peers::Remote;
use sammy_remote_e2e::{
    Owner, PATIENCE, ServiceSetup, World, parse, read_arguments, request_line, root_fixture,
    search_arguments,
};
use serde_json::{Value, json};

fn member(reply: &Value) -> Value {
    match reply.get("result") {
        Some(result) => json!({ "result": result }),
        None => json!({ "error": reply["error"] }),
    }
}

fn local_line(tool: &str, arguments: &Value) -> String {
    request_line(
        "tools/call",
        &json!({ "name": tool, "arguments": arguments }),
    )
}

fn local(world: &World, tool: &str, arguments: &Value) -> Value {
    member(&world.sammy.local(&local_line(tool, arguments)))
}

fn cases(name: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(root_fixture(name)).expect("a fixture");
    parse(&text)["cases"].as_array().expect("cases").clone()
}

fn both(world: &World, remote: &Remote, tool: &str, arguments: &Value) -> Value {
    let far = member(&remote.call(&world.paired.credential, tool, arguments));
    assert_eq!(far, local(world, tool, arguments), "{tool} {arguments}");
    far
}

#[test]
fn rq01_the_tools_listed_are_the_services() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let far = remote.list(&world.paired.credential);
    let near = world.sammy.local(&request_line("tools/list", &json!({})));
    let tools = far["result"]["tools"].as_array().expect("tools");
    assert_eq!(tools.len(), 2);
    assert_eq!(far["result"]["tools"], near["result"]["tools"]);
    for tool in tools {
        for member in ["name", "description", "inputSchema", "outputSchema"] {
            assert!(!tool[member].is_null(), "{member}");
        }
    }
}

#[test]
fn rq02_every_search_case() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let cases = cases("mail/cases.json");
    assert!(cases.len() >= 20);
    for case in &cases {
        let reply = both(&world, &remote, "mail.search", &case["request"]);
        assert!(!reply.is_null(), "{}", case["label"]);
    }
}

#[test]
fn rq03_every_refusal() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let inbox = "personal-inbox";
    let long = "x".repeat(65);
    for (tool, arguments) in [
        ("no.such.tool", json!({})),
        // Longer than the link carries.
        (long.as_str(), json!({})),
        ("mail.send", json!({ "to": "x" })),
        ("mail.delete", json!({ "mailbox": inbox })),
        ("mail.search", json!({ "mailbox": inbox, "recipient": "x" })),
        ("mail.search", json!({ "mailbox": inbox, "limit": 6 })),
        ("mail.search", json!({ "mailbox": inbox, "limit": 50 })),
        ("mail.search", json!({ "mailbox": "work-inbox" })),
        ("mail.search", json!({ "mailbox": "undeclared" })),
    ] {
        let reply = both(&world, &remote, tool, &arguments);
        let refused = reply["error"].is_object() || reply["result"]["isError"] == true;
        assert!(refused, "{tool} {arguments}: {reply}");
    }
}

/// A read through `start`, the owner approving it if the case is one that asks.
fn answered<T>(
    owner: &mut Owner,
    asks: bool,
    mut waiting: T,
    finish: impl FnOnce(&mut T) -> Value,
) -> Value {
    if asks {
        let (id, _) = owner.pending();
        owner.approve(&id);
    }
    member(&finish(&mut waiting))
}

#[test]
fn rq04_every_read_case_approved() {
    let cases = cases("mail/read-cases.json");
    let count = |remotely: bool| {
        let world = World::start(&ServiceSetup::default(), None);
        let remote = Remote::new(&world.gateway.http);
        let mut owner = Owner::greet(&world.sammy);
        let replies: Vec<Value> = cases
            .iter()
            .map(|case| {
                let arguments = &case["request"];
                // The owner is asked about a message that the example policy binds and holds.
                let asks =
                    case["expect"]["error"].is_null() && arguments["mailbox"] == "personal-inbox";
                if remotely {
                    let call = remote.start_call(&world.paired.credential, "mail.read", arguments);
                    let mut call = Some(call);
                    answered(&mut owner, asks, &mut call, |call| {
                        remote.finish(call.take().expect("one answer"))
                    })
                } else {
                    let mut bridge = world.sammy.bridge();
                    bridge.send(&local_line("mail.read", arguments));
                    answered(&mut owner, asks, bridge, |bridge| {
                        parse(&bridge.stdout.line())
                    })
                }
            })
            .collect();
        (replies, world.sammy.stop())
    };
    let (near, near_calls) = count(false);
    let (far, far_calls) = count(true);
    for ((near, far), case) in near.iter().zip(&far).zip(&cases) {
        assert_eq!(near, far, "{}", case["label"]);
    }
    assert!(near_calls >= 4);
    assert_eq!(far_calls, near_calls);
}

#[test]
fn rq05_and_rq06_no_owner_and_an_owner_who_denies() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let denied = json!({ "code": "denied" });
    let reply = both(&world, &remote, "mail.read", &read_arguments());
    assert_eq!(reply["result"]["structuredContent"]["error"], denied);

    let mut owner = Owner::greet(&world.sammy);
    let call = remote.start_call(&world.paired.credential, "mail.read", &read_arguments());
    let (id, _) = owner.pending();
    owner.deny(&id);
    let far = member(&remote.finish(call));
    let mut bridge = world.sammy.bridge();
    bridge.send(&local_line("mail.read", &read_arguments()));
    let (id, _) = owner.pending();
    owner.deny(&id);
    assert_eq!(member(&parse(&bridge.stdout.line())), far);
    assert_eq!(far["result"]["structuredContent"]["error"], denied);
    drop(bridge);
    assert_eq!(world.sammy.stop(), 0);
}

#[test]
fn rq07_the_audit_records_are_those_of_a_local_call() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let mut owner = Owner::greet(&world.sammy);
    let calls = [
        ("mail.search", search_arguments()),
        ("mail.search", json!({ "mailbox": "work-inbox" })),
        ("mail.send", json!({})),
        ("mail.read", read_arguments()),
    ];
    let kept = |from: usize| -> Vec<Value> {
        world.sammy.records()[from..]
            .iter()
            .filter(|r| r["event"] == "call" || r["event"] == "approval_requested")
            .map(|r| {
                json!([
                    r["event"],
                    r["tool"],
                    r["decision"],
                    r["reason"],
                    r["outcome"]
                ])
            })
            .collect()
    };
    let mut slices = Vec::new();
    for remotely in [false, true] {
        let from = world.sammy.records().len();
        for (tool, arguments) in &calls {
            let asks = *tool == "mail.read";
            if remotely {
                let call = remote.start_call(&world.paired.credential, tool, arguments);
                if asks {
                    let (id, _) = owner.pending();
                    owner.approve(&id);
                }
                remote.finish(call);
            } else {
                let mut bridge = world.sammy.bridge();
                bridge.send(&local_line(tool, arguments));
                if asks {
                    let (id, _) = owner.pending();
                    owner.approve(&id);
                }
                bridge.stdout.line();
            }
        }
        slices.push(kept(from));
    }
    assert!(slices[0].len() >= 5, "{slices:?}");
    assert_eq!(slices[0], slices[1]);
    let all = std::fs::read_to_string(&world.sammy.audit).expect("the audit file");
    for text in ["receipt", "personal-inbox", "work-inbox", "p-receipt-06"] {
        // The policy's rule identifiers name the inbox; no record holds the alias itself.
        let found = all
            .match_indices(text)
            .any(|(at, _)| !all[..at].ends_with("search-") && !all[..at].ends_with("read-"));
        assert!(!found, "{text}");
    }
}

#[test]
fn rq08_the_owner_sees_the_connector_and_nothing_of_the_caller() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let mut owner = Owner::greet(&world.sammy);
    let call = remote.start_call(&world.paired.credential, "mail.read", &read_arguments());
    let (id, shown) = owner.pending();
    assert_eq!(shown["verified"], "local endpoint, shared local profile");
    assert_eq!(shown["claimed_name"], "sammy-remote-device");
    assert_eq!(shown["device"], "demo-device");
    let text = shown.to_string();
    for absent in ["sammy-test", "gateway", &world.paired.credential, "Bearer"] {
        assert!(!text.contains(absent), "{absent}: {text}");
    }
    owner.deny(&id);
    remote.finish(call);
}

/// The same through the SDK's own Streamable HTTP client at 2026-07-28, as a remote MCP client
/// would speak.
#[test]
fn rq01_and_rq02_through_the_sdks_client() {
    let world = World::start(&ServiceSetup::default(), None);
    let config =
        StreamableHttpClientTransportConfig::with_uri(format!("http://{}/mcp", world.gateway.http))
            .auth_header(world.paired.credential.clone());
    let runtime = sammy_remote_e2e::peers::runtime();
    let exchange = async {
        let client = ()
            .serve_with_lifecycle(
                StreamableHttpClientTransport::from_config(config),
                ClientLifecycleMode::Discover {
                    preferred_versions: vec![ProtocolVersion::V_2026_07_28],
                },
            )
            .await
            .expect("discovery");
        let tools = client.list_all_tools().await.expect("a list");
        let arguments = search_arguments().as_object().cloned().expect("an object");
        let result = client
            .call_tool(CallToolRequestParams::new("mail.search").with_arguments(arguments))
            .await
            .expect("a result");
        client.cancel().await.expect("closed");
        (tools, result)
    };
    let (tools, result) = runtime
        .block_on(async { tokio::time::timeout(PATIENCE, exchange).await })
        .expect("answers in time");
    let near = local(&world, "mail.search", &search_arguments());
    assert_eq!(
        serde_json::to_value(&result.structured_content).expect("JSON"),
        near["result"]["structuredContent"]
    );
    let near = world.sammy.local(&request_line("tools/list", &json!({})));
    let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
    let near: Vec<&str> = near["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(names, near);
}

/// The link carries no call without arguments, so the gateway answers this one itself, in the
/// words the service uses.
#[test]
fn rq03_a_call_without_arguments() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let line = request_line("tools/call", &json!({ "name": "mail.search" }));
    let near = member(&world.sammy.local(&line));
    let bearer = format!("Bearer {}", world.paired.credential);
    let headers = [
        ("authorization", bearer.as_str()),
        ("mcp-protocol-version", "2026-07-28"),
        ("mcp-method", "tools/call"),
        ("mcp-name", "mail.search"),
    ];
    let far = member(&remote.post(&headers, line).json());
    assert_eq!(far, near);
    assert_eq!(far["error"]["code"], -32602, "{far}");
}

/// A difference from local use, pinned as observed (#27). The service refuses an argument given
/// twice. The gateway's JSON parser keeps the last one before the device sees the call, so the
/// same request is decided remotely as if it had been given once.
#[test]
fn rq03_a_repeated_argument_key_is_not_seen_by_the_device() {
    let world = World::start(&ServiceSetup::default(), None);
    let remote = Remote::new(&world.gateway.http);
    let once = json!({ "name": "mail.search", "arguments": { "mailbox": "work-inbox" } });
    let line = request_line("tools/call", &once).replace(
        r#""mailbox":"work-inbox""#,
        r#""mailbox":"work-inbox","mailbox":"personal-inbox","subject_contains":"receipt","limit":1"#,
    );
    let near = member(&world.sammy.local(&line));
    assert_eq!(
        near["result"]["structuredContent"]["error"]["code"], "invalid_request",
        "{near}"
    );
    let bearer = format!("Bearer {}", world.paired.credential);
    let headers = [
        ("authorization", bearer.as_str()),
        ("mcp-protocol-version", "2026-07-28"),
        ("mcp-method", "tools/call"),
        ("mcp-name", "mail.search"),
    ];
    let far = member(&remote.post(&headers, line).json());
    assert_eq!(far["result"]["isError"], false, "{far}");
}
