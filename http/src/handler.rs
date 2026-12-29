//! What the SDK calls for the three methods. Each takes the request **as the caller sent it**
//! and the token, both put into the request by the gate, asks the service, and turns the
//! service's reply into the SDK's result or error. Nothing the SDK parsed is used, nothing is
//! decided here and no answer is kept.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use axum::body::Bytes;
use axum::http::request::Parts;
use rmcp::ErrorData;
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, DiscoverResult, ErrorCode,
    Implementation, ListToolsResult, PaginatedRequestParams, ProtocolVersion, ServerCapabilities,
    ServerConfig,
};
use rmcp::service::{RequestContext, RoleServer};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::channel::{self, Answer};
use crate::diag::{self, Line};

/// One request on its way through the SDK.
pub(crate) struct Forward {
    /// Passed on in the frame and forgotten. Never printed.
    pub(crate) token: String,
    /// The HTTP body as the caller sent it.
    pub(crate) body: Bytes,
    /// Set once, by the handler. A request the SDK answered itself leaves it empty.
    pub(crate) outcome: OnceLock<Outcome>,
}

/// What became of a request the handler received.
#[derive(Clone, Copy)]
pub(crate) enum Outcome {
    /// The answer is the service's reply.
    Answered,
    Credential,
    Limit,
    Busy,
    Unavailable,
    /// The service answered nothing, or with something that is no reply.
    Silent,
}

/// Where the service is, and whether it could last be reached.
pub(crate) struct Service {
    path: PathBuf,
    unreachable: AtomicBool,
}

impl Service {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self {
            path,
            unreachable: AtomicBool::new(false),
        }
    }

    /// Says so once, until the service is reached again.
    fn reached(&self, reached: bool) {
        let was_unreachable = self.unreachable.swap(!reached, Ordering::Relaxed);
        if !reached && !was_unreachable {
            diag::emit(&Line::ServiceUnreachable);
        }
    }
}

#[derive(Clone)]
pub(crate) struct Handler(pub(crate) Arc<Service>);

/// The error of a request that will not be answered with what the SDK writes: the gate puts its
/// own answer in its place.
fn replaced() -> ErrorData {
    ErrorData::new(ErrorCode::INTERNAL_ERROR, "Unavailable", None)
}

/// The service's reply as the SDK's result or error.
fn reading<T: DeserializeOwned>(reply: &[u8]) -> Option<Result<T, ErrorData>> {
    let mut reply: Value = serde_json::from_slice(reply).ok()?;
    if let Some(result) = reply.get_mut("result") {
        return serde_json::from_value(result.take()).ok().map(Ok);
    }
    let error = reply.get_mut("error")?;
    let code = i32::try_from(error.get("code")?.as_i64()?).ok()?;
    let message = error.get("message")?.as_str()?.to_owned();
    let data = error.get_mut("data").map(Value::take);
    Some(Err(ErrorData::new(ErrorCode(code), message, data)))
}

impl Handler {
    async fn forward<T: DeserializeOwned>(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<T, ErrorData> {
        let Some(forward) = context
            .extensions
            .get::<Parts>()
            .and_then(|parts| parts.extensions.get::<Arc<Forward>>())
        else {
            return Err(replaced());
        };
        let exchanged = tokio::select! {
            // The caller has gone: the connection to the service is dropped with this branch,
            // and the service sees it.
            () = context.ct.cancelled() => return Err(replaced()),
            exchanged = channel::exchange(&self.0.path, &forward.token, &forward.body) => exchanged,
        };
        self.0.reached(exchanged.is_ok());
        let (outcome, result) = match exchanged {
            Ok(Answer::Reply(reply)) => match reading(&reply) {
                Some(result) => (Outcome::Answered, result),
                None => (Outcome::Silent, Err(replaced())),
            },
            Ok(Answer::Silent) => (Outcome::Silent, Err(replaced())),
            Ok(Answer::Credential) => (Outcome::Credential, Err(replaced())),
            Ok(Answer::Limit) => (Outcome::Limit, Err(replaced())),
            Ok(Answer::Busy) => (Outcome::Busy, Err(replaced())),
            Err(_) => (Outcome::Unavailable, Err(replaced())),
        };
        // One request reaches one method once.
        let _ = forward.outcome.set(outcome);
        result
    }
}

impl ServerHandler for Handler {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("sammy", env!("CARGO_PKG_VERSION")))
            .with_protocol_version(ProtocolVersion::V_2026_07_28)
    }

    fn supported_protocol_versions(&self) -> std::borrow::Cow<'static, [ProtocolVersion]> {
        std::borrow::Cow::Borrowed(&[ProtocolVersion::V_2026_07_28])
    }

    async fn discover(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<DiscoverResult, ErrorData> {
        self.forward(context).await
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        self.forward(context).await
    }

    async fn call_tool(
        &self,
        _: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        self.forward::<CallToolResult>(context)
            .await
            .map(CallToolResponse::from)
    }
}
