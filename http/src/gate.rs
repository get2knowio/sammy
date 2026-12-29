//! Sammy's own layer in front of the SDK (contracts/http-surface.md §2). It does every refusal
//! of the HTTP level, in the contract's order, and runs Sammy's strict reading on the bytes as
//! sent. Only a request that passes all of it reaches the SDK, and **what the SDK is given is
//! not the caller's request**: it is a fresh one naming the method and the id, which is all the
//! SDK needs to route it, so it has nothing of the caller's to reinterpret or repeat. The
//! caller's bytes travel beside it to the handler and from there to the service, which reads
//! them again and decides.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderName, Method, Request, Response, StatusCode, header};
use http_body_util::BodyExt;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use sammy::mcp::{Finding, MAX_LINE_BYTES, PROTOCOL_VERSION, preflight};
use serde_json::{Value, json};

use crate::answer::{self, Counts, Kind};
use crate::handler::{Forward, Handler, Outcome, Service};
use crate::listen::Progress;

/// The time for the body to arrive.
const BODY_TIME: Duration = Duration::from_secs(5);
/// How much of a body beyond the bound is read and thrown away, so that the refusal reaches a
/// caller that is still sending.
const MAX_DISCARDED_BYTES: usize = 4 * MAX_LINE_BYTES;
/// The most of the SDK's answer that is read back.
const MAX_REPLY_BYTES: usize = 16 << 20;

const VERSION_HEADER: &str = "mcp-protocol-version";
const METHOD_HEADER: &str = "mcp-method";
const NAME_HEADER: &str = "mcp-name";
const SESSION_HEADER: &str = "mcp-session-id";
/// The bound the SDK holds its request to. That request is the gate's own, and can be a little
/// longer than the caller's, whose length the gate has bounded.
const ROUTED_BYTES: usize = MAX_LINE_BYTES + 1024;
/// What the SDK is told a call names. The caller's name is in the caller's bytes.
const ROUTED_TOOL: &str = "forward";

/// Why a body was not taken.
enum BodyRefused {
    Slow,
    Size,
}

pub(crate) struct Gate {
    hosts: Vec<String>,
    counts: Counts,
    sdk: StreamableHttpService<Handler, LocalSessionManager>,
}

/// The one value of a header, as text; `None` if it is absent, repeated or not visible ASCII.
fn single<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?;
    values.next().is_none().then(|| value.to_str().ok())?
}

/// The token of `Authorization: Bearer sammy1-<64 lowercase hex digits>`.
fn token(headers: &HeaderMap) -> Option<&str> {
    let token = single(headers, header::AUTHORIZATION.as_str())?.strip_prefix("Bearer ")?;
    let digits = token.strip_prefix("sammy1-")?;
    (digits.len() == 64
        && digits
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))
    .then_some(token)
}

/// The media type of a header value's item, without its parameters.
fn essence(item: &str) -> &str {
    item.split_once(';')
        .map_or(item, |(essence, _)| essence)
        .trim()
}

