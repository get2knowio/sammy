//! The service's clock. The core is told the time and never asks; this is where it comes from.

use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use sammy_core::Moment;

/// What the service reads the time from. A test supplies its own.
pub trait Clock: Send + Sync {
    /// The moment now, on a clock that never goes back. Deadlines and expiries are compared
    /// with it.
    fn now(&self) -> Moment;

    /// Seconds since 1970-01-01T00:00:00Z: for records, for a client's "last used" and for
    /// whether its token has expired. 0 if the system cannot say.
    fn unix_seconds(&self) -> u64;
}

/// The operating system's clocks.
#[derive(Clone, Copy, Debug)]
pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    /// A clock whose moments count from now.
    #[must_use]
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Moment {
        Moment::from_millis(u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX))
    }

    fn unix_seconds(&self) -> u64 {
        // A time before 1970 is reported as 0.
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs())
    }
}

impl<C: Clock + ?Sized> Clock for Arc<C> {
    fn now(&self) -> Moment {
        (**self).now()
    }

    fn unix_seconds(&self) -> u64 {
        (**self).unix_seconds()
    }
}
