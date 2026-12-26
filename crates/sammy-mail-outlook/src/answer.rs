//! The strict parser of the script's answer (contracts/outlook-provider.md §4). An answer is
//! all or nothing: anything outside the grammar refuses the whole of it. It never panics.
//!
//! ```text
//! sammy-outlook 1
//! ok <n>                                              error <kind>
//! <id> <ms> <subject> <name> <type> <address>   (n)   end
//! end
//! ```

use std::fmt;

use crate::{MAX_ANSWER_BYTES, MAX_MESSAGES};

/// The first line of every answer.
const HEADER: &str = "sammy-outlook 1";

/// The kinds of failure the script states by name. `hresult <number>` is the eleventh form.
const NAMED: [(&str, Kind); 10] = [
    ("not-running", Kind::NotRunning),
    ("new-outlook", Kind::NewOutlook),
    ("not-reachable", Kind::NotReachable),
    ("profile-mismatch", Kind::ProfileMismatch),
    ("store-missing", Kind::StoreMissing),
    ("store-ambiguous", Kind::StoreAmbiguous),
    ("folder-missing", Kind::FolderMissing),
    ("too-many", Kind::TooMany),
    ("changed", Kind::Changed),
    ("internal", Kind::Internal),
];

/// The most code units of each text of a message.
const MAX_ID_UNITS: usize = 512;
const MAX_SUBJECT_UNITS: usize = 512;
const MAX_NAME_UNITS: usize = 512;
const MAX_TYPE_UNITS: usize = 16;
const MAX_ADDRESS_UNITS: usize = 640;

/// Why the script says it has no messages to give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    NotRunning,
    NewOutlook,
    NotReachable,
    ProfileMismatch,
    StoreMissing,
    StoreAmbiguous,
    FolderMissing,
    TooMany,
    Changed,
    Internal,
    /// An error number of Windows or Outlook.
    Hresult(i64),
}

/// One message as the answer holds it. Its text is Outlook's and is never printed.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct HeaderRecord {
    /// Outlook's own identifier.
    pub(crate) native: String,
    /// The received instant, in milliseconds since 1970-01-01T00:00:00Z.
    pub(crate) received_ms: i64,
    /// UTF-16 code units; `None` if the message has none. The same for the three below.
    pub(crate) subject: Option<Vec<u16>>,
    pub(crate) name: Option<Vec<u16>>,
    pub(crate) kind: Option<Vec<u16>>,
    pub(crate) address: Option<Vec<u16>>,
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

/// One message line: six fields separated by exactly one space.
fn record(line: &str) -> Option<HeaderRecord> {
    let mut fields = line.split(' ');
    let native = units(fields.next()?, MAX_ID_UNITS)?;
    let received_ms = milliseconds(fields.next()?)?;
    let subject = field(fields.next()?, MAX_SUBJECT_UNITS)?;
    let name = field(fields.next()?, MAX_NAME_UNITS)?;
    let kind = field(fields.next()?, MAX_TYPE_UNITS)?;
    let address = field(fields.next()?, MAX_ADDRESS_UNITS)?;
    fields.next().is_none().then(|| HeaderRecord {
        native: String::from_utf16_lossy(&native),
        received_ms,
        subject,
        name,
        kind,
        address,
    })
}

