//! What the matrix does not reach: a provider that answers badly, and rules in every order.
//! These use the public interface only, so that `engine.rs` needs no child module.

use std::cell::{Cell, RefCell};

use sammy_core::{
    Authorized, BindingDraft, Call, Caller, ClaimedMetadata, Decision, DeviceId, Engine, HostState,
    MailError, MailProvider, MessageId, MessageSummary, Operation, OsPermission, Outcome, Policy,
    PolicyDraft, ProviderCapabilities, ProviderSupport, RawArguments, RawValue, Reason, ReceivedAt,
    Replacement, Request, RuleDraft, SearchRequest, SearchResult, Sender, VerifiedCaller,
};

/// Answers with a fixed number of messages, or a fixed error.
struct Stub {
    answer: Result<usize, MailError>,
    calls: Cell<usize>,
}

impl Stub {
    fn new(answer: Result<usize, MailError>) -> Self {
        Self {
            answer,
            calls: Cell::new(0),
        }
    }
}

impl MailProvider for Stub {
    fn search(&self, _: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.calls.set(self.calls.get() + 1);
        let count = self.answer?;
        let messages = (0..count)
            .filter_map(|n| {
                let id = MessageId::parse(&format!("m{n}"))?;
                let at = ReceivedAt::parse("2026-11-05T18:30:00Z")?;
                Some(MessageSummary::new(
                    id,
                    Sender::new(None, None),
                    "receipt".to_owned(),
                    at,
                ))
            })
            .collect();
        Ok(SearchResult::new(messages))
    }
}

fn rule(id: &str, effect: &str) -> RuleDraft {
    RuleDraft {
        id: id.to_owned(),
        operation: "mail.search".to_owned(),
        effect: effect.to_owned(),
        mailboxes: Some(vec!["personal-inbox".to_owned()]),
        note: None,
    }
}

fn engine(rules: Vec<RuleDraft>) -> Engine {
    let policy = Policy::new(PolicyDraft {
        revision: 1,
        profile: "local".to_owned(),
        bindings: vec![BindingDraft {
            alias: "personal-inbox".to_owned(),
            account: "personal".to_owned(),
            mailbox: "INBOX".to_owned(),
        }],
        rules,
        remote_rules: Vec::new(),
        owner_scope: None,
    })
    .expect("a valid policy");
    Engine::new(
        DeviceId::parse("test-device").expect("an identifier"),
        policy,
    )
}

fn decide(engine: &Engine, limit: f64) -> Decision {
    let caller = Caller::Verified(VerifiedCaller::local_endpoint());
    let claimed = ClaimedMetadata::none();
    let mut arguments = RawArguments::new();
    for (key, value) in [
        ("mailbox", RawValue::Text("personal-inbox".to_owned())),
        ("subject_contains", RawValue::Text("receipt".to_owned())),
        ("limit", RawValue::Number(limit)),
    ] {
        arguments.insert(key.to_owned(), value);
    }
    let host = HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported),
    };
    engine.decide(Call {
        caller: &caller,
        claimed: &claimed,
        operation: "mail.search",
        arguments: &arguments,
        host: &host,
    })
}

fn dispatch(limit: f64, provider: &dyn MailProvider) -> Outcome {
    let engine = engine(vec![rule("a", "allow")]);
    match decide(&engine, limit) {
        Decision::Allow(permit) => engine.execute(permit, provider),
        other => panic!("expected an allow, got {other:?}"),
    }
}

#[test]
fn a_result_longer_than_the_authorized_limit_is_not_released() {
    for (limit, returned) in [(5.0, 6), (1.0, 2), (3.0, 4)] {
        let stub = Stub::new(Ok(returned));
        let outcome = dispatch(limit, &stub);
        assert!(
            matches!(outcome, Outcome::Failed(MailError::ProviderFailure)),
            "{outcome:?}"
        );
        assert_eq!(stub.calls.get(), 1);
    }
    for (limit, returned) in [(5.0, 5), (5.0, 0), (1.0, 1)] {
        match dispatch(limit, &Stub::new(Ok(returned))) {
            Outcome::Served(result) => assert_eq!(result.messages().len(), returned),
            other => panic!("expected a result, got {other:?}"),
        }
    }
}

#[test]
fn a_provider_error_is_a_failure_and_not_a_denial() {
    for error in [
        MailError::UnknownMailbox,
        MailError::Unsupported,
        MailError::PermissionRequired,
        MailError::Unavailable,
        MailError::ProviderFailure,
        MailError::UnknownMessage,
    ] {
        let outcome = dispatch(5.0, &Stub::new(Err(error)));
        assert!(
            matches!(outcome, Outcome::Failed(e) if e == error),
            "{outcome:?}"
        );
    }
}

