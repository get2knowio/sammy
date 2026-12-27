//! A prototype gateway (spec 009): MCP over Streamable HTTP on a loopback address, forwarded
//! over an authenticated link to one paired device. **Not part of Sammy.** It reads every
//! argument and every result that passes through it; it can narrow what a device offers and
//! cannot widen it.

pub mod cli;
pub mod diag;

#[cfg(unix)]
pub mod links;
#[cfg(unix)]
pub mod mcp;
#[cfg(unix)]
pub mod operator;
#[cfg(unix)]
pub mod registry;
#[cfg(unix)]
pub mod state;

#[cfg(not(unix))]
pub mod unsupported;
