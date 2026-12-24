//! An MCP client probe that shares no code and no types with the server it drives, and does not
//! use the server's SDK. It writes each request line itself, from the specification text of
//! revision 2026-07-28, and reads each reply itself, so that it can also send what a
//! well-behaved client library would refuse to send.
//!
//! An error from this library is fixed text plus, where there is one, an exchange label. It never
//! repeats a reply.

mod scenario;
mod schema;
mod wire;

pub use scenario::{
    Capture, Expected, FIVE_RESULT_CASE, LIMIT_ONE_CASE, MARKER, SEARCH_ARGUMENTS,
    capture_local_stdio, capture_sammy_local, capture_sdk_echo,
};
pub use schema::{
    expected_input_schema, expected_output_schema, expected_read_input_schema,
    expected_read_output_schema, expected_sammy_output_schema, validate,
};
pub use wire::{
    PROTOCOL_VERSION, Server, Stopped, call_line, canonical, request_line, request_meta,
};
