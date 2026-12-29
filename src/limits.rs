//! The bounds the service keeps for remote callers (spec 012, FR-041 to FR-044), and the count
//! of what was refused. All of it is in memory, fixed and compiled in: nothing a request, a
//! policy or an option says changes a bound.
//!
//! A time is in milliseconds of the injected clock. A "minute" is the 60 seconds before now
//! for a client's bounds, so no 60 seconds hold more than the bound; for a count of refusals
//! it is the 60 seconds from the first of them.

use std::collections::{BTreeMap, VecDeque};

use crate::clients::{ClientName, ClientRef};

/// The most calls of one client in a minute.
pub const CALLS_PER_MINUTE: usize = 60;
/// The most requests of one client waiting for the owner at once.
pub const WAITING_AT_ONCE: usize = 2;
/// The most requests of one client put before the owner in a minute.
pub const ASKED_PER_MINUTE: usize = 6;

const MINUTE: u64 = 60_000;

/// Which bound of a client was reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    /// Calls in a minute.
    Calls,
    /// Requests waiting for the owner at once.
    Waiting,
    /// Requests put before the owner in a minute.
    Asked,
}

impl Bound {
    /// The word of the answer.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Calls => "calls",
            Self::Waiting => "waiting",
            Self::Asked => "asked",
        }
    }
}

/// What is counted, one record at most at its first and one at its minute's end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Counted {
    /// A token that is no client's.
    Credentials,
    /// A client's token presented after it expired.
    Expired(ClientName),
    /// The endpoint had no free place.
    Connections,
    /// A client's bound on calls or on requests put before the owner.
    Rate(ClientName),
    /// A client's bound on requests waiting at once.
    Waiting(ClientName),
}

#[derive(Debug, Default)]
struct Usage {
    calls: VecDeque<u64>,
    asked: VecDeque<u64>,
    waiting: usize,
    /// When the last request was accepted, in seconds since 1970.
    last_used: Option<u64>,
}

#[derive(Debug)]
struct Window {
    start: u64,
    count: u64,
}

/// Room in `times` for one more within a minute, which is then taken.
fn take(times: &mut VecDeque<u64>, now: u64, bound: usize) -> bool {
    while times
        .front()
        .is_some_and(|then| now.saturating_sub(*then) >= MINUTE)
    {
        times.pop_front();
    }
    let room = times.len() < bound;
    if room {
        times.push_back(now);
    }
    room
}

/// The counters.
#[derive(Debug, Default)]
pub struct Limits {
    clients: BTreeMap<u64, Usage>,
    counted: BTreeMap<Counted, Window>,
}

impl Limits {
    /// Counts a call of `client`. A refused call is not counted against the bound.
    pub fn call(&mut self, client: ClientRef, now: u64) -> Result<(), Bound> {
        let usage = self.clients.entry(client.serial).or_default();
        if take(&mut usage.calls, now, CALLS_PER_MINUTE) {
            Ok(())
        } else {
            Err(Bound::Calls)
        }
    }

    /// Notes that a request of `client` was accepted at `unix_seconds`.
    pub fn used(&mut self, client: ClientRef, unix_seconds: u64) {
        self.clients.entry(client.serial).or_default().last_used = Some(unix_seconds);
    }

    /// When the last request of `client` was accepted, if one was since the service started.
    #[must_use]
    pub fn last_used(&self, client: ClientRef) -> Option<u64> {
        self.clients
            .get(&client.serial)
            .and_then(|usage| usage.last_used)
    }

    /// Takes a place for a request of `client` about to be put before the owner, to be given
    /// back with [`Limits::answered`].
    pub fn ask(&mut self, client: ClientRef, now: u64) -> Result<(), Bound> {
        let usage = self.clients.entry(client.serial).or_default();
        if usage.waiting >= WAITING_AT_ONCE {
            return Err(Bound::Waiting);
        }
        if !take(&mut usage.asked, now, ASKED_PER_MINUTE) {
            return Err(Bound::Asked);
        }
        usage.waiting += 1;
        Ok(())
    }

    /// A request taken by [`Limits::ask`] has stopped waiting.
    pub fn answered(&mut self, client: ClientRef) {
        if let Some(usage) = self.clients.get_mut(&client.serial) {
            usage.waiting = usage.waiting.saturating_sub(1);
        }
    }

    /// Forgets the counters of a registration that is no more.
    pub fn forget(&mut self, client: ClientRef) {
        self.clients.remove(&client.serial);
    }

    /// Counts one refusal. `Some(1)` if it is the first of a minute, which is recorded at
    /// once. [`Limits::ended`] is to be called first.
    pub fn refused(&mut self, what: Counted, now: u64) -> Option<u64> {
        let mut first = false;
        let window = self.counted.entry(what).or_insert_with(|| {
            first = true;
            Window {
                start: now,
                count: 0,
            }
        });
        window.count = window.count.saturating_add(1);
        first.then_some(window.count)
    }

    /// The counts of the minutes that are over, or of all of them, that hold more than their
    /// first record said.
    pub fn ended(&mut self, now: u64, all: bool) -> Vec<(Counted, u64)> {
        let mut over = Vec::new();
        self.counted.retain(|what, window| {
            let ended = all || now.saturating_sub(window.start) >= MINUTE;
            if ended && window.count > 1 {
                over.push((*what, window.count));
            }
            !ended
        });
        over
    }
}
