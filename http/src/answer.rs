//! Every answer this program gives of its own, and its counts. Each answer is a constant: the
//! only thing taken from a request is its `id`, and the line the strict reading wrote.

use std::sync::atomic::{AtomicU64, Ordering};

use axum::body::Body;
use axum::http::{HeaderValue, Response, StatusCode, header};
use serde_json::{Value, json};

/// What was refused, as counted.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Verb,
    Path,
    Origin,
    Host,
    Credential,
    Media,
    Header,
    Slow,
    Size,
    Strict,
    Mismatch,
    Id,
    Limit,
    Busy,
    Unavailable,
    /// The safety net: an answer for a request that passed did not come from the handler.
    Net,
}

const KINDS: [&str; 16] = [
    "verb",
    "path",
    "origin",
    "host",
    "credential",
    "media",
    "header",
    "slow",
    "size",
    "strict",
    "mismatch",
    "id",
    "limit",
    "busy",
    "unavailable",
    "net",
];

/// How many of each.
#[derive(Default)]
pub(crate) struct Counts([AtomicU64; KINDS.len()]);

impl Counts {
    pub(crate) fn add(&self, kind: Kind) {
        self.0[kind as usize].fetch_add(1, Ordering::Relaxed);
    }

    /// `kind=count` for every kind.
    pub(crate) fn line(&self) -> String {
        KINDS
            .iter()
            .zip(&self.0)
            .map(|(kind, count)| format!("{kind}={}", count.load(Ordering::Relaxed)))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// An answer with no body.
pub(crate) fn empty(status: StatusCode) -> Response<Body> {
    let mut response = Response::new(Body::empty());
    *response.status_mut() = status;
    response
}

/// An answer whose body is one JSON line.
pub(crate) fn line(status: StatusCode, line: String) -> Response<Body> {
    let mut response = Response::new(Body::from(line));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

fn error(status: StatusCode, code: i64, message: &str, id: Option<&Value>) -> Response<Body> {
    let mut body = json!({ "jsonrpc": "2.0", "error": { "code": code, "message": message } });
    if let Some(id) = id {
        body["id"] = id.clone();
    }
    line(status, body.to_string())
}

/// 401, the same for a header that is missing or malformed and for a token the service does not
/// know.
pub(crate) fn unauthorized() -> Response<Body> {
    let mut response = empty(StatusCode::UNAUTHORIZED);
    response
        .headers_mut()
        .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
    response
}

/// 405.
pub(crate) fn not_post() -> Response<Body> {
    let mut response = empty(StatusCode::METHOD_NOT_ALLOWED);
    response
        .headers_mut()
        .insert(header::ALLOW, HeaderValue::from_static("POST"));
    response
}

/// "Invalid request", as stdio says it (E-request).
pub(crate) fn invalid_request(status: StatusCode, id: Option<&Value>) -> Response<Body> {
    error(status, -32600, "Invalid request", id)
}

/// Where stdio answers nothing (D1).
pub(crate) fn parse_error() -> Response<Body> {
    error(StatusCode::BAD_REQUEST, -32700, "Parse error", None)
}

/// A bound of the service: a code no denial uses.
pub(crate) fn limit(status: StatusCode, id: &Value) -> Response<Body> {
    error(status, -32010, "Limit reached", Some(id))
}

/// The service cannot be asked. Nothing is answered from memory.
pub(crate) fn unavailable(id: &Value) -> Response<Body> {
    error(
        StatusCode::SERVICE_UNAVAILABLE,
        -32603,
        "Unavailable",
        Some(id),
    )
}
