//! The requests that wait for the owner (data-model.md §3).
//!
//! An entry is **waiting**, then **approved** or **closed**, and only the thread that registered
//! it takes it out: a grant is handed to one call and no other. That thread also closes its own
//! entry, as `caller_gone`, when the caller it serves has left (spec 011). Every transition
//! happens under one lock, so that of an approval and such a closing exactly one finds the entry
//! waiting. The registry can deny; it cannot grant, because a grant is made only by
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
    Engine, Grant, MarkerKind, MessageSummary, Operation, PendingApproval, PolicyRevision, RuleId,
};

use crate::clients::ClientRef;
use crate::clock::Clock;
use crate::service::Presence;

/// The longest a wait goes without reading the clock and asking for its caller, and the longest
/// [`Registry::changes`] blocks.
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
    /// The caller's input ended or its connection failed (spec 011).
    CallerGone,
    /// The caller's client was revoked (spec 012).
    ClientRevoked,
    /// The caller's token expired (issue #116).
    ClientExpired,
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
            Self::CallerGone => "caller_gone",
            Self::ClientRevoked => "client_revoked",
            Self::ClientExpired => "credential_expired",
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
    /// The client, for a caller of the remote endpoint (spec 012).
    pub client: Option<ClientRef>,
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
    /// The kind of the owner scope's marker, if the request was decided under a scope
    /// (spec 015).
    pub scope_kind: Option<MarkerKind>,
    /// The marker of that scope, as the owner's policy writes it.
    pub scope_marker: Option<String>,
    /// How many items of the request's mailbox are in scope, as the mail source counted them;
    /// `None` without a scope or when the count could not be made.
    pub scope_count: Option<u64>,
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
    /// Whether [`Registry::waiting`] has given it out.
    listed: bool,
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
                // A caller can come and go far faster than an interface that takes nothing, such
                // as a console whose terminal is held, and what is untold must not pile up: of a
                // request it has not been told of, it is told nothing.
                let untold = self
                    .events
                    .iter()
                    .rposition(|event| matches!(event, Event::Pending(n, _) if *n == id));
                match untold {
                    Some(at) if why == Closed::CallerGone && !entry.listed => {
                        self.events.remove(at);
                    }
                    _ => self.events.push(Event::Closed(id, why)),
                }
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
                listed: false,
            },
        );
        inner.version += 1;
        self.changed.notify_all();
        Ok(())
    }

    /// Blocks until `id` is approved or closed, and takes it out. Only the thread that
    /// registered it calls this. After each step `presence` is asked, with the lock released; a
    /// caller that has gone closes the entry if it is still waiting. The deadline is looked at
    /// first.
    pub fn wait(
        &self,
        id: ApprovalId,
        clock: &dyn Clock,
        presence: &mut dyn Presence,
    ) -> Result<Grant, Closed> {
        self.wait_while(id, clock, presence, &|| false)
    }

    /// As [`Registry::wait`], for a caller whose token can expire: `expired` is asked at each
    /// step as `presence` is, with the lock released, and closes the entry likewise.
    pub fn wait_while(
        &self,
        id: ApprovalId,
        clock: &dyn Clock,
        presence: &mut dyn Presence,
        expired: &dyn Fn() -> bool,
    ) -> Result<Grant, Closed> {
        let mut inner = self.lock().ok_or(Closed::Unavailable)?;
        let mut gone = false;
        let mut lapsed = false;
        loop {
            let Some(entry) = inner.entries.get(&id) else {
                return Err(Closed::Unavailable);
            };
            if matches!(entry.state, State::Waiting(_)) {
                if clock.now().as_millis() >= entry.deadline {
                    inner.close(id, Closed::Timeout);
                } else if gone {
                    inner.close(id, Closed::CallerGone);
                } else if lapsed {
                    inner.close(id, Closed::ClientExpired);
                } else {
                    inner = self
                        .changed
                        .wait_timeout(inner, STEP)
                        .map_err(|_| Closed::Unavailable)?
                        .0;
                    // The look at the caller is input, so it is made without the lock. What
                    // became of the entry meanwhile is read again above.
                    drop(inner);
                    gone = presence.gone();
                    lapsed = expired();
                    inner = self.lock().ok_or(Closed::Unavailable)?;
                    continue;
                }
                self.changed.notify_all();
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

    /// Closes every waiting request of one client's registration, and no other. Returns how
    /// many there were.
    pub fn close_client(&self, client: ClientRef) -> usize {
        let Some(mut inner) = self.lock() else {
            return 0;
        };
        let ids: Vec<ApprovalId> = inner
            .entries
            .iter()
            .filter(|(_, entry)| entry.shown.client == Some(client))
            .map(|(id, _)| *id)
            .collect();
        let closed = ids
            .into_iter()
            .filter(|id| inner.close(*id, Closed::ClientRevoked))
            .count();
        self.changed.notify_all();
        closed
    }

    /// The requests waiting now, oldest first.
    pub fn waiting(&self) -> Vec<(ApprovalId, Shown)> {
        let Some(mut inner) = self.lock() else {
            return Vec::new();
        };
        inner
            .entries
            .iter_mut()
            .filter(|(_, entry)| matches!(entry.state, State::Waiting(_)))
            .map(|(id, entry)| {
                entry.listed = true;
                (*id, entry.shown.clone())
            })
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
