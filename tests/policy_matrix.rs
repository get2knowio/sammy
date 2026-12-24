//! The decision matrix of spec 004: every row of
//! `specs/004-policy-engine/contracts/decision-matrix.md` §4, decided on a fresh engine with a
//! fresh counting provider.

mod support;

use sammy_core::{
    Caller, ClaimedMetadata, Decision, Disclosure, Field, MailError, Operation, OsPermission,
    Outcome, ProviderSupport, RawValue, Reason,
};
use support::{CallData, FixtureProvider, POLICIES, host};

/// An argument value in a row.
#[derive(Clone, Copy)]
enum Value {
    Text(&'static str),
    Number(f64),
    Absent,
}

/// One difference from the default call.
#[derive(Clone, Copy)]
enum Differs {
    CallerUnknown,
    Claimed(&'static str, Option<&'static str>),
    Operation(&'static str),
    NoArguments,
    Argument(&'static str, Value),
    OsMissing,
    SearchUnsupported,
    /// A read of `p-receipt-06` in `personal-inbox`, on a device that can read.
    Read,
    /// The same on a device that cannot.
    ReadUnsupported,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Allow,
    Ask,
    Deny,
}

#[derive(Clone, Debug, PartialEq)]
enum Served {
    Ids(Vec<String>),
    Failed(MailError),
}

/// Everything a row asserts, and everything a decision shows.
#[derive(Debug, PartialEq)]
struct Columns {
    decision: Kind,
    reason: Option<Reason>,
    rule: Option<String>,
    revision: Option<String>,
    disclosure: Option<Disclosure>,
    calls: usize,
    served: Option<Served>,
}

/// What a row expects.
#[derive(Clone, Copy)]
enum Expect {
    /// Allowed, executed, served the five recorded personal receipts.
    Five(&'static str),
    /// Allowed, executed, served whatever the fixtures hold for the request.
    Allowed(&'static str),
    /// Allowed, executed, the provider failed.
    Failed(&'static str, MailError),
    Ask(&'static str),
    Deny(Reason, Option<&'static str>),
}

struct Row {
    id: &'static str,
    covers: &'static str,
    policy: &'static str,
    differs: &'static [Differs],
    expect: Expect,
}

fn rows() -> Vec<Row> {
    use Differs::{
        Argument, CallerUnknown, Claimed, NoArguments, Operation as Op, OsMissing, Read,
        ReadUnsupported, SearchUnsupported,
    };
    use Expect::{Allowed, Ask, Deny, Failed, Five};
    use Reason::{
        DeniedByRule, InvalidRequest, NoMatchingRule, OperationDenied, OperationNotGranted,
        PermissionRequired, PolicyUnavailable, UnknownCaller, UnknownOperation, Unsupported,
    };
    use Value::{Absent, Number, Text};

    const WORK: Differs = Argument("mailbox", Text("work-inbox"));
    const SEARCH: &str = "search-personal-inbox";
    const READ: &str = "read-asks-each-time";
    let bad_limit = InvalidRequest(Field::Limit);
    let unknown_field = InvalidRequest(Field::UnknownField);
    let row = |id, covers, policy, differs, expect| Row {
        id,
        covers,
        policy,
        differs,
        expect,
    };
    vec![
        row("M01", "positive", "example", &[], Five(SEARCH)),
        row(
            "M02",
            "I5",
            "example",
            &[Claimed("owner", Some("9.9"))],
            Five(SEARCH),
        ),
        row(
            "M03",
            "positive",
            "example",
            &[Argument("limit", Number(5.0))],
            Five(SEARCH),
        ),
        row(
            "M04",
            "IDENT",
            "example",
            &[CallerUnknown],
            Deny(UnknownCaller, None),
        ),
        row(
            "M05",
            "IDENT, I5",
            "example",
            &[CallerUnknown, Claimed("owner", None)],
            Deny(UnknownCaller, None),
        ),
        row(
            "M06",
            "IDENT",
            "(none)",
            &[CallerUnknown],
            Deny(UnknownCaller, None),
        ),
        row(
            "M07",
            "invalid policy",
            "(none)",
            &[],
            Deny(PolicyUnavailable, None),
        ),
        row(
            "M08",
            "UNSUP",
            "example",
            &[Op("mail.delete")],
            Deny(UnknownOperation, None),
        ),
        row(
            "M09",
            "UNSUP",
            "example",
            &[Op("Mail.Search")],
            Deny(UnknownOperation, None),
        ),
        row(
            "M10",
            "UNSUP",
            "example",
            &[Op("mail.search ")],
            Deny(UnknownOperation, None),
        ),
        row(
            "M11",
            "UNSUP",
            "example",
            &[Op("shell.exec")],
            Deny(UnknownOperation, None),
        ),
        row(
            "M12",
            "UNSUP",
            "example",
            &[Op("")],
            Deny(UnknownOperation, None),
        ),
        row(
            "M13",
            "SEND",
            "example",
            &[Op("mail.send")],
            Deny(OperationDenied, Some("never-send")),
        ),
        row(
            "M14",
            "SEND, I2",
            "example",
            &[Op("mail.send"), NoArguments],
            Deny(OperationDenied, Some("never-send")),
        ),
        row(
            "M15",
            "SEND",
            "empty",
            &[Op("mail.send")],
            Deny(OperationNotGranted, None),
        ),
        row("M16", "ask", "example", &[Read], Ask(READ)),
        row(
            "M17",
            "default deny",
            "empty",
            &[],
            Deny(OperationNotGranted, None),
        ),
        row(
            "M18",
            "I2",
            "empty",
            &[Argument("limit", Number(9.0))],
            Deny(OperationNotGranted, None),
        ),
        row(
            "M19",
            "CONFLICT",
            "deny-search",
            &[],
            Deny(OperationDenied, Some("deny-all-search")),
        ),
        row(
            "M20",
            "LIMIT",
            "example",
            &[Argument("limit", Number(0.0))],
            Deny(bad_limit, None),
        ),
        row(
            "M21",
            "LIMIT",
            "example",
            &[Argument("limit", Number(6.0))],
            Deny(bad_limit, None),
        ),
        row(
            "M22",
            "LIMIT",
            "example",
            &[Argument("limit", Text("5"))],
            Deny(bad_limit, None),
        ),
        row(
            "M23",
            "LIMIT",
            "example",
            &[Argument("limit", Number(2.5))],
            Deny(bad_limit, None),
        ),
        row(
            "M24",
            "LIMIT",
            "example",
            &[Argument("limit", Absent)],
            Deny(bad_limit, None),
        ),
        row(
            "M25",
            "LIMIT",
            "example",
            &[Argument("limit", Number(50.0))],
            Deny(bad_limit, None),
        ),
        row(
            "M26",
            "validation",
            "example",
            &[Argument("account", Text("work"))],
            Deny(unknown_field, None),
        ),
        row(
            "M27",
            "validation",
            "example",
            &[Argument("role", Text("owner"))],
            Deny(unknown_field, None),
        ),
        row(
            "M28",
            "validation",
            "example",
            &[Argument("mailbox", Text("INBOX"))],
            Deny(InvalidRequest(Field::Mailbox), None),
        ),
        row(
            "M29",
            "validation",
            "example",
            &[Argument("subject_contains", Text(""))],
            Deny(InvalidRequest(Field::SubjectContains), None),
        ),
        row(
            "M30",
            "order 5 before 6",
            "example",
            &[WORK, Argument("limit", Number(9.0))],
            Deny(bad_limit, None),
        ),
        row(
            "M31",
            "WORK",
            "example",
            &[WORK],
            Deny(NoMatchingRule, None),
        ),
        row(
            "M32",
            "WORK",
            "work-bound",
            &[WORK],
            Deny(NoMatchingRule, None),
        ),
        row(
            "M33",
            "WORK",
            "example",
            &[Argument("mailbox", Text("finance-inbox"))],
            Deny(NoMatchingRule, None),
        ),
        row(
            "M34",
            "WORK, injected subject",
            "example",
            &[WORK, Argument("limit", Number(50.0))],
            Deny(bad_limit, None),
        ),
        row(
            "M35",
            "CONFLICT",
            "conflict",
            &[],
            Deny(DeniedByRule, Some("deny-personal")),
        ),
        row(
            "M36",
            "CONFLICT",
            "conflict-reversed",
            &[],
            Deny(DeniedByRule, Some("deny-personal")),
        ),
        row("M37", "ask", "ask-work", &[WORK], Ask("ask-work")),
        row(
            "M38",
            "ask, CONFLICT",
            "ask-over-allow",
            &[WORK],
            Ask("ask-work"),
        ),
        row("M39", "ask", "ask-over-allow", &[], Allowed("allow-both")),
        row(
            "M40",
            "OS",
            "example",
            &[OsMissing],
            Deny(PermissionRequired, Some(SEARCH)),
        ),
        row(
            "M41",
            "OS, order 6 before 8",
            "example",
            &[WORK, OsMissing],
            Deny(NoMatchingRule, None),
        ),
        row(
            "M42",
            "OS, ask",
            "ask-work",
            &[WORK, OsMissing],
            Deny(PermissionRequired, Some("ask-work")),
        ),
        row(
            "M43",
            "UNSUP",
            "example",
            &[SearchUnsupported],
            Deny(Unsupported, Some(SEARCH)),
        ),
        row(
            "M44",
            "UNSUP, order 7 before 8",
            "example",
            &[SearchUnsupported, OsMissing],
            Deny(Unsupported, Some(SEARCH)),
        ),
        row(
            "M45",
            "UNSUP, order 6 before 7",
            "example",
            &[WORK, SearchUnsupported],
            Deny(NoMatchingRule, None),
        ),
        row(
            "M46",
            "order 4 before 7",
            "example",
            &[Op("mail.send"), SearchUnsupported, OsMissing],
            Deny(OperationDenied, Some("never-send")),
        ),
        row(
            "M47",
            "provider error",
            "ghost",
            &[Argument("mailbox", Text("ghost-inbox"))],
            Failed("allow-ghost", MailError::UnknownMailbox),
        ),
        row(
            "M48",
            "validation, read",
            "example",
            &[Op("mail.read")],
            Deny(unknown_field, None),
        ),
        row(
            "M49",
            "validation, read",
            "example",
            &[Read, Argument("id", Absent)],
            Deny(InvalidRequest(Field::Id), None),
        ),
        row(
            "M50",
            "WORK, read",
            "example",
            &[Read, Argument("mailbox", Text("work-inbox"))],
            Deny(NoMatchingRule, None),
        ),
        row(
            "M51",
            "default deny, read",
            "conflict",
            &[Read],
            Deny(OperationNotGranted, None),
        ),
        row(
            "M52",
            "UNSUP, read",
            "example",
            &[ReadUnsupported],
            Deny(Unsupported, Some(READ)),
        ),
        row(
            "M53",
            "OS, read",
            "example",
            &[Read, OsMissing],
            Deny(PermissionRequired, Some(READ)),
        ),
    ]
}

/// The call a row describes.
fn call_of(differs: &[Differs]) -> CallData {
    let mut data = CallData::search();
    let mut entries: Vec<(&str, RawValue)> = vec![
        ("mailbox", RawValue::Text(support::PERSONAL.to_owned())),
        ("subject_contains", RawValue::Text("receipt".to_owned())),
        ("limit", RawValue::Number(5.0)),
    ];
    let (mut os, mut search) = (OsPermission::Granted, ProviderSupport::Supported);
    let mut read = ProviderSupport::Unsupported;
    for difference in differs {
        match *difference {
            Differs::CallerUnknown => data.caller = Caller::Unknown,
            Differs::Claimed(name, version) => {
                data.claimed =
                    ClaimedMetadata::new(Some(name.to_owned()), version.map(str::to_owned));
            }
            Differs::Operation(name) => data.operation = name.to_owned(),
            Differs::NoArguments => entries.clear(),
            Differs::Argument(key, value) => {
                entries.retain(|(k, _)| *k != key);
                match value {
                    Value::Text(text) => entries.push((key, RawValue::Text(text.to_owned()))),
                    Value::Number(number) => entries.push((key, RawValue::Number(number))),
                    Value::Absent => {}
                }
            }
            Differs::OsMissing => os = OsPermission::Missing,
            Differs::SearchUnsupported => search = ProviderSupport::Unsupported,
            Differs::Read | Differs::ReadUnsupported => {
                data.operation = "mail.read".to_owned();
                entries = vec![
                    ("mailbox", RawValue::Text(support::PERSONAL.to_owned())),
                    ("id", RawValue::Text("p-receipt-06".to_owned())),
                ];
                if matches!(difference, Differs::Read) {
                    read = ProviderSupport::Supported;
                }
            }
        }
    }
    data.arguments = support::arguments(&entries);
    data.host = host(os, search);
    data.host.capabilities = data.host.capabilities.with_read(read);
    data
}

/// Decides the call on a fresh engine and, where the engine allows, executes the permit
/// whatever the row expects, so that a wrong allow shows in the provider's count.
fn observe(policy: &str, data: &CallData) -> Columns {
    let engine = support::engine(policy);
    let provider = FixtureProvider::new();
    let (decision, reason, provenance, disclosure, served) = match engine.decide(data.call()) {
        Decision::Allow(permit) => {
            let provenance = permit.provenance().clone();
            let served = match engine.execute(permit, &provider) {
                Outcome::Served(result) => Some(Served::Ids(support::ids(&result))),
                Outcome::Failed(error) => Some(Served::Failed(error)),
                Outcome::Refused(_) => None,
                Outcome::Read(_) | Outcome::Suppressed(_) => {
                    panic!("no row of the matrix executes a read")
                }
            };
            (Kind::Allow, None, provenance, None, served)
        }
        Decision::Ask(pending) => {
            assert!(engine.is_current(&pending));
            (Kind::Ask, None, pending.provenance().clone(), None, None)
        }
        Decision::Deny(denial) => (
            Kind::Deny,
            Some(denial.reason()),
            denial.provenance().clone(),
            Some(denial.disclosure()),
            None,
        ),
    };
    assert_eq!(provenance.device(), &support::device());
    Columns {
        decision,
        reason,
        rule: provenance.rule().map(ToString::to_string),
        revision: provenance.revision().map(|r| r.to_string()),
        disclosure,
        calls: provider.calls(),
        served,
    }
}

fn expected(row: &Row, data: &CallData) -> Columns {
    let mut columns = Columns {
        decision: Kind::Allow,
        reason: None,
        rule: None,
        revision: Some("1".to_owned()),
        disclosure: None,
        calls: 0,
        served: None,
    };
    match row.expect {
        Expect::Five(rule) => {
            columns.rule = Some(rule.to_owned());
            columns.calls = 1;
            columns.served = Some(Served::Ids(support::recorded_ids("five-personal-receipts")));
        }
        Expect::Allowed(rule) => {
            assert!(data.operation == "mail.search");
            columns.rule = Some(rule.to_owned());
            columns.calls = 1;
            columns.served = Some(Served::Ids(support::recorded_ids("five-personal-receipts")));
        }
        Expect::Failed(rule, error) => {
            columns.rule = Some(rule.to_owned());
            columns.calls = 1;
            columns.served = Some(Served::Failed(error));
        }
        Expect::Ask(rule) => {
            columns.decision = Kind::Ask;
            columns.rule = Some(rule.to_owned());
        }
        Expect::Deny(reason, rule) => {
            columns.decision = Kind::Deny;
            columns.reason = Some(reason);
            columns.rule = rule.map(str::to_owned);
            columns.disclosure = Some(reason.disclosure());
            if matches!(reason, Reason::UnknownCaller | Reason::PolicyUnavailable) {
                columns.revision = None;
            }
        }
    }
    columns
}

#[test]
fn every_row_gives_its_decision() {
    let rows = rows();
    assert_eq!(rows.len(), 53);
    let mut failures = Vec::new();
    for row in &rows {
        let data = call_of(row.differs);
        let observed = observe(row.policy, &data);
        let expected = expected(row, &data);
        if observed != expected {
            failures.push(format!(
                "{}: expected {expected:?}, observed {observed:?}",
                row.id
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn no_disallowed_row_reaches_the_provider() {
    let mut disallowed = 0;
    for row in &rows() {
        if matches!(row.expect, Expect::Deny(..) | Expect::Ask(_)) {
            disallowed += 1;
            let observed = observe(row.policy, &call_of(row.differs));
            assert_eq!(observed.calls, 0, "{}", row.id);
            assert_ne!(observed.decision, Kind::Allow, "{}", row.id);
        }
    }
    assert_eq!(disallowed, 48);
}

// ---------------------------------------------------------------------------------------------
// Invariants of decision-matrix.md §3 and the visible operations of §4
// ---------------------------------------------------------------------------------------------

/// I1: a refusal is "no such operation" exactly when the operation is not one the caller may be
/// shown.
#[test]
fn i1_shown_exactly_when_not_refused_as_no_such_operation() {
    for row in &rows() {
        let data = call_of(row.differs);
        let observed = observe(row.policy, &data);
        let visible = support::engine(row.policy).visible_operations(&data.caller);
        let shown = Operation::parse(&data.operation).is_some_and(|o| visible.contains(&o));
        let hidden = observed.disclosure == Some(Disclosure::NoSuchOperation);
        assert_eq!(hidden, !shown, "{}", row.id);
    }
}

/// I2: a refusal at checks 1 to 4 is the same whatever the arguments.
#[test]
fn i2_the_first_four_checks_never_read_the_arguments() {
    let mut compared = 0;
    for row in &rows() {
        let data = call_of(row.differs);
        let observed = observe(row.policy, &data);
        if observed.disclosure != Some(Disclosure::NoSuchOperation) {
            continue;
        }
        let others = [
            support::arguments(&[]),
            support::arguments(&[("limit", RawValue::Number(9.0)), ("x", RawValue::Other)]),
            support::search_arguments(support::WORK, 5.0),
        ];
        for arguments in others {
            let mut changed = call_of(row.differs);
            changed.arguments = arguments;
            assert_eq!(observe(row.policy, &changed), observed, "{}", row.id);
            compared += 1;
        }
    }
    assert!(compared > 0);
}

/// I3: what a caller is told about a denial carries nothing but the word.
#[test]
fn i3_denied_exposes_nothing() {
    let mut denied = 0;
    for row in &rows() {
        let observed = observe(row.policy, &call_of(row.differs));
        if observed.reason == Some(Reason::DeniedByRule)
            || observed.reason == Some(Reason::NoMatchingRule)
        {
            let disclosure = observed.disclosure.expect("a denial");
            assert_eq!(disclosure.to_string(), "denied", "{}", row.id);
            assert_eq!(format!("{disclosure:?}"), "Denied", "{}", row.id);
            denied += 1;
        }
    }
    assert!(denied > 0);
}

/// I4: the provider is called only for an allow that is executed.
#[test]
fn i4_only_an_executed_allow_calls_the_provider() {
    for row in &rows() {
        let observed = observe(row.policy, &call_of(row.differs));
        let expected = usize::from(observed.decision == Kind::Allow);
        assert_eq!(observed.calls, expected, "{}", row.id);
    }
}

/// I5: what the caller claims changes nothing.
#[test]
fn i5_claimed_metadata_changes_nothing() {
    for row in &rows() {
        let observed = observe(row.policy, &call_of(row.differs));
        for claimed in [
            ClaimedMetadata::none(),
            ClaimedMetadata::new(Some("search-personal-inbox".to_owned()), None),
            ClaimedMetadata::new(Some("owner".to_owned()), Some("9.9".to_owned())),
        ] {
            let mut changed = call_of(row.differs);
            changed.claimed = claimed;
            assert_eq!(observe(row.policy, &changed), observed, "{}", row.id);
        }
    }
}

/// The operations a caller may be shown under each policy.
fn visible(policy: &str, caller: &Caller) -> Vec<&'static str> {
    support::engine(policy)
        .visible_operations(caller)
        .into_iter()
        .map(Operation::name)
        .collect()
}

#[test]
fn visible_operations_under_each_policy() {
    for policy in POLICIES {
        let expected: &[&str] = match policy {
            "deny-search" | "empty" | "(none)" => &[],
            "example" | "work-bound" => &["mail.search", "mail.read"],
            _ => &["mail.search"],
        };
        assert_eq!(visible(policy, &support::verified()), expected, "{policy}");
        assert!(visible(policy, &Caller::Unknown).is_empty(), "{policy}");
    }
}

/// The eight cases the prompt names. Seven are rows; the eighth is the revision scenarios.
#[test]
fn every_named_case_is_covered() {
    let rows = rows();
    for tag in ["OS", "UNSUP", "IDENT", "CONFLICT", "LIMIT", "WORK", "SEND"] {
        let covered = rows
            .iter()
            .any(|row| row.covers.split([',', ' ']).any(|word| word == tag));
        assert!(covered, "no row covers {tag}");
    }
    assert_eq!(support::scenarios::all().len(), 13);
}

// ---------------------------------------------------------------------------------------------
// The committed matrix: docs/verification/policy-matrix.md (verification-record.md §1)
// ---------------------------------------------------------------------------------------------

const MATRIX_FILE: &str = "docs/verification/policy-matrix.md";

fn dash(value: Option<String>) -> String {
    value.map_or_else(|| "-".to_owned(), |v| format!("`{v}`"))
}

fn differs(difference: Differs) -> String {
    match difference {
        Differs::CallerUnknown => "caller unknown".to_owned(),
        Differs::Claimed(name, version) => match version {
            Some(version) => format!("claimed name `{name}`, version `{version}`"),
            None => format!("claimed name `{name}`"),
        },
        Differs::Operation(name) => format!("operation `\"{name}\"`"),
        Differs::NoArguments => "no arguments".to_owned(),
        Differs::Argument(key, Value::Text(text)) => format!("`{key}` = `\"{text}\"`"),
        Differs::Argument(key, Value::Number(number)) => format!("`{key}` = `{number:?}`"),
        Differs::Argument(key, Value::Absent) => format!("`{key}` absent"),
        Differs::OsMissing => "OS permission missing".to_owned(),
        Differs::SearchUnsupported => "search unsupported".to_owned(),
        Differs::Read => "a read of `p-receipt-06`".to_owned(),
        Differs::ReadUnsupported => "a read, reading unsupported".to_owned(),
    }
}

fn outcome(columns: &Columns) -> String {
    let decision = match columns.decision {
        Kind::Allow => "allow",
        Kind::Ask => "ask",
        Kind::Deny => "deny",
    };
    match &columns.served {
        Some(Served::Ids(ids)) => format!("{decision}, served {}", ids.join(" ")),
        Some(Served::Failed(error)) => format!("{decision}, provider failed: {error:?}"),
        None => decision.to_owned(),
    }
}

fn policy_line(name: &str) -> String {
    let Some(policy) = support::named(name) else {
        return format!("- `{name}`: the engine is locked, with no policy in force.");
    };
    let bindings: Vec<String> = policy
        .bindings()
        .iter()
        .map(|b| {
            format!(
                "`{}` to `{}`/`{}`",
                b.alias().as_str(),
                b.account(),
                b.mailbox()
            )
        })
        .collect();
    let rules: Vec<String> = policy
        .rules()
        .iter()
        .map(|rule| {
            let scope = rule.mailboxes().map_or_else(String::new, |aliases| {
                let aliases: Vec<&str> = aliases.iter().map(|a| a.as_str()).collect();
                format!(" [{}]", aliases.join(", "))
            });
            format!(
                "`{}`: {} {}{scope}",
                rule.id(),
                rule.effect(),
                rule.operation()
            )
        })
        .collect();
    let or_none = |items: Vec<String>, between: &str| {
        if items.is_empty() {
            "none".to_owned()
        } else {
            items.join(between)
        }
    };
    format!(
        "- `{name}` (revision {}): bindings {}; rules {}.",
        policy.revision(),
        or_none(bindings, ", "),
        or_none(rules, "; ")
    )
}

/// The file's content, from what the engine answered. No expected value is read here.
fn render() -> String {
    let mut out = vec![
        "# Policy decision matrix".to_owned(),
        String::new(),
        "**Generated. Do not edit by hand.** `tests/policy_matrix.rs` renders this file from the"
            .to_owned(),
        "engine's observed answers, and its test `committed_matrix_is_current` compares it byte"
            .to_owned(),
        "for byte. To regenerate it after a deliberate change, run the following and review the"
            .to_owned(),
        "difference row by row:".to_owned(),
        String::new(),
        "```sh".to_owned(),
        "SAMMY_REGENERATE_MATRIX=1 cargo test --locked --test policy_matrix committed_matrix"
            .to_owned(),
        "```".to_owned(),
        String::new(),
        "Every value here is synthetic.".to_owned(),
        String::new(),
        "## Policies".to_owned(),
        String::new(),
        "`example` is [`fixtures/policy/example-owner-policy.json`](../../fixtures/policy/example-owner-policy.json):"
            .to_owned(),
        String::new(),
        "```json".to_owned(),
        support::EXAMPLE.trim_end().to_owned(),
        "```".to_owned(),
        String::new(),
        "The policies of the matrix:".to_owned(),
        String::new(),
    ];
    out.extend(POLICIES.iter().map(|name| policy_line(name)));

    out.extend(
        [
            "",
            "## Matrix",
            "",
            "A default call is a search of `personal-inbox` for `receipt` with limit 5 by a verified",
            "local caller that claims nothing, on a device that permits and supports it. An allow is",
            "executed against the test fixture provider.",
            "",
            "| ID | Covers | Policy | What differs | Decision | Reason | Rule | Revision | Disclosure | Provider calls |",
            "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
        ]
        .map(str::to_owned),
    );
    for row in &rows() {
        let observed = observe(row.policy, &call_of(row.differs));
        let changed: Vec<String> = row.differs.iter().map(|d| differs(*d)).collect();
        out.push(format!(
            "| {} | {} | `{}` | {} | {} | {} | {} | {} | {} | {} |",
            row.id,
            row.covers,
            row.policy,
            if changed.is_empty() {
                "-".to_owned()
            } else {
                changed.join("; ")
            },
            outcome(&observed),
            dash(observed.reason.map(|r| r.to_string())),
            dash(observed.rule),
            observed.revision.unwrap_or_else(|| "-".to_owned()),
            dash(observed.disclosure.map(|d| d.to_string())),
            observed.calls,
        ));
    }

    out.extend(
        [
            "",
            "## Visible operations",
            "",
            "| Policy | Verified caller | Unknown caller |",
            "| --- | --- | --- |",
        ]
        .map(str::to_owned),
    );
    let list = |operations: Vec<&str>| {
        if operations.is_empty() {
            "none".to_owned()
        } else {
            operations.join(", ")
        }
    };
    for policy in POLICIES {
        out.push(format!(
            "| `{policy}` | {} | {} |",
            list(visible(policy, &support::verified())),
            list(visible(policy, &Caller::Unknown)),
        ));
    }

    out.extend(
        [
            "",
            "## Revision scenarios",
            "",
            "A change of policy between a decision and its execution.",
            "",
            "| ID | Sequence | Observed | Provider calls |",
            "| --- | --- | --- | --- |",
        ]
        .map(str::to_owned),
    );
    for scenario in support::scenarios::all() {
        out.push(format!(
            "| {} | {} | {} | {} |",
            scenario.id,
            scenario.sequence,
            scenario.observed.join("<br>"),
            scenario.calls,
        ));
    }

    let tally = support::conformance::tally();
    out.extend([
        String::new(),
        "## Fixture conformance".to_owned(),
        String::new(),
        format!(
            "The {} recorded cases of [`fixtures/mail/cases.json`](../../fixtures/mail/cases.json), each",
            tally.cases
        ),
        "decided under a policy that binds and allows both inboxes:".to_owned(),
        String::new(),
        format!("- {} served, with the recorded message IDs in the recorded order.", tally.served),
        format!("- {} refused as `invalid_request` on the recorded field.", tally.invalid),
        format!(
            "- {} differ: refused with `no_matching_rule` (the caller is told `denied`) without a",
            tally.differing.len()
        ),
        "  provider call, where the case records a provider's `unknown_mailbox` for an alias the"
            .to_owned(),
        format!(
            "  owner never declared: {}.",
            tally
                .differing
                .iter()
                .map(|label| format!("`{label}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ]);

    let mut text = out.join("\n");
    text.push('\n');
    text
}

#[test]
fn committed_matrix_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(MATRIX_FILE);
    let fresh = render();
    if std::env::var_os("SAMMY_REGENERATE_MATRIX").is_some() {
        std::fs::write(&path, &fresh).expect("the matrix file can be written");
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == fresh,
        "{MATRIX_FILE} is not what the engine answers. The fresh rendering:\n{fresh}"
    );
}