fn kind(text: &str) -> Option<Kind> {
    if let Some(number) = text.strip_prefix("hresult ") {
        let (sign, digits) = match number.strip_prefix('-') {
            Some(digits) => (-1, digits),
            None => (1, number),
        };
        let shaped = (1..=10).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit());
        return shaped
            .then(|| digits.parse::<i64>().ok())
            .flatten()
            .map(|n| Kind::Hresult(sign * n));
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
    // One line feed after `end` is accepted, and no more.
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
    use super::{Answer, HEADER, HeaderRecord, Kind, NAMED, parse};
    use crate::MAX_MESSAGES;
    use crate::script::FixedScript;

    fn framed(body: &str) -> Vec<u8> {
        format!("sammy-outlook 1\n{body}\nend").into_bytes()
    }

    fn hex(units: usize) -> String {
        "0061".repeat(units)
    }

    fn ok_line(line: &str) -> Vec<u8> {
        framed(&format!("ok 1\n{line}"))
    }

    /// The fields of one line, with one replaced.
    fn with_field(at: usize, value: &str) -> Vec<u8> {
        let mut fields = ["0061", "0", "0062", "0063", "0064", "0065"];
        fields[at] = value;
        ok_line(&fields.join(" "))
    }

    fn valid() -> Vec<u8> {
        framed(&format!(
            "ok 2\n{} -5 = - 0053004d00540050 {}\n0062 12 - = - -",
            hex(2),
            hex(3)
        ))
    }

    fn records(answer: &[u8]) -> Vec<HeaderRecord> {
        match parse(answer) {
            Ok(Answer::Messages(records)) => records,
            other => panic!("not messages: {other:?}"),
        }
    }

    #[test]
    fn o21_the_grammar_is_accepted() {
        let parsed = records(&valid());
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].received_ms, -5);
        assert_eq!(parsed[0].subject, Some(Vec::new()));
        assert_eq!(parsed[0].name, None);
        assert_eq!(parsed[0].kind, Some("SMTP".encode_utf16().collect()));
        assert_eq!(parsed[0].native, "aa");
        assert_eq!(records(&framed("ok 0")), []);
        let mut trailing = valid();
        trailing.push(b'\n');
        assert_eq!(records(&trailing).len(), 2);
        // The largest of each field.
        let longest = ok_line(&format!(
            "{} -9999999999999999 {} {} {} {}",
            hex(512),
            hex(512),
            hex(512),
            hex(16),
            hex(640)
        ));
        assert_eq!(records(&longest).len(), 1);
    }

    #[test]
    fn o21_each_malformed_answer_is_refused() {
        let text = String::from_utf8(valid()).expect("ASCII");
        let mut bom = vec![0xef, 0xbb, 0xbf];
        bom.extend(valid());
        let mut cases: Vec<Vec<u8>> = vec![
            Vec::new(),
            bom,
            text.replace("sammy-outlook", "sammy-apple-mail")
                .into_bytes(),
            text.replace("outlook 1", "outlook 2").into_bytes(),
            format!("{text}\r\n").into_bytes(),
            text.replace('\n', "\r\n").into_bytes(),
            text.strip_suffix("\nend").expect("an end").into(),
            format!("{text}x").into_bytes(),
            format!("{text}\n\n").into_bytes(),
            framed("ok 1"),
            framed("ok 0\n0061 0 - - - -"),
            framed("ok 2\n0061 0 - - - -"),
            framed("ok -0"),
            framed("ok +1\n0061 0 - - - -"),
            framed("ok 01\n0061 0 - - - -"),
            framed("ok x"),
            framed("ok "),
            ok_line("0061 0 - - -"),
            ok_line("0061 0 - - - - -"),
            ok_line("0061  0 - - - -"),
            ok_line("0061\t0 - - - -"),
            ok_line("0061 0 - - - - "),
            with_field(0, &hex(513)),
            with_field(0, "-"),
            with_field(0, "="),
            with_field(0, ""),
            with_field(2, "006"),
            with_field(2, "00A1"),
            with_field(2, "00g1"),
            with_field(2, &hex(513)),
            with_field(3, &hex(513)),
            with_field(4, &hex(17)),
            with_field(5, &hex(641)),
            framed("error no-such-kind"),
            framed("error "),
            framed("error not-running\nmore"),
            framed("error hresult"),
            framed("error hresult "),
            framed("error hresult 12345678901"),
            framed("error hresult 1x"),
            framed("error hresult +1"),
            framed("ok 1\n0061 0 \u{e9} - - -"),
        ];
        for ms in ["-0", "+1", "01", "12345678901234567", "", "-", "1.5"] {
            cases.push(with_field(1, ms));
        }
        for case in &cases {
            assert_eq!(
                parse(case).map_err(|_| ()),
                Err(()),
                "{:?}",
                String::from_utf8_lossy(case)
            );
        }
    }

    #[test]
    fn o21_no_prefix_and_no_changed_byte_panics() {
        let whole = valid();
        for length in 0..whole.len() {
            assert!(parse(&whole[..length]).is_err(), "{length}");
        }
        for at in 0..whole.len() {
            for byte in 0..=u8::MAX {
                let mut changed = whole.clone();
                changed[at] = byte;
                let _ = parse(&changed);
            }
        }
    }

    #[test]
    fn o19_more_than_the_bound_is_refused() {
        let line = "0061 0 - - - -";
        let of = |count: usize| {
            let mut body = format!("ok {count}");
            for _ in 0..count {
                body.push('\n');
                body.push_str(line);
            }
            framed(&body)
        };
        assert_eq!(records(&of(MAX_MESSAGES)).len(), MAX_MESSAGES);
        assert!(parse(&of(MAX_MESSAGES + 1)).is_err());
    }

    #[test]
    fn hresult_numbers() {
        for (text, number) in [
            ("0", 0),
            ("-2147221246", -2_147_221_246),
            ("2147483647", 2_147_483_647),
            ("-9999999999", -9_999_999_999),
        ] {
            assert_eq!(
                parse(&framed(&format!("error hresult {text}"))),
                Ok(Answer::Failed(Kind::Hresult(number)))
            );
        }
    }

    /// PS16: what the script writes and what the parser knows are the same.
    #[test]
    fn ps16_the_header_and_the_kinds_are_the_scripts() {
        let body = FixedScript::search().body();
        assert!(body.contains(&format!("'{HEADER}'")));
        let mut written: Vec<&str> = body
            .split('\'')
            .skip(1)
            .step_by(2)
            .filter_map(|literal| literal.strip_prefix("error "))
            .collect();
        written.sort_unstable();
        written.dedup();
        let mut known: Vec<&str> = NAMED.iter().map(|(name, _)| *name).collect();
        known.push("hresult ");
        known.sort_unstable();
        assert_eq!(written, known);
        for (name, kind) in NAMED {
            assert_eq!(
                parse(&framed(&format!("error {name}"))),
                Ok(Answer::Failed(kind))
            );
        }
    }

    /// J10.
    #[test]
    fn j10_printing_an_answer_shows_none_of_its_text() {
        let parsed = parse(&valid()).expect("an answer");
        assert_eq!(format!("{parsed:?}"), "Messages(2)");
        for record in records(&valid()) {
            assert_eq!(format!("{record:?}"), "HeaderRecord(<redacted>)");
        }
    }
}
