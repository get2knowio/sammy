//! The MCP handler of the **mock**: discovery, one listed tool and its call. Every request is
//! answered from what it carries; nothing is kept between requests.

use std::borrow::Cow;

use rmcp::model::{
    CacheScope, CallToolRequestParams, CallToolResponse, CallToolResult, Implementation,
    ListToolsResult, PaginatedRequestParams, ProtocolVersion, ServerCapabilities, ServerConfig,
    Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{Map, Value};

use crate::grant::Grant;
use crate::mail::{self, CallOutcome, Store};
use crate::scrub::UNKNOWN_TOOL;
use crate::{diag, schema};

const SUPPORTED: &[ProtocolVersion] = &[ProtocolVersion::V_2026_07_28];

pub struct MockServer {
    pub grant: Grant,
    pub store: Store,
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

fn tool() -> Tool {
    let mut tool = Tool::new(
        schema::TOOL_NAME,
        schema::DESCRIPTION,
        object(schema::input_schema()),
    );
    tool.output_schema = Some(object(schema::output_schema()).into());
    tool
}

impl ServerHandler for MockServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "sammy-mcp-mock",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_protocol_version(ProtocolVersion::V_2026_07_28)
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Borrowed(SUPPORTED)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let tools = if self.grant.lists_search() {
            vec![tool()]
        } else {
            Vec::new()
        };
        Ok(ListToolsResult::with_all_items(tools)
            .with_ttl_ms(0)
            .with_cache_scope(CacheScope::Private))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let arguments = request.arguments.unwrap_or_default();
        let outcome = mail::evaluate(&self.store, self.grant, &request.name, &arguments);
        diag::call(&outcome);
        let served = matches!(outcome, CallOutcome::Served(_));
        match outcome.structured_content() {
            Some(content) if served => Ok(CallToolResult::structured(content).into()),
            Some(content) => Ok(CallToolResult::structured_error(content).into()),
            None => Err(ErrorData::invalid_params(UNKNOWN_TOOL, None)),
        }
    }
}
