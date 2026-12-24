//! The bodies loader: the committed fixture loads, and every defect is refused by name and
//! position, repeating no text of the document.

use sammy::bodies_file::load;
use sammy::store_file::{self, MAX_BYTES};
use sammy_mail_memory::MemoryStore;

const BODIES: &str = include_str!("../fixtures/mail/bodies.json");
const SECRET: &str = "forbidden-loader-text";

fn store() -> MemoryStore {
    store_file::load(include_str!("../fixtures/mail/store.json")).expect("the store loads")
}

fn entry(id: &str) -> String {
    format!(r#"{{"id":"{id}","body":"{SECRET}"}}"#)
}

fn document(entries: &[String]) -> String {
    format!(r#"{{"schema":1,"bodies":[{}]}}"#, entries.join(","))
}

#[test]
fn the_fixture_loads() {
    let loaded = load(BODIES, &store()).expect("the fixture loads");
    assert!(loaded.has_bodies());
    assert_eq!(loaded.messages().len(), 10);
}

#[test]
fn each_defect_is_named_with_its_position_and_no_text() {
    let good = entry("p-receipt-06");
    let cases: Vec<(String, &str)> = vec![
        (" ".repeat(MAX_BYTES + 1), "too_large at the whole text"),
        (format!("{{{SECRET}"), "not_well_formed at line 1"),
        (format!(r#"["{SECRET}"]"#), "wrong_type at the document"),
        (
            format!(r#"{{"schema":1,"schema":1,"bodies":["{SECRET}"]}}"#),
            "duplicate_key at the document",
        ),
        (
            format!(r#"{{"schema":1,"bodies":[],"{SECRET}":1}}"#),
            "unknown_field at the document",
        ),
        (r#"{"bodies":[]}"#.to_owned(), "missing_field at /schema"),
        (r#"{"schema":1}"#.to_owned(), "missing_field at /bodies"),
        (
            r#"{"schema":2,"bodies":[]}"#.to_owned(),
            "unsupported_schema at /schema",
        ),
        (
            format!(r#"{{"schema":"{SECRET}","bodies":[]}}"#),
            "wrong_type at /schema",
        ),
        (
            format!(r#"{{"schema":1,"bodies":"{SECRET}"}}"#),
            "wrong_type at /bodies",
        ),
        (
            document(&[format!(r#""{SECRET}""#)]),
            "wrong_type at /bodies/0",
        ),
        (
            document(&[r#"{"id":"p-receipt-06"}"#.to_owned()]),
            "missing_field at /bodies/0/body",
        ),
        (
            document(&[r#"{"id":"p-receipt-06","body":7}"#.to_owned()]),
            "wrong_type at /bodies/0/body",
        ),
        (
            document(&[format!(r#"{{"id":"a b","body":"{SECRET}"}}"#)]),
            "bad_message_id at /bodies/0/id",
        ),
        (
            document(&[good.clone(), entry(SECRET)]),
            "inconsistent at /bodies/1",
        ),
        (document(&[good.clone(), good]), "inconsistent at /bodies/1"),
    ];
    for (text, expected) in cases {
        let error = load(&text, &store()).expect_err(expected);
        let shown = error.to_string();
        assert!(shown.starts_with(expected), "{shown} is not {expected}");
        assert!(!format!("{error:?}{shown}").contains(SECRET), "{expected}");
    }
}
