//! What the core prints carries no message content and nothing a caller supplied (FR-038).
//!
//! Every public type is built with a marker in each text position it has, and formatted. Rule
//! and device identifiers are the exception by design: they are the owner's and the host's own
//! labels, and provenance exists to name them, so the marker is not put in them.
//!
//! The list at the end is compared with the sources, so a new public type has to be added here.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::{Debug, Display};

use sammy_core::{
    Authorized, BindingDraft, Call, Caller, ClaimedMetadata, Decision, DeviceId, Dispatch, Effect,
    Engine, Field, ForOwner, Grant, HostState, InvalidRequest, ItemCount, Limit, Location,
    MailError, MailProvider, MailboxAlias, MarkerKind, MarkerSupport, MessageBody, MessageId,
    MessageSummary, Moment, Operation, OsPermission, Outcome, OwnerScopeDraft, Policy,
    PolicyDefect, PolicyDraft, PolicyError, Preview, PreviewError, Profile, ProviderCapabilities,
    ProviderSupport, RawArguments, RawValue, ReadRequest, ReadResult, ReceivedAt, Replacement,
    Request, RuleDraft, SearchRequest, SearchResult, Sender, SubjectNeedle, VerifiedCaller,
};

/// Fits every grammar a text position has.
const MARKER: &str = "synthetic-marker-7f3a";
/// A time cannot hold the marker, so a date that appears nowhere else stands for it.
const DATE: &str = "1987-06-05T04:03:02Z";

/// The types whose text has been looked at, and those of them printed with `Display`.
#[derive(Default)]
struct Seen(BTreeSet<&'static str>, BTreeSet<&'static str>);

impl Seen {
    fn check(&mut self, name: &'static str, printed: &[String]) {
        for text in printed {
            assert!(!text.contains(MARKER), "{name} printed the marker: {text}");
            assert!(!text.contains("1987"), "{name} printed the date: {text}");
        }
        self.0.insert(name);
    }

    fn debug(&mut self, name: &'static str, value: &dyn Debug) {
        self.check(name, &[format!("{value:?}"), format!("{value:#?}")]);
    }

    fn display(&mut self, name: &'static str, value: &dyn Display) {
        self.check(name, &[format!("{value}")]);
        self.1.insert(name);
    }

    /// An error and everything it says caused it.
    fn error(&mut self, name: &'static str, value: &dyn Error) {
        self.display(name, &value);
        let mut next = Some(value);
        while let Some(error) = next {
            self.check(name, &[format!("{error}"), format!("{error:?}")]);
            next = error.source();
        }
    }
}

fn marker() -> String {
    MARKER.to_owned()
}

fn summary() -> MessageSummary {
    MessageSummary::new(
        MessageId::parse(MARKER).expect("an ID"),
        Sender::new(Some(marker()), Some(marker())),
        marker(),
        ReceivedAt::parse(DATE).expect("a time"),
    )
}

/// Prints what it is given, and keeps the text.
#[derive(Default)]
struct Printer {
    printed: RefCell<Vec<String>>,
    looked_up: RefCell<Vec<String>>,
}

impl MailProvider for Printer {
    fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.printed
            .borrow_mut()
            .extend([format!("{given:?}"), format!("{given:#?}")]);
        Ok(SearchResult::new(vec![summary()]))
    }

    fn read(&self, given: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        self.printed
            .borrow_mut()
            .extend([format!("{given:?}"), format!("{given:#?}")]);
        Ok(read_result())
    }

    fn preview(&self, given: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.looked_up
            .borrow_mut()
            .extend([format!("{given:?}"), format!("{given:#?}")]);
        Ok(summary())
    }
}

fn read_result() -> ReadResult {
    ReadResult::new(summary(), MessageBody::new(marker()))
}

fn draft() -> PolicyDraft {
    let rule = |id: &str, effect: &str, alias: String| RuleDraft {
        id: id.to_owned(),
        operation: "mail.search".to_owned(),
        effect: effect.to_owned(),
        mailboxes: Some(vec![alias]),
        note: Some(marker()),
    };
    let binding = |alias: &str| BindingDraft {
        alias: alias.to_owned(),
        account: marker(),
        mailbox: format!("{MARKER} of {alias}"),
    };
    PolicyDraft {
        revision: 1,
        profile: "local".to_owned(),
        bindings: vec![binding(MARKER), binding("asking")],
        rules: vec![
            rule("allow-rule", "allow", marker()),
            rule("ask-rule", "ask", "asking".to_owned()),
        ],
        remote_rules: Vec::new(),
        owner_scope: None,
    }
}

