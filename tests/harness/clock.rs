//! A clock the test moves. **Test only**.

use std::sync::{Mutex, MutexGuard, PoisonError};

use sammy::clock::Clock;
use sammy_core::Moment;

/// Where the clock starts, in milliseconds.
pub const START_MS: u64 = 1_000_000;
/// Where its civil time starts: 2026-12-24T10:00:00Z.
pub const START_UNIX: u64 = 1_798_106_400;

struct State {
    now: u64,
    unix: u64,
    step: u64,
}

pub struct ManualClock(Mutex<State>);

impl ManualClock {
    pub fn new() -> Self {
        Self(Mutex::new(State {
            now: START_MS,
            unix: START_UNIX,
            step: 0,
        }))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn advance(&self, ms: u64) {
        self.state().now += ms;
    }

    /// Sets the civil time of the records.
    pub fn set_unix(&self, seconds: u64) {
        self.state().unix = seconds;
    }

    /// From now on every reading of the moment is followed by a step of `ms`.
    pub fn arm(&self, ms: u64) {
        self.state().step = ms;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Moment {
        let mut state = self.state();
        let now = state.now;
        state.now += state.step;
        Moment::from_millis(now)
    }

    fn unix_seconds(&self) -> u64 {
        self.state().unix
    }
}
