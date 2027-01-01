//! The owner scope failing closed, through a service (spec 015, contracts/scenario-matrix.md:
//! SC01 to SC07 and SF01, SF02, SF04, SF05, SF07). The providers that misbehave are test
//! doubles of `harness::scope`. All data is synthetic.

mod harness;
mod support;

use std::sync::atomic::Ordering;

use harness::scope::{self, Faulty, Mode, Written, document, rig, rig_with};
use harness::{HostWith, Rig, Sink, WAIT_MS, line, read, read_of, search, send};
use sammy::service::{Host, MemoryHost};
use sammy_core::{
    Authorized, ForOwner, MailError, MailProvider, MarkerKind, MessageSummary, ReadRequest,
    ReadResult, SearchRequest, SearchResult,
};
use sammy_mail_memory::MemoryProvider;
use serde_json::{Value, json};

fn search_of(mailbox: &str, needle: &str) -> String {
    search(
        "1",
        &json!({ "mailbox": mailbox, "subject_contains": needle, "limit": 5 }).to_string(),
    )
}

fn read_line_of(mailbox: &str, id: &str) -> String {
    read("1", &read_of(mailbox, id))
}

/// One call: the reply, and everything it wrote added to `written`.
fn ask<P: MailProvider>(rig: &Rig<P>, request: &str, written: &mut Written) -> Value {
    let reply = line(&send(&rig.service, request)).to_owned();
    let parsed = support::json(&reply);
    written.push(reply);
    written.of(rig);
    parsed
}

fn error(reply: &Value) -> Value {
    harness::tool_error(reply)
}

fn refused(code: &str) -> Value {
    json!({ "code": code })
}

/// A search over a provider that misbehaves in `mode`: refused, with the record a failed call
/// has had all along, and nothing hidden written.
fn a_search_is_refused(mode: Mode, needle: &str) {
    let rig = rig_with(document("policy-mark.json"), Faulty::new(mode));
    let mut written = Written::default();
    let reply = ask(&rig, &search_of("personal-inbox", needle), &mut written);
    assert_eq!(error(&reply), refused("provider_failure"), "{mode:?}");
    written.holds_nothing_hidden();
    written.holds_none_of(&["invented paper", "invented ink"]);
    let calls = rig.audit.of("call");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["decision"], "allow");
    assert_eq!(calls[0]["outcome"], "failed");
    assert_eq!(calls[0]["error"], "provider_failure");
}

#[test]
fn sc01_a_provider_that_ignores_the_scope_releases_no_search() {
    a_search_is_refused(Mode::Ignores, "invoice");
    a_search_is_refused(Mode::Unstamped, "invoice");
}

#[test]
fn sc02_one_unstamped_item_refuses_the_whole_answer() {
    a_search_is_refused(Mode::OneUnstamped, "invoice");
}

#[test]
fn sc03_another_marker_and_the_other_kind_are_refused() {
    a_search_is_refused(Mode::WrongMarker, "invoice");
    a_search_is_refused(Mode::WrongKind, "invoice");
}

/// The modes under which a single message is not reported in scope.
const UNREPORTED: [Mode; 4] = [
    Mode::Ignores,
    Mode::Unstamped,
    Mode::WrongMarker,
    Mode::WrongKind,
];

#[test]
fn sc04_a_read_that_is_not_reported_in_scope_releases_no_body() {
    for mode in UNREPORTED {
        let rig = rig_with(document("policy-mark.json"), Faulty::new(mode));
        let mut written = Written::default();
        let reply = ask(&rig, &read_line_of("personal-inbox", "in-07"), &mut written);
        assert_eq!(error(&reply), refused("provider_failure"), "{mode:?}");
        written.holds_none_of(&["Invoice number 7", "for invented paper"]);
        written.holds_nothing_hidden();
    }
}

#[test]
fn sc05_a_preview_that_is_not_reported_in_scope_asks_nobody() {
    for (mode, id) in UNREPORTED
        .into_iter()
        .map(|mode| (mode, "in-07"))
        .chain([(Mode::Ignores, "hid-01")])
    {
        let faulty = Faulty::new(mode);
        let asked = faulty.asked.clone();
        let rig = rig_with(document("policy-mark-ask.json"), faulty);
        let mut owner = harness::owner::attached(&rig.service, "example");
        let request = read_line_of("personal-inbox", id);
        // The owner is attached and answers nothing: the call ends without them.
        let reply = harness::owner::start(&rig.service, 1, &request).reply();
        assert_eq!(
            error(&support::json(&reply)),
            refused("provider_failure"),
            "{mode:?} {id}"
        );
        let mut written = Written::default();
        written.owner_lines(&harness::owner::tell(&mut owner, "list"));
        written.push(reply);
        written.of(&rig);
        written.holds_nothing_hidden();
        written.holds_none_of(&["Invoice number 7", "for invented paper"]);
        assert!(rig.audit.of("approval_requested").is_empty());
        assert!(rig.service.owner_port().pending().is_empty());
        assert_eq!(rig.audit.of("call")[0]["reason"], "preview_failed");
        assert_eq!(asked.load(Ordering::SeqCst), 1);
    }
}

