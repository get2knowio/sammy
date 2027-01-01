//! The core's read request, grants, dispatch and preview (scenario-matrix.md §2, rows K01 to
//! K30). Each row builds its own engine, call and spy, and uses only the public interface.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;

use sammy_core::{
    Authorized, BindingDraft, Call, Caller, ClaimedMetadata, Decision, DeviceId, Engine, Field,
    ForOwner, Grant, HostState, MailError, MailProvider, MessageBody, MessageId, MessageSummary,
    Moment, Operation, OsPermission, Outcome, PendingApproval, Permit, Policy, PolicyDraft,
    PolicyError, PreviewError, ProviderCapabilities, ProviderSupport, RawArguments, RawValue,
    ReadRequest, ReadResult, Reason, ReceivedAt, Replacement, Request, RuleDraft, SearchRequest,
    SearchResult, Sender, VerifiedCaller,
};

const PERSONAL: &str = "personal-inbox";
const WORK: &str = "work-inbox";
const WANTED: &str = "p-receipt-06";
const T0: Moment = Moment::from_millis(1_000_000);

fn rule(id: &str, operation: &str, effect: &str, scope: &[&str]) -> RuleDraft {
    RuleDraft {
        id: id.to_owned(),
        operation: operation.to_owned(),
        effect: effect.to_owned(),
        mailboxes: (!scope.is_empty()).then(|| scope.iter().map(|a| (*a).to_owned()).collect()),
        note: None,
    }
}

fn policy(name: &str, revision: u64) -> Policy {
    let binding = |alias: &str, account: &str| BindingDraft {
        alias: alias.to_owned(),
        account: account.to_owned(),
        mailbox: "INBOX".to_owned(),
    };
    let search = || rule("search", "mail.search", "allow", &[PERSONAL]);
    let example = || {
        vec![
            search(),
            rule("read-asks", "mail.read", "ask", &[]),
            rule("never-send", "mail.send", "deny", &[]),
        ]
    };
    let (bindings, rules) = match name {
        "example" => (vec![binding(PERSONAL, "personal")], example()),
        "read-allow" => (
            vec![binding(PERSONAL, "personal")],
            vec![search(), rule("read", "mail.read", "allow", &[])],
        ),
        "read-both" => (
            vec![binding(PERSONAL, "personal"), binding(WORK, "work")],
            vec![rule("read-asks", "mail.read", "ask", &[])],
        ),
        "no-read" => (vec![binding(PERSONAL, "personal")], vec![search()]),
        "ask-work" => (
            vec![binding(PERSONAL, "personal"), binding(WORK, "work")],
            vec![search(), rule("ask-work", "mail.search", "ask", &[WORK])],
        ),
        "empty" => (vec![], vec![]),
        other => panic!("no policy named {other}"),
    };
    Policy::new(PolicyDraft {
        revision,
        profile: "local".to_owned(),
        bindings,
        rules,
        remote_rules: Vec::new(),
        owner_scope: None,
    })
    .expect("a test policy is valid")
}

fn engine(name: &str) -> Engine {
    Engine::new(
        DeviceId::parse("test-device").expect("an identifier"),
        policy(name, 1),
    )
}

/// Everything a `Call` borrows.
struct Data {
    caller: Caller,
    claimed: ClaimedMetadata,
    operation: &'static str,
    arguments: RawArguments,
    host: HostState,
}

fn text_arguments(entries: &[(&str, &str)]) -> RawArguments {
    let mut arguments = RawArguments::new();
    for (key, value) in entries {
        arguments.insert((*key).to_owned(), RawValue::Text((*value).to_owned()));
    }
    arguments
}

fn host(os: OsPermission, search: ProviderSupport, read: ProviderSupport) -> HostState {
    HostState {
        os_permission: os,
        capabilities: ProviderCapabilities::new(search).with_read(read),
    }
}

fn ready() -> HostState {
    use ProviderSupport::Supported;
    host(OsPermission::Granted, Supported, Supported)
}

impl Data {
    /// The default read `DR`.
    fn read() -> Self {
        Self::read_of(PERSONAL, WANTED)
    }

