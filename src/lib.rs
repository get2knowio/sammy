//! The parts of Sammy that sit outside the policy core and may use libraries.
//!
//! The core itself is the `sammy-core` crate, which has no dependency. Here a request line is
//! read ([`mcp`]), decided and served ([`service`]), and carried between two processes
//! ([`endpoint`], [`bridge`]).

pub mod approvals;
pub mod audit;
pub mod bodies_file;
pub mod bridge;
pub mod cli;
pub mod clients;
pub mod clock;
pub mod control;
pub mod diag;
pub mod endpoint;
pub mod limits;
pub mod mcp;
pub mod owner;
pub mod policy_file;
pub mod provider;
pub mod service;
pub mod sha256;
pub mod store_file;
