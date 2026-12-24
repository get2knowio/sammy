//! The parts of Sammy that sit outside the policy core and may use libraries.
//!
//! The core itself is the `sammy-core` crate, which has no dependency. Here a request line is
//! read ([`mcp`]), decided and served ([`service`]), and carried between two processes
//! ([`endpoint`], [`bridge`]).

pub mod bridge;
pub mod cli;
pub mod diag;
pub mod endpoint;
pub mod mcp;
pub mod policy_file;
pub mod service;
pub mod store_file;
