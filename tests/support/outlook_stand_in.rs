//! A stand-in for Outlook behind the [`Transport`] seam (spec 008, scenario-matrix.md §1).
//! **Test only; it contacts nothing.** Its encoder is written from
//! contracts/outlook-provider.md §4 and shares no code with the crate's parser, and it follows
//! the order of the script's checks. It does not compute SHA-256: a store's fingerprint and a
//! folder's identifier are made by rules of its own.

// Each test binary uses a different part of this module.
#![allow(dead_code)]

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use sammy_mail_outlook::{
    FixedScript, IdSource, OutlookProvider, ProcessKey, Profile, Target, Transport, TransportError,
};

use crate::provider_contract::{ContractStore, ProviderUnderTest};

/// Only a guard against a hang.
const PATIENCE: Duration = Duration::from_secs(60);

/// How long a call waits for a second one to arrive, where overlap is being looked for.
const RENDEZVOUS: Duration = Duration::from_millis(20);

/// The profile the tests name.
pub const PROFILE: &str = "rc-profile";

/// Groups of four lowercase hexadecimal digits, one for each UTF-16 code unit.
pub fn hex(text: &str) -> String {
    text.encode_utf16().map(|u| format!("{u:04x}")).collect()
}

/// A number of a text, by a rule that is this module's own (FNV-1a).
fn number(text: &str, seed: u64) -> u64 {
    text.bytes()
        .fold(0xcbf2_9ce4_8422_2325 ^ seed, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

/// The stand-in's fingerprint of a store: 64 lowercase hexadecimal digits.
pub fn fingerprint(account: &str) -> String {
    (1..=4)
        .map(|n| format!("{:016x}", number(account, n)))
        .collect()
}

/// The stand-in's identifier of a folder: upper-case hexadecimal digits.
pub fn folder_id(account: &str, mailbox: &str) -> String {
    let text = format!("{account}\u{0}{mailbox}");
    format!("0000{:016X}{:016X}", number(&text, 5), number(&text, 6))
}

/// The binding values of a store's account and mailbox names. A pair the fixtures do not have
/// gets a fingerprint that matches no store.
pub fn binding_values(account: &str, mailbox: &str) -> (String, String) {
    let known = ContractStore::fixtures()
        .mailboxes
        .iter()
        .any(|(a, m)| a == account && m == mailbox);
    let store = if known {
        fingerprint(account)
    } else {
        fingerprint(&format!("{account}\u{0}{mailbox}"))
    };
    (store, folder_id(account, mailbox))
}

/// Text cut to `most` code units.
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
pub fn line(
    native: &str,
    ms: i64,
    subject: Option<&str>,
    name: Option<&str>,
    kind: Option<&str>,
    address: Option<&str>,
) -> String {
    format!(
        "{} {ms} {} {} {} {}",
        hex(native),
        field(subject, 512),
        field(name, 512),
        field(kind, 16),
        field(address, 640)
    )
}

fn framed(body: &str) -> Vec<u8> {
    format!("sammy-outlook 1\n{body}\nend").into_bytes()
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

/// The native identifier of the message of this rank: 24 characters, the last eight a number.
pub fn native(rank: usize) -> String {
    format!("EF00000000ABCDEF{:08}", 900_001 + rank)
}

/// What one call was given.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Recorded {
    pub script: String,
    pub variables: [(String, String); 3],
}

/// What the stand-in's computer is like.
#[derive(Clone)]
pub struct Machine {
    pub classic_running: bool,
    pub new_running: bool,
    pub reachable: bool,
    /// The profile Outlook has open.
    pub profile: String,
    /// An account whose fingerprint the profile holds twice.
    pub twice: Option<String>,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            classic_running: true,
            new_running: false,
            reachable: true,
            profile: PROFILE.to_owned(),
            twice: None,
        }
    }
}

#[derive(Default)]
struct State {
    machine: Machine,
    calls: Vec<Recorded>,
    /// Given out before the store is consulted.
    scripted: VecDeque<Result<Vec<u8>, TransportError>>,
    /// The last answer the stand-in made itself.
    answered: Vec<u8>,
    /// How often the stores of the profile were looked at.
    stores_looked_at: u32,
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

