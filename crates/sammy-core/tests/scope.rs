//! The owner scope in the core (spec 015): the policy clause (SP04 to SP09), what a provider
//! is handed, the kind check (SF01 to SF03, SF07, SF08), the recheck before release (SC01 to
//! SC06) and a change of scope (ST04 to ST06). Public interface only, so that `engine.rs`
//! needs no child module.

use std::cell::{Cell, RefCell};
use std::sync::mpsc::{Receiver, Sender as Channel, channel};
use std::thread;

use sammy_core::{
    Authorized, BindingDraft, Call, Caller, ClaimedMetadata, CountRequest, Decision, DeviceId,
    Engine, ForOwner, HostState, ItemCount, Location, MailError, MailProvider, MarkerKind,
    MarkerSupport, MessageBody, MessageId, MessageSummary, Moment, OsPermission, Outcome,
    OwnerScope, OwnerScopeDraft, PendingApproval, Policy, PolicyDefect, PolicyDraft, PolicyError,
    PreviewError, ProviderCapabilities, ProviderSupport, RawArguments, RawValue, ReadRequest,
    ReadResult, Reason, ReceivedAt, Replacement, RuleDraft, SearchRequest, SearchResult, Sender,
    VerifiedCaller,
};

const MARKER: &str = "synthetic-marker-7f3a";

// ---------------------------------------------------------------------------------------------
// Drafts
// ---------------------------------------------------------------------------------------------

fn clause(kind: &str, marker: &str) -> Option<OwnerScopeDraft> {
    Some(OwnerScopeDraft {
        kind: kind.to_owned(),
        marker: marker.to_owned(),
    })
}

fn binding(alias: &str, account: &str, mailbox: &str) -> BindingDraft {
    BindingDraft {
        alias: alias.to_owned(),
        account: account.to_owned(),
        mailbox: mailbox.to_owned(),
    }
}

fn rule(id: &str, operation: &str, effect: &str, aliases: Option<&[&str]>) -> RuleDraft {
    RuleDraft {
        id: id.to_owned(),
        operation: operation.to_owned(),
        effect: effect.to_owned(),
        mailboxes: aliases.map(|a| a.iter().map(|a| (*a).to_owned()).collect()),
        note: None,
    }
}

/// One mailbox `AI`, bound to one alias, with a search allowed and a read with `read` effect.
fn draft(revision: u64, scope: Option<OwnerScopeDraft>, read: &str) -> PolicyDraft {
    PolicyDraft {
        revision,
        profile: "local".to_owned(),
        bindings: vec![binding("ai-box", "personal", "AI")],
        rules: vec![
            rule("search", "mail.search", "allow", Some(&["ai-box"])),
            rule("read", "mail.read", read, None),
        ],
        remote_rules: Vec::new(),
        owner_scope: scope,
    }
}

fn mark(revision: u64, read: &str) -> Policy {
    Policy::new(draft(revision, clause("mark", "ai-ok"), read)).expect("a valid policy")
}

fn engine(policy: Policy) -> Engine {
    Engine::new(
        DeviceId::parse("test-device").expect("an identifier"),
        policy,
    )
}

// ---------------------------------------------------------------------------------------------
// Calls and providers
// ---------------------------------------------------------------------------------------------

const BOTH: MarkerSupport = MarkerSupport {
    container: ProviderSupport::Supported,
    mark: ProviderSupport::Supported,
};

const NEITHER: MarkerSupport = MarkerSupport {
    container: ProviderSupport::Unsupported,
    mark: ProviderSupport::Unsupported,
};

fn host(markers: MarkerSupport) -> HostState {
    HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported)
            .with_read(ProviderSupport::Supported)
            .with_markers(markers),
    }
}

fn arguments(operation: &str) -> RawArguments {
    let mut arguments = RawArguments::new();
    arguments.insert("mailbox".to_owned(), RawValue::Text("ai-box".to_owned()));
    if operation == "mail.search" {
        arguments.insert(
            "subject_contains".to_owned(),
            RawValue::Text("invoice".to_owned()),
        );
        arguments.insert("limit".to_owned(), RawValue::Number(5.0));
    } else {
        arguments.insert("id".to_owned(), RawValue::Text("m1".to_owned()));
    }
    arguments
}

struct Request {
    caller: Caller,
    claimed: ClaimedMetadata,
    operation: &'static str,
    arguments: RawArguments,
    host: HostState,
}

