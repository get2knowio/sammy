//! A target without an endpoint that can be restricted and checked: every operation is
//! unsupported, and no connection or listener can exist.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;

use super::{EndpointError, KEY_BYTES};

/// This target has no endpoint.
pub const SUPPORTED: bool = false;

/// No connection exists here.
#[derive(Debug)]
pub enum Stream {}

impl Stream {
    /// Cannot be called: there is no value.
    pub fn set_nonblocking(&self, _: bool) -> io::Result<()> {
        match *self {}
    }

    /// Cannot be called: there is no value.
    pub fn set_read_timeout(&self, _: Option<Duration>) -> io::Result<()> {
        match *self {}
    }

    /// Cannot be called: there is no value.
    pub fn set_write_timeout(&self, _: Option<Duration>) -> io::Result<()> {
        match *self {}
    }
}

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

/// No file is made here.
#[derive(Debug)]
pub enum PrivateFile {}

impl PrivateFile {
    /// Cannot be called: there is no value.
    pub fn remove(&self) {
        match *self {}
    }
}

/// Unsupported.
pub(super) fn random_bytes() -> Result<[u8; KEY_BYTES], EndpointError> {
    Err(EndpointError::Unsupported)
}

/// Unsupported.
pub fn private_new(_: &Path, _: &[u8]) -> Result<PrivateFile, EndpointError> {
    Err(EndpointError::Unsupported)
}

/// Unsupported.
pub fn private_append(_: &Path) -> Result<File, EndpointError> {
    Err(EndpointError::Unsupported)
}

/// Unsupported.
pub fn private_read(_: &Path, _: usize) -> Result<Option<Vec<u8>>, EndpointError> {
    Err(EndpointError::Unsupported)
}

/// Unsupported.
pub fn private_replace(_: &Path, _: &[u8]) -> Result<(), EndpointError> {
    Err(EndpointError::Unsupported)
}