    fn read_of(mailbox: &str, id: &str) -> Self {
        Self {
            caller: Caller::Verified(VerifiedCaller::local_endpoint()),
            claimed: ClaimedMetadata::none(),
            operation: "mail.read",
            arguments: text_arguments(&[("mailbox", mailbox), ("id", id)]),
            host: ready(),
        }
    }

    fn search(mailbox: &str) -> Self {
        let mut arguments = text_arguments(&[("mailbox", mailbox), ("subject_contains", "x")]);
        arguments.insert("limit".to_owned(), RawValue::Number(5.0));
        Self {
            operation: "mail.search",
            arguments,
            ..Self::read()
        }
    }

    fn call(&self) -> Call<'_> {
        Call {
            caller: &self.caller,
            claimed: &self.claimed,
            operation: self.operation,
            arguments: &self.arguments,
            host: &self.host,
        }
    }
}

fn summary(id: &str) -> MessageSummary {
    MessageSummary::new(
        MessageId::parse(id).expect("an identifier"),
        Sender::new(Some("Shop".to_owned()), None),
        "a receipt".to_owned(),
        ReceivedAt::parse("2026-11-05T18:30:00Z").expect("a time"),
    )
}

/// Counts each entry and answers as scripted. `returns` is the identifier of what it gives back.
struct Spy {
    reads: AtomicU64,
    previews: AtomicU64,
    searches: AtomicU64,
    returns: Option<&'static str>,
    fails: Option<MailError>,
}

impl Spy {
    fn new() -> Self {
        Self {
            reads: AtomicU64::new(0),
            previews: AtomicU64::new(0),
            searches: AtomicU64::new(0),
            returns: None,
            fails: None,
        }
    }

    fn returning(id: &'static str) -> Self {
        Self {
            returns: Some(id),
            ..Self::new()
        }
    }

    fn failing(error: MailError) -> Self {
        Self {
            fails: Some(error),
            ..Self::new()
        }
    }

    fn reads(&self) -> u64 {
        self.reads.load(Ordering::SeqCst)
    }

    fn previews(&self) -> u64 {
        self.previews.load(Ordering::SeqCst)
    }

    fn searches(&self) -> u64 {
        self.searches.load(Ordering::SeqCst)
    }
}

impl MailProvider for Spy {
    fn search(&self, _: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.searches.fetch_add(1, Ordering::SeqCst);
        self.fails
            .map_or_else(|| Ok(SearchResult::new(Vec::new())), Err)
    }

    fn read(&self, given: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.fails {
            return Err(error);
        }
        let id = self
            .returns
            .unwrap_or_else(|| given.request().id().as_str());
        Ok(ReadResult::new(
            summary(id),
            MessageBody::new("synthetic body".to_owned()),
        ))
    }

    fn preview(&self, given: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.previews.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.fails {
            return Err(error);
        }
        assert!(!given.binding().account().is_empty());
        let id = self
            .returns
            .unwrap_or_else(|| given.request().id().as_str());
        Ok(summary(id))
    }
}

fn ask(engine: &Engine, data: &Data) -> PendingApproval {
    match engine.decide(data.call()) {
        Decision::Ask(pending) => pending,
        other => panic!("expected an ask, got {other:?}"),
    }
}

fn allow(engine: &Engine, data: &Data) -> Permit {
    match engine.decide(data.call()) {
        Decision::Allow(permit) => permit,
        other => panic!("expected an allow, got {other:?}"),
    }
}

fn denied(engine: &Engine, data: &Data) -> Reason {
    match engine.decide(data.call()) {
        Decision::Deny(denial) => denial.reason(),
        other => panic!("expected a deny, got {other:?}"),
    }
}

fn grant(engine: &Engine, data: &Data, now: Moment) -> Grant {
    engine
        .approve(ask(engine, data), now)
        .expect("a current request is approved")
}

fn redeem(engine: &Engine, grant: Grant, data: &Data, now: Moment, provider: &Spy) -> Outcome {
    match engine.redeem(grant, data.call(), now) {
        Ok(dispatch) => dispatch.run(provider),
        Err(denial) => Outcome::Refused(denial),
    }
}

