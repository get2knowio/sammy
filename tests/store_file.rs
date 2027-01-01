//! The store document loader (contracts/memory-provider.md §4).

use sammy::store_file::{self, Position, StoreDefect, StoreFileError};

const STORE: &str = include_str!("../fixtures/mail/store.json");
const MARKER: &str = "synthetic-marker-7f3a";

/// The fixture with the first occurrence of `from` replaced.
fn edited(from: &str, to: &str) -> String {
    assert!(STORE.contains(from), "the fixture no longer has {from:?}");
    STORE.replacen(from, to, 1)
}

fn refused(text: &str) -> StoreFileError {
    let error = store_file::load(text).expect_err("the document must be refused");
    for printed in [error.to_string(), format!("{error:?}")] {
        assert!(!printed.contains(MARKER), "the error repeats the document");
    }
    error
}

fn at(text: &str, defect: StoreDefect, path: &str) {
    let error = refused(text);
    assert_eq!(error.defect, defect, "{path}");
    assert_eq!(error.at, Position::Path(path.to_owned()));
}

#[test]
fn the_fixture_store_loads() {
    let store = store_file::load(STORE).expect("the fixture store loads");
    let pairs: Vec<(&str, &str)> = store
        .mailboxes()
        .iter()
        .map(|(a, m)| (a.as_str(), m.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("personal", "INBOX"),
            ("personal", "Archive"),
            ("work", "INBOX")
        ]
    );
    assert_eq!(store.messages().len(), 10);
}

#[test]
fn a_document_over_the_bound_is_refused_whole() {
    let text = " ".repeat(store_file::MAX_BYTES + 1);
    let error = refused(&text);
    assert_eq!(
        (error.defect, error.at),
        (StoreDefect::TooLarge, Position::Whole)
    );
    assert_eq!(
        store_file::load(&" ".repeat(store_file::MAX_BYTES))
            .expect_err("spaces are not JSON")
            .defect,
        StoreDefect::NotWellFormed
    );
}

#[test]
fn text_that_is_not_one_value_gives_a_position_only() {
    let text = format!("{{\"schema\": {MARKER}}}");
    let error = refused(&text);
    assert_eq!(error.defect, StoreDefect::NotWellFormed);
    assert!(matches!(error.at, Position::Text { line: 1, .. }));
}

#[test]
fn a_wrong_type_is_refused_where_it_is() {
    let quoted = format!("\"{MARKER}\"");
    at(&format!("[\"{MARKER}\"]"), StoreDefect::WrongType, "");
    at(
        &edited("\"schema\": 1", &format!("\"schema\": {quoted}")),
        StoreDefect::WrongType,
        "/schema",
    );
    at(
        &edited("\"unread\": true", &format!("\"unread\": {quoted}")),
        StoreDefect::WrongType,
        "/messages/0/unread",
    );
    at(
        &edited("\"role\": \"personal-receipt\"", "\"role\": 1"),
        StoreDefect::WrongType,
        "/messages/0/role",
    );
    at(
        &edited(
            "\"address\": \"owner@personal.example\"",
            "\"address\": null",
        ),
        StoreDefect::WrongType,
        "/accounts/0/address",
    );
    at(
        &edited("\"alias\": \"personal-inbox\"", "\"alias\": 1"),
        StoreDefect::WrongType,
        "/aliases/0/alias",
    );
    at(
        &edited("\"Archive\"", "1"),
        StoreDefect::WrongType,
        "/accounts/0/mailboxes/1",
    );
    at(
        &edited("\"name\": \"Fixture Books\"", "\"name\": 1"),
        StoreDefect::WrongType,
        "/messages/0/sender/name",
    );
}

#[test]
fn keys_are_checked_in_order() {
    at(
        &edited(
            "\"schema\": 1,",
            &format!("\"schema\": 1, \"schema\": \"{MARKER}\","),
        ),
        StoreDefect::DuplicateKey,
        "",
    );
    at(
        &edited(
            "\"unread\": true,",
            &format!("\"unread\": true, \"{MARKER}\": 1,"),
        ),
        StoreDefect::UnknownField,
        "/messages/0",
    );
    at(
        &edited("\"unread\": true,", "\"unread\": true, \"unread\": false,"),
        StoreDefect::DuplicateKey,
        "/messages/0",
    );
    at(
        &edited("\"unread\": true,\n", ""),
        StoreDefect::MissingField,
        "/messages/0/unread",
    );
    at(
        &edited("\"address\": \"orders@books.example\"", "\"name\": null"),
        StoreDefect::DuplicateKey,
        "/messages/0/sender",
    );
}

