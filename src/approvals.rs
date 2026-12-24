//! The requests that wait for the owner (data-model.md §3).
//!
//! An entry is **waiting**, then **approved** or **closed**, and only the thread that registered
//! it takes it out: a grant is handed to one call and no other. Every transition happens under
//! one lock. The registry can deny; it cannot grant, because a grant is made only by
//! [`Engine::approve`] from the pending request the entry holds.
//!
//! **Lock order: engine, then registry, then audit.** A caller of [`Registry::approve`] holds
//! the engine; nothing here takes it.
//!
//! The wait is stepped: a condition variable wakes it, and no more than 25 ms later it reads the
//! injected clock again, so that a test's clock decides when a deadline has passed.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use sammy_core::{
    Engine, Grant, MessageSummary, Operation, PendingApproval, PolicyRevision, RuleId,
};

use crate::clock::Clock;

/// The longest a wait goes without reading the clock, and the longest [`Registry::changes`]
/// blocks.
const STEP: Duration = Duration::from_millis(25);

/// The number of a waiting request, printed `a-<n>`. It is not a secret.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ApprovalId(u64);

impl ApprovalId {
    /// `a-` and 1 to 10 decimal digits with no leading zero.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix("a-")?;
        if !(1..=10).contains(&digits.len())
            || digits.starts_with('0')
            || !digits.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        digits.parse().ok().map(Self)
    }
}

impl fmt::Display for ApprovalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a-{}", self.0)
    }
}

/// Why a request stopped waiting without being approved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    /// The owner denied it.
    DeniedByOwner,
    /// The deadline passed.
    Timeout,
    /// No owner's interface is attached, or the registry cannot be used.
    Unavailable,
    /// The owner revoked.
    Revoked,
    /// The policy changed.
    PolicyChanged,
}

impl Closed {
    /// The reason as the owner is told it.
    pub fn name(self) -> &'static str {
        match self {
            Self::DeniedByOwner => "denied_by_owner",
            Self::Timeout => "approval_timeout",
            Self::Unavailable => "approval_unavailable",
            Self::Revoked => "revoked",
            Self::PolicyChanged => "policy_changed",
        }
    }
}

/// What the owner is shown about one waiting request (owner-interface.md §5). It holds message
/// text, so it prints nothing of it, and it goes only to the owner's port.
#[derive(Clone)]
pub struct Shown {
    /// The operation.
    pub operation: Operation,
    /// The ordinal of the caller's connection.
    pub caller: u64,
    /// What the client said it is. Unverified.
    pub claimed_name: Option<String>,
    /// The version the client said it has. Unverified.
    pub claimed_version: Option<String>,
    /// The deciding device.
    pub device: String,
    /// The mailbox alias, validated.
    pub alias: String,
    /// The account the alias is bound to.
    pub account: String,
    /// The mailbox the alias is bound to.
    pub mailbox: String,
    /// The rule that asks.
    pub rule: RuleId,
    /// The policy revision.
    pub revision: PolicyRevision,
    /// For a read: the preview.
    pub message: Option<MessageSummary>,
    /// For a search: the text and the limit.
    pub search: Option<(String, u8)>,
}

impl fmt::Debug for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Shown(<redacted>)")
    }
}

/// Something the attached interface has not been told yet.
#[derive(Clone, Debug)]
pub enum Event {
    /// A request started waiting.
    Pending(ApprovalId, Box<Shown>),
    /// A request was approved.
    Approved(ApprovalId),
    /// A request stopped waiting otherwise.
    Closed(ApprovalId, Closed),
}

enum State {
    Waiting(Box<PendingApproval>),
    Approved(Box<Grant>),
    Closed(Closed),
}

struct Entry {
    state: State,
    shown: Shown,
    deadline: u64,
}

#[derive(Default)]
struct Inner {
    attached: bool,
    last_id: u64,
    entries: BTreeMap<ApprovalId, Entry>,
    events: Vec<Event>,
    /// Advances on every change.
    version: u64,
}

impl Inner {
    /// Closes a waiting entry. Returns whether it was waiting.
    fn close(&mut self, id: ApprovalId, why: Closed) -> bool {
        match self.entries.get_mut(&id) {
            Some(entry) if matches!(entry.state, State::Waiting(_)) => {
                entry.state = State::Closed(why);
                self.events.push(Event::Closed(id, why));
                self.version += 1;
                true
            }
            _ => false,
        }
    }

    fn close_waiting(&mut self, why: Closed) {
        let ids: Vec<ApprovalId> = self.entries.keys().copied().collect();
        for id in ids {
            self.close(id, why);
        }
    }

    /// Whether `id` is waiting before its deadline; one past it is closed.
    fn answerable(&mut self, id: ApprovalId, now: u64) -> bool {
        match self.entries.get(&id) {
            Some(entry) if matches!(entry.state, State::Waiting(_)) => {
                if now < entry.deadline {
                    return true;
                }
                self.close(id, Closed::Timeout);
                false
            }
            _ => false,
        }
    }
}

/// The waiting requests, and whether an owner's interface is attached.
#[derive(Default)]
pub struct Registry {
    inner: Mutex<Inner>,
    changed: Condvar,
}