/// Reports a marker on everything, whatever was authorized.
struct AlwaysStamps(MemoryProvider);

impl AlwaysStamps {
    fn stamp(message: &MessageSummary) -> MessageSummary {
        message
            .clone()
            .observed(MarkerKind::Mark, "ai-ok".to_owned())
    }
}

impl MailProvider for AlwaysStamps {
    fn search(&self, given: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        let result = self.0.search(given)?;
        Ok(SearchResult::new(
            result.messages().iter().map(Self::stamp).collect(),
        ))
    }

    fn read(&self, given: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        let result = self.0.read(given)?;
        Ok(ReadResult::new(
            Self::stamp(result.message()),
            result.body().clone(),
        ))
    }

    fn preview(&self, given: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        self.0.preview(given).map(|message| Self::stamp(&message))
    }
}

#[test]
fn sc06_without_a_scope_a_report_changes_no_answer() {
    let plain = rig("policy-none.json");
    let stamping = rig_with(
        document("policy-none.json"),
        AlwaysStamps(MemoryProvider::new(scope::store())),
    );
    for request in [
        search_of("personal-inbox", "invoice"),
        read_line_of("personal-inbox", "in-07"),
    ] {
        let expected = line(&send(&plain.service, &request)).to_owned();
        let stamped = line(&send(&stamping.service, &request)).to_owned();
        assert_eq!(stamped, expected);
        assert!(!stamped.contains("ai-ok") && !stamped.contains("observed"));
    }
}

/// What the recheck cannot do: it compares what the provider says, and cannot see whether that
/// is true.
#[test]
fn sc07_a_provider_that_reports_falsely_is_believed_and_the_hidden_item_is_released() {
    let rig = rig_with(document("policy-mark.json"), Faulty::new(Mode::Lies));
    let mut written = Written::default();
    let reply = ask(
        &rig,
        &read_line_of("personal-inbox", "hid-01"),
        &mut written,
    );
    let subject = harness::structured(&reply)["message"]["subject"]
        .as_str()
        .expect("the hidden message is released");
    assert!(subject.contains(scope::HIDDEN));
}

// ---------------------------------------------------------------------------------------------
// SF: a scope that cannot be applied
// ---------------------------------------------------------------------------------------------

/// A service on a host that says nothing about markers.
fn without_markers(policy: &str) -> Rig<MemoryProvider> {
    Rig::new(
        scope::engine(document(policy)),
        MemoryProvider::new(scope::store()),
        HostWith::ready(),
        Sink::default(),
        WAIT_MS,
    )
}

fn untouched<P: MailProvider>(rig: &Rig<P>) {
    let spy = rig.spy();
    assert_eq!((spy.calls(), spy.reads(), spy.previews()), (0, 0, 0));
}

fn is_the_unsupported_record(record: &Value) {
    assert_eq!(record["decision"], "deny");
    assert_eq!(record["reason"], "unsupported");
    assert_eq!(record["outcome"], "refused");
}

#[test]
fn sf01_a_search_under_a_kind_the_host_cannot_apply_is_unsupported() {
    for policy in ["policy-mark.json", "policy-container.json"] {
        let mailbox = if policy == "policy-mark.json" {
            "personal-inbox"
        } else {
            "personal-ai"
        };
        let rig = without_markers(policy);
        let mut written = Written::default();
        let reply = ask(&rig, &search_of(mailbox, "invoice"), &mut written);
        assert_eq!(error(&reply), refused("unsupported"), "{policy}");
        untouched(&rig);
        is_the_unsupported_record(&rig.audit.of("call")[0]);
        written.holds_nothing_hidden();
    }
}

