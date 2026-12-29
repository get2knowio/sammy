//! HS01: the SDK's own client, over its own HTTP library, lists, searches and is refused.

#![cfg(unix)]

mod harness;

use harness::{PATIENCE, World, request, search_arguments};
use rmcp::model::{CallToolRequestParams, ProtocolVersion};
use rmcp::service::{ClientLifecycleMode, ClientServiceExt};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

fn member<'a>(value: &'a Value, name: &str) -> &'a Value {
    value.get(name).unwrap_or(&Value::Null)
}

#[test]
fn hs01_the_sdks_client_lists_and_searches() {
    let world = World::start();
    let stdio_tools = world.service.local(&request("1", "tools/list", &json!({})));
    let uri = format!("http://{}/mcp", world.http.address);
    let token = world.token.clone();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        tokio::time::timeout(PATIENCE, async {
            let transport = StreamableHttpClientTransport::from_config(
                StreamableHttpClientTransportConfig::with_uri(uri).auth_header(token),
            );
            let client = ()
                .serve_with_lifecycle(
                    transport,
                    ClientLifecycleMode::Discover {
                        preferred_versions: vec![ProtocolVersion::V_2026_07_28],
                    },
                )
                .await
                .expect("discovered");
            let tools =
                serde_json::to_value(client.list_all_tools().await.expect("listed")).expect("JSON");
            let names: Vec<&Value> = tools
                .as_array()
                .expect("tools")
                .iter()
                .map(|tool| member(tool, "name"))
                .collect();
            let expected: Vec<&Value> = stdio_tools["result"]["tools"]
                .as_array()
                .expect("tools")
                .iter()
                .map(|tool| member(tool, "name"))
                .collect();
            assert_eq!(names, expected);

            let arguments = search_arguments().as_object().cloned().expect("an object");
            let found = client
                .call_tool(CallToolRequestParams::new("mail.search").with_arguments(arguments))
                .await
                .expect("searched");
            assert_eq!(found.is_error, Some(false));
            assert!(found.structured_content.is_some());

            let refused = client
                .call_tool(
                    CallToolRequestParams::new("mail.send").with_arguments(Default::default()),
                )
                .await
                .expect_err("not granted");
            assert!(refused.to_string().contains("Unknown tool"), "{refused}");
            client.cancel().await.expect("closed");
        })
        .await
        .expect("in time");
    });
    // The client sent nothing this program refused.
    let counted = world.http.stop().counts;
    assert!(counted.values().all(|count| *count == 0), "{counted:?}");
}
