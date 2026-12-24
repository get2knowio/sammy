//! A stand-in for Mail behind the [`Transport`] seam (spec 007, scenario-matrix.md §1).
//! **Test only; it contacts nothing.** Its encoder is written from
//! contracts/apple-mail-provider.md §4 and shares no code with the crate's parser.

// Each test binary uses a different part of this module.
#![allow(dead_code)]

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use sammy_mail_apple::{
    AppleMailProvider, FixedScript, IdSource, ProcessKey, Target, Transport, TransportError,
};

use crate::provider_contract::{ContractStore, ProviderUnderTest};

/// Only a guard against a hang.
const PATIENCE: Duration = Duration::from_secs(60);

/// How long a call waits for a second one to arrive, where overlap is being looked for.
const RENDEZVOUS: Duration = Duration::from_millis(20);

/// Groups of four lowercase hexadecimal digits, one for each UTF-16 code unit.
pub fn hex(text: &str) -> String {
    text.encode_utf16().map(|u| format!("{u:04x}")).collect()
}

/// A text field cut to `most` code units.
fn field(value: Option<&str>, most: usize) -> String {
    match value {
        None => "-".to_owned(),
        Some("") => "=".to_owned(),
        Some(text) => text
            .encode_utf16()
            .take(most)
            .map(|u| format!("{u:04x}"))
            .collect(),
    }
}

/// One message line.
pub fn line(native: &str, ms: i64, subject: Option<&str>, sender: Option<&str>) -> String {
    format!(
        "{} {ms} {} {}",
        hex(native),
        field(subject, 512),
        field(sender, 1_024)
    )
}

fn framed(body: &str) -> Vec<u8> {
    format!("sammy-apple-mail 1\n{body}\nend\n").into_bytes()
}

/// An answer holding these message lines.
pub fn ok_answer(lines: &[String]) -> Vec<u8> {
    let mut body = format!("ok {}", lines.len());
    for line in lines {
        body.push('\n');
        body.push_str(line);
    }
    framed(&body)
}

/// An answer stating a failure.
pub fn error_answer(kind: &str) -> Vec<u8> {
    framed(&format!("error {kind}"))
}

/// The sender as one text, as Mail is assumed to give it.
fn sender(name: Option<&str>, address: Option<&str>) -> Option<String> {
    match (name, address) {
        (Some(name), Some(address)) => Some(format!("{name} <{address}>")),
        (Some(name), None) => Some(name.to_owned()),
        (None, Some(address)) => Some(address.to_owned()),
        (None, None) => None,
    }
}

/// What the fixed script would answer for this account and mailbox over this store. The native
/// identifiers are `900001` onwards, in label order.
fn answer(store: &ContractStore, account: &str, mailbox: &str) -> Vec<u8> {
    match store.accounts.iter().filter(|a| *a == account).count() {
        0 => return error_answer("account-missing"),
        1 => {}
        _ => return error_answer("account-ambiguous"),
    }
    let boxes = store
        .mailboxes
        .iter()
        .filter(|(a, m)| a == account && m == mailbox)
        .count();
    match boxes {
        0 => return error_answer("mailbox-missing"),
        1 => {}
        _ => return error_answer("mailbox-ambiguous"),
    }
    let ranks: BTreeMap<&str, usize> = {
        let mut labels: Vec<&str> = store.messages.iter().map(|m| m.label.as_str()).collect();
        labels.sort_unstable();
        labels
            .into_iter()
            .enumerate()
            .map(|(i, l)| (l, i))
            .collect()
    };
    let lines: Vec<String> = store
        .messages
        .iter()
        .filter(|m| m.account == account && m.mailbox == mailbox)
        .map(|m| {
            line(
                &(900_001 + ranks[m.label.as_str()]).to_string(),
                m.received_ms(),
                Some(&m.subject),
                sender(m.name.as_deref(), m.address.as_deref()).as_deref(),
            )
        })
        .collect();
    if lines.len() > 5_000 {
        return error_answer("too-many");
    }
    ok_answer(&lines)
}

/// What one call was given.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Recorded {
    pub script: String,
    pub arguments: [String; 2],
}

#[derive(Default)]
struct State {
    calls: Vec<Recorded>,
    /// Given out before the store is consulted.
    scripted: VecDeque<Result<Vec<u8>, TransportError>>,
    inside: u32,
    most_inside: u32,
    /// The gate: whether calls are held, and whether one has arrived.
    held: bool,
    entered: bool,
    watch_overlap: bool,
}

struct Shared {
    store: ContractStore,
    state: Mutex<State>,
    changed: Condvar,
}

/// The stand-in. Cloning shares it, so that a test keeps a handle on what a provider holds.
#[derive(Clone)]
pub struct StandIn(Arc<Shared>);

