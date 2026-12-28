//! The strict parser of the script's answer (contracts/apple-mail-provider.md §4). An answer is
//! all or nothing: anything outside the grammar refuses the whole of it. It never panics.
//!
//! ```text
//! sammy-apple-mail 1
//! ok <n>                               error <kind>
//! <id> <ms> <subject> <sender>   (n)   end
//! end
//! ```

use std::fmt;

use crate::{MAX_ANSWER_BYTES, MAX_MESSAGES};

/// The first line of every answer.
const HEADER: &str = "sammy-apple-mail 1";

/// The kinds of failure the script states by name. `event <number>` is the eleventh form.
const NAMED: [(&str, Kind); 10] = [
    ("not-running", Kind::NotRunning),
    ("no-application", Kind::NoApplication),
    ("account-missing", Kind::AccountMissing),
    ("account-ambiguous", Kind::AccountAmbiguous),
    ("mailbox-missing", Kind::MailboxMissing),
    ("mailbox-ambiguous", Kind::MailboxAmbiguous),
    ("too-many", Kind::TooMany),
    ("changed", Kind::Changed),
    ("internal", Kind::Internal),
    ("timed-out", Kind::TimedOut),
];

/// The most code units of Mail's identifier, of a subject and of a sender.
const MAX_ID_UNITS: usize = 64;
const MAX_SUBJECT_UNITS: usize = 512;
const MAX_SENDER_UNITS: usize = 1_024;

/// Why the script says it has no messages to give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    NotRunning,
    NoApplication,
    AccountMissing,
    AccountAmbiguous,
    MailboxMissing,
    MailboxAmbiguous,
    TooMany,
    Changed,
    Internal,
    /// The script's own time limit passed before it made its next request (spec 011).
    TimedOut,
    /// An error number of the operating system's events.
    Event(i64),
}

/// One message as the answer holds it. Its text is Mail's and is never printed.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct HeaderRecord {
    /// Mail's own identifier.
    pub(crate) native: String,
    /// The received instant, in milliseconds since 1970-01-01T00:00:00Z.
    pub(crate) received_ms: i64,
    /// UTF-16 code units; `None` if the message has none.
    pub(crate) subject: Option<Vec<u16>>,
    /// UTF-16 code units; `None` if the message has none.
    pub(crate) sender: Option<Vec<u16>>,
}

impl fmt::Debug for HeaderRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HeaderRecord(<redacted>)")
    }
}

/// A whole, well-formed answer.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Answer {
    Messages(Vec<HeaderRecord>),
    Failed(Kind),
}

impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Messages(records) => write!(f, "Messages({})", records.len()),
            Self::Failed(kind) => write!(f, "Failed({kind:?})"),
        }
    }
}

/// The bytes are not an answer. It holds nothing of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Malformed;

/// A decimal number of 1 to `most` digits with no leading zero except `0` itself.
fn number(text: &str, most: usize) -> Option<i64> {
    let digits = (1..=most).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    if !digits || (text.len() > 1 && text.starts_with('0')) {
        return None;
    }
    text.parse().ok()
}

fn milliseconds(text: &str) -> Option<i64> {
    match text.strip_prefix('-') {
        Some(rest) => number(rest, 16).filter(|n| *n != 0).map(|n| -n),
        None => number(text, 16),
    }
}

/// Groups of four lowercase hexadecimal digits, one for each of 1 to `most` code units.
fn units(text: &str, most: usize) -> Option<Vec<u16>> {
    let bytes = text.as_bytes();
    if bytes.is_empty() || bytes.len() % 4 != 0 || bytes.len() / 4 > most {
        return None;
    }
    bytes
        .chunks_exact(4)
        .map(|group| {
            group.iter().try_fold(0_u16, |unit, byte| {
                let digit = match byte {
                    b'0'..=b'9' => byte - b'0',
                    b'a'..=b'f' => byte - b'a' + 10,
                    _ => return None,
                };
                Some(unit * 16 + u16::from(digit))
            })
        })
        .collect()
}

/// `-` for absent, `=` for empty, otherwise hex text.
fn field(text: &str, most: usize) -> Option<Option<Vec<u16>>> {
    match text {
        "-" => Some(None),
        "=" => Some(Some(Vec::new())),
        _ => units(text, most).map(Some),
    }
}

/// One message line: four fields separated by exactly one space.
fn record(line: &str) -> Option<HeaderRecord> {
    let mut fields = line.split(' ');
    let native = units(fields.next()?, MAX_ID_UNITS)?;
    let received_ms = milliseconds(fields.next()?)?;
    let subject = field(fields.next()?, MAX_SUBJECT_UNITS)?;
    let sender = field(fields.next()?, MAX_SENDER_UNITS)?;
    fields.next().is_none().then(|| HeaderRecord {
        native: String::from_utf16_lossy(&native),
        received_ms,
        subject,
        sender,
    })
}

