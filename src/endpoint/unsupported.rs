//! A target without an endpoint that can be restricted and checked: every operation is
//! unsupported, and no connection or listener can exist.

use std::io::{self, Read, Write};
use std::path::Path;

use super::EndpointError;

/// This target has no endpoint.
pub const SUPPORTED: bool = false;

/// No connection exists here.
#[derive(Debug)]
pub enum Stream {}

/// No listener exists here.
#[derive(Debug)]
pub enum Listener {}

impl Listener {
    /// Cannot be called: there is no value.
    pub fn accept(&self) -> io::Result<Stream> {
        match *self {}
    }

    /// Cannot be called: there is no value.
    pub fn close(&self) {
        match *self {}
    }
}

impl Read for &Stream {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        match **self {}
    }
}

impl Write for &Stream {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        match **self {}
    }

    fn flush(&mut self) -> io::Result<()> {
        match **self {}
    }
}

/// Unsupported.
pub fn open(_: &Path) -> Result<Listener, EndpointError> {
    Err(EndpointError::Unsupported)
}

/// Unsupported.
pub fn connect(_: &Path) -> Result<Stream, EndpointError> {
    Err(EndpointError::Unsupported)
}

/// Cannot be called: there is no value.
pub fn half_close(stream: &Stream) {
    match *stream {}
}
