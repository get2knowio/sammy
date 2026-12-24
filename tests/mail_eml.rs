//! The message files for loading the synthetic mailboxes by hand
//! (spec 007, scenario-matrix.md §9: F01 and F02). `fixtures/mail/eml/` is exactly what the
//! generator here makes from `fixtures/mail/store.json`. **Everything in it is synthetic.**

mod support;

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;

fn directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/mail/eml")
}

fn text(value: &Value) -> &str {
    value.as_str().expect("fixture text")
}

/// The days since 1970-01-01 of a date from that day on.
fn days(year: u32, month: u32, day: u32) -> u32 {
    let leap = |y: u32| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let years: u32 = (1970..year).map(|y| if leap(y) { 366 } else { 365 }).sum();
    let months: u32 = lengths[..month as usize - 1].iter().sum();
    years + months + u32::from(month > 2 && leap(year)) + day - 1
}

/// `YYYY-MM-DDTHH:MM:SSZ` as the date of a message header (RFC 5322).
fn date(received_at: &str) -> String {
    const WEEKDAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let number = |from: usize, to: usize| -> u32 { received_at[from..to].parse().expect("digits") };
    let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
    format!(
        "{}, {day:02} {} {year} {} +0000",
        WEEKDAYS[days(year, month, day) as usize % 7],
        MONTHS[month as usize - 1],
        &received_at[11..19]
    )
}

/// Every message of the store: its label and the text of its file.
fn generated() -> Vec<(String, String)> {
    let store = support::json(support::STORE);
    let accounts = store["accounts"].as_array().expect("accounts");
    store["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .map(|message| {
            let label = text(&message["id"]);
            let to = accounts
                .iter()
                .find(|account| account["key"] == message["account"])
                .map(|account| text(&account["address"]))
                .expect("the message's account");
            let sender = &message["sender"];
            let from = match (sender["name"].as_str(), sender["address"].as_str()) {
                (Some(name), Some(address)) => format!("{name} <{address}>"),
                (None, Some(address)) => address.to_owned(),
                _ => panic!("every fixture sender has an address"),
            };
            let file = format!(
                "Date: {}\n\
                 From: {from}\n\
                 To: {to}\n\
                 Subject: {}\n\
                 Message-ID: <{label}@fixtures.example>\n\
                 \n\
                 Synthetic test message {label}. No real person or account.\n",
                date(text(&message["received_at"])),
                text(&message["subject"]),
            );
            (label.to_owned(), file)
        })
        .collect()
}

#[test]
fn f01_the_files_are_what_the_store_generates() {
    let generated = generated();
    assert_eq!(generated.len(), 10);
    let expected: BTreeSet<String> = generated
        .iter()
        .map(|(label, _)| format!("{label}.eml"))
        .collect();
    let present: BTreeSet<String> = std::fs::read_dir(directory())
        .expect("fixtures/mail/eml")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .into_string()
                .expect("a plain name")
        })
        .collect();
    assert_eq!(present, expected);
    for (label, file) in generated {
        let committed = std::fs::read_to_string(directory().join(format!("{label}.eml")))
            .expect("a message file");
        assert_eq!(committed, file, "{label}");
    }
}

#[test]
fn f02_every_address_is_on_a_reserved_domain() {
    let mut addresses = 0;
    for (label, file) in generated() {
        for word in file.split([' ', '\n', '<', '>']) {
            if word.contains('@') {
                addresses += 1;
                assert!(word.ends_with(".example"), "{label}: {word}");
            }
        }
    }
    assert!(addresses >= 30);
}

#[test]
fn the_dates_are_right() {
    assert_eq!(
        date("1970-01-01T00:00:00Z"),
        "Thu, 01 Jan 1970 00:00:00 +0000"
    );
    assert_eq!(
        date("2026-11-20T08:00:00Z"),
        "Fri, 20 Nov 2026 08:00:00 +0000"
    );
}

/// Writes the files. Run by hand after a change to the store:
/// `cargo test --test mail_eml -- --ignored`.
#[test]
#[ignore = "writes fixtures/mail/eml"]
fn write_the_message_files() {
    std::fs::create_dir_all(directory()).expect("the directory");
    for (label, file) in generated() {
        std::fs::write(directory().join(format!("{label}.eml")), file).expect("written");
    }
}
