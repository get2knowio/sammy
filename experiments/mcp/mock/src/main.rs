//! `sammy-mcp-mock [--grant none|personal|all]`: a **mock** MCP server over stdio, for one
//! protocol experiment with synthetic data (spec 003). It is not Sammy, not an enforcement
//! point (decision 01, L1), not the policy engine and not a mail provider.

mod diag;
mod grant;
mod mail;
mod schema;
mod scrub;
mod server;

use std::ffi::OsString;
use std::process::ExitCode;

use rmcp::service::{QuitReason, ServerInitializeError};
use rmcp::transport::{IntoTransport, stdio};
use rmcp::{RoleServer, ServiceExt};

use crate::grant::Grant;
use crate::mail::Store;
use crate::scrub::Scrubbed;
use crate::server::MockServer;

const BAD_ARGUMENT: u8 = 64;
const REFUSED_OPENING: u8 = 2;
const STOPPED: u8 = 3;

fn launch_grant(arguments: &[OsString]) -> Option<Grant> {
    match arguments {
        [] => Some(Grant::default()),
        [flag, value] if flag == "--grant" => value.to_str().and_then(Grant::parse),
        _ => None,
    }
}

async fn serve(server: MockServer) -> u8 {
    // No SDK error value is ever formatted: at least one variant holds the received message.
    let transport = Scrubbed(IntoTransport::<RoleServer, _, _>::into_transport(stdio()));
    match server.serve(transport).await {
        Ok(running) => match running.waiting().await {
            Ok(QuitReason::Closed) => 0,
            _ => {
                diag::stopped();
                STOPPED
            }
        },
        // Input ended before the first request that opens the service.
        Err(ServerInitializeError::ConnectionClosed(_)) => 0,
        Err(ServerInitializeError::InitializeFailed(_)) => {
            diag::stopped_before_serving();
            REFUSED_OPENING
        }
        Err(_) => {
            diag::stopped();
            STOPPED
        }
    }
}

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some(grant) = launch_grant(&arguments) else {
        diag::bad_launch_argument();
        return ExitCode::from(BAD_ARGUMENT);
    };
    diag::grant(grant);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    let (Some(store), Ok(runtime)) = (Store::load(), runtime) else {
        diag::stopped();
        return ExitCode::from(STOPPED);
    };
    let status = runtime.block_on(serve(MockServer { grant, store }));
    // A read of standard input may still be pending on a blocking thread; do not wait for it.
    runtime.shutdown_background();
    ExitCode::from(status)
}