fn arguments(mailbox: &str) -> RawArguments {
    let mut arguments = RawArguments::new();
    arguments.insert("mailbox".to_owned(), RawValue::Text(mailbox.to_owned()));
    arguments.insert("subject_contains".to_owned(), RawValue::Text(marker()));
    arguments.insert("limit".to_owned(), RawValue::Number(5.0));
    arguments
}

#[test]
fn nothing_public_prints_content_or_caller_text() {
    let mut seen = Seen::default();

    // Policy.
    let draft = draft();
    seen.debug("PolicyDraft", &draft);
    seen.debug("BindingDraft", draft.bindings.first().expect("a binding"));
    seen.debug("RuleDraft", draft.rules.first().expect("a rule"));
    let policy = Policy::new(draft.clone()).expect("a valid policy");
    seen.debug("Policy", &policy);
    let rule = policy.rules().first().expect("a rule");
    seen.debug("Rule", rule);
    seen.debug("RuleId", rule.id());
    seen.display("RuleId", rule.id());
    seen.debug("Binding", policy.bindings().first().expect("a binding"));
    seen.debug("PolicyRevision", &policy.revision());
    seen.display("PolicyRevision", &policy.revision());
    seen.debug("Effect", &Effect::Allow);
    seen.display("Effect", &Effect::Allow);

    // Errors from a draft that holds the marker where it is wrong.
    let mut bad = draft.clone();
    bad.profile = marker();
    let mut undeclared = draft.clone();
    undeclared.bindings.clear();
    for draft in [bad, undeclared] {
        let error: PolicyError = Policy::new(draft).expect_err("an invalid policy");
        seen.debug("PolicyError", &error);
        seen.error("PolicyError", &error);
    }
    seen.debug("Location", &Location::Rule(0));
    seen.display("Location", &Location::Rule(0));
    seen.debug("PolicyDefect", &PolicyDefect::BadNote);
    seen.display("PolicyDefect", &PolicyDefect::BadNote);

    // The call.
    let claimed = ClaimedMetadata::new(Some(marker()), Some(marker()));
    seen.debug("ClaimedMetadata", &claimed);
    let caller = Caller::Verified(VerifiedCaller::local_endpoint());
    seen.debug("Caller", &caller);
    seen.debug("VerifiedCaller", &VerifiedCaller::local_endpoint());
    seen.debug("Profile", &Profile::Local);
    let raw = arguments(MARKER);
    seen.debug("RawArguments", &raw);
    let mut marked_key = arguments(MARKER);
    marked_key.insert(marker(), RawValue::Other);
    seen.debug("RawArguments", &marked_key);
    seen.debug("RawValue", &RawValue::Text(marker()));
    let host = HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported),
    };
    seen.debug("HostState", &host);
    seen.debug("OsPermission", &host.os_permission);
    seen.debug("ProviderCapabilities", &host.capabilities);
    seen.debug("ProviderSupport", &ProviderSupport::Supported);
    let device = DeviceId::parse("test-device").expect("an identifier");
    seen.debug("DeviceId", &device);
    seen.display("DeviceId", &device);

    // Validated values.
    let request = SearchRequest::from_raw(&raw).expect("a valid request");
    seen.debug("SearchRequest", &request);
    seen.debug(
        "MailboxAlias",
        &MailboxAlias::parse(MARKER).expect("an alias"),
    );
    seen.debug(
        "SubjectNeedle",
        &SubjectNeedle::parse(MARKER).expect("text"),
    );
    seen.debug("Limit", &Limit::new(5).expect("a limit"));
    seen.debug("Field", &Field::Mailbox);
    seen.display("Field", &Field::Mailbox);
    seen.debug(
        "InvalidRequest",
        &InvalidRequest {
            field: Field::Mailbox,
        },
    );
    seen.debug("Operation", &Operation::MailSearch);
    seen.display("Operation", &Operation::MailSearch);

    // What a provider returns.
    let message = summary();
    seen.debug("MessageSummary", &message);
    seen.debug("MessageId", message.id());
    seen.debug("Sender", message.sender());
    seen.debug("ReceivedAt", message.received_at());
    seen.debug("SearchResult", &SearchResult::new(vec![summary()]));
    seen.debug("MailError", &MailError::ProviderFailure);

    // The engine, and everything it gives out.
    let mut engine = Engine::new(device, policy);
    seen.debug("Engine", &engine);
    let operation = MARKER.to_owned();
    let call = |operation, arguments| Call {
        caller: &caller,
        claimed: &claimed,
        operation,
        arguments,
        host: &host,
    };
    seen.debug("Call", &call(&operation, &raw));

    let denied = engine.decide(call(&operation, &raw));
    seen.debug("Decision", &denied);
    let Decision::Deny(denial) = denied else {
        panic!("an unknown operation is denied");
    };
    seen.debug("Denial", &denial);
    seen.display("Denial", &denial);
    seen.debug("Provenance", denial.provenance());
    seen.debug("Reason", &denial.reason());
    seen.display("Reason", &denial.reason());
    seen.debug("Disclosure", &denial.disclosure());
    seen.display("Disclosure", &denial.disclosure());

    // Every other refusal of a call that holds the marker: a key the contract does not define,
    // an alias no rule covers, and a device that does not permit the search.
    let elsewhere = arguments("elsewhere");
    let missing = HostState {
        os_permission: OsPermission::Missing,
        ..host
    };
    for call in [
        call("mail.search", &marked_key),
        call("mail.search", &elsewhere),
        Call {
            host: &missing,
            ..call("mail.search", &raw)
        },
    ] {
        let decision = engine.decide(call);
        seen.debug("Decision", &decision);
        let Decision::Deny(denial) = decision else {
            panic!("denied");
        };
        seen.debug("Denial", &denial);
        seen.display("Denial", &denial);
    }

    let asking = arguments("asking");
    let asked = engine.decide(call("mail.search", &asking));
    seen.debug("Decision", &asked);
    let Decision::Ask(pending) = asked else {
        panic!("asked");
    };
    seen.debug("PendingApproval", &pending);

    let allowed = engine.decide(call("mail.search", &raw));
    seen.debug("Decision", &allowed);
    let Decision::Allow(permit) = allowed else {
        panic!("allowed");
    };
    seen.debug("Permit", &permit);
    let printer = Printer::default();
    let outcome = engine.execute(permit, &printer);
    seen.debug("Outcome", &outcome);
    seen.check("Authorized", &printer.printed.borrow());

    let Decision::Allow(stale) = engine.decide(call("mail.search", &raw)) else {
        panic!("allowed");
    };
    let mut next = draft;
    next.revision = 2;
    let replacement: Replacement = engine.replace(Policy::new(next));
    seen.debug("Outcome", &engine.execute(stale, &printer));
    seen.debug("Replacement", &replacement);

    reads(&mut seen, &caller, &claimed);
    scoped(&mut seen, &caller, &claimed);

    let listed: BTreeSet<String> = seen.0.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(
        listed,
        declared(&["pub struct ", "pub enum "]),
        "a public type is not covered"
    );
    let displayed: BTreeSet<String> = seen.1.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(
        displayed,
        declared(&["impl fmt::Display for "]),
        "a Display is not covered"
    );
}