impl Request {
    fn new(operation: &'static str, markers: MarkerSupport) -> Self {
        Self {
            caller: Caller::Verified(VerifiedCaller::local_endpoint()),
            claimed: ClaimedMetadata::none(),
            operation,
            arguments: arguments(operation),
            host: host(markers),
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

    fn decide(&self, engine: &Engine) -> Decision {
        engine.decide(self.call())
    }
}

/// What a provider says it saw on one item.
type Stamp = Option<(MarkerKind, &'static str)>;

const HONEST: Stamp = Some((MarkerKind::Mark, "ai-ok"));

fn summary(id: &str, stamp: Stamp) -> MessageSummary {
    let made = MessageSummary::new(
        MessageId::parse(id).expect("an ID"),
        Sender::new(None, None),
        "invoice".to_owned(),
        ReceivedAt::parse("2026-11-05T18:30:00Z").expect("a time"),
    );
    match stamp {
        Some((kind, text)) => made.observed(kind, text.to_owned()),
        None => made,
    }
}

/// Answers with the stamps it is told, and keeps the scope of each call.
#[derive(Default)]
struct Stub {
    stamps: Vec<Stamp>,
    calls: Cell<usize>,
    scopes: RefCell<Vec<Option<(MarkerKind, String)>>>,
    /// The account and mailbox of each count asked for.
    counted: RefCell<Vec<(String, String)>>,
}

impl Stub {
    fn new(stamps: &[Stamp]) -> Self {
        Self {
            stamps: stamps.to_vec(),
            ..Self::default()
        }
    }

    fn saw(&self, scope: Option<&OwnerScope>) {
        self.calls.set(self.calls.get() + 1);
        self.scopes
            .borrow_mut()
            .push(scope.map(|s| (s.kind(), s.marker().as_str().to_owned())));
    }
}

impl MailProvider for Stub {
    fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.saw(given.scope());
        let messages = self.stamps.iter().enumerate();
        Ok(SearchResult::new(
            messages
                .map(|(n, stamp)| summary(&format!("m{n}"), *stamp))
                .collect(),
        ))
    }

    fn read(&self, given: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.saw(given.scope());
        let stamp = self.stamps.first().copied().flatten();
        Ok(ReadResult::new(
            summary("m1", stamp),
            MessageBody::new("body".to_owned()),
        ))
    }

    fn preview(&self, given: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.saw(given.scope());
        Ok(summary("m1", self.stamps.first().copied().flatten()))
    }

    fn count(&self, given: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        self.saw(given.scope());
        self.counted.borrow_mut().push((
            given.binding().account().to_owned(),
            given.binding().mailbox().to_owned(),
        ));
        Ok(ItemCount::new(7))
    }
}

fn pending(engine: &Engine, markers: MarkerSupport) -> PendingApproval {
    match Request::new("mail.read", markers).decide(engine) {
        Decision::Ask(pending) => pending,
        other => panic!("asked, not {other:?}"),
    }
}

/// Runs one allowed call.
fn run(engine: &Engine, operation: &'static str, provider: &Stub) -> Outcome {
    match Request::new(operation, BOTH).decide(engine) {
        Decision::Allow(permit) => engine.execute(permit, provider),
        other => panic!("allowed, not {other:?}"),
    }
}

fn failed(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Failed(MailError::ProviderFailure))
}

// ---------------------------------------------------------------------------------------------
// SP04 to SP09: the clause
// ---------------------------------------------------------------------------------------------

fn refused(draft: PolicyDraft) -> PolicyError {
    Policy::new(draft).expect_err("refused")
}

fn scope_error(defect: PolicyDefect) -> PolicyError {
    PolicyError {
        defect,
        at: Location::OwnerScope,
    }
}

#[test]
fn sp04_an_unknown_kind_is_refused_at_the_scope() {
    for kind in ["folder", "Mark", "", "container ", MARKER] {
        let error = refused(draft(1, clause(kind, "ai-ok"), "ask"));
        assert_eq!(
            error,
            scope_error(PolicyDefect::BadOwnerScopeKind),
            "{kind:?}"
        );
        assert_eq!(
            error.to_string(),
            "invalid policy: bad_owner_scope_kind at the owner scope"
        );
    }
}

#[test]
fn sp05_a_marker_is_bounded_printable_text_kept_as_written() {
    let long = "é".repeat(257);
    for marker in ["", long.as_str(), "a\nb", "a\tb", "\u{7f}"] {
        let error = refused(draft(1, clause("mark", marker), "ask"));
        assert_eq!(
            error,
            scope_error(PolicyDefect::BadOwnerScopeMarker),
            "{marker:?}"
        );
        assert_eq!(
            error.to_string(),
            "invalid policy: bad_owner_scope_marker at the owner scope"
        );
    }
    let longest = "é".repeat(256);
    for marker in [longest.as_str(), "  AI ok  ", "a"] {
        let policy = Policy::new(draft(1, clause("mark", marker), "ask")).expect("valid");
        let scope = policy.owner_scope().expect("a scope");
        assert_eq!(scope.kind(), MarkerKind::Mark);
        assert_eq!(scope.marker().as_str(), marker);
    }
}

#[test]
fn sp06_the_marker_is_in_no_error_and_no_debug_text() {
    let errors = [
        refused(draft(1, clause(MARKER, "ai-ok"), "ask")),
        refused(draft(1, clause("mark", &format!("{MARKER}\n")), "ask")),
        refused(draft(1, clause("container", MARKER), "ask")),
    ];
    for error in errors {
        for printed in [error.to_string(), format!("{error:?}")] {
            assert!(!printed.contains(MARKER), "{printed}");
        }
    }

    let policy = Policy::new(draft(1, clause("mark", MARKER), "ask")).expect("valid");
    let scope = policy.owner_scope().expect("a scope").clone();
    let mut printed = vec![
        format!("{policy:?}"),
        format!("{scope:?}"),
        format!("{:?}", scope.marker()),
    ];
    let engine = engine(policy);
    let allowed = Request::new("mail.search", BOTH).decide(&engine);
    printed.push(format!("{allowed:?}"));
    let Decision::Allow(permit) = allowed else {
        panic!("allowed");
    };
    printed.push(format!("{permit:?}"));
    let dispatch = engine.begin(permit).expect("current");
    printed.push(format!("{dispatch:?}"));
    let waiting = pending(&engine, BOTH);
    printed.push(format!("{waiting:?}"));
    let grant = engine
        .approve(waiting, Moment::from_millis(1))
        .expect("current");
    printed.push(format!("{grant:?}"));
    for text in printed {
        assert!(!text.contains(MARKER), "{text}");
    }
}

#[test]
fn sp07_a_container_scope_binds_only_that_container() {
    let with = |kind: &str, bindings: Vec<BindingDraft>| {
        let mut draft = draft(1, clause(kind, "AI"), "ask");
        draft.rules.retain(|rule| rule.id == "read");
        draft.bindings = bindings;
        Policy::new(draft)
    };
    let outside = |index| {
        Some(PolicyError {
            defect: PolicyDefect::BindingOutsideOwnerScope,
            at: Location::Binding(index),
        })
    };
    let ai = || binding("ai-box", "personal", "AI");
    for other in ["INBOX", "ai", "Ai", "AI/Nested", "AI "] {
        let error = with("container", vec![ai(), binding("other", "personal", other)]).err();
        assert_eq!(error, outside(1), "{other:?}");
    }
    let error = with("container", vec![binding("inbox", "work", "INBOX"), ai()]).err();
    assert_eq!(error, outside(0));
    assert_eq!(
        error.map(|e| e.to_string()).as_deref(),
        Some("invalid policy: binding_outside_owner_scope at binding 0")
    );
    // Two accounts may both bind the marker's name.
    assert!(with("container", vec![ai(), binding("work-ai", "work", "AI")]).is_ok());
    // A mark puts no condition on a binding.
    assert!(with("mark", vec![ai(), binding("other", "personal", "INBOX")]).is_ok());
}

#[test]
fn sp08_the_order_of_the_checks_and_the_lock() {
    // A bad kind and a bad binding: the kind.
    let mut first = draft(1, clause("folder", "AI"), "ask");
    first.bindings = vec![binding("ai-box", "", "AI")];
    // A bad binding target and a binding outside the scope: the target.
    let mut second = draft(1, clause("container", "AI"), "ask");
    second.bindings = vec![binding("ai-box", "", "INBOX")];
    // A binding outside the scope and a bad rule: the binding.
    let mut third = draft(1, clause("container", "AI"), "ask");
    third.bindings = vec![binding("ai-box", "personal", "INBOX")];
    third.rules = vec![rule("BAD", "mail.read", "ask", None)];
    let cases = [
        (first, PolicyDefect::BadOwnerScopeKind, Location::OwnerScope),
        (second, PolicyDefect::BadBindingTarget, Location::Binding(0)),
        (
            third,
            PolicyDefect::BindingOutsideOwnerScope,
            Location::Binding(0),
        ),
    ];
    for (draft, defect, at) in cases {
        assert_eq!(refused(draft.clone()), PolicyError { defect, at });
        let mut engine = engine(mark(1, "allow"));
        assert_eq!(engine.replace(Policy::new(draft)), Replacement::Locked);
        let provider = Stub::new(&[HONEST]);
        for operation in ["mail.search", "mail.read"] {
            let Decision::Deny(denial) = Request::new(operation, BOTH).decide(&engine) else {
                panic!("denied");
            };
            assert_eq!(denial.reason(), Reason::PolicyUnavailable);
        }
        assert_eq!(provider.calls.get(), 0);
    }
}

#[test]
fn sp09_policies_that_differ_only_in_the_scope_are_not_equal() {
    let policy = |scope| Policy::new(draft(1, scope, "ask")).expect("valid");
    let mark = || clause("mark", "AI");
    assert!(policy(mark()) == policy(mark()));
    assert!(policy(None) == policy(None));
    for other in [None, clause("mark", "ai"), clause("container", "AI")] {
        assert!(policy(mark()) != policy(other));
    }
    assert!(policy(None).owner_scope().is_none());
}

// ---------------------------------------------------------------------------------------------
// What a provider is handed
// ---------------------------------------------------------------------------------------------

#[test]
fn a_provider_is_handed_the_scope_of_the_policy_on_search_read_and_preview() {
    let expected = Some((MarkerKind::Mark, "ai-ok".to_owned()));
    let engine = engine(mark(1, "ask"));
    let provider = Stub::new(&[HONEST]);
    assert!(matches!(
        run(&engine, "mail.search", &provider),
        Outcome::Served(_)
    ));
    let waiting = pending(&engine, BOTH);
    engine.preview(&waiting, &provider).expect("a preview");
    let grant = engine
        .approve(waiting, Moment::from_millis(1))
        .expect("current");
    let request = Request::new("mail.read", BOTH);
    let dispatch = engine
        .redeem(grant, request.call(), Moment::from_millis(2))
        .expect("redeemed");
    assert!(matches!(dispatch.run(&provider), Outcome::Read(_)));
    assert_eq!(
        *provider.scopes.borrow(),
        [expected.clone(), expected.clone(), expected]
    );
}

#[test]
fn without_a_scope_a_provider_is_handed_none() {
    let engine = engine(Policy::new(draft(1, None, "ask")).expect("valid"));
    let provider = Stub::new(&[None]);
    assert!(matches!(
        run(&engine, "mail.search", &provider),
        Outcome::Served(_)
    ));
    let waiting = pending(&engine, NEITHER);
    engine.preview(&waiting, &provider).expect("a preview");
    assert_eq!(*provider.scopes.borrow(), [None, None]);
}

// ---------------------------------------------------------------------------------------------
// SF01 to SF03, SF07, SF08: the kind check
// ---------------------------------------------------------------------------------------------

/// Support for the other kind only.
fn other_than(kind: &str) -> MarkerSupport {
    match kind {
        "mark" => MarkerSupport {
            mark: ProviderSupport::Unsupported,
            ..BOTH
        },
        _ => MarkerSupport {
            container: ProviderSupport::Unsupported,
            ..BOTH
        },
    }
}

fn unsupported(decision: Decision) -> bool {
    matches!(decision, Decision::Deny(denial) if denial.reason() == Reason::Unsupported)
}

#[test]
fn sf01_a_search_under_a_kind_the_provider_cannot_apply_is_unsupported() {
    for kind in ["mark", "container"] {
        let policy = Policy::new(draft(1, clause(kind, "AI"), "allow")).expect("valid");
        let engine = engine(policy);
        let request = Request::new("mail.search", other_than(kind));
        assert!(unsupported(request.decide(&engine)), "{kind}");
    }
}

#[test]
fn sf02_a_read_allowed_or_asked_is_unsupported_and_nobody_is_asked() {
    for read in ["allow", "ask"] {
        let engine = engine(mark(1, read));
        let request = Request::new("mail.read", other_than("mark"));
        assert!(unsupported(request.decide(&engine)), "{read}");
    }
}

#[test]
fn sf03_a_grant_is_refused_when_the_kind_is_no_longer_supported() {
    let engine = engine(mark(1, "ask"));
    let waiting = pending(&engine, BOTH);
    let grant = engine
        .approve(waiting, Moment::from_millis(1))
        .expect("current");
    let request = Request::new("mail.read", other_than("mark"));
    let refused = engine
        .redeem(grant, request.call(), Moment::from_millis(2))
        .expect_err("refused");
    assert_eq!(refused.reason(), Reason::Unsupported);
}

#[test]
fn sf07_what_the_rules_refuse_is_answered_as_today() {
    let mut draft = draft(1, clause("mark", "ai-ok"), "deny");
    draft.rules.retain(|rule| rule.id == "read");
    let engine = engine(Policy::new(draft).expect("valid"));
    let reason = |operation, markers| match Request::new(operation, markers).decide(&engine) {
        Decision::Deny(denial) => denial.reason(),
        other => panic!("denied, not {other:?}"),
    };
    for operation in ["mail.search", "mail.read"] {
        let today = reason(operation, BOTH);
        assert_ne!(today, Reason::Unsupported);
        assert_eq!(reason(operation, NEITHER), today, "{operation}");
    }
    assert_eq!(
        engine.visible_operations(&Caller::Verified(VerifiedCaller::local_endpoint())),
        []
    );
}

#[test]
fn sf08_a_host_that_says_nothing_about_markers_is_unsupported() {
    let said_nothing = HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported)
            .with_read(ProviderSupport::Supported),
    };
    for kind in ["mark", "container"] {
        let policy = Policy::new(draft(1, clause(kind, "AI"), "allow")).expect("valid");
        let engine = engine(policy);
        for operation in ["mail.search", "mail.read"] {
            let mut request = Request::new(operation, BOTH);
            request.host = said_nothing;
            assert!(unsupported(request.decide(&engine)), "{kind} {operation}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// SC01 to SC06: the recheck before release
// ---------------------------------------------------------------------------------------------

#[test]
fn sc01_a_search_whose_provider_ignores_the_scope_releases_nothing() {
    let engine = engine(mark(1, "allow"));
    let outcome = run(&engine, "mail.search", &Stub::new(&[None, None]));
    assert!(failed(&outcome), "{outcome:?}");
}

#[test]
fn sc02_one_item_of_five_without_an_observation_refuses_the_whole_answer() {
    let engine = engine(mark(1, "allow"));
    let stamps = [HONEST, HONEST, HONEST, HONEST, None];
    for at in 0..stamps.len() {
        let mut moved = stamps;
        moved.swap(at, stamps.len() - 1);
        let outcome = run(&engine, "mail.search", &Stub::new(&moved));
        assert!(failed(&outcome), "{at}: {outcome:?}");
    }
    assert!(matches!(
        run(&engine, "mail.search", &Stub::new(&[HONEST; 5])),
        Outcome::Served(result) if result.messages().len() == 5
    ));
}

const WRONG: [Stamp; 3] = [
    Some((MarkerKind::Mark, "ai-other")),
    Some((MarkerKind::Mark, "AI-OK")),
    Some((MarkerKind::Container, "ai-ok")),
];

#[test]
fn sc03_items_stamped_with_another_marker_or_kind_are_refused() {
    let engine = engine(mark(1, "allow"));
    for wrong in WRONG {
        let outcome = run(&engine, "mail.search", &Stub::new(&[HONEST, wrong]));
        assert!(failed(&outcome), "{wrong:?}: {outcome:?}");
    }
}

#[test]
fn sc04_a_read_without_a_true_observation_releases_no_body() {
    let engine = engine(mark(1, "allow"));
    for stamp in [None].into_iter().chain(WRONG) {
        let outcome = run(&engine, "mail.read", &Stub::new(&[stamp]));
        assert!(failed(&outcome), "{stamp:?}: {outcome:?}");
    }
    assert!(matches!(
        run(&engine, "mail.read", &Stub::new(&[HONEST])),
        Outcome::Read(_)
    ));
}

#[test]
fn sc05_a_preview_without_a_true_observation_is_a_provider_failure() {
    let engine = engine(mark(1, "ask"));
    let waiting = pending(&engine, BOTH);
    for stamp in [None].into_iter().chain(WRONG) {
        let error = engine
            .preview(&waiting, &Stub::new(&[stamp]))
            .expect_err("refused");
        assert!(
            matches!(error, PreviewError::Failed(MailError::ProviderFailure)),
            "{stamp:?}: {error:?}"
        );
    }
    engine
        .preview(&waiting, &Stub::new(&[HONEST]))
        .expect("a true stamp is shown");
}

#[test]
fn sc06_without_a_scope_observations_are_ignored() {
    let engine = engine(Policy::new(draft(1, None, "allow")).expect("valid"));
    for stamps in [[None, None], [HONEST, None], [WRONG[0], WRONG[2]]] {
        assert!(matches!(
            run(&engine, "mail.search", &Stub::new(&stamps)),
            Outcome::Served(result) if result.messages().len() == 2
        ));
        assert!(matches!(
            run(&engine, "mail.read", &Stub::new(&stamps)),
            Outcome::Read(_)
        ));
    }
}

// ---------------------------------------------------------------------------------------------
// ST04 to ST06: a change of scope is a change of policy
// ---------------------------------------------------------------------------------------------

fn other_scope(revision: u64) -> Result<Policy, PolicyError> {
    Policy::new(draft(revision, clause("mark", "ai-other"), "ask"))
}

#[test]
fn st04_another_scope_at_the_same_revision_locks() {
    let mut engine = engine(mark(1, "ask"));
    assert_eq!(engine.replace(other_scope(1)), Replacement::Locked);
    for operation in ["mail.search", "mail.read"] {
        let Decision::Deny(denial) = Request::new(operation, BOTH).decide(&engine) else {
            panic!("denied");
        };
        assert_eq!(denial.reason(), Reason::PolicyUnavailable);
    }
}

#[test]
fn st05_a_grant_made_under_another_scope_is_not_redeemed() {
    let mut engine = engine(mark(1, "ask"));
    let waiting = pending(&engine, BOTH);
    let grant = engine
        .approve(waiting, Moment::from_millis(1))
        .expect("current");
    assert!(matches!(
        engine.replace(other_scope(2)),
        Replacement::Installed(_)
    ));
    let request = Request::new("mail.read", BOTH);
    let refused = engine
        .redeem(grant, request.call(), Moment::from_millis(2))
        .expect_err("refused");
    assert_eq!(refused.reason(), Reason::PolicyChanged);
}

/// A provider that says it has started and waits to be let go.
struct Held {
    started: Channel<()>,
    go: Receiver<()>,
}

impl MailProvider for Held {
    fn search(&self, _: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.started.send(()).map_err(|_| MailError::Unavailable)?;
        self.go.recv().map_err(|_| MailError::Unavailable)?;
        Ok(SearchResult::new(vec![summary("m1", HONEST)]))
    }
}

#[test]
fn st06_a_scope_replaced_while_the_provider_works_releases_nothing() {
    let mut engine = engine(mark(1, "ask"));
    let Decision::Allow(permit) = Request::new("mail.search", BOTH).decide(&engine) else {
        panic!("allowed");
    };
    let dispatch = engine.begin(permit).expect("current");
    let (started, has_started) = channel();
    let (let_go, go) = channel();
    let running = thread::spawn(move || dispatch.run(&Held { started, go }));
    has_started.recv().expect("the provider was called");
    assert!(matches!(
        engine.replace(other_scope(2)),
        Replacement::Installed(_)
    ));
    let_go.send(()).expect("still waiting");
    let outcome = running.join().expect("no panic");
    assert!(
        matches!(&outcome, Outcome::Suppressed(denial) if denial.reason() == Reason::PolicyChanged),
        "{outcome:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// The count, for the owner (PR 2)
// ---------------------------------------------------------------------------------------------

/// Two bindings, in the order the policy writes them.
fn two_bindings(scope: Option<OwnerScopeDraft>) -> PolicyDraft {
    let mut draft = draft(1, scope, "ask");
    draft.bindings = vec![
        binding("ai-box", "personal", "AI"),
        binding("work-box", "work", "Inbox"),
    ];
    draft
}

#[test]
fn census_asks_for_one_count_per_binding_in_the_policys_order() {
    let engine = engine(Policy::new(two_bindings(clause("mark", "ai-ok"))).expect("valid"));
    let census = engine.census().expect("a scope is in force");
    assert_eq!(Some(census.revision()), engine.revision());
    assert_eq!(census.scope().kind(), MarkerKind::Mark);
    assert_eq!(census.scope().marker().as_str(), "ai-ok");
    let provider = Stub::default();
    let mut aliases = Vec::new();
    for (binding, request) in census.requests() {
        aliases.push(binding.alias().as_str().to_owned());
        assert_eq!(provider.count(request).expect("a count").get(), 7);
    }
    assert_eq!(aliases, ["ai-box", "work-box"]);
    assert_eq!(
        *provider.counted.borrow(),
        [
            ("personal".to_owned(), "AI".to_owned()),
            ("work".to_owned(), "Inbox".to_owned())
        ]
    );
    let expected = Some((MarkerKind::Mark, "ai-ok".to_owned()));
    assert_eq!(*provider.scopes.borrow(), [expected.clone(), expected]);
}

#[test]
fn census_is_nothing_without_a_scope_or_a_policy() {
    let without = engine(Policy::new(two_bindings(None)).expect("valid"));
    assert!(without.census().is_none());
    let mut locked = engine(mark(1, "ask"));
    assert!(locked.census().is_some());
    locked.lock();
    assert!(locked.census().is_none());
    let device = DeviceId::parse("test-device").expect("an identifier");
    assert!(Engine::locked(device).census().is_none());
}

#[test]
fn a_waiting_request_counts_its_own_binding_with_the_scope_it_was_decided_under() {
    let engine = engine(Policy::new(two_bindings(clause("mark", "ai-ok"))).expect("valid"));
    let provider = Stub::default();
    let waiting = pending(&engine, BOTH);
    assert_eq!(waiting.count(&provider).expect("a count").get(), 7);
    assert_eq!(
        *provider.counted.borrow(),
        [("personal".to_owned(), "AI".to_owned())]
    );
    assert_eq!(
        *provider.scopes.borrow(),
        [Some((MarkerKind::Mark, "ai-ok".to_owned()))]
    );
}

#[test]
fn a_waiting_request_without_a_scope_is_never_counted() {
    let engine = engine(Policy::new(draft(1, None, "ask")).expect("valid"));
    let provider = Stub::default();
    let waiting = pending(&engine, NEITHER);
    assert!(matches!(
        waiting.count(&provider),
        Err(PreviewError::Failed(MailError::Unsupported))
    ));
    assert_eq!(provider.calls.get(), 0);
}

#[test]
fn a_waiting_request_is_not_counted_after_the_policy_changed() {
    let mut engine = engine(mark(1, "ask"));
    let provider = Stub::default();
    let waiting = pending(&engine, BOTH);
    assert!(matches!(
        engine.replace(other_scope(2)),
        Replacement::Installed(_)
    ));
    assert!(matches!(
        waiting.count(&provider),
        Err(PreviewError::Refused(denial)) if denial.reason() == Reason::PolicyChanged
    ));
    assert_eq!(provider.calls.get(), 0);
}

#[test]
fn a_count_made_while_the_policy_changed_is_not_released() {
    struct HeldCount {
        started: Channel<()>,
        go: Receiver<()>,
    }
    impl MailProvider for HeldCount {
        fn search(&self, _: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
            Err(MailError::Unsupported)
        }
        fn count(&self, _: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
            self.started.send(()).map_err(|_| MailError::Unavailable)?;
            self.go.recv().map_err(|_| MailError::Unavailable)?;
            Ok(ItemCount::new(7))
        }
    }
    let mut engine = engine(mark(1, "ask"));
    let waiting = pending(&engine, BOTH);
    let (started, has_started) = channel();
    let (let_go, go) = channel();
    let counting = thread::spawn(move || waiting.count(&HeldCount { started, go }));
    has_started.recv().expect("the provider was called");
    assert!(matches!(
        engine.replace(other_scope(2)),
        Replacement::Installed(_)
    ));
    let_go.send(()).expect("still waiting");
    let counted = counting.join().expect("no panic");
    assert!(
        matches!(&counted, Err(PreviewError::Refused(denial)) if denial.reason() == Reason::PolicyChanged),
        "{counted:?}"
    );
}

/// A provider that can search and says nothing about counting.
struct SearchOnly;

impl MailProvider for SearchOnly {
    fn search(&self, _: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        Ok(SearchResult::new(Vec::new()))
    }
}

#[test]
fn a_provider_that_does_not_count_answers_unsupported() {
    let engine = engine(mark(1, "ask"));
    let census = engine.census().expect("a scope");
    for (_, request) in census.requests() {
        assert_eq!(SearchOnly.count(request), Err(MailError::Unsupported));
    }
}
