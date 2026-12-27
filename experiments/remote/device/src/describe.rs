//! What the device says of itself (contracts/link-protocol.md §8): its platform, the tools its
//! service lists at this moment, and that the OS permission state is not reported, because the
//! service has no way to ask it.

use sammy_remote_link::frame::Description;
use serde_json::Value;

use crate::bridge::{self, BridgeError};
use crate::cli::Service;
use crate::diag::{self, Line};
use crate::request::{mcp_line, parse_reply};

/// `<os>-<arch>` from the compiler's constants.
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// Asks the service for its tools. The bridge used is not one of a request.
pub async fn describe(service: &Service) -> Result<Description, BridgeError> {
    let line = mcp_line(None).ok_or(BridgeError::Failure)?;
    let exchange = bridge::exchange(service, &line, None);
    let reply = tokio::time::timeout(sammy_remote_link::tls::HANDSHAKE_TIMEOUT, exchange)
        .await
        .map_err(|_| BridgeError::Unavailable)??;
    let reply = parse_reply(&reply).ok_or(BridgeError::Failure)?;
    let tools = reply
        .pointer("/result/tools")
        .and_then(Value::as_array)
        .ok_or(BridgeError::Failure)?
        .iter()
        .map(|tool| tool.get("name").and_then(Value::as_str).map(str::to_owned))
        .collect::<Option<_>>()
        .ok_or(BridgeError::Failure)?;
    Ok(Description {
        platform: platform(),
        tools,
    })
}

/// The lines from `device` to `os access`, as `pair` and `describe` show them. The endpoint is
/// the owner's own argument, shown back to the owner on standard output.
pub fn shown(device: &str, service: &Service, description: &Description) -> String {
    format!(
        "  device       {device}\n  \
           endpoint     {endpoint}\n  \
           platform     {platform}\n  \
           tools        {tools}        (what this device's service lists now)\n  \
           os access    not reported                  (the service has no way to ask; see the record)\n",
        endpoint = service.endpoint.display(),
        platform = description.platform,
        tools = if description.tools.is_empty() {
            "none".to_owned()
        } else {
            description.tools.join(", ")
        },
    )
}

/// The `describe` command.
pub async fn command(service: &Service, device: &str) -> u8 {
    let Ok(description) = describe(service).await else {
        diag::emit(Line::ServiceNotReachable);
        return 74;
    };
    crate::pair::say(&shown(device, service, &description));
    0
}