/// A read, its grant, its dispatch and its preview, with the marker as the identifier, the
/// alias and every field of the message and its body.
fn reads(seen: &mut Seen, caller: &Caller, claimed: &ClaimedMetadata) {
    let mut draft = draft();
    draft.rules = vec![RuleDraft {
        id: "read-rule".to_owned(),
        operation: "mail.read".to_owned(),
        effect: "ask".to_owned(),
        mailboxes: None,
        note: Some(marker()),
    }];
    let mut engine = Engine::new(
        DeviceId::parse("test-device").expect("an identifier"),
        Policy::new(draft.clone()).expect("a valid policy"),
    );
    let mut arguments = RawArguments::new();
    arguments.insert("mailbox".to_owned(), RawValue::Text(marker()));
    arguments.insert("id".to_owned(), RawValue::Text(marker()));
    let host = HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported)
            .with_read(ProviderSupport::Supported),
    };
    let call = || Call {
        caller,
        claimed,
        operation: "mail.read",
        arguments: &arguments,
        host: &host,
    };
    let request = ReadRequest::from_raw(&arguments).expect("a valid read");
    seen.debug("ReadRequest", &request);
    seen.debug("Request", &Request::Read(request));
    seen.debug("MessageBody", &MessageBody::new(marker()));
    seen.debug("ReadResult", &read_result());
    let now = Moment::from_millis(1);
    seen.debug("Moment", &now);

    let ask = |engine: &Engine| match engine.decide(call()) {
        Decision::Ask(pending) => pending,
        other => panic!("asked, not {other:?}"),
    };
    let printer = Printer::default();
    let pending = ask(&engine);
    seen.debug("PendingApproval", &pending);
    let preview: Preview = engine.preview(&pending, &printer).expect("a preview");
    seen.debug("Preview", &preview);
    seen.check("ForOwner", &printer.looked_up.borrow());

    let grant: Grant = engine.approve(pending, now).expect("a grant");
    seen.debug("Grant", &grant);
    let dispatch: Dispatch = engine.redeem(grant, call(), now).expect("a dispatch");
    seen.debug("Dispatch", &dispatch);
    let outcome = dispatch.run(&printer);
    assert!(matches!(outcome, Outcome::Read(_)));
    seen.debug("Outcome", &outcome);
    seen.check("Authorized", &printer.printed.borrow());

    let stale = ask(&engine);
    engine.lock();
    let refused: PreviewError = engine
        .preview(&stale, &printer)
        .expect_err("a stale request");
    seen.debug("PreviewError", &refused);
    seen.debug("PreviewError", &PreviewError::NotARead);
    seen.debug(
        "PreviewError",
        &PreviewError::Failed(MailError::UnknownMessage),
    );
}

