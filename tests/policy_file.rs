//! The example owner policy, and every way a policy document is refused.

mod support;

use sammy::policy_file::{FileDefect, FileError, LoadError, Position, load};
use sammy_core::{
    Decision, Effect, Engine, Location, Operation, Policy, PolicyDefect, PolicyError, Profile,
    Reason, Replacement,
};
use support::{CallData, EXAMPLE, Spy};

const README: &str = include_str!("../README.md");

const MARKER: &str = "synthetic-marker-7f3a";

/// The example with one occurrence of `from` replaced.
fn edit(from: &str, to: &str) -> String {
    let edited = EXAMPLE.replacen(from, to, 1);
    assert_ne!(edited, EXAMPLE, "the edit of {from:?} changed nothing");
    edited
}

// ---------------------------------------------------------------------------------------------
// Part 1: the example
// ---------------------------------------------------------------------------------------------

/// Operation, effect, alias scope and rule identifier of each rule.
type Summary = Vec<(Operation, Effect, Option<Vec<String>>, String)>;

fn summary(policy: &Policy) -> Summary {
    policy
        .rules()
        .iter()
        .map(|rule| {
            (
                rule.operation(),
                rule.effect(),
                rule.mailboxes()
                    .map(|a| a.iter().map(|a| a.as_str().to_owned()).collect()),
                rule.id().to_string(),
            )
        })
        .collect()
}

#[test]
fn the_example_loads_as_written() {
    let policy = load(EXAMPLE).expect("the example is valid");
    assert_eq!(policy.revision().to_string(), "1");
    assert_eq!(policy.profile(), Profile::Local);
    let bindings: Vec<_> = policy
        .bindings()
        .iter()
        .map(|b| (b.alias().as_str(), b.account(), b.mailbox()))
        .collect();
    assert_eq!(bindings, [("personal-inbox", "personal", "INBOX")]);
    let personal = Some(vec!["personal-inbox".to_owned()]);
    let expected: Summary = vec![
        (
            Operation::MailSearch,
            Effect::Allow,
            personal,
            "search-personal-inbox".to_owned(),
        ),
        (
            Operation::MailRead,
            Effect::Ask,
            None,
            "read-asks-each-time".to_owned(),
        ),
        (
            Operation::MailSend,
            Effect::Deny,
            None,
            "never-send".to_owned(),
        ),
    ];
    assert_eq!(summary(&policy), expected);
    assert_eq!(
        policy,
        support::example(),
        "the test builder differs from the file"
    );
}

/// The README's table of what the owner controls, row by row.
#[test]
fn the_example_matches_the_readme_table() {
    let rows: Vec<Vec<&str>> = README
        .lines()
        .skip_while(|line| !line.starts_with("| Tool | Decision | Scope |"))
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    let policy = load(EXAMPLE).expect("the example is valid");
    assert_eq!(rows.len(), 4);
    let mut covered = Vec::new();
    for row in &rows {
        let [tool, decision, scope] = row.as_slice() else {
            panic!("a row has three cells: {row:?}");
        };
        if *tool == "Everything else" {
            assert_eq!(*decision, "Deny by default");
            continue;
        }
        let operation = Operation::parse(tool.trim_matches('`')).expect("a known tool");
        let effect = match *decision {
            "Allow" => Effect::Allow,
            "Ask each time" => Effect::Ask,
            "Deny" => Effect::Deny,
            other => panic!("unknown decision {other}"),
        };
        let rules: Vec<_> = policy
            .rules()
            .iter()
            .filter(|r| r.operation() == operation)
            .collect();
        assert_eq!(rules.len(), 1, "{tool}");
        assert_eq!(rules.first().map(|r| r.effect()), Some(effect), "{tool}");
        if operation == Operation::MailSearch {
            assert!(scope.starts_with("Personal inbox only."), "{scope}");
        }
        covered.push(operation);
    }
    assert_eq!(covered, Operation::ALL);
    assert_eq!(policy.rules().len(), 3, "the policy grants nothing else");
}

// ---------------------------------------------------------------------------------------------
// Part 2: every defect, with where it is
// ---------------------------------------------------------------------------------------------

