//! Where there is no Unix socket there is no service to speak to: nothing is opened or created.

use crate::diag::{self, Line};

/// An exit status for "unsupported on this platform", as `sammy` uses it.
const EXIT_UNSUPPORTED: u8 = 69;

pub(crate) fn run() -> u8 {
    diag::emit(&Line::Unsupported);
    EXIT_UNSUPPORTED
}