impl StandIn {
    pub fn over(store: ContractStore) -> Self {
        Self(Arc::new(Shared {
            store,
            state: Mutex::new(State::default()),
            changed: Condvar::new(),
        }))
    }

    pub fn fixtures() -> Self {
        Self::over(ContractStore::fixtures())
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The next call gets this instead of the store's answer.
    pub fn then(&self, answer: Result<Vec<u8>, TransportError>) {
        self.state().scripted.push_back(answer);
    }

    /// A stand-in whose next call gets this.
    pub fn answering(answer: Result<Vec<u8>, TransportError>) -> Self {
        let stand_in = Self::fixtures();
        stand_in.then(answer);
        stand_in
    }

    pub fn calls(&self) -> Vec<Recorded> {
        self.state().calls.clone()
    }

    /// The most calls ever in progress at once.
    pub fn most_inside(&self) -> u32 {
        self.state().most_inside
    }

    /// Each call now waits briefly for another to arrive, so that two that are not serialized
    /// are seen together.
    pub fn watch_overlap(&self) {
        self.state().watch_overlap = true;
    }

    /// Calls now block inside `run` until [`StandIn::open`].
    pub fn hold(&self) {
        let mut state = self.state();
        state.held = true;
        state.entered = false;
    }

    pub fn await_entered(&self) {
        let (state, timed_out) = self
            .0
            .changed
            .wait_timeout_while(self.state(), PATIENCE, |state| !state.entered)
            .unwrap_or_else(PoisonError::into_inner);
        drop(state);
        assert!(!timed_out.timed_out(), "nothing entered the stand-in");
    }

    pub fn open(&self) {
        self.state().held = false;
        self.0.changed.notify_all();
    }
}

impl Transport for StandIn {
    fn run(&self, script: &FixedScript, target: &Target<'_>) -> Result<Vec<u8>, TransportError> {
        let arguments = target.arguments();
        let mut state = self.state();
        state.calls.push(Recorded {
            script: script.text(),
            arguments: arguments.clone(),
        });
        state.inside += 1;
        state.most_inside = state.most_inside.max(state.inside);
        state.entered = true;
        self.0.changed.notify_all();
        if state.watch_overlap {
            state = self
                .0
                .changed
                .wait_timeout_while(state, RENDEZVOUS, |state| state.most_inside < 2)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        let (mut state, timed_out) = self
            .0
            .changed
            .wait_timeout_while(state, PATIENCE, |state| state.held)
            .unwrap_or_else(PoisonError::into_inner);
        assert!(!timed_out.timed_out(), "the stand-in was never opened");
        state.inside -= 1;
        let scripted = state.scripted.pop_front();
        drop(state);
        scripted.unwrap_or_else(|| {
            let strip = |text: &str, prefix: &str| {
                text.strip_prefix(prefix)
                    .expect("a prefixed argument")
                    .to_owned()
            };
            Ok(answer(
                &self.0.store,
                &strip(&arguments[0], "a:"),
                &strip(&arguments[1], "m:"),
            ))
        })
    }
}

/// An identifier source under which the fixtures' tied pair sorts by label.
pub struct Ascending;

/// The reverse of [`Ascending`].
pub struct Descending;

fn native_number(native: &str) -> u64 {
    native.parse().expect("a stand-in identifier")
}

impl IdSource for Ascending {
    fn digest(&self, _account: &str, _mailbox: &str, native: &str) -> u64 {
        (native_number(native) << 32) | 0xabcd
    }
}

impl IdSource for Descending {
    fn digest(&self, account: &str, mailbox: &str, native: &str) -> u64 {
        u64::MAX - Ascending.digest(account, mailbox, native)
    }
}

/// The Apple Mail provider over the stand-in, for the contract suite.
pub struct Apple<I>(pub fn() -> I);

impl<I: IdSource> ProviderUnderTest for Apple<I> {
    type Provider = AppleMailProvider<StandIn, I>;
    const OWN_IDS: bool = true;

    fn build(&self, store: &ContractStore) -> Self::Provider {
        AppleMailProvider::new(StandIn::over(store.clone()), (self.0)())
    }

    fn calls(provider: &Self::Provider) -> u64 {
        provider.calls()
    }
}

/// The fixtures behind the stand-in, with the product's identifiers, and a handle on it.
pub fn provider() -> (AppleMailProvider<StandIn>, StandIn) {
    providing(StandIn::fixtures())
}

pub fn providing(stand_in: StandIn) -> (AppleMailProvider<StandIn>, StandIn) {
    let provider = AppleMailProvider::new(stand_in.clone(), ProcessKey::new());
    (provider, stand_in)
}