fn file(defect: FileDefect, path: &str) -> LoadError {
    LoadError::File(FileError {
        defect,
        at: Position::Path(path.to_owned()),
    })
}

fn policy_error(defect: PolicyDefect, at: Location) -> LoadError {
    LoadError::Policy(PolicyError { defect, at })
}

const BINDING: &str = r#"{ "alias": "personal-inbox", "account": "personal", "mailbox": "INBOX" }"#;
const SCOPE: &str = r#""mailboxes": ["personal-inbox"],"#;

/// Documents the file layer refuses at a path.
fn file_cases() -> Vec<(&'static str, String, LoadError)> {
    use FileDefect::{DuplicateKey, MissingField, UnknownField, UnsupportedSchema, WrongType};
    let case = |label, document, defect, path| (label, document, file(defect, path));
    let revision = |to: &str| edit("\"revision\": 1", &format!("\"revision\": {to}"));
    vec![
        case(
            "key twice in the document",
            edit("\"revision\": 1,", "\"revision\": 1,\n  \"revision\": 2,"),
            DuplicateKey,
            "",
        ),
        case(
            "key twice, once written with an escape",
            edit(
                "\"revision\": 1,",
                "\"revision\": 1, \"\\u0072evision\": 2,",
            ),
            DuplicateKey,
            "",
        ),
        case(
            "key twice in a binding",
            edit(
                "\"account\": \"personal\",",
                "\"account\": \"personal\", \"account\": \"work\",",
            ),
            DuplicateKey,
            "/mailboxes/0",
        ),
        case(
            "key twice in a rule",
            edit(
                "\"effect\": \"allow\",",
                "\"effect\": \"deny\", \"effect\": \"allow\",",
            ),
            DuplicateKey,
            "/rules/0",
        ),
        case(
            "unknown field in the document",
            edit("\"schema\": 1,", "\"schema\": 1, \"owner\": \"x\","),
            UnknownField,
            "",
        ),
        case(
            "unknown field in a binding",
            edit("\"alias\":", "\"label\": \"x\", \"alias\":"),
            UnknownField,
            "/mailboxes/0",
        ),
        case(
            "unknown field in a rule",
            edit("\"effect\": \"ask\",", "\"effect\": \"ask\", \"until\": 1,"),
            UnknownField,
            "/rules/1",
        ),
        case(
            "no schema",
            edit("\"schema\": 1,", ""),
            MissingField,
            "/schema",
        ),
        case(
            "no revision",
            edit("\"revision\": 1,", ""),
            MissingField,
            "/revision",
        ),
        case(
            "no profile",
            edit("\"profile\": \"local\",", ""),
            MissingField,
            "/profile",
        ),
        case(
            "no mailboxes",
            r#"{"schema":1,"revision":1,"profile":"local","rules":[]}"#.to_owned(),
            MissingField,
            "/mailboxes",
        ),
        case(
            "no rules",
            r#"{"schema":1,"revision":1,"profile":"local","mailboxes":[]}"#.to_owned(),
            MissingField,
            "/rules",
        ),
        case(
            "no alias",
            edit("\"alias\": \"personal-inbox\", ", ""),
            MissingField,
            "/mailboxes/0/alias",
        ),
        case(
            "no account",
            edit("\"account\": \"personal\", ", ""),
            MissingField,
            "/mailboxes/0/account",
        ),
        case(
            "no mailbox",
            edit(", \"mailbox\": \"INBOX\"", ""),
            MissingField,
            "/mailboxes/0/mailbox",
        ),
        case(
            "no rule id",
            edit("\"id\": \"never-send\",", ""),
            MissingField,
            "/rules/2/id",
        ),
        case(
            "no operation",
            edit("\"operation\": \"mail.send\",", ""),
            MissingField,
            "/rules/2/operation",
        ),
        case(
            "no effect",
            edit("\"effect\": \"deny\",", ""),
            MissingField,
            "/rules/2/effect",
        ),
        case("document a list", "[]".to_owned(), WrongType, ""),
        case("document a number", "1".to_owned(), WrongType, ""),
        case(
            "schema text",
            edit("\"schema\": 1", "\"schema\": \"1\""),
            WrongType,
            "/schema",
        ),
        case("revision 1.0", revision("1.0"), WrongType, "/revision"),
        case("revision 1e0", revision("1e0"), WrongType, "/revision"),
        case("revision text", revision("\"1\""), WrongType, "/revision"),
        case("revision negative", revision("-1"), WrongType, "/revision"),
        case(
            "revision too large",
            revision("18446744073709551616"),
            WrongType,
            "/revision",
        ),
        case("revision null", revision("null"), WrongType, "/revision"),
        case(
            "profile number",
            edit("\"profile\": \"local\"", "\"profile\": 1"),
            WrongType,
            "/profile",
        ),
        case(
            "mailboxes an object",
            r#"{"schema":1,"revision":1,"profile":"local","mailboxes":{},"rules":[]}"#.to_owned(),
            WrongType,
            "/mailboxes",
        ),
        case(
            "rules text",
            r#"{"schema":1,"revision":1,"profile":"local","mailboxes":[],"rules":""}"#.to_owned(),
            WrongType,
            "/rules",
        ),
        case(
            "binding not an object",
            edit(BINDING, "1"),
            WrongType,
            "/mailboxes/0",
        ),
        case(
            "account number",
            edit("\"account\": \"personal\"", "\"account\": 1"),
            WrongType,
            "/mailboxes/0/account",
        ),
        case(
            "rule id number",
            edit("\"id\": \"never-send\"", "\"id\": 7"),
            WrongType,
            "/rules/2/id",
        ),
        case(
            "scope text",
            edit(SCOPE, "\"mailboxes\": \"personal-inbox\","),
            WrongType,
            "/rules/0/mailboxes",
        ),
        case(
            "scope entry number",
            edit(SCOPE, "\"mailboxes\": [\"personal-inbox\", 1],"),
            WrongType,
            "/rules/0/mailboxes/1",
        ),
        case(
            "note null",
            edit(
                "\"note\": \"Ask each time. Approval covers one message body.\"",
                "\"note\": null",
            ),
            WrongType,
            "/rules/1/note",
        ),
        case(
            "schema 2",
            edit("\"schema\": 1", "\"schema\": 2"),
            UnsupportedSchema,
            "/schema",
        ),
        case(
            "schema 0",
            edit("\"schema\": 1", "\"schema\": 0"),
            UnsupportedSchema,
            "/schema",
        ),
        // Simultaneous defects: document order, and within an object duplicate key, then
        // unknown field, then the members in the order of the format.
        case(
            "duplicate key before unknown field",
            edit(
                "\"schema\": 1,",
                "\"extra\": 1, \"schema\": 1, \"schema\": 1,",
            ),
            DuplicateKey,
            "",
        ),
        case(
            "unknown field before a wrong type",
            edit("\"schema\": 1,", "\"extra\": 1, \"schema\": \"x\","),
            UnknownField,
            "",
        ),
        case(
            "an earlier member before a later one",
            edit(
                "\"revision\": 1,\n  \"profile\": \"local\",",
                "\"profile\": 1,",
            ),
            MissingField,
            "/revision",
        ),
    ]
}