#[test]
fn values_are_checked() {
    at(
        &edited("\"schema\": 1", "\"schema\": 2"),
        StoreDefect::UnsupportedSchema,
        "/schema",
    );
    at(
        &edited(
            "\"id\": \"p-receipt-06\"",
            &format!("\"id\": \"{MARKER} x\""),
        ),
        StoreDefect::BadMessageId,
        "/messages/0/id",
    );
    at(
        &edited(
            "\"received_at\": \"2026-11-15T16:45:10Z\"",
            &format!("\"received_at\": \"{MARKER}\""),
        ),
        StoreDefect::BadReceivedAt,
        "/messages/0/received_at",
    );
}

#[test]
fn the_three_rules_of_a_store_are_inconsistencies() {
    at(
        &edited("\"Archive\"", "\"INBOX\""),
        StoreDefect::Inconsistent,
        "/accounts/0/mailboxes/1",
    );
    at(
        &edited(
            "\"mailbox\": \"INBOX\",\n      \"sender\"",
            &format!("\"mailbox\": \"{MARKER}\",\n      \"sender\""),
        ),
        StoreDefect::Inconsistent,
        "/messages/0",
    );
    at(
        &edited("\"id\": \"p-nonmatch-01\"", "\"id\": \"p-receipt-06\""),
        StoreDefect::Inconsistent,
        "/messages/1",
    );
}

#[test]
fn the_text_of_an_error_is_fixed() {
    let error = refused(&edited("\"schema\": 1", "\"schema\": 2"));
    assert_eq!(error.to_string(), "unsupported_schema at /schema");
}

// ---------------------------------------------------------------------------------------------
// Marks (spec 015, contracts/synthetic-store.md §1; part of SS06)
// ---------------------------------------------------------------------------------------------

const SCOPE_STORE: &str = include_str!("../fixtures/scope/store.json");

/// The fixture with this text as the first message's `marks` member.
fn with_marks(marks: &str) -> String {
    edited(r#""role":"#, &format!(r#""marks": {marks}, "role":"#))
}

#[test]
fn a_store_without_marks_is_the_store_built_before() {
    let plain = store_file::load(STORE).expect("loads");
    assert!(plain.messages().iter().all(|m| m.marks().is_empty()));
    let empty = store_file::load(&with_marks("[]")).expect("loads");
    assert!(plain == empty, "an absent list and an empty one differ");
}

#[test]
fn marks_are_kept_as_written() {
    let longest = "é".repeat(256);
    let sixteen: Vec<String> = (0..15).map(|n| format!("\"m{n}\"")).collect();
    let list = format!(r#"[{}, "{longest}"]"#, sixteen.join(", "));
    let store = store_file::load(&with_marks(&list)).expect("loads");
    let marks = store.messages()[0].marks();
    assert_eq!(marks.len(), 16);
    assert_eq!(marks.last(), Some(&longest));

    let scoped = store_file::load(SCOPE_STORE).expect("the scope fixtures load");
    let of = |id: &str| {
        let found = scoped
            .messages()
            .iter()
            .find(|m| m.summary().id().as_str() == id);
        found.expect("a message").marks().to_vec()
    };
    assert_eq!(of("both-01"), ["ai-other", "ai-ok"]);
    assert_eq!(of("hid-01"), Vec::<String>::new());
}

#[test]
fn each_wrong_list_of_marks_is_refused_with_its_position() {
    let seventeen: Vec<String> = (0..17).map(|n| format!("\"m{n}\"")).collect();
    let seventeen = format!("[{}]", seventeen.join(", "));
    let long = format!(r#"["{}"]"#, "x".repeat(257));
    let repeated = format!(r#"["a", "{MARKER}", "{MARKER}"]"#);
    for (marks, defect, path) in [
        (r#""ai-ok""#, StoreDefect::WrongType, "/messages/0/marks"),
        ("null", StoreDefect::WrongType, "/messages/0/marks"),
        (r#"["a", 1]"#, StoreDefect::WrongType, "/messages/0/marks/1"),
        (
            seventeen.as_str(),
            StoreDefect::BadMarks,
            "/messages/0/marks",
        ),
        (r#"[""]"#, StoreDefect::BadMarks, "/messages/0/marks/0"),
        (long.as_str(), StoreDefect::BadMarks, "/messages/0/marks/0"),
        (r#"["a\nb"]"#, StoreDefect::BadMarks, "/messages/0/marks/0"),
        (
            repeated.as_str(),
            StoreDefect::BadMarks,
            "/messages/0/marks/2",
        ),
    ] {
        at(&with_marks(marks), defect, path);
    }
}