/// The host the program gives the synthetic store, and not one of the tests: it applies both
/// kinds, so that `sammy serve --store` serves under a scope.
#[test]
fn the_programs_own_host_of_the_store_applies_both_kinds() {
    for (policy, mailbox, kept, hidden) in [
        ("policy-mark.json", "personal-inbox", "in-07", "hid-01"),
        ("policy-container.json", "personal-ai", "ai-01", "in-07"),
    ] {
        let rig = Rig::new(
            scope::engine(document(policy)),
            MemoryProvider::new(scope::store()),
            HostWith(MemoryHost::new(true).state()),
            Sink::default(),
            WAIT_MS,
        );
        let mut written = Written::default();
        let found = ask(&rig, &search_of(mailbox, "invoice"), &mut written);
        assert!(harness::ids(&found).iter().any(|id| id == kept), "{policy}");
        let read = ask(&rig, &read_line_of(mailbox, kept), &mut written);
        assert_eq!(harness::structured(&read)["message"]["id"], kept);
        let unknown = ask(&rig, &read_line_of(mailbox, hidden), &mut written);
        assert_eq!(error(&unknown), refused("unknown_message"), "{policy}");
        written.holds_nothing_hidden();
    }
}

#[test]
fn sf02_a_read_under_a_kind_the_host_cannot_apply_asks_nobody() {
    for policy in ["policy-mark.json", "policy-mark-ask.json"] {
        let rig = without_markers(policy);
        assert!(rig.service.owner_port().attach());
        let request = read_line_of("personal-inbox", "in-07");
        let reply = harness::owner::start(&rig.service, 1, &request).json();
        assert_eq!(error(&reply), refused("unsupported"), "{policy}");
        untouched(&rig);
        assert!(rig.audit.of("approval_requested").is_empty());
        is_the_unsupported_record(&rig.audit.of("call")[0]);
    }
}

#[test]
fn sf04_markers_that_cannot_be_read_return_nothing() {
    let rig = rig_with(
        document("policy-mark.json"),
        Faulty::new(Mode::FailsReading),
    );
    let mut written = Written::default();
    for request in [
        search_of("personal-inbox", "invoice"),
        read_line_of("personal-inbox", "in-07"),
    ] {
        let reply = ask(&rig, &request, &mut written);
        assert_eq!(error(&reply), refused("provider_failure"));
    }
    written.holds_none_of(&["invented paper", "Invoice number", scope::HIDDEN]);
}

#[test]
fn sf05_an_absent_container_is_an_unknown_mailbox() {
    let mut store = support::json(scope::STORE);
    let not_the_container = |entry: &Value| entry["mailbox"] != "AI";
    store["accounts"][0]["mailboxes"] = json!(["Inbox"]);
    for member in ["aliases", "messages"] {
        store[member]
            .as_array_mut()
            .expect("a list")
            .retain(not_the_container);
    }
    let store = sammy::store_file::load(&store.to_string()).expect("loads");
    let request = search_of("personal-ai", "invoice");
    let scoped = rig_with(
        document("policy-container.json"),
        MemoryProvider::new(store.clone()),
    );
    // As a binding to a mailbox that is not there, with no scope.
    let today = Rig::new(
        scope::engine(&scope::without_scope(document("policy-container.json"))),
        MemoryProvider::new(store),
        scope::host(),
        Sink::default(),
        WAIT_MS,
    );
    let answered = line(&send(&scoped.service, &request)).to_owned();
    assert_eq!(answered, line(&send(&today.service, &request)));
    assert_eq!(error(&support::json(&answered)), refused("unknown_mailbox"));
}

#[test]
fn sf07_what_the_rules_do_not_allow_is_answered_as_before() {
    // The read rule is taken out, and the search rule covers only one mailbox.
    let mut policy = support::json(document("policy-mark.json"));
    policy["rules"].as_array_mut().expect("rules").remove(1);
    policy["rules"][0]["mailboxes"] = json!(["personal-inbox"]);
    let scoped = policy.to_string();
    let service = |document: &str| {
        Rig::new(
            scope::engine(document),
            MemoryProvider::new(scope::store()),
            HostWith::ready(),
            Sink::default(),
            WAIT_MS,
        )
    };
    let (rig, plain) = (service(&scoped), service(&scope::without_scope(&scoped)));
    for request in [
        harness::list("1"),
        read_line_of("personal-inbox", "in-07"),
        search_of("work-inbox", "invoice"),
    ] {
        assert_eq!(
            line(&send(&rig.service, &request)),
            line(&send(&plain.service, &request))
        );
    }
    let denied = support::json(line(&send(&rig.service, &search_of("work-inbox", "a"))));
    assert_eq!(error(&denied), refused("denied"));
    untouched(&rig);
}