/// `Content-Type: application/json`, and one `Accept` naming both types an answer may have.
fn media(headers: &HeaderMap) -> Option<StatusCode> {
    let content = single(headers, header::CONTENT_TYPE.as_str());
    if !content.is_some_and(|content| essence(content).eq_ignore_ascii_case("application/json")) {
        return Some(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    let accepted = single(headers, header::ACCEPT.as_str()).unwrap_or_default();
    let names = |wanted: &str| {
        accepted
            .split(',')
            .any(|item| essence(item).eq_ignore_ascii_case(wanted))
    };
    (!(names("application/json") && names("text/event-stream")))
        .then_some(StatusCode::NOT_ACCEPTABLE)
}

/// No session, and none of the standard headers twice.
fn headers_are_single(headers: &HeaderMap) -> bool {
    !headers.contains_key(SESSION_HEADER)
        && [VERSION_HEADER, METHOD_HEADER, NAME_HEADER]
            .iter()
            .all(|name| headers.get_all(*name).iter().count() <= 1)
}

/// Whether the standard headers say what the body says.
fn headers_match(headers: &HeaderMap, method: &str, tool: Option<&str>) -> bool {
    single(headers, VERSION_HEADER) == Some(PROTOCOL_VERSION)
        && single(headers, METHOD_HEADER) == Some(method)
        && tool.is_none_or(|tool| single(headers, NAME_HEADER) == Some(tool))
}

/// A string, or a whole number written plainly that a signed 64-bit integer holds with its
/// negation (D3).
fn carried(id: &Value) -> bool {
    match id {
        Value::String(_) => true,
        Value::Number(number) => number.as_i64().is_some_and(|n| n != i64::MIN),
        _ => false,
    }
}

/// The id the strict reading found, if it found one.
fn id_of(body: &[u8]) -> Option<Value> {
    match preflight(body) {
        Finding::Request { id, .. } => Some(id),
        Finding::Refused { line, .. } => serde_json::from_str::<Value>(&line)
            .ok()?
            .get_mut("id")
            .map(Value::take),
        Finding::Unreadable | Finding::NoAnswer => None,
    }
    .filter(carried)
}

/// The whole body within its bounds.
async fn take(mut body: hyper::body::Incoming) -> Result<Bytes, BodyRefused> {
    let read = async {
        let mut taken = Vec::new();
        let mut length = 0_usize;
        while let Some(frame) = body.frame().await {
            // A body that breaks off has a caller that will not read the answer.
            let Ok(frame) = frame else {
                return Err(BodyRefused::Slow);
            };
            let Ok(data) = frame.into_data() else {
                continue;
            };
            length = length.saturating_add(data.len());
            if length <= MAX_LINE_BYTES {
                taken.extend_from_slice(&data);
            } else if length > MAX_DISCARDED_BYTES {
                break;
            }
        }
        if length > MAX_LINE_BYTES {
            return Err(BodyRefused::Size);
        }
        Ok(Bytes::from(taken))
    };
    tokio::time::timeout(BODY_TIME, read)
        .await
        .unwrap_or(Err(BodyRefused::Slow))
}

/// The request the SDK is given.
fn routed(
    host: &str,
    id: &Value,
    method: &'static str,
    call: bool,
    forward: Arc<Forward>,
) -> Option<Request<Body>> {
    let mut params = json!({ "_meta": {
        "io.modelcontextprotocol/protocolVersion": PROTOCOL_VERSION,
        "io.modelcontextprotocol/clientCapabilities": {},
    } });
    if call {
        params["name"] = ROUTED_TOOL.into();
        params["arguments"] = json!({});
    }
    let body = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let mut request = Request::post("/mcp")
        .header(header::HOST, host)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header(HeaderName::from_static(VERSION_HEADER), PROTOCOL_VERSION)
        .header(HeaderName::from_static(METHOD_HEADER), method);
    if call {
        request = request.header(HeaderName::from_static(NAME_HEADER), ROUTED_TOOL);
    }
    let mut request = request.body(Body::from(body.to_string())).ok()?;
    request.extensions_mut().insert(forward);
    Some(request)
}

impl Gate {
    pub(crate) fn new(address: SocketAddr, service: PathBuf, hosts: Vec<String>) -> Self {
        let mut allowed = vec![address.to_string(), format!("localhost:{}", address.port())];
        allowed.extend(hosts);
        // The SDK's own settings are a second line only; each property is the gate's.
        let config = StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            .with_sse_keep_alive(None)
            .with_allowed_hosts(allowed.clone())
            .enforce_origin_validation()
            .with_stateless_protocol_metadata_required(true)
            .with_max_request_body_bytes(ROUTED_BYTES);
        let service = Arc::new(Service::new(service));
        let sdk = StreamableHttpService::new(
            move || Ok(Handler(Arc::clone(&service))),
            Arc::new(LocalSessionManager::default()),
            config,
        );
        Self {
            hosts: allowed,
            counts: Counts::default(),
            sdk,
        }
    }

    pub(crate) fn counts(&self) -> String {
        self.counts.line()
    }

    fn refuse(&self, kind: Kind, response: Response<Body>) -> Response<Body> {
        self.counts.add(kind);
        response
    }

    /// G1 to G7, which the body has no part in: `None` if all pass.
    fn head(&self, parts: &axum::http::request::Parts) -> Option<(Kind, Response<Body>)> {
        let headers = &parts.headers;
        if parts.method != Method::POST {
            return Some((Kind::Verb, answer::not_post()));
        }
        if parts.uri.path() != "/mcp" || parts.uri.query().is_some() {
            return Some((Kind::Path, answer::empty(StatusCode::NOT_FOUND)));
        }
        // Any origin, whatever it says: a browser's permission probe too.
        if headers.contains_key(header::ORIGIN) {
            return Some((Kind::Origin, answer::empty(StatusCode::FORBIDDEN)));
        }
        let ours = |host: &str| {
            self.hosts
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(host))
        };
        // A target in absolute form names a host too, and it is the one that counts.
        let target = parts.uri.authority();
        if !single(headers, header::HOST.as_str()).is_some_and(ours)
            || !target.is_none_or(|target| ours(target.as_str()))
        {
            return Some((Kind::Host, answer::empty(StatusCode::FORBIDDEN)));
        }
        if token(headers).is_none() {
            return Some((Kind::Credential, answer::unauthorized()));
        }
        if let Some(status) = media(headers) {
            return Some((Kind::Media, answer::empty(status)));
        }
        None
    }

    /// One request to one answer.
    pub(crate) async fn handle(
        &self,
        request: Request<hyper::body::Incoming>,
        progress: &Progress,
    ) -> Response<Body> {
        let (parts, incoming) = request.into_parts();
        let head = self.head(&parts);
        // The body is read before anything is answered: an answer sent while the caller is
        // still sending can be lost when the connection closes.
        let body = take(incoming).await;
        if let Some((kind, response)) = head {
            return self.refuse(kind, response);
        }
        // G7.
        if !headers_are_single(&parts.headers) {
            let id = body.as_deref().ok().and_then(id_of);
            let response = answer::invalid_request(StatusCode::BAD_REQUEST, id.as_ref());
            return self.refuse(Kind::Header, response);
        }
        // G8.
        let body = match body {
            Ok(body) => body,
            Err(BodyRefused::Slow) => {
                return self.refuse(Kind::Slow, answer::empty(StatusCode::REQUEST_TIMEOUT));
            }
            Err(BodyRefused::Size) => {
                let response = answer::invalid_request(StatusCode::PAYLOAD_TOO_LARGE, None);
                return self.refuse(Kind::Size, response);
            }
        };
        // G9.
        let (id, method, tool) = match preflight(&body) {
            Finding::Request { id, method, tool } => (id, method, tool),
            Finding::Refused { code, line } => {
                let status = if code == -32601 {
                    StatusCode::NOT_FOUND
                } else {
                    StatusCode::BAD_REQUEST
                };
                return self.refuse(Kind::Strict, answer::line(status, line));
            }
            Finding::Unreadable => return self.refuse(Kind::Strict, answer::parse_error()),
            Finding::NoAnswer => {
                return self.refuse(Kind::Strict, answer::empty(StatusCode::ACCEPTED));
            }
        };
        // G10.
        if !headers_match(&parts.headers, method, tool.as_deref()) {
            let response = answer::invalid_request(StatusCode::BAD_REQUEST, Some(&id));
            return self.refuse(Kind::Mismatch, response);
        }
        // G11.
        if !carried(&id) {
            let response = answer::invalid_request(StatusCode::BAD_REQUEST, None);
            return self.refuse(Kind::Id, response);
        }
        progress.passed.notify_one();
        self.pass(&parts.headers, id, method, tool.is_some(), body)
            .await
    }

    /// Through the SDK to the service, and the safety net behind it (§4).
    async fn pass(
        &self,
        headers: &HeaderMap,
        id: Value,
        method: &'static str,
        call: bool,
        body: Bytes,
    ) -> Response<Body> {
        let net = || answer::invalid_request(StatusCode::BAD_REQUEST, Some(&id));
        let (Some(token), Some(host)) = (token(headers), single(headers, header::HOST.as_str()))
        else {
            return self.refuse(Kind::Net, net());
        };
        let forward = Arc::new(Forward {
            token: token.to_owned(),
            body,
            outcome: OnceLock::new(),
        });
        let Some(request) = routed(host, &id, method, call, Arc::clone(&forward)) else {
            return self.refuse(Kind::Net, net());
        };
        let response = self.sdk.handle(request).await;
        match forward.outcome.get() {
            Some(Outcome::Answered) if response.status() == StatusCode::OK => {
                let (parts, body) = response.into_parts();
                match axum::body::to_bytes(Body::new(body), MAX_REPLY_BYTES).await {
                    Ok(body) => Response::from_parts(parts, Body::from(body)),
                    Err(_) => self.refuse(Kind::Net, net()),
                }
            }
            Some(Outcome::Credential) => self.refuse(Kind::Credential, answer::unauthorized()),
            Some(Outcome::Limit) => self.refuse(
                Kind::Limit,
                answer::limit(StatusCode::TOO_MANY_REQUESTS, &id),
            ),
            Some(Outcome::Busy) => self.refuse(
                Kind::Busy,
                answer::limit(StatusCode::SERVICE_UNAVAILABLE, &id),
            ),
            Some(Outcome::Unavailable) => self.refuse(Kind::Unavailable, answer::unavailable(&id)),
            Some(Outcome::Answered | Outcome::Silent) | None => self.refuse(Kind::Net, net()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The net itself: methods the SDK answers or refuses without asking the handler, put past
    /// the gate's checks. What it says is thrown away, and counted.
    #[tokio::test]
    async fn an_answer_of_the_sdks_own_never_leaves() {
        let address = "127.0.0.1:1".parse().expect("an address");
        let gate = Gate::new(address, PathBuf::from("/nonexistent"), Vec::new());
        let mut headers = HeaderMap::new();
        let bearer = format!("Bearer sammy1-{}", "0".repeat(64));
        headers.insert(header::AUTHORIZATION, bearer.parse().expect("a value"));
        headers.insert(header::HOST, "127.0.0.1:1".parse().expect("a value"));
        for (method, number) in [("ping", 1), ("initialize", 2), ("resources/list", 3)] {
            let response = gate
                .pass(&headers, json!("an id"), method, false, Bytes::new())
                .await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{method}");
            let body = axum::body::to_bytes(response.into_body(), 4096).await;
            let body: Value = serde_json::from_slice(&body.expect("whole")).expect("JSON");
            assert_eq!(
                body,
                json!({ "jsonrpc": "2.0", "id": "an id",
                        "error": { "code": -32600, "message": "Invalid request" } }),
                "{method}"
            );
            assert!(gate.counts().ends_with(&format!("net={number}")));
        }
    }
}