/// Documents that are well formed and describe an invalid policy: each `PolicyDefect`.
fn policy_cases() -> Vec<(&'static str, String, LoadError)> {
    use Location::{Binding, Document, Rule};
    use PolicyDefect as D;
    let case = |label, document, defect, at| (label, document, policy_error(defect, at));
    let scope = |to: &str| edit(SCOPE, to);
    let many = |count: usize, item: &dyn Fn(usize) -> String| {
        (0..count).map(item).collect::<Vec<_>>().join(",")
    };
    let document = |mailboxes: String, rules: String| {
        format!(
            r#"{{"schema":1,"revision":1,"profile":"local","mailboxes":[{mailboxes}],"rules":[{rules}]}}"#
        )
    };
    let bindings = many(65, &|i| {
        format!(r#"{{"alias":"m{i}","account":"a","mailbox":"b"}}"#)
    });
    let rules = many(257, &|i| {
        format!(r#"{{"id":"r{i}","operation":"mail.send","effect":"deny"}}"#)
    });
    let second_binding = format!("{BINDING}, {BINDING}");
    let note = "\"note\": \"Even if the mail app supports sending.\"";
    vec![
        case(
            "revision 0",
            edit("\"revision\": 1", "\"revision\": 0"),
            D::RevisionZero,
            Document,
        ),
        case(
            "profile",
            edit("\"profile\": \"local\"", "\"profile\": \"remote\""),
            D::UnknownProfile,
            Document,
        ),
        case(
            "65 bindings",
            document(bindings, String::new()),
            D::TooManyBindings,
            Document,
        ),
        case(
            "257 rules",
            document(String::new(), rules),
            D::TooManyRules,
            Document,
        ),
        case(
            "bad alias",
            edit("\"alias\": \"personal-inbox\"", "\"alias\": \"Personal\""),
            D::BadAlias,
            Binding(0),
        ),
        case(
            "empty account",
            edit("\"account\": \"personal\"", "\"account\": \"\""),
            D::BadBindingTarget,
            Binding(0),
        ),
        case(
            "alias twice",
            edit(BINDING, &second_binding),
            D::DuplicateAlias,
            Binding(1),
        ),
        case(
            "two aliases for one mailbox",
            edit(
                BINDING,
                &format!(
                    "{BINDING}, {}",
                    BINDING.replacen("personal-inbox", "other-name", 1)
                ),
            ),
            D::DuplicateTarget,
            Binding(1),
        ),
        case(
            "bad rule id",
            edit("\"id\": \"never-send\"", "\"id\": \"Never Send\""),
            D::BadRuleId,
            Rule(2),
        ),
        case(
            "rule id twice",
            edit(
                "\"id\": \"never-send\"",
                "\"id\": \"search-personal-inbox\"",
            ),
            D::DuplicateRuleId,
            Rule(2),
        ),
        case(
            "unknown operation",
            edit(
                "\"operation\": \"mail.send\"",
                "\"operation\": \"mail.delete\"",
            ),
            D::UnknownOperation,
            Rule(2),
        ),
        case(
            "unknown effect",
            edit("\"effect\": \"deny\"", "\"effect\": \"never\""),
            D::UnknownEffect,
            Rule(2),
        ),
        case("no scope", scope(""), D::ScopeRequired, Rule(0)),
        case(
            "scope on read",
            edit(
                "\"effect\": \"ask\",",
                &format!("\"effect\": \"ask\", {SCOPE}"),
            ),
            D::ScopeNotApplicable,
            Rule(1),
        ),
        case(
            "empty scope",
            scope("\"mailboxes\": [],"),
            D::EmptyScope,
            Rule(0),
        ),
        case(
            "bad scope alias",
            scope("\"mailboxes\": [\"INBOX\"],"),
            D::BadScopeAlias,
            Rule(0),
        ),
        case(
            "scope repeats",
            scope("\"mailboxes\": [\"personal-inbox\", \"personal-inbox\"],"),
            D::DuplicateScopeAlias,
            Rule(0),
        ),
        case(
            "undeclared alias",
            scope("\"mailboxes\": [\"work-inbox\"],"),
            D::UndeclaredAlias,
            Rule(0),
        ),
        case(
            "note with a control character",
            edit(note, "\"note\": \"a\\nb\""),
            D::BadNote,
            Rule(2),
        ),
    ]
}

/// Documents refused by the parser or the size check.
fn unreadable_cases() -> Vec<(&'static str, String, FileDefect)> {
    use FileDefect::{NotWellFormed, TooLarge};
    let nested = format!("{}{}", "[".repeat(200), "]".repeat(200));
    let large = format!("{EXAMPLE}{}", " ".repeat(1 << 20));
    vec![
        (
            "truncated",
            EXAMPLE.chars().take(100).collect(),
            NotWellFormed,
        ),
        ("trailing text", format!("{EXAMPLE}x"), NotWellFormed),
        ("a second value", format!("{EXAMPLE}{{}}"), NotWellFormed),
        (
            "byte-order mark",
            format!("\u{feff}{EXAMPLE}"),
            NotWellFormed,
        ),
        ("200 nested arrays", nested, NotWellFormed),
        ("empty", String::new(), NotWellFormed),
        (
            "an unpaired surrogate",
            edit("\"local\"", "\"\\ud800\""),
            NotWellFormed,
        ),
        (
            "a number no f64 holds",
            edit("\"revision\": 1", "\"revision\": 1e400"),
            NotWellFormed,
        ),
        ("over 1 MiB", large, TooLarge),
        ("one byte over 1 MiB", " ".repeat((1 << 20) + 1), TooLarge),
        (
            "over 1 MiB in bytes, not in characters",
            "é".repeat((1 << 19) + 1),
            TooLarge,
        ),
    ]
}

#[test]
fn every_invalid_document_is_refused_with_its_defect_and_position() {
    for (label, document, expected) in file_cases().into_iter().chain(policy_cases()) {
        assert_eq!(load(&document), Err(expected), "{label}");
    }
    for (label, document, defect) in unreadable_cases() {
        match load(&document) {
            Err(LoadError::File(error)) => {
                assert_eq!(error.defect, defect, "{label}");
                match (defect, error.at) {
                    (FileDefect::TooLarge, Position::Whole) => {}
                    (FileDefect::NotWellFormed, Position::Text { line, .. }) => {
                        assert!(line >= 1, "{label}");
                    }
                    (_, at) => panic!("{label}: unexpected position {at:?}"),
                }
            }
            other => panic!("{label}: {other:?}"),
        }
    }
}

/// A partly written file is never a shorter valid policy.
#[test]
fn every_truncation_is_refused() {
    let whole = EXAMPLE.trim_end();
    for (end, _) in whole.char_indices() {
        assert!(whole.get(..end).is_some_and(|text| load(text).is_err()));
    }
}

#[test]
fn a_document_of_exactly_1_mib_is_read() {
    let padded = format!("{EXAMPLE}{}", " ".repeat((1 << 20) - EXAMPLE.len()));
    assert_eq!(padded.len(), 1 << 20);
    assert!(load(&padded).is_ok());
}

// ---------------------------------------------------------------------------------------------
// Part 3: what an error says, and what it does to an engine
// ---------------------------------------------------------------------------------------------

/// Documents holding the marker in every place a document can hold text.
fn marked() -> Vec<(&'static str, String)> {
    let m = MARKER;
    vec![
        (
            "unknown key",
            edit(
                "\"schema\": 1,",
                &format!("\"schema\": 1, \"{m}\": \"{m}\","),
            ),
        ),
        (
            "repeated key",
            edit(
                "\"schema\": 1,",
                &format!("\"{m}\": 1, \"{m}\": 2, \"schema\": 1,"),
            ),
        ),
        (
            "wrong type",
            edit("\"revision\": 1", &format!("\"revision\": \"{m}\"")),
        ),
        (
            "profile",
            edit("\"profile\": \"local\"", &format!("\"profile\": \"{m}\"")),
        ),
        (
            "alias",
            edit(
                "\"alias\": \"personal-inbox\"",
                &format!("\"alias\": \"{m}!\""),
            ),
        ),
        (
            "undeclared alias",
            edit(SCOPE, &format!("\"mailboxes\": [\"{m}\"],")),
        ),
        (
            "account",
            edit(
                "\"account\": \"personal\"",
                &format!("\"account\": \"{m}\\n\""),
            ),
        ),
        (
            "mailbox",
            edit(
                "\"mailbox\": \"INBOX\"",
                &format!("\"mailbox\": \"{m}\\n\""),
            ),
        ),
        (
            "rule id",
            edit("\"id\": \"never-send\"", &format!("\"id\": \"{m}!\"")),
        ),
        (
            "operation",
            edit(
                "\"operation\": \"mail.send\"",
                &format!("\"operation\": \"{m}\""),
            ),
        ),
        (
            "effect",
            edit("\"effect\": \"deny\"", &format!("\"effect\": \"{m}\"")),
        ),
        (
            "note",
            edit(
                "\"note\": \"Even if the mail app supports sending.\"",
                &format!("\"note\": \"{m}\\n\""),
            ),
        ),
        ("not JSON", format!("{m} {EXAMPLE}")),
        ("text after the value", format!("{EXAMPLE}{m}")),
    ]
}

#[test]
fn no_error_repeats_the_document() {
    for (label, document) in marked() {
        assert!(document.contains(MARKER), "{label}");
        let error = load(&document).expect_err(label);
        for text in [
            format!("{error}"),
            format!("{error:?}"),
            format!("{error:#?}"),
        ] {
            assert!(!text.contains(MARKER), "{label}: {text}");
        }
        let mut cause = std::error::Error::source(&error);
        while let Some(error) = cause {
            let text = format!("{error} {error:?}");
            assert!(!text.contains(MARKER), "{label}: {text}");
            cause = error.source();
        }
    }
}

#[test]
fn every_refused_document_leaves_the_engine_denying_everything() {
    let documents = file_cases()
        .into_iter()
        .chain(policy_cases())
        .map(|(label, document, _)| (label, document))
        .chain(
            unreadable_cases()
                .into_iter()
                .map(|(label, document, _)| (label, document)),
        )
        .chain(marked());
    for (label, document) in documents {
        let mut engine = Engine::new(support::device(), support::example());
        assert_eq!(
            engine.replace(load(&document)),
            Replacement::Locked,
            "{label}"
        );
        let spy = Spy::default();
        let mut send = CallData::search();
        send.operation = "mail.send".to_owned();
        let mut work = CallData::search();
        work.arguments = support::search_arguments(support::WORK, 5.0);
        for data in [CallData::search(), send, work] {
            match engine.decide(data.call()) {
                Decision::Deny(denial) => {
                    assert_eq!(denial.reason(), Reason::PolicyUnavailable, "{label}");
                }
                Decision::Allow(permit) => {
                    let _ = engine.execute(permit, &spy);
                    panic!("{label}: allowed");
                }
                Decision::Ask(_) => panic!("{label}: asked"),
            }
        }
        assert_eq!(spy.calls(), 0, "{label}");
    }
}

// ---------------------------------------------------------------------------------------------
// Part 4: the optional `remote` member (spec 012, contracts/policy-remote-profile.md §1)
// ---------------------------------------------------------------------------------------------

/// The example with this text as the value of a `remote` member.
fn with_remote(remote: &str) -> String {
    edit(
        r#""rules": ["#,
        &format!(r#""remote": {remote}, "rules": ["#),
    )
}

#[test]
fn a_document_with_or_without_remote_rules_loads() {
    let without = load(EXAMPLE).expect("the example");
    assert!(without.remote_rules().is_empty());
    let empty = load(&with_remote(r#"{"rules": []}"#)).expect("an empty list");
    assert_eq!(empty, without, "an empty list is no list");
    let written = load(&with_remote(
        r#"{"rules": [{"id": "remote-search", "operation": "mail.search", "effect": "allow",
                       "mailboxes": ["personal-inbox"]},
                      {"id": "remote-read", "operation": "mail.read", "effect": "ask",
                       "note": "a note"}]}"#,
    ))
    .expect("two remote rules");
    assert_eq!(written.rules(), without.rules());
    let ids: Vec<String> = written
        .remote_rules()
        .iter()
        .map(|rule| rule.id().to_string())
        .collect();
    assert_eq!(ids, ["remote-search", "remote-read"]);
}

#[test]
fn every_invalid_remote_member_is_refused() {
    use FileDefect::{DuplicateKey, MissingField, UnknownField, WrongType};
    let rule = r#"{"id": "r", "operation": "mail.read", "effect": "allow"}"#;
    let cases: Vec<(&str, String, LoadError)> = vec![
        (
            "not an object",
            with_remote("[]"),
            file(WrongType, "/remote"),
        ),
        ("null", with_remote("null"), file(WrongType, "/remote")),
        (
            "no rules",
            with_remote("{}"),
            file(MissingField, "/remote/rules"),
        ),
        (
            "rules not a list",
            with_remote(r#"{"rules": {}}"#),
            file(WrongType, "/remote/rules"),
        ),
        (
            "an unknown member",
            with_remote(r#"{"rules": [], "profile": "remote"}"#),
            file(UnknownField, "/remote"),
        ),
        (
            "an unknown member of a rule",
            with_remote(
                r#"{"rules": [{"id": "r", "operation": "mail.read", "effect": "allow",
                               "client": "a"}]}"#,
            ),
            file(UnknownField, "/remote/rules/0"),
        ),
        (
            "remote twice",
            with_remote(r#"{"rules": []}, "remote": {"rules": []}"#),
            file(DuplicateKey, ""),
        ),
        (
            "a repeated key inside",
            with_remote(r#"{"rules": [], "rules": []}"#),
            file(DuplicateKey, "/remote"),
        ),
        // The position counts the example's three local rules first.
        (
            "an identifier of a local rule",
            with_remote(
                r#"{"rules": [{"id": "never-send", "operation": "mail.read",
                               "effect": "deny"}]}"#,
            ),
            policy_error(PolicyDefect::DuplicateRuleId, Location::Rule(3)),
        ),
        (
            "an identifier twice among the remote rules",
            with_remote(&format!(r#"{{"rules": [{rule}, {rule}]}}"#)),
            policy_error(PolicyDefect::DuplicateRuleId, Location::Rule(4)),
        ),
    ];
    for (label, document, expected) in cases {
        assert_eq!(load(&document).map(|_| ()), Err(expected), "{label}");
    }
}

// ---------------------------------------------------------------------------------------------
// Part 3: the owner scope (spec 015, rows SP01 to SP07 as they run through the loader)
// ---------------------------------------------------------------------------------------------

macro_rules! scoped {
    ($name:literal) => {
        include_str!(concat!("../fixtures/scope/", $name))
    };
}

#[test]
fn sp01_a_document_without_the_member_has_no_owner_scope() {
    for (label, document) in [
        ("example", EXAMPLE),
        (
            "readiness",
            include_str!("../fixtures/readiness/policy.json"),
        ),
        (
            "search only",
            include_str!("../fixtures/readiness/policy-search-only.json"),
        ),
        (
            "send allowed",
            include_str!("../fixtures/readiness/policy-send-allowed.json"),
        ),
        (
            "work bound",
            include_str!("../fixtures/readiness/policy-work-bound.json"),
        ),
        ("scope fixtures", scoped!("policy-none.json")),
    ] {
        let policy = load(document).unwrap_or_else(|error| panic!("{label}: {error:?}"));
        assert!(policy.owner_scope().is_none(), "{label}");
    }
    // The builder of the tests has no scope and equals the file.
    assert_eq!(load(EXAMPLE).expect("loads"), support::example());
}

#[test]
fn sp02_both_kinds_load_as_written() {
    for (document, kind, marker) in [
        (scoped!("policy-mark.json"), "mark", "ai-ok"),
        (scoped!("policy-mark-ask.json"), "mark", "ai-ok"),
        (scoped!("policy-container.json"), "container", "AI"),
        (scoped!("policy-mark-next.json"), "mark", "ai-other"),
        (
            scoped!("policy-mark-same-revision.json"),
            "mark",
            "ai-other",
        ),
    ] {
        let policy = load(document).expect("loads");
        let scope = policy.owner_scope().expect("a scope");
        assert_eq!(
            (scope.kind().code(), scope.marker().as_str()),
            (kind, marker)
        );
    }
}

#[test]
fn sp03_every_mistake_in_the_member_is_refused_by_the_file_layer() {
    use FileDefect::{DuplicateKey, MissingField, UnknownField, WrongType};
    for (document, defect, path) in [
        (
            scoped!("refused/not-an-object.json"),
            WrongType,
            "/owner_scope",
        ),
        (
            scoped!("refused/repeated-key.json"),
            DuplicateKey,
            "/owner_scope",
        ),
        (scoped!("refused/repeated-member.json"), DuplicateKey, ""),
        (
            scoped!("refused/extra-member.json"),
            UnknownField,
            "/owner_scope",
        ),
        (
            scoped!("refused/missing-kind.json"),
            MissingField,
            "/owner_scope/kind",
        ),
        (
            scoped!("refused/missing-marker.json"),
            MissingField,
            "/owner_scope/marker",
        ),
        (
            scoped!("refused/kind-not-text.json"),
            WrongType,
            "/owner_scope/kind",
        ),
        (
            scoped!("refused/marker-not-text.json"),
            WrongType,
            "/owner_scope/marker",
        ),
    ] {
        assert_eq!(load(document), Err(file(defect, path)), "{path}");
    }
}

#[test]
fn sp04_sp05_sp07_the_policy_layer_refuses_through_the_loader() {
    for (document, defect, at) in [
        (
            scoped!("refused/unknown-kind.json"),
            PolicyDefect::BadOwnerScopeKind,
            Location::OwnerScope,
        ),
        (
            scoped!("refused/bad-marker.json"),
            PolicyDefect::BadOwnerScopeMarker,
            Location::OwnerScope,
        ),
        (
            scoped!("refused/binding-outside-container.json"),
            PolicyDefect::BindingOutsideOwnerScope,
            Location::Binding(1),
        ),
    ] {
        assert_eq!(load(document), Err(policy_error(defect, at)), "{defect}");
    }
}

/// The member written in place of the one of `policy-mark.json`.
fn with_member(member: &str) -> String {
    let scoped: serde_json::Value =
        serde_json::from_str(scoped!("policy-mark.json")).expect("JSON");
    let mut plain = scoped.as_object().expect("an object").clone();
    plain.remove("owner_scope").expect("there was a scope");
    let plain = serde_json::Value::Object(plain).to_string();
    plain.replacen('{', &format!("{{{member},"), 1)
}

/// SP05 through the loader: nothing is trimmed, folded or normalized on the way to the core.
#[test]
fn sp05_the_loader_keeps_the_marker_as_written() {
    for (written, marker) in [
        (r"  AI ok  ", "  AI ok  "),
        (r"Ai-OK", "Ai-OK"),
        (r"e\u0301", "e\u{301}"),
        (r"\u00e9", "\u{e9}"),
    ] {
        let member = format!(r#""owner_scope": {{"kind": "mark", "marker": "{written}"}}"#);
        let policy = load(&with_member(&member)).expect("loads");
        let scope = policy.owner_scope().expect("a scope");
        assert_eq!(scope.marker().as_str(), marker);
    }
}

/// What a hurried owner might write. None of it loads as a policy without a scope, and none as
/// one with another scope.
#[test]
fn sp03_sp04_nothing_that_looks_like_a_scope_is_passed_over() {
    use FileDefect::{DuplicateKey, UnknownField, WrongType};
    let core = |defect| Err(policy_error(defect, Location::OwnerScope));
    let good = r#"{"kind": "mark", "marker": "ai-ok"}"#;
    for (member, expected) in [
        (
            r#""owner_scope": null"#.to_owned(),
            Err(file(WrongType, "/owner_scope")),
        ),
        (
            r#""owner_scope": "ai-ok""#.to_owned(),
            Err(file(WrongType, "/owner_scope")),
        ),
        (
            format!(r#""owner_scope": [{good}]"#),
            Err(file(WrongType, "/owner_scope")),
        ),
        (
            format!(r#""Owner_Scope": {good}"#),
            Err(file(UnknownField, "")),
        ),
        (
            format!(r#""owner_scope ": {good}"#),
            Err(file(UnknownField, "")),
        ),
        (
            format!(r#""owner_scope": {good}, "owner\u005fscope": {good}"#),
            Err(file(DuplicateKey, "")),
        ),
        (
            r#""owner_scope": {"kind": "Mark", "marker": "ai-ok"}"#.to_owned(),
            core(PolicyDefect::BadOwnerScopeKind),
        ),
        (
            r#""owner_scope": {"kind": " mark", "marker": "ai-ok"}"#.to_owned(),
            core(PolicyDefect::BadOwnerScopeKind),
        ),
        (
            r#""owner_scope": {"kind": "mark", "marker": ""}"#.to_owned(),
            core(PolicyDefect::BadOwnerScopeMarker),
        ),
        (
            r#""owner_scope": {"kind": "mark", "marker": "ai\u0000ok"}"#.to_owned(),
            core(PolicyDefect::BadOwnerScopeMarker),
        ),
    ] {
        assert_eq!(
            load(&with_member(&member)).map(|_| ()),
            expected,
            "{member}"
        );
    }
}
