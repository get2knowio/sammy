//! Where the served path of the product does not exist, the connector does nothing
//! (research R13; issue #48). Nothing is read, opened or created.

use crate::diag::{self, Line};

/// Says so and gives status 69.
pub fn run() -> u8 {
    diag::emit(Line::Unsupported);
    69
}
