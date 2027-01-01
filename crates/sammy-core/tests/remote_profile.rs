//! The remote profile beside the local one (spec 012, contracts/policy-remote-profile.md §4).

use std::cell::Cell;

use sammy_core::{
    Authorized, BindingDraft, Call, Caller, ClaimedMetadata, Decision, DeviceId, Engine, HostState,
    MailError, MailProvider, MessageBody, MessageId, MessageSummary, Moment, Operation,
    OsPermission, Outcome, Policy, PolicyDefect, PolicyDraft, Profile, ProviderCapabilities,
    ProviderSupport, RawArguments, RawValue, ReadRequest, ReadResult, Reason, ReceivedAt,
    RuleDraft, SearchRequest, SearchResult, Sender, VerifiedCaller,
};

#[derive(Default)]
struct Counting {
    calls: Cell<usize>,
}

impl MailProvider for Counting {
    fn search(&self, _: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.calls.set(self.calls.get() + 1);
        Ok(SearchResult::new(Vec::new()))
    }

    fn read(&self, _: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.calls.set(self.calls.get() + 1);
        let summary = MessageSummary::new(
            MessageId::parse("p-1").expect("an identifier"),
            Sender::new(None, None),
            String::new(),
            ReceivedAt::parse("2026-11-05T18:30:00Z").expect("a time"),
        );
        Ok(ReadResult::new(summary, MessageBody::new(String::new())))
    }
}

fn rule(id: &str, operation: &str, effect: &str) -> RuleDraft {
    RuleDraft {
        id: id.to_owned(),
        operation: operation.to_owned(),
        effect: effect.to_owned(),
        mailboxes: (operation == "mail.search").then(|| vec!["personal-inbox".to_owned()]),
        note: None,
    }
}

fn draft(rules: Vec<RuleDraft>, remote_rules: Vec<RuleDraft>) -> PolicyDraft {
    PolicyDraft {
        revision: 1,
        profile: "local".to_owned(),
        bindings: vec![BindingDraft {
            alias: "personal-inbox".to_owned(),
            account: "personal".to_owned(),
            mailbox: "INBOX".to_owned(),
        }],
        rules,
        remote_rules,
        owner_scope: None,
    }
}

fn engine(rules: Vec<RuleDraft>, remote_rules: Vec<RuleDraft>) -> Engine {
    let policy = Policy::new(draft(rules, remote_rules)).expect("a valid draft");
    Engine::new(
        DeviceId::parse("demo-device").expect("an identifier"),
        policy,
    )
}

fn local_rules() -> Vec<RuleDraft> {
    vec![
        rule("local-search", "mail.search", "allow"),
        rule("local-read", "mail.read", "allow"),
    ]
}

fn local() -> Caller {
    Caller::Verified(VerifiedCaller::local_endpoint())
}

fn remote() -> Caller {
    Caller::Verified(VerifiedCaller::remote_endpoint())
}

fn decide(engine: &Engine, caller: &Caller, operation: &str) -> Decision {
    let text = |value: &str| RawValue::Text(value.to_owned());
    let mut arguments = RawArguments::new();
    arguments.insert("mailbox".to_owned(), text("personal-inbox"));
    if operation == "mail.read" {
        arguments.insert("id".to_owned(), text("p-1"));
    } else {
        arguments.insert("subject_contains".to_owned(), text("x"));
        arguments.insert("limit".to_owned(), RawValue::Number(1.0));
    }
    let host = HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported)
            .with_read(ProviderSupport::Supported),
    };
    engine.decide(Call {
        caller,
        claimed: &ClaimedMetadata::none(),
        operation,
        arguments: &arguments,
        host: &host,
    })
}

/// What one call comes to, and how often the provider was called for it.
fn outcome(engine: &Engine, caller: &Caller, operation: &str) -> (&'static str, usize) {
    let provider = Counting::default();
    let said = match decide(engine, caller, operation) {
        Decision::Allow(permit) => match engine.execute(permit, &provider) {
            Outcome::Served(_) | Outcome::Read(_) => "served",
            _ => "not served",
        },
        Decision::Ask(_) => "ask",
        Decision::Deny(denial) => denial.reason().code(),
    };
    (said, provider.calls.get())
}

#[test]
fn the_two_callers_have_two_profiles() {
    assert_eq!(VerifiedCaller::local_endpoint().profile(), Profile::Local);
    assert_eq!(VerifiedCaller::remote_endpoint().profile(), Profile::Remote);
    assert_ne!(local(), remote());
}

/// PR01 and PR02: no `remote` rules, whether absent or empty, deny everything remote.
#[test]
fn pr01_pr02_by_default_every_remote_call_is_denied() {
    let engine = engine(local_rules(), Vec::new());
    for operation in ["mail.search", "mail.read"] {
        assert_eq!(outcome(&engine, &local(), operation), ("served", 1));
        let (said, calls) = outcome(&engine, &remote(), operation);
        assert_eq!(calls, 0, "{operation}");
        assert_eq!(said, Reason::OperationNotGranted.code(), "{operation}");
    }
    assert_eq!(engine.visible_operations(&remote()), Vec::new());
}