/// Deny beats ask beats allow in both written orders, and the winner is named.
#[test]
fn the_order_of_the_rules_changes_nothing() {
    let effects = ["deny", "ask", "allow"];
    for (strong_index, strong) in effects.iter().enumerate() {
        for weak in effects.iter().skip(strong_index) {
            for reversed in [false, true] {
                let mut rules = vec![rule("first", strong), rule("second", weak)];
                if reversed {
                    rules.reverse();
                }
                // Of two rules with the winning effect, the first written is named.
                let named = if strong == weak && reversed {
                    "second"
                } else {
                    "first"
                };
                let engine = engine(rules);
                let (effect, provenance) = match decide(&engine, 5.0) {
                    Decision::Allow(permit) => ("allow", permit.provenance().clone()),
                    Decision::Ask(pending) => ("ask", pending.provenance().clone()),
                    Decision::Deny(denial) => {
                        // A deny rule with a scope leaves the operation "not granted" only
                        // when nothing else allows or asks for it.
                        let expected = if *weak == "deny" {
                            Reason::OperationNotGranted
                        } else {
                            Reason::DeniedByRule
                        };
                        assert_eq!(denial.reason(), expected, "{strong} {weak}");
                        ("deny", denial.provenance().clone())
                    }
                };
                assert_eq!(effect, *strong, "{strong} {weak} {reversed}");
                if *weak != "deny" {
                    assert_eq!(
                        provenance.rule().map(ToString::to_string).as_deref(),
                        Some(named),
                        "{strong} {weak} {reversed}"
                    );
                }
            }
        }
    }
}

/// Keeps the account and mailbox of each request it is given.
#[derive(Default)]
struct Targets(RefCell<Vec<(String, String, String)>>);

impl MailProvider for Targets {
    fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        let binding = given.binding();
        assert!(binding.alias() == given.request().mailbox());
        self.0.borrow_mut().push((
            binding.account().to_owned(),
            binding.mailbox().to_owned(),
            given.revision().to_string(),
        ));
        Ok(SearchResult::new(Vec::new()))
    }
}

/// The provider is told which mailbox to search with each request, so one that outlives a
/// change of policy cannot search the mailbox the alias used to mean.
#[test]
fn a_provider_is_given_the_mailbox_of_the_policy_in_force() {
    let policy = |revision, account: &str, mailbox: &str| {
        let bind = |alias: &str, account: &str, mailbox: &str| BindingDraft {
            alias: alias.to_owned(),
            account: account.to_owned(),
            mailbox: mailbox.to_owned(),
        };
        Policy::new(PolicyDraft {
            revision,
            profile: "local".to_owned(),
            bindings: vec![
                bind("another-inbox", "another", "INBOX"),
                bind("personal-inbox", account, mailbox),
            ],
            rules: vec![rule("a", "allow")],
            remote_rules: Vec::new(),
            owner_scope: None,
        })
    };
    let provider = Targets::default();
    let mut engine = Engine::new(
        DeviceId::parse("test-device").expect("an identifier"),
        policy(1, "personal", "INBOX").expect("a valid policy"),
    );
    for next in [Some(policy(2, "moved", "Archive")), None] {
        let Decision::Allow(permit) = decide(&engine, 5.0) else {
            panic!("allowed");
        };
        assert!(matches!(
            engine.execute(permit, &provider),
            Outcome::Served(_)
        ));
        if let Some(next) = next {
            assert!(matches!(engine.replace(next), Replacement::Installed(_)));
        }
    }
    let row = |a: &str, m: &str, r: &str| (a.to_owned(), m.to_owned(), r.to_owned());
    assert_eq!(
        *provider.0.borrow(),
        [row("personal", "INBOX", "1"), row("moved", "Archive", "2")]
    );
}

/// A pending approval holds what an approval step must show, and a refused permit still says
/// which rule and revision it came from.
#[test]
fn pending_approvals_and_stale_permits_keep_what_they_were_decided_on() {
    let caller = Caller::Verified(VerifiedCaller::local_endpoint());
    let claimed = ClaimedMetadata::new(Some("client".to_owned()), Some("1".to_owned()));
    let mut arguments = RawArguments::new();
    for (key, value) in [
        ("mailbox", RawValue::Text("personal-inbox".to_owned())),
        ("subject_contains", RawValue::Text("receipt".to_owned())),
        ("limit", RawValue::Number(2.0)),
    ] {
        arguments.insert(key.to_owned(), value);
    }
    let host = HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported),
    };
    let asking = engine(vec![rule("a", "ask")]);
    let Decision::Ask(pending) = asking.decide(Call {
        caller: &caller,
        claimed: &claimed,
        operation: "mail.search",
        arguments: &arguments,
        host: &host,
    }) else {
        panic!("asked");
    };
    assert_eq!(pending.operation(), Operation::MailSearch);
    assert_eq!(pending.caller(), &caller);
    assert_eq!(pending.claimed().unverified_name(), Some("client"));
    assert_eq!(pending.claimed().unverified_version(), Some("1"));
    assert!(
        SearchRequest::from_raw(&arguments)
            .map(Request::Search)
            .as_ref()
            == Ok(pending.request())
    );

    let mut changing = engine(vec![rule("a", "allow")]);
    let Decision::Allow(permit) = decide(&changing, 5.0) else {
        panic!("allowed");
    };
    assert_eq!(permit.operation(), Operation::MailSearch);
    let given = permit.provenance().clone();
    assert_eq!(changing.replace::<()>(Err(())), Replacement::Locked);
    let stub = Stub::new(Ok(0));
    let Outcome::Refused(denial) = changing.execute(permit, &stub) else {
        panic!("refused");
    };
    assert_eq!(denial.reason(), Reason::PolicyChanged);
    assert_eq!(denial.provenance(), &given);
    assert_eq!(stub.calls.get(), 0);
}
