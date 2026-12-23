//! A transport wrapper that rewrites every error the SDK sends through it.
//!
//! The SDK builds some protocol errors before any server code runs, and they repeat what the
//! caller sent (`bin/sdk_echo.rs` shows it). Each outgoing error therefore gets the fixed text
//! for its code and loses its `data`, except for the unsupported-version error, whose `data` the
//! specification requires. Replies the SDK writes from inside its own transport do not pass
//! through here.

use std::future::Future;

use rmcp::RoleServer;
use rmcp::model::{ErrorCode, ErrorData, JsonRpcMessage};
use rmcp::service::{RxJsonRpcMessage, TxJsonRpcMessage};
use rmcp::transport::Transport;

pub const UNKNOWN_TOOL: &str = "Unknown tool";

pub struct Scrubbed<T>(pub T);

fn scrubbed(error: ErrorData) -> ErrorData {
    let (code, message) = match error.code {
        ErrorCode::INVALID_PARAMS if error.message == UNKNOWN_TOOL => (error.code, UNKNOWN_TOOL),
        ErrorCode::INVALID_PARAMS => (error.code, "Invalid params"),
        ErrorCode::METHOD_NOT_FOUND => (error.code, "Method not found"),
        ErrorCode::INVALID_REQUEST => (error.code, "Invalid request"),
        ErrorCode::UNSUPPORTED_PROTOCOL_VERSION => (error.code, "Unsupported protocol version"),
        _ => (ErrorCode::INTERNAL_ERROR, "Internal error"),
    };
    let data = error
        .data
        .filter(|_| code == ErrorCode::UNSUPPORTED_PROTOCOL_VERSION);
    ErrorData::new(code, message, data)
}

impl<T: Transport<RoleServer>> Transport<RoleServer> for Scrubbed<T> {
    type Error = T::Error;

    fn send(
        &mut self,
        item: TxJsonRpcMessage<RoleServer>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
        self.0.send(match item {
            JsonRpcMessage::Error(mut reply) => {
                reply.error = scrubbed(reply.error);
                JsonRpcMessage::Error(reply)
            }
            other => other,
        })
    }

    fn receive(&mut self) -> impl Future<Output = Option<RxJsonRpcMessage<RoleServer>>> + Send {
        self.0.receive()
    }

    fn close(&mut self) -> impl Future<Output = Result<(), Self::Error>> + Send {
        self.0.close()
    }
}