/// PR03, PR04, PR05 and PR12: the remote rules alone say what a remote caller may do.
#[test]
fn pr03_to_pr05_the_remote_rules_decide() {
    let search = engine(
        local_rules(),
        vec![rule("remote-search", "mail.search", "allow")],
    );
    assert_eq!(outcome(&search, &remote(), "mail.search"), ("served", 1));
    assert_eq!(outcome(&search, &remote(), "mail.read").1, 0);
    assert_eq!(
        search.visible_operations(&remote()),
        [Operation::MailSearch]
    );
    // PR04: no ceiling: a read is served without the owner.
    let read = engine(Vec::new(), vec![rule("remote-read", "mail.read", "allow")]);
    assert_eq!(outcome(&read, &remote(), "mail.read"), ("served", 1));
    assert_eq!(read.visible_operations(&remote()), [Operation::MailRead]);
    let asks = engine(local_rules(), vec![rule("remote-asks", "mail.read", "ask")]);
    assert_eq!(outcome(&asks, &remote(), "mail.read"), ("ask", 0));
}

/// PR06: a local rule never serves a remote caller, and the reverse.
#[test]
fn pr06_neither_list_serves_the_other_caller() {
    let local_only = engine(local_rules(), Vec::new());
    assert_eq!(outcome(&local_only, &remote(), "mail.read").1, 0);
    let remote_only = engine(
        Vec::new(),
        vec![
            rule("remote-search", "mail.search", "allow"),
            rule("remote-read", "mail.read", "allow"),
        ],
    );
    assert_eq!(outcome(&remote_only, &local(), "mail.search").1, 0);
    assert_eq!(outcome(&remote_only, &local(), "mail.read").1, 0);
    assert_eq!(remote_only.visible_operations(&local()), Vec::new());
}

/// An approval given for one of the two callers is not redeemed by the other.
#[test]
fn a_grant_is_the_callers_it_was_given_for() {
    let asks = |id| vec![rule(id, "mail.read", "ask")];
    let engine = engine(asks("local-asks"), asks("remote-asks"));
    let mut arguments = RawArguments::new();
    arguments.insert(
        "mailbox".to_owned(),
        RawValue::Text("personal-inbox".to_owned()),
    );
    arguments.insert("id".to_owned(), RawValue::Text("p-1".to_owned()));
    let host = HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported)
            .with_read(ProviderSupport::Supported),
    };
    let now = Moment::from_millis(0);
    for (asker, redeemer, works) in [
        (local(), remote(), false),
        (remote(), local(), false),
        (remote(), remote(), true),
    ] {
        let Decision::Ask(pending) = decide(&engine, &asker, "mail.read") else {
            panic!("asked");
        };
        let grant = engine.approve(pending, now).expect("a grant");
        let call = Call {
            caller: &redeemer,
            claimed: &ClaimedMetadata::none(),
            operation: "mail.read",
            arguments: &arguments,
            host: &host,
        };
        let said = engine.redeem(grant, call, now).map(|_| ());
        assert_eq!(said.is_ok(), works);
        if let Err(denial) = said {
            assert_eq!(denial.reason(), Reason::GrantMismatch);
        }
    }
}

/// PR07: deny first within the remote list; and `mail.send` is denied for both.
#[test]
fn pr07_deny_first_and_send_stays_denied() {
    let both = engine(
        local_rules(),
        vec![
            rule("remote-read", "mail.read", "allow"),
            rule("remote-never", "mail.read", "deny"),
            rule("remote-send", "mail.send", "allow"),
        ],
    );
    assert_eq!(
        outcome(&both, &remote(), "mail.read"),
        (Reason::OperationDenied.code(), 0)
    );
    assert_eq!(outcome(&both, &local(), "mail.read"), ("served", 1));
    assert_eq!(
        outcome(&both, &remote(), "mail.send"),
        (Reason::OperationUnavailable.code(), 0)
    );
    assert_eq!(outcome(&both, &local(), "mail.send").1, 0);
}

/// PR10: a rule identifier is used once, whichever list it is in; 256 rules in both.
#[test]
fn pr10_identifiers_and_the_bound_cover_both_lists() {
    let same = || rule("same", "mail.read", "allow");
    let error = Policy::new(draft(vec![same()], vec![same()])).expect_err("a repeat");
    assert_eq!(error.defect, PolicyDefect::DuplicateRuleId);
    let many = |from: usize, to: usize| {
        (from..to)
            .map(|n| rule(&format!("r{n}"), "mail.read", "allow"))
            .collect::<Vec<_>>()
    };
    assert!(Policy::new(draft(many(0, 200), many(200, 256))).is_ok());
    let error = Policy::new(draft(many(0, 200), many(200, 257))).expect_err("over");
    assert_eq!(error.defect, PolicyDefect::TooManyRules);
}

/// PR11: a revocation and a reload cover both lists at once.
#[test]
fn pr11_revoke_and_reload_cover_both() {
    let mut engine = engine(
        local_rules(),
        vec![rule("remote-read", "mail.read", "allow")],
    );
    let Decision::Allow(permit) = decide(&engine, &remote(), "mail.read") else {
        panic!("allowed");
    };
    engine.lock();
    assert!(engine.begin(permit).is_err());
    for caller in [local(), remote()] {
        assert_eq!(
            outcome(&engine, &caller, "mail.read"),
            (Reason::PolicyUnavailable.code(), 0)
        );
    }
    let mut next = draft(local_rules(), Vec::new());
    next.revision = 2;
    engine.replace(Policy::new(next));
    assert_eq!(outcome(&engine, &local(), "mail.read"), ("served", 1));
    assert_eq!(outcome(&engine, &remote(), "mail.read").1, 0);
}