impl Registry {
    /// An empty registry with no interface attached.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// `None` if a thread panicked while holding the lock: everything then closes as a denial.
    fn lock(&self) -> Option<MutexGuard<'_, Inner>> {
        self.inner.lock().ok()
    }

    /// Attaches the one interface. False if another is attached.
    pub fn attach(&self) -> bool {
        let Some(mut inner) = self.lock() else {
            return false;
        };
        if inner.attached {
            return false;
        }
        inner.attached = true;
        inner.events.clear();
        inner.version += 1;
        self.changed.notify_all();
        true
    }

    /// The interface left: every waiting request is closed as unavailable.
    pub fn detach(&self) {
        if let Some(mut inner) = self.lock() {
            inner.attached = false;
            inner.close_waiting(Closed::Unavailable);
            inner.events.clear();
            inner.version += 1;
            self.changed.notify_all();
        }
    }

    /// Whether an interface is attached.
    pub fn attached(&self) -> bool {
        self.lock().is_some_and(|inner| inner.attached)
    }

    /// The number the next registered request will have.
    pub fn reserve(&self) -> Option<ApprovalId> {
        let mut inner = self.lock()?;
        inner.last_id += 1;
        Some(ApprovalId(inner.last_id))
    }

    /// Starts `pending` waiting under `id`, until the clock reaches `deadline`.
    pub fn register(
        &self,
        id: ApprovalId,
        pending: PendingApproval,
        shown: Shown,
        deadline: u64,
    ) -> Result<(), Closed> {
        let mut inner = self.lock().ok_or(Closed::Unavailable)?;
        if !inner.attached {
            return Err(Closed::Unavailable);
        }
        inner
            .events
            .push(Event::Pending(id, Box::new(shown.clone())));
        inner.entries.insert(
            id,
            Entry {
                state: State::Waiting(Box::new(pending)),
                shown,
                deadline,
            },
        );
        inner.version += 1;
        self.changed.notify_all();
        Ok(())
    }

    /// Blocks until `id` is approved or closed, and takes it out. Only the thread that
    /// registered it calls this.
    pub fn wait(&self, id: ApprovalId, clock: &dyn Clock) -> Result<Grant, Closed> {
        let mut inner = self.lock().ok_or(Closed::Unavailable)?;
        loop {
            let Some(entry) = inner.entries.get(&id) else {
                return Err(Closed::Unavailable);
            };
            if matches!(entry.state, State::Waiting(_)) {
                if clock.now().as_millis() >= entry.deadline {
                    inner.close(id, Closed::Timeout);
                    self.changed.notify_all();
                } else {
                    inner = self
                        .changed
                        .wait_timeout(inner, STEP)
                        .map_err(|_| Closed::Unavailable)?
                        .0;
                    continue;
                }
            }
            inner.version += 1;
            self.changed.notify_all();
            return match inner.entries.remove(&id).map(|entry| entry.state) {
                Some(State::Approved(grant)) => Ok(*grant),
                Some(State::Closed(why)) => Err(why),
                _ => Err(Closed::Unavailable),
            };
        }
    }

    /// The owner approves. `applied` runs under the registry's lock, before the waiting call
    /// can go on, with the operation approved. False if `id` is not waiting.
    pub fn approve(
        &self,
        engine: &Engine,
        id: ApprovalId,
        clock: &dyn Clock,
        applied: impl FnOnce(Operation),
    ) -> bool {
        let Some(mut inner) = self.lock() else {
            return false;
        };
        let now = clock.now();
        let answered = inner.answerable(id, now.as_millis()) && {
            let Some(entry) = inner.entries.get_mut(&id) else {
                return false;
            };
            match std::mem::replace(&mut entry.state, State::Closed(Closed::PolicyChanged)) {
                State::Waiting(pending) => match engine.approve(*pending, now) {
                    Ok(grant) => {
                        let operation = grant.operation();
                        entry.state = State::Approved(Box::new(grant));
                        inner.events.push(Event::Approved(id));
                        inner.version += 1;
                        applied(operation);
                        true
                    }
                    // The policy changed a moment before.
                    Err(_) => {
                        inner.events.push(Event::Closed(id, Closed::PolicyChanged));
                        inner.version += 1;
                        false
                    }
                },
                other => {
                    entry.state = other;
                    false
                }
            }
        };
        self.changed.notify_all();
        answered
    }

    /// The owner denies. As [`Registry::approve`].
    pub fn deny(&self, id: ApprovalId, clock: &dyn Clock, applied: impl FnOnce(Operation)) -> bool {
        let Some(mut inner) = self.lock() else {
            return false;
        };
        let now = clock.now();
        let answered = inner.answerable(id, now.as_millis()) && {
            let operation = inner.entries.get(&id).map(|entry| entry.shown.operation);
            inner.close(id, Closed::DeniedByOwner);
            operation.map(applied).is_some()
        };
        self.changed.notify_all();
        answered
    }

    /// Closes every waiting request.
    pub fn close_all(&self, why: Closed) {
        if let Some(mut inner) = self.lock() {
            inner.close_waiting(why);
            self.changed.notify_all();
        }
    }

    /// The requests waiting now, oldest first.
    pub fn waiting(&self) -> Vec<(ApprovalId, Shown)> {
        let Some(inner) = self.lock() else {
            return Vec::new();
        };
        inner
            .entries
            .iter()
            .filter(|(_, entry)| matches!(entry.state, State::Waiting(_)))
            .map(|(id, entry)| (*id, entry.shown.clone()))
            .collect()
    }

    /// What the attached interface has not been told yet.
    pub fn take_events(&self) -> Vec<Event> {
        self.lock()
            .map(|mut inner| std::mem::take(&mut inner.events))
            .unwrap_or_default()
    }

    /// Blocks until something has changed since `seen`, or a short bound has passed, and gives
    /// the number to pass next time.
    pub fn changes(&self, seen: u64) -> u64 {
        let Some(inner) = self.lock() else {
            std::thread::sleep(STEP);
            return seen;
        };
        self.changed
            .wait_timeout_while(inner, STEP, |inner| inner.version == seen)
            .map_or(seen, |(inner, _)| inner.version)
    }
}

impl fmt::Debug for Registry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Registry(..)")
    }
}