fn kind(text: &str) -> Option<Kind> {
    if let Some(event) = text.strip_prefix("event ") {
        let (sign, digits) = match event.strip_prefix('-') {
            Some(digits) => (-1, digits),
            None => (1, event),
        };
        let shaped = (1..=10).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit());
        return shaped
            .then(|| digits.parse::<i64>().ok())
            .flatten()
            .map(|n| Kind::Event(sign * n));
    }
    NAMED
        .iter()
        .find(|(name, _)| *name == text)
        .map(|(_, kind)| *kind)
}

fn read_answer(bytes: &[u8]) -> Option<Answer> {
    if bytes.len() > MAX_ANSWER_BYTES || !bytes.is_ascii() {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    // One line feed after `end` is what the script runner writes; no more is accepted.
    let text = text.strip_suffix('\n').unwrap_or(text);
    let rest = text.strip_prefix(HEADER)?.strip_prefix('\n')?;
    let rest = rest.strip_suffix("\nend")?;
    let mut lines = rest.split('\n');
    let first = lines.next()?;
    if let Some(count) = first.strip_prefix("ok ") {
        let count = usize::try_from(number(count, 4)?).ok()?;
        if count > MAX_MESSAGES {
            return None;
        }
        let mut records = Vec::with_capacity(count);
        for line in lines {
            if records.len() == count {
                return None;
            }
            records.push(record(line)?);
        }
        (records.len() == count).then_some(Answer::Messages(records))
    } else {
        let kind = kind(first.strip_prefix("error ")?)?;
        lines.next().is_none().then_some(Answer::Failed(kind))
    }
}

/// Reads one answer.
pub(crate) fn parse(bytes: &[u8]) -> Result<Answer, Malformed> {
    read_answer(bytes).ok_or(Malformed)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Answer, HEADER, HeaderRecord, Kind, Malformed, NAMED, parse};
    use crate::script::FixedScript;

    /// Three messages, with no line feed after `end`, so that every proper prefix is short.
    const THREE: &str = "sammy-apple-mail 1\nok 3\n\
        0039 1762367400000 0041 0042\n\
        00310032 -1 = -\n\
        0061 0 - =\n\
        end";

    fn messages(text: &str) -> Vec<HeaderRecord> {
        match parse(text.as_bytes()) {
            Ok(Answer::Messages(records)) => records,
            other => panic!("not messages: {other:?}"),
        }
    }

    fn ok(line: &str) -> String {
        format!("{HEADER}\nok 1\n{line}\nend\n")
    }

    fn error(kind: &str) -> String {
        format!("{HEADER}\nerror {kind}\nend\n")
    }

    #[test]
    fn well_formed_answers() {
        assert_eq!(messages(&format!("{HEADER}\nok 0\nend")), []);
        assert_eq!(messages(&format!("{HEADER}\nok 0\nend\n")), []);
        let record = |native: &str, ms, subject: Option<&str>, sender: Option<&str>| HeaderRecord {
            native: native.to_owned(),
            received_ms: ms,
            subject: subject.map(|t| t.encode_utf16().collect()),
            sender: sender.map(|t| t.encode_utf16().collect()),
        };
        assert_eq!(
            messages(THREE),
            [
                record("9", 1_762_367_400_000, Some("A"), Some("B")),
                record("12", -1, Some(""), None),
                record("a", 0, None, Some("")),
            ]
        );
        assert_eq!(messages(&format!("{THREE}\n")).len(), 3);
        // The longest fields.
        let line = format!(
            "{} 9999999999999999 {} {}",
            "0061".repeat(64),
            "0062".repeat(512),
            "0063".repeat(1_024)
        );
        assert_eq!(messages(&ok(&line)).len(), 1);
        for (name, kind) in NAMED {
            assert_eq!(parse(error(name).as_bytes()), Ok(Answer::Failed(kind)));
        }
        for (text, number) in [
            ("event -1743", -1743),
            ("event 0", 0),
            ("event 2147483647", 2_147_483_647),
            ("event -9999999999", -9_999_999_999),
        ] {
            assert_eq!(
                parse(error(text).as_bytes()),
                Ok(Answer::Failed(Kind::Event(number)))
            );
        }
    }

    /// A22: each malformed answer yields no message.
    #[test]
    fn a22_malformed_answers_are_refused() {
        let line = "0039 0 0041 0042";
        let cases: Vec<String> = vec![
            String::new(),
            "\n".to_owned(),
            "sammy-apple-mail 2\nok 0\nend".to_owned(),
            "sammy-outlook 1\nok 0\nend".to_owned(),
            "ok 0\nend".to_owned(),
            format!("{HEADER}\nok 0\n"),
            format!("{HEADER}\nok 0"),
            format!("{HEADER}\nok 0\nend\nmore"),
            format!("{HEADER}\nok 0\nend\n\n"),
            format!("{HEADER}\nok 0\n\nend"),
            format!("{HEADER}\nok 2\n{line}\nend"),
            format!("{HEADER}\nok 0\n{line}\nend"),
            format!("{HEADER}\nok 1\nend"),
            format!("{HEADER}\nok +1\n{line}\nend"),
            format!("{HEADER}\nok -1\n{line}\nend"),
            format!("{HEADER}\nok 01\n{line}\nend"),
            format!("{HEADER}\nok 1x\n{line}\nend"),
            format!("{HEADER}\nok x\nend"),
            format!("{HEADER}\nok 5001\nend"),
            format!("{HEADER}\nok 99999999999999999999\nend"),
            ok("0039 0 0041"),
            ok("0039 0 0041 0042 0043"),
            ok("0039  0 0041 0042"),
            ok("0039\t0 0041 0042"),
            ok("0039 0 0041 0042\r"),
            ok("0039 0 0041 0042 "),
            ok(" 0039 0 0041 0042"),
            ok("0039 0 00A1 0042"),
            ok("0039 0 004 0042"),
            ok("0039 0 00411 0042"),
            ok("- 0 0041 0042"),
            ok("= 0 0041 0042"),
            ok(&format!("{} 0 - -", "0061".repeat(65))),
            ok(&format!("0039 0 {} -", "0061".repeat(513))),
            ok(&format!("0039 0 - {}", "0061".repeat(1_025))),
            ok("0039 -0 - -"),
            ok("0039 00 - -"),
            ok("0039 +1 - -"),
            ok("0039 1.5 - -"),
            ok("0039 10000000000000000 - -"),
            ok("0039 -10000000000000000 - -"),
            error(""),
            error("unknown"),
            error("not-running "),
            error("event"),
            error("event "),
            error("event +1"),
            error("event -"),
            error("event 12345678901"),
            format!("{HEADER}\nerror internal\nerror internal\nend"),
            format!("{HEADER}\nok 0\nend\r\n"),
            format!("{HEADER}\r\nok 0\r\nend"),
            ok("0039 0 é -"),
            ok("0039 0 - -\0"),
        ];
        for text in cases {
            assert_eq!(parse(text.as_bytes()), Err(Malformed), "{text:?}");
        }
        assert_eq!(parse(&[0xff, 0xfe]), Err(Malformed));
    }

    /// SL01, spec 011: the kind of the script's own time limit, and what is only near it.
    #[test]
    fn sl01_timed_out_is_a_kind_and_nothing_near_it_is() {
        let answer = |kind: &str| format!("{HEADER}\nerror {kind}\nend\n");
        assert_eq!(
            parse(answer("timed-out").as_bytes()),
            Ok(Answer::Failed(Kind::TimedOut))
        );
        for near in ["timed-out ", "timedout", "timed_out"] {
            assert_eq!(parse(answer(near).as_bytes()), Err(Malformed), "{near:?}");
        }
    }

    #[test]
    fn a22_no_prefix_is_accepted_and_no_damage_panics() {
        let whole = THREE.as_bytes();
        assert_eq!(messages(THREE).len(), 3);
        for end in 0..whole.len() {
            assert_eq!(
                parse(&whole[..end]),
                Err(Malformed),
                "prefix of {end} bytes"
            );
        }
        for at in 0..whole.len() {
            let mut damaged = whole.to_vec();
            damaged[at] = b'x';
            // Refused or parsed; reaching the next line is the point.
            let _ = parse(&damaged);
        }
    }

    /// J5.
    #[test]
    fn j5_printing_an_answer_shows_no_text() {
        let answer = parse(THREE.as_bytes()).expect("well formed");
        assert_eq!(format!("{answer:?}"), "Messages(3)");
        for record in messages(THREE) {
            assert_eq!(format!("{record:?}"), "HeaderRecord(<redacted>)");
        }
    }

    /// S07: the script and the parser agree on the header and on the kinds.
    #[test]
    fn s07_the_header_and_the_kinds_are_the_scripts() {
        let body = FixedScript::search().body();
        assert!(body.contains(&format!("'{HEADER}\\n'")));
        let stated: BTreeSet<&str> = body
            .split("'error ")
            .skip(1)
            .filter_map(|rest| rest.split('\'').next())
            .collect();
        let known: BTreeSet<&str> = NAMED
            .iter()
            .map(|(name, _)| *name)
            .chain(["event "])
            .collect();
        assert_eq!(stated, known);
    }
}
