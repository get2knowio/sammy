//! The failing example of spec 003: the smallest server on the SDK, with **no tool, no
//! scrubber and no fixture**. A `tools/call` whose `arguments` is a string is answered by the
//! SDK itself, before any server code, with an error that repeats that string.

use std::borrow::Cow;
use std::process::ExitCode;

use rmcp::model::ProtocolVersion;
use rmcp::service::ServerInitializeError;
use rmcp::transport::stdio;
use rmcp::{ServerHandler, ServiceExt};

struct Echo;

impl ServerHandler for Echo {
    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Borrowed(&[ProtocolVersion::V_2026_07_28])
    }
}

fn main() -> ExitCode {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return ExitCode::FAILURE;
    };
    let served = runtime.block_on(async {
        match Echo.serve(stdio()).await {
            Ok(running) => running.waiting().await.is_ok(),
            Err(error) => matches!(error, ServerInitializeError::ConnectionClosed(_)),
        }
    });
    runtime.shutdown_background();
    if served {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
