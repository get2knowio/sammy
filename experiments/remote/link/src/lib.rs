//! The device link of a paired-device prototype (spec 009,
//! `specs/009-paired-remote-device/contracts/link-protocol.md`): the only thing the gateway and
//! the device connector share. Version 1 has no compatibility promise.

pub mod frame;
#[cfg(unix)]
pub mod identity;
#[cfg(unix)]
pub mod tls;