/// Everything that holds an owner scope or an observation, with the marker as the scope's
/// marker and as what was observed.
fn scoped(seen: &mut Seen, caller: &Caller, claimed: &ClaimedMetadata) {
    let mut draft = draft();
    draft.owner_scope = Some(OwnerScopeDraft {
        kind: "mark".to_owned(),
        marker: marker(),
    });
    seen.debug("OwnerScopeDraft", draft.owner_scope.as_ref().expect("set"));
    let policy = Policy::new(draft).expect("a valid policy");
    seen.debug("Policy", &policy);
    let scope = policy.owner_scope().expect("a scope");
    seen.debug("OwnerScope", scope);
    seen.debug("Marker", scope.marker());
    seen.debug("MarkerKind", &scope.kind());
    let observed = summary().observed(MarkerKind::Mark, marker());
    seen.debug("Observed", observed.observation().expect("stamped"));
    seen.debug("MessageSummary", &observed);
    let markers = MarkerSupport::default();
    seen.debug("MarkerSupport", &markers);

    let mut engine = Engine::new(
        DeviceId::parse("test-device").expect("an identifier"),
        policy,
    );
    let raw = arguments(MARKER);
    let host = HostState {
        os_permission: OsPermission::Granted,
        capabilities: ProviderCapabilities::new(ProviderSupport::Supported).with_markers(
            MarkerSupport {
                container: ProviderSupport::Supported,
                mark: ProviderSupport::Supported,
            },
        ),
    };
    let call = || Call {
        caller,
        claimed,
        operation: "mail.search",
        arguments: &raw,
        host: &host,
    };
    let Decision::Allow(permit) = engine.decide(call()) else {
        panic!("allowed");
    };
    seen.debug("Permit", &permit);
    let printer = Printer::default();
    let dispatch = engine.begin(permit).expect("current");
    seen.debug("Dispatch", &dispatch);
    seen.debug("Outcome", &dispatch.run(&printer));
    seen.check("Authorized", &printer.printed.borrow());
    let census = engine.census().expect("a scope is in force");
    seen.debug("Census", &census);
    for (_, request) in census.requests() {
        seen.debug("CountRequest", request.request());
    }
    seen.debug("ItemCount", &ItemCount::new(3));
    engine.lock();
}

/// The name that follows any of the prefixes, on every line of the sources that begins with one.
fn declared(prefixes: &[&str]) -> BTreeSet<String> {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(source).expect("the source directory") {
        let path = entry.expect("an entry").path();
        let text = std::fs::read_to_string(path).expect("a source file");
        for line in text.lines() {
            let line = line.trim_start();
            if let Some(rest) = prefixes.iter().find_map(|p| line.strip_prefix(p)) {
                names.insert(
                    rest.chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect(),
                );
            }
        }
    }
    names
}