fn refused(outcome: &Outcome) -> Reason {
    match outcome {
        Outcome::Refused(denial) => denial.reason(),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn after(moment: Moment, millis: u64) -> Moment {
    Moment::from_millis(moment.as_millis() + millis)
}

fn invalid_policy() -> Result<Policy, PolicyError> {
    Policy::new(PolicyDraft {
        revision: 0,
        profile: "local".to_owned(),
        bindings: Vec::new(),
        rules: Vec::new(),
        remote_rules: Vec::new(),
        owner_scope: None,
    })
}

#[test]
fn k01_a_read_asks() {
    let engine = engine("example");
    let pending = ask(&engine, &Data::read());
    let Request::Read(request) = pending.request() else {
        panic!("the request is a read");
    };
    assert_eq!(request.mailbox().as_str(), PERSONAL);
    assert_eq!(request.id().as_str(), WANTED);
    assert_eq!(pending.request().operation(), Operation::MailRead);
    assert_eq!(pending.binding().account(), "personal");
    assert_eq!(pending.binding().mailbox(), "INBOX");
    assert!(engine.is_current(&pending));
}

#[test]
fn k02_a_read_allowed_outright() {
    let engine = engine("read-allow");
    let spy = Spy::new();
    let outcome = engine.execute(allow(&engine, &Data::read()), &spy);
    let Outcome::Read(result) = outcome else {
        panic!("not read");
    };
    assert_eq!(result.message().id().as_str(), WANTED);
    assert_eq!(result.body().text(), "synthetic body");
    assert!(!result.body().truncated());
    assert_eq!(spy.reads(), 1);
}

#[test]
fn k03_the_order_of_validation() {
    let engine = engine("example");
    let field = |arguments: RawArguments| {
        let data = Data {
            arguments,
            ..Data::read()
        };
        match denied(&engine, &data) {
            Reason::InvalidRequest(field) => field,
            other => panic!("not invalid: {other}"),
        }
    };
    let mut number = text_arguments(&[("mailbox", PERSONAL)]);
    number.insert("id".to_owned(), RawValue::Number(7.0));
    assert_eq!(
        field(text_arguments(&[("x", "y"), ("mailbox", "Bad Alias")])),
        Field::UnknownField
    );
    assert_eq!(
        field(text_arguments(&[("mailbox", "Bad Alias")])),
        Field::Mailbox
    );
    assert_eq!(field(text_arguments(&[("mailbox", PERSONAL)])), Field::Id);
    assert_eq!(field(number), Field::Id);
    assert_eq!(
        field(text_arguments(&[
            ("mailbox", PERSONAL),
            ("id", "has space")
        ])),
        Field::Id
    );
}

#[test]
fn k04_the_host_state_at_the_decision() {
    use ProviderSupport::{Supported, Unsupported};
    let engine = engine("example");
    let mut data = Data::read();
    data.host = host(OsPermission::Granted, Supported, Unsupported);
    assert_eq!(denied(&engine, &data), Reason::Unsupported);
    // A host that says nothing about reading does not support it.
    data.host.capabilities = ProviderCapabilities::new(Supported);
    assert_eq!(denied(&engine, &data), Reason::Unsupported);
    data.host = host(OsPermission::Missing, Supported, Supported);
    assert_eq!(denied(&engine, &data), Reason::PermissionRequired);
}

#[test]
fn k05_not_granted_and_reserved() {
    assert_eq!(
        denied(&engine("no-read"), &Data::read()),
        Reason::OperationNotGranted
    );
    for (name, reason) in [
        ("example", Reason::OperationDenied),
        ("read-allow", Reason::OperationNotGranted),
        ("empty", Reason::OperationNotGranted),
    ] {
        let data = Data {
            operation: "mail.send",
            ..Data::read()
        };
        assert_eq!(denied(&engine(name), &data), reason, "{name}");
    }
}

#[test]
fn k06_listing() {
    let caller = Caller::Verified(VerifiedCaller::local_endpoint());
    let listed = |name| engine(name).visible_operations(&caller);
    assert_eq!(
        listed("example"),
        [Operation::MailSearch, Operation::MailRead]
    );
    assert_eq!(listed("no-read"), [Operation::MailSearch]);
    assert_eq!(listed("empty"), []);
}

#[test]
fn k07_an_approval_yields_a_grant() {
    let engine = engine("example");
    let spy = Spy::new();
    let pending = ask(&engine, &Data::read());
    let provenance = pending.provenance().clone();
    let grant = engine.approve(pending, T0).expect("a grant");
    assert_eq!(grant.expires_at(), after(T0, 30_000));
    assert_eq!(Grant::LIFETIME_MS, 30_000);
    assert_eq!(grant.operation(), Operation::MailRead);
    assert_eq!(*grant.provenance(), provenance);
    assert_eq!(spy.reads() + spy.previews(), 0);
}

#[test]
fn k08_one_approval_one_read() {
    let engine = engine("example");
    let data = Data::read();
    let spy = Spy::new();
    let outcome = redeem(
        &engine,
        grant(&engine, &data, T0),
        &data,
        after(T0, 1),
        &spy,
    );
    assert!(matches!(outcome, Outcome::Read(_)), "{outcome:?}");
    assert_eq!(spy.reads(), 1);
}

#[test]
fn k09_another_message_is_not_released() {
    let engine = engine("example");
    let data = Data::read();
    let spy = Spy::returning("p-receipt-05");
    let outcome = redeem(&engine, grant(&engine, &data, T0), &data, T0, &spy);
    assert!(matches!(
        outcome,
        Outcome::Failed(MailError::ProviderFailure)
    ));
    assert_eq!(spy.reads(), 1);
}

#[test]
fn k10_provider_errors() {
    for error in [MailError::UnknownMessage, MailError::Unavailable] {
        let engine = engine("example");
        let data = Data::read();
        let spy = Spy::failing(error);
        let outcome = redeem(&engine, grant(&engine, &data, T0), &data, T0, &spy);
        assert!(matches!(outcome, Outcome::Failed(found) if found == error));
        assert_eq!(spy.reads(), 1);
    }
}

#[test]
fn k11_an_asked_search() {
    let engine = engine("ask-work");
    let data = Data::search(WORK);
    let spy = Spy::new();
    let outcome = redeem(&engine, grant(&engine, &data, T0), &data, T0, &spy);
    assert!(matches!(outcome, Outcome::Served(_)));
    assert_eq!((spy.searches(), spy.reads()), (1, 0));
}

#[test]
fn k12_preview() {
    let mut engine = engine("example");
    let data = Data::read();
    let spy = Spy::new();
    let pending = ask(&engine, &data);
    let preview = engine.preview(&pending, &spy).expect("a preview");
    assert_eq!(preview.message().id().as_str(), WANTED);
    // The pending request was borrowed: it can still be approved.
    assert!(engine.approve(pending, T0).is_ok());
    assert_eq!((spy.previews(), spy.reads()), (1, 0));

    let stale = ask(&engine, &data);
    engine.replace::<PolicyError>(Ok(policy("example", 2)));
    let spy = Spy::new();
    match engine.preview(&stale, &spy) {
        Err(PreviewError::Refused(denial)) => assert_eq!(denial.reason(), Reason::PolicyChanged),
        other => panic!("{other:?}"),
    }
    assert_eq!(spy.previews(), 0);

    let engine = self::engine("ask-work");
    let search = ask(&engine, &Data::search(WORK));
    assert!(matches!(
        engine.preview(&search, &spy),
        Err(PreviewError::NotARead)
    ));
    assert_eq!(spy.previews(), 0);

    let engine = self::engine("example");
    let other = Spy::returning("p-receipt-05");
    assert!(matches!(
        engine.preview(&ask(&engine, &data), &other),
        Err(PreviewError::Failed(MailError::ProviderFailure))
    ));
    assert_eq!((other.previews(), other.reads()), (1, 0));
}

/// The outcome and the reads of a grant made at `approved` and redeemed `at`.
fn redeemed_at(approved: Moment, at: Moment) -> (Outcome, u64) {
    let engine = engine("example");
    let data = Data::read();
    let spy = Spy::new();
    let outcome = redeem(&engine, grant(&engine, &data, approved), &data, at, &spy);
    (outcome, spy.reads())
}

#[test]
fn k13_one_instant_before_expiry() {
    let (outcome, reads) = redeemed_at(T0, after(T0, Grant::LIFETIME_MS - 1));
    assert!(matches!(outcome, Outcome::Read(_)), "{outcome:?}");
    assert_eq!(reads, 1);
}

#[test]
fn k14_at_expiry() {
    let (outcome, reads) = redeemed_at(T0, after(T0, Grant::LIFETIME_MS));
    assert_eq!(refused(&outcome), Reason::GrantExpired);
    assert_eq!(reads, 0);
}

#[test]
fn k15_far_after_and_without_overflow() {
    let (outcome, reads) = redeemed_at(T0, after(T0, 1_000_000_000));
    assert_eq!(refused(&outcome), Reason::GrantExpired);
    assert_eq!(reads, 0);

    let end = Moment::from_millis(u64::MAX);
    let engine = engine("example");
    let data = Data::read();
    let grant = grant(&engine, &data, Moment::from_millis(u64::MAX - 1));
    assert_eq!(grant.expires_at(), end);
    let spy = Spy::new();
    let outcome = redeem(&engine, grant, &data, end, &spy);
    assert_eq!(refused(&outcome), Reason::GrantExpired);
    assert_eq!(spy.reads(), 0);
}

/// Approves `DR` under `policy` and redeems with `other`: the reason, reads and searches.
fn mismatched(name: &str, other: &Data) -> (Reason, u64, u64) {
    let engine = engine(name);
    let spy = Spy::new();
    let outcome = redeem(&engine, grant(&engine, &Data::read(), T0), other, T0, &spy);
    (refused(&outcome), spy.reads(), spy.searches())
}

#[test]
fn k16_bound_to_the_message() {
    let other = Data::read_of(PERSONAL, "p-receipt-05");
    assert_eq!(mismatched("example", &other), (Reason::GrantMismatch, 0, 0));
}

#[test]
fn k17_bound_to_the_mailbox() {
    let other = Data::read_of(WORK, WANTED);
    assert_eq!(
        mismatched("read-both", &other),
        (Reason::GrantMismatch, 0, 0)
    );
}

#[test]
fn k18_bound_to_the_operation() {
    assert_eq!(
        mismatched("example", &Data::search(PERSONAL)),
        (Reason::GrantMismatch, 0, 0)
    );
    // The same arguments under another operation name.
    let other = Data {
        operation: "mail.send",
        ..Data::read()
    };
    assert_eq!(mismatched("example", &other), (Reason::GrantMismatch, 0, 0));
}

#[test]
fn k19_bound_to_the_caller() {
    let other = Data {
        caller: Caller::Unknown,
        ..Data::read()
    };
    assert_eq!(mismatched("example", &other), (Reason::GrantMismatch, 0, 0));
}

#[test]
fn k20_claims_are_not_read() {
    let engine = engine("example");
    let spy = Spy::new();
    let grant = grant(&engine, &Data::read(), T0);
    let other = Data {
        claimed: ClaimedMetadata::new(Some("owner".to_owned()), Some("9".to_owned())),
        ..Data::read()
    };
    assert!(matches!(
        redeem(&engine, grant, &other, T0, &spy),
        Outcome::Read(_)
    ));
    assert_eq!(spy.reads(), 1);
}

#[test]
fn k21_the_host_state_at_redemption() {
    use ProviderSupport::{Supported, Unsupported};
    for (host_state, reason) in [
        (
            host(OsPermission::Granted, Supported, Unsupported),
            Reason::Unsupported,
        ),
        (
            host(OsPermission::Missing, Supported, Supported),
            Reason::PermissionRequired,
        ),
    ] {
        let other = Data {
            host: host_state,
            ..Data::read()
        };
        assert_eq!(mismatched("example", &other), (reason, 0, 0));
    }
}

#[test]
fn k22_bound_to_the_engine() {
    let first = engine("example");
    let second = engine("example");
    let data = Data::read();
    let spy = Spy::new();
    let outcome = redeem(&second, grant(&first, &data, T0), &data, T0, &spy);
    assert_eq!(refused(&outcome), Reason::PolicyChanged);
    assert_eq!(spy.reads(), 0);
    // Nor will another engine approve what it did not ask.
    let pending = ask(&first, &data);
    assert!(second.approve(pending, T0).is_err());
}

#[test]
fn k23_a_stale_pending_request() {
    let mut engine = engine("example");
    let pending = ask(&engine, &Data::read());
    engine.replace::<PolicyError>(Ok(policy("example", 2)));
    let denial = engine.approve(pending, T0).expect_err("stale");
    assert_eq!(denial.reason(), Reason::PolicyChanged);
}

#[test]
fn k24_one_grant_and_many_threads() {
    const THREADS: usize = 32;
    let engine = engine("example");
    let data = Data::read();
    for repetition in 0..200 {
        let spy = Spy::new();
        let shared = Mutex::new(Some(grant(&engine, &data, T0)));
        let barrier = Barrier::new(THREADS);
        let read = AtomicU64::new(0);
        thread::scope(|scope| {
            for _ in 0..THREADS {
                scope.spawn(|| {
                    barrier.wait();
                    let taken = shared.lock().expect("not poisoned").take();
                    if let Some(grant) = taken {
                        let outcome = redeem(&engine, grant, &data, T0, &spy);
                        assert!(matches!(outcome, Outcome::Read(_)), "{outcome:?}");
                        read.fetch_add(1, Ordering::SeqCst);
                    }
                });
            }
        });
        assert_eq!(read.load(Ordering::SeqCst), 1, "repetition {repetition}");
        assert_eq!(spy.reads(), 1, "repetition {repetition}");
    }
}

#[test]
fn k25_replaced_before_redemption() {
    let mut engine = engine("example");
    let data = Data::read();
    let spy = Spy::new();
    let grant = grant(&engine, &data, T0);
    engine.replace::<PolicyError>(Ok(policy("example", 2)));
    let outcome = redeem(&engine, grant, &data, T0, &spy);
    assert_eq!(refused(&outcome), Reason::PolicyChanged);
    assert_eq!(spy.reads(), 0);
}

#[test]
fn k26_locked_before_redemption() {
    let mut engine = engine("example");
    let data = Data::read();
    let spy = Spy::new();
    let grant = grant(&engine, &data, T0);
    assert_eq!(engine.lock(), Replacement::Locked);
    assert_eq!(denied(&engine, &data), Reason::PolicyUnavailable);
    assert!(matches!(
        engine.replace::<PolicyError>(Ok(policy("example", 1))),
        Replacement::Installed(_)
    ));
    let outcome = redeem(&engine, grant, &data, T0, &spy);
    assert_eq!(refused(&outcome), Reason::PolicyChanged);
    assert_eq!(spy.reads(), 0);
}

#[test]
fn k27_an_unchanged_policy_changes_nothing() {
    let mut engine = engine("example");
    let data = Data::read();
    let spy = Spy::new();
    let grant = grant(&engine, &data, T0);
    assert_eq!(
        engine.replace::<PolicyError>(Ok(policy("example", 1))),
        Replacement::Unchanged
    );
    assert!(matches!(
        redeem(&engine, grant, &data, T0, &spy),
        Outcome::Read(_)
    ));
    assert_eq!(spy.reads(), 1);
}

#[test]
fn k28_begun_then_revoked() {
    let mut engine = engine("read-allow");
    let spy = Spy::new();
    let dispatch = engine
        .begin(allow(&engine, &Data::read()))
        .expect("a live permit");
    engine.lock();
    assert_eq!(refused(&dispatch.run(&spy)), Reason::PolicyChanged);
    assert_eq!((spy.reads(), spy.searches()), (0, 0));
    // And a permit decided before cannot be begun.
    engine.replace::<PolicyError>(Ok(policy("read-allow", 2)));
    let permit = allow(&engine, &Data::read());
    engine.lock();
    let denial = engine.begin(permit).expect_err("void");
    assert_eq!(denial.reason(), Reason::PolicyChanged);
}

/// Changes the engine from inside the provider call.
struct Revoking {
    engine: Arc<Mutex<Engine>>,
    change: fn(&mut Engine),
    reads: AtomicU64,
    searches: AtomicU64,
    previews: AtomicU64,
}

impl Revoking {
    fn new(engine: &Arc<Mutex<Engine>>, change: fn(&mut Engine)) -> Self {
        Self {
            engine: Arc::clone(engine),
            change,
            reads: AtomicU64::new(0),
            searches: AtomicU64::new(0),
            previews: AtomicU64::new(0),
        }
    }

    fn apply(&self) {
        (self.change)(&mut self.engine.lock().expect("not poisoned"));
    }
}

impl MailProvider for Revoking {
    fn search(&self, _: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.searches.fetch_add(1, Ordering::SeqCst);
        self.apply();
        Ok(SearchResult::new(vec![summary(WANTED)]))
    }

    fn read(&self, _: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.apply();
        Ok(ReadResult::new(
            summary(WANTED),
            MessageBody::new("synthetic body".to_owned()),
        ))
    }

    fn preview(&self, _: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.previews.fetch_add(1, Ordering::SeqCst);
        self.apply();
        Ok(summary(WANTED))
    }
}

/// Dispatches under `name`, the provider applying `change` while it runs. The engine's lock is
/// not held across the call.
fn changed_during(name: &str, data: &Data, change: fn(&mut Engine)) -> (Outcome, u64, u64) {
    let engine = Arc::new(Mutex::new(engine(name)));
    let provider = Revoking::new(&engine, change);
    let dispatch = {
        let engine = engine.lock().expect("not poisoned");
        let permit = allow(&engine, data);
        engine.begin(permit).expect("a live permit")
    };
    let outcome = dispatch.run(&provider);
    (
        outcome,
        provider.reads.load(Ordering::SeqCst),
        provider.searches.load(Ordering::SeqCst),
    )
}

#[test]
fn k29_revoked_during_the_provider_call() {
    let (outcome, reads, _) = changed_during("read-allow", &Data::read(), |engine| {
        engine.lock();
    });
    let Outcome::Suppressed(denial) = outcome else {
        panic!("not suppressed: {outcome:?}");
    };
    assert_eq!(denial.reason(), Reason::PolicyChanged);
    assert_eq!(reads, 1);
}

/// K12, with the change while the provider looks the message up and nothing holding the engine.
#[test]
fn k12_revoked_during_a_preview() {
    let engine = Arc::new(Mutex::new(engine("example")));
    let pending = ask(&engine.lock().expect("not poisoned"), &Data::read());
    let provider = Revoking::new(&engine, |engine| {
        engine.lock();
    });
    for _ in 0..2 {
        match pending.preview(&provider) {
            Err(PreviewError::Refused(denial)) => {
                assert_eq!(denial.reason(), Reason::PolicyChanged);
            }
            other => panic!("{other:?}"),
        }
        // The second time it is stale at the start, and the provider is not asked again.
        assert_eq!(provider.previews.load(Ordering::SeqCst), 1);
    }
    assert_eq!(provider.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn k30_a_failed_load() {
    let mut engine = engine("example");
    let data = Data::read();
    let spy = Spy::new();
    let grant = grant(&engine, &data, T0);
    engine.replace(invalid_policy());
    let outcome = redeem(&engine, grant, &data, T0, &spy);
    assert_eq!(refused(&outcome), Reason::PolicyChanged);
    assert_eq!(spy.reads(), 0);

    let (outcome, _, searches) = changed_during("read-allow", &Data::search(PERSONAL), |engine| {
        engine.replace(invalid_policy());
    });
    assert!(matches!(outcome, Outcome::Suppressed(_)), "{outcome:?}");
    assert_eq!(searches, 1);
}
