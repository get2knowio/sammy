//! The caller's hop: MCP over Streamable HTTP at 2026-07-28, served by the SDK on a loopback
//! address (contracts/programs.md §2). The bearer credential of a request selects its pairing
//! before the SDK sees it; nothing else in a request selects anything.

use std::borrow::Cow;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header, request::Parts};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ErrorCode, Implementation,
    ListToolsResult, PaginatedRequestParams, ProtocolVersion, ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{ErrorData, RoleServer, ServerHandler};
use sammy_remote_link::frame::{MAX_TOOL_CHARS, Why, is_hex};
use serde_json::{Value, json};

use crate::diag::{self, Line, Outcome};
use crate::links::{Answer, Forward, Gateway};
use crate::registry::PairingId;

const SUPPORTED: &[ProtocolVersion] = &[ProtocolVersion::V_2026_07_28];

/// The gateway's own errors: a fixed code and message, and no caller text. A device's decision
/// never takes this form.
const UNAVAILABLE: (i32, &str) = (-32001, "Device unavailable");
const DEADLINE: (i32, &str) = (-32002, "Deadline exceeded");
const REFUSED: (i32, &str) = (-32003, "Device refused");

fn gateway_error(error: (i32, &'static str), data: Option<Value>) -> ErrorData {
    ErrorData::new(ErrorCode(error.0), error.1, data)
}

fn refused(why: Why) -> ErrorData {
    gateway_error(REFUSED, Some(json!({ "why": why.name() })))
}

/// The router: `/mcp`, behind the credential check.
pub fn router(gateway: Arc<Gateway>) -> Router {
    let handler = Handler {
        gateway: Arc::clone(&gateway),
    };
    let mut config = StreamableHttpServerConfig::default();
    config.sse_keep_alive = None;
    config.legacy_session_mode = false;
    config.json_response = true;
    let service = StreamableHttpService::new(
        move || Ok(handler.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    Router::new()
        .route_service("/mcp", service)
        .layer(middleware::from_fn_with_state(gateway, credential))
}

/// Answers `401` unless the one `Authorization` header holds an active pairing's credential,
/// and attaches that pairing to the request.
async fn credential(
    State(gateway): State<Arc<Gateway>>,
    mut request: Request,
    next: Next,
) -> Response {
    let mut values = request.headers().get_all(header::AUTHORIZATION).iter();
    let pairing = match (values.next(), values.next()) {
        (Some(value), None) => value
            .to_str()
            .ok()
            .and_then(|value| value.strip_prefix("Bearer "))
            .filter(|credential| is_hex(credential, 64))
            .and_then(|credential| gateway.pairing_of(credential)),
        _ => None,
    };
    let response = match pairing {
        Some(pairing) => {
            request.extensions_mut().insert(pairing);
            next.run(request).await
        }
        None => {
            diag::emit(Line::Request(Outcome::Unauthenticated));
            (
                StatusCode::UNAUTHORIZED,
                [(header::WWW_AUTHENTICATE, "Bearer")],
            )
                .into_response()
        }
    };
    gateway.requests.fetch_add(1, Ordering::SeqCst);
    response
}

/// Answers discovery about the gateway itself; forwards listing and calling.
#[derive(Clone)]
struct Handler {
    gateway: Arc<Gateway>,
}

fn pairing_of(context: &RequestContext<RoleServer>) -> Result<PairingId, ErrorData> {
    context
        .extensions
        .get::<Parts>()
        .and_then(|parts| parts.extensions.get::<PairingId>())
        .copied()
        .ok_or_else(|| gateway_error(UNAVAILABLE, None))
}

/// Gives the request's outcome its one diagnostic line.
fn note(outcome: Outcome) {
    diag::emit(Line::Request(outcome));
}

impl Handler {
    /// Forwards once, and gives the device's `result` member or its `error` as it came.
    async fn forward(
        &self,
        context: &RequestContext<RoleServer>,
        pairing: PairingId,
        request: Forward,
    ) -> Result<Value, ErrorData> {
        let Some(mut sent) = self.gateway.send(pairing, request) else {
            note(Outcome::Unavailable);
            return Err(gateway_error(UNAVAILABLE, None));
        };
        // Leaving this function without an answer drops `sent`, which cancels on the link.
        let answer = tokio::select! {
            answer = &mut sent.answer => answer,
            () = tokio::time::sleep(self.gateway.deadline) => {
                note(Outcome::Deadline);
                return Err(gateway_error(DEADLINE, None));
            }
            () = context.ct.cancelled() => {
                note(Outcome::Cancelled);
                return Err(gateway_error(UNAVAILABLE, None));
            }
        };
        match answer {
            Err(_) => {
                note(Outcome::Unavailable);
                Err(gateway_error(UNAVAILABLE, None))
            }
            Ok(Answer::Refused(why)) => {
                note(Outcome::Refused);
                Err(refused(why))
            }
            Ok(Answer::Result(mut reply)) => {
                note(Outcome::Forwarded);
                if let Some(result) = reply.get_mut("result") {
                    return Ok(result.take());
                }
                // The service's protocol error, code and message unchanged.
                let error = reply.get("error");
                let code = error
                    .and_then(|e| e.get("code"))
                    .and_then(Value::as_i64)
                    .and_then(|code| i32::try_from(code).ok());
                let message = error.and_then(|e| e.get("message")).and_then(Value::as_str);
                match (code, message) {
                    (Some(code), Some(message)) => Err(ErrorData::new(
                        ErrorCode(code),
                        Cow::Owned(message.to_owned()),
                        error.and_then(|e| e.get("data")).cloned(),
                    )),
                    _ => Err(refused(Why::ServiceFailure)),
                }
            }
        }
    }
}

impl ServerHandler for Handler {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "sammy-remote-gateway",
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
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let pairing = pairing_of(&context)?;
        let value = self.forward(&context, pairing, Forward::List).await?;
        // A reply that the SDK's types cannot hold is not passed on in part.
        let mut result: ListToolsResult =
            serde_json::from_value(value).map_err(|_| refused(Why::ServiceFailure))?;
        // Narrowing removes entries and changes nothing else of any.
        result
            .tools
            .retain(|tool| self.gateway.allows(pairing, &tool.name));
        Ok(result)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let pairing = pairing_of(&context)?;
        // The link carries no name of another length, and the product has no such tool.
        let carried = (1..=MAX_TOOL_CHARS).contains(&request.name.chars().count());
        if !carried || !self.gateway.allows(pairing, &request.name) {
            // As the product answers an unknown tool, so that listing and calling agree.
            note(if carried {
                Outcome::Narrowed
            } else {
                Outcome::Refused
            });
            return Err(ErrorData::new(
                ErrorCode::INVALID_PARAMS,
                "Unknown tool",
                None,
            ));
        }
        // The product refuses a call without an arguments object; the link carries no such
        // call, so it is answered here in the product's words.
        let Some(arguments) = request.arguments else {
            note(Outcome::Refused);
            return Err(ErrorData::new(
                ErrorCode::INVALID_PARAMS,
                "Invalid params",
                None,
            ));
        };
        let forward = Forward::Call {
            tool: request.name.into_owned(),
            arguments: Value::Object(arguments),
        };
        let value = self.forward(&context, pairing, forward).await?;
        let result: CallToolResult =
            serde_json::from_value(value).map_err(|_| refused(Why::ServiceFailure))?;
        Ok(result.into())
    }
}