    /// Changes what the computer is like.
    pub fn set(&self, change: impl FnOnce(&mut Machine)) {
        change(&mut self.state().machine);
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

    /// The last answer made from the store, as text.
    pub fn last_answer(&self) -> String {
        String::from_utf8_lossy(&self.state().answered).into_owned()
    }

    pub fn stores_looked_at(&self) -> u32 {
        self.state().stores_looked_at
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

    /// What the fixed script would answer on this computer, in the script's order of checks.
    fn answer(&self, state: &mut State, variables: &[(String, String); 3]) -> Vec<u8> {
        let [(_, profile), (_, want_store), (_, want_folder)] = variables;
        let machine = &state.machine;
        if !machine.classic_running {
            return error_answer(if machine.new_running {
                "new-outlook"
            } else {
                "not-running"
            });
        }
        if !machine.reachable {
            return error_answer("not-reachable");
        }
        if *profile != hex(&machine.profile) {
            return error_answer("profile-mismatch");
        }
        state.stores_looked_at += 1;
        let store = &self.0.store;
        let mut matching: Vec<&String> = store
            .accounts
            .iter()
            .filter(|account| fingerprint(account) == *want_store)
            .collect();
        if let Some(twice) = &state.machine.twice {
            matching.extend(store.accounts.iter().filter(|account| *account == twice));
        }
        let account = match matching.as_slice() {
            [] => return error_answer("store-missing"),
            [account] => account.as_str(),
            _ => return error_answer("store-ambiguous"),
        };
        let found = store
            .mailboxes
            .iter()
            .find(|(a, m)| a == account && folder_id(a, m) == *want_folder);
        let Some((_, mailbox)) = found else {
            return error_answer("folder-missing");
        };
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
            .filter(|m| m.account == account && m.mailbox == *mailbox)
            .map(|m| {
                line(
                    &native(ranks[m.label.as_str()]),
                    m.received_ms(),
                    Some(&m.subject),
                    m.name.as_deref(),
                    m.address.as_ref().map(|_| "SMTP"),
                    m.address.as_deref(),
                )
            })
            .collect();
        if lines.len() > 5_000 {
            return error_answer("too-many");
        }
        ok_answer(&lines)
    }
}

impl Transport for StandIn {
    fn run(&self, script: &FixedScript, target: &Target<'_>) -> Result<Vec<u8>, TransportError> {
        let variables = target
            .variables()
            .map(|(name, value)| (name.to_owned(), value));
        let mut state = self.state();
        state.calls.push(Recorded {
            script: script.text(),
            variables: variables.clone(),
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
        match state.scripted.pop_front() {
            Some(scripted) => scripted,
            None => {
                let answer = self.answer(&mut state, &variables);
                state.answered.clone_from(&answer);
                Ok(answer)
            }
        }
    }
}

/// An identifier source under which the fixtures' tied pair sorts by label.
pub struct Ascending;

/// The reverse of [`Ascending`].
pub struct Descending;

impl IdSource for Ascending {
    fn digest(&self, _store: &str, _folder: &str, native: &str) -> u64 {
        let number: u64 = native[native.len() - 8..]
            .parse()
            .expect("a stand-in identifier");
        (number << 32) | 0xabcd
    }
}

impl IdSource for Descending {
    fn digest(&self, store: &str, folder: &str, native: &str) -> u64 {
        u64::MAX - Ascending.digest(store, folder, native)
    }
}

/// The provider over this stand-in for the profile of this name.
pub fn providing_for(stand_in: StandIn, profile: &str) -> (OutlookProvider<StandIn>, StandIn) {
    let profile = Profile::parse(profile).expect("a profile");
    let provider = OutlookProvider::new(stand_in.clone(), ProcessKey::new(), profile);
    (provider, stand_in)
}

pub fn profile() -> Profile {
    Profile::parse(PROFILE).expect("a profile")
}

/// The Outlook provider over the stand-in, for the contract suite.
pub struct Outlook<I>(pub fn() -> I);

impl<I: IdSource> ProviderUnderTest for Outlook<I> {
    type Provider = OutlookProvider<StandIn, I>;
    const OWN_IDS: bool = true;

    fn binding(account: &str, mailbox: &str) -> (String, String) {
        binding_values(account, mailbox)
    }

    fn build(&self, store: &ContractStore) -> Self::Provider {
        OutlookProvider::new(StandIn::over(store.clone()), (self.0)(), profile())
    }

    fn calls(provider: &Self::Provider) -> u64 {
        provider.calls()
    }
}

/// The fixtures behind the stand-in, with the product's identifiers, and a handle on it.
pub fn provider() -> (OutlookProvider<StandIn>, StandIn) {
    providing(StandIn::fixtures())
}

pub fn providing(stand_in: StandIn) -> (OutlookProvider<StandIn>, StandIn) {
    let provider = OutlookProvider::new(stand_in.clone(), ProcessKey::new(), profile());
    (provider, stand_in)
}
