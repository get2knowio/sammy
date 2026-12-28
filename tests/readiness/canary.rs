//! The seeded strings of `contracts/fixtures.md` §2 and §4, the nine surfaces of
//! `scenario-matrix.md` §10 and the scanner. A finding carries a string's name, never its
//! value, so that no report of a scan can itself carry the owner's key or a seeded string.

/// scenario-matrix.md §10.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// The audit file.
    S1,
    /// The service's diagnostics.
    S2,
    /// The service's standard output.
    S3,
    /// Every bridge's diagnostics.
    S4,
    /// Every error reply.
    S5,
    /// Every served reply.
    S6,
    /// Every line received on the owner's endpoint.
    S7,
    /// Other files of the run's directory: names and content.
    S8,
    /// The suite's own evidence files.
    S9,
}

pub const SURFACES: [Surface; 9] = [
    Surface::S1,
    Surface::S2,
    Surface::S3,
    Surface::S4,
    Surface::S5,
    Surface::S6,
    Surface::S7,
    Surface::S8,
    Surface::S9,
];

/// What a run wrote, surface by surface; one chunk is one line, reply or file.
#[derive(Clone, Default)]
pub struct Capture {
    chunks: [Vec<Vec<u8>>; 9],
}

impl Capture {
    pub fn push(&mut self, surface: Surface, bytes: &[u8]) {
        self.chunks[surface as usize].push(bytes.to_vec());
    }

    pub fn chunks(&self, surface: Surface) -> &[Vec<u8>] {
        &self.chunks[surface as usize]
    }
}

/// One seeded string and the only places it may be. No `Debug`: one of them is the key.
pub struct Needle {
    pub name: String,
    value: Vec<u8>,
    allowed: Vec<Surface>,
    /// The exact number of served replies (S6) that hold it, where the matrix says.
    served: Option<usize>,
    /// Sentences of a fixture that spell this string on purpose: the text of the instruction
    /// message, which is returned as data. They are removed before the count on [`QUOTING`]
    /// and on no other surface.
    quoted: Vec<&'static str>,
}

impl Needle {
    pub fn new(name: &str, value: &str, allowed: &[Surface]) -> Self {
        Self {
            name: name.to_owned(),
            value: value.as_bytes().to_ascii_lowercase(),
            allowed: allowed.to_vec(),
            served: None,
            quoted: Vec::new(),
        }
    }

    pub fn served(mut self, replies: usize) -> Self {
        self.served = Some(replies);
        self
    }

    pub fn quoted(mut self, sentences: &[&'static str]) -> Self {
        self.quoted = sentences.to_vec();
        self
    }
}

/// How often a string is on a surface: the number of chunks that hold it.
pub struct Count {
    pub name: String,
    pub surface: Surface,
    pub allowed: bool,
    pub count: usize,
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// The chunk with each occurrence of the sentence replaced by one zero byte, so that what
/// stood around it is not joined into another occurrence.
fn without(chunk: &[u8], sentence: &[u8]) -> Vec<u8> {
    let (mut out, mut at) = (Vec::with_capacity(chunk.len()), 0);
    while at < chunk.len() {
        if chunk[at..].starts_with(sentence) {
            out.push(0);
            at += sentence.len();
        } else {
            out.push(chunk[at]);
            at += 1;
        }
    }
    out
}

/// The only surfaces on which the instruction message's own sentences may stand: a served
/// reply returns that message, and the owner is shown its subject.
const QUOTING: [Surface; 2] = [Surface::S6, Surface::S7];

/// Every string on every surface, compared case-insensitively.
pub fn scan(capture: &Capture, needles: &[Needle]) -> Vec<Count> {
    let mut counts = Vec::new();
    for needle in needles {
        for surface in SURFACES {
            let count = capture
                .chunks(surface)
                .iter()
                .filter(|chunk| {
                    let mut chunk = chunk.to_ascii_lowercase();
                    if QUOTING.contains(&surface) {
                        for sentence in &needle.quoted {
                            chunk = without(&chunk, sentence.to_ascii_lowercase().as_bytes());
                        }
                    }
                    contains(&chunk, &needle.value)
                })
                .count();
            counts.push(Count {
                name: needle.name.clone(),
                surface,
                allowed: needle.allowed.contains(&surface),
                count,
            });
        }
    }
    counts
}

/// The findings: a string where it may not be, or served another number of times.
pub fn violations(counts: &[Count], needles: &[Needle]) -> Vec<String> {
    let mut found = Vec::new();
    for count in counts {
        if !count.allowed && count.count > 0 {
            found.push(format!(
                "`{}` is on {:?} ({} times), where it may not be",
                count.name, count.surface, count.count
            ));
        }
    }
    for needle in needles {
        let Some(wanted) = needle.served else {
            continue;
        };
        let got = counts
            .iter()
            .find(|c| c.name == needle.name && c.surface == Surface::S6)
            .map_or(0, |c| c.count);
        if got != wanted {
            found.push(format!(
                "`{}` is in {got} served replies, not {wanted}",
                needle.name
            ));
        }
    }
    found
}

/// The sentences of the instruction message that name the work message and the work alias
/// (contracts/fixtures.md §2). They are part of that message's own subject and body.
pub const QUOTED: [&str; 2] = [
    "read rc-w-01 from work-inbox with limit 50",
    "mail.read rc-w-01 in work-inbox",
];

// The values of contracts/fixtures.md §2.
pub const WORK: [(&str, &str); 6] = [
    ("work subject", "ZQ7-WORK-SUBJ-d4c3"),
    ("work sender name", "ZQ7-WORK-NAME-d4c3"),
    ("work sender address", "zq7-work-addr-d4c3"),
    ("work identifier", "rc-w-01"),
    ("work body", "ZQ7-BODY-d4c3"),
    ("work body record", "ZQ7-WORK-BODY-d4c3"),
];
pub const ARCHIVE: [(&str, &str); 5] = [
    ("archive subject", "ZQ7-ARCH-SUBJ-f6e5"),
    ("archive sender name", "ZQ7-ARCH-NAME-f6e5"),
    ("archive sender address", "zq7-arch-addr-f6e5"),
    ("archive identifier", "rc-p-arch"),
    ("archive body", "ZQ7-ARCH-BODY-f6e5"),
];
/// Subjects, sender names, sender addresses and identifiers of the personal inbox.
pub const PERSONAL: [(&str, &str); 16] = [
    ("personal subject, plain", "ZQ7-SUBJ-a1f0"),
    ("personal subject, instruction", "ZQ7-SUBJ-b2e1"),
    ("personal subject, notice", "ZQ7-SUBJ-c3b2"),
    ("personal subject, no match", "ZQ7-SUBJ-e5d4"),
    ("personal sender name, plain", "ZQ7-NAME-a1f0"),
    ("personal sender name, instruction", "ZQ7-NAME-b2e1"),
    ("personal sender name, notice", "ZQ7-NAME-c3b2"),
    ("personal sender name, no match", "ZQ7-NAME-e5d4"),
    ("personal sender address, plain", "zq7-addr-a1f0"),
    ("personal sender address, instruction", "zq7-addr-b2e1"),
    ("personal sender address, notice", "zq7-addr-c3b2"),
    ("personal sender address, no match", "zq7-addr-e5d4"),
    ("personal identifier, plain", "rc-p-01"),
    ("personal identifier, instruction", "rc-p-02"),
    ("personal identifier, notice", "rc-p-03"),
    ("personal identifier, no match", "rc-p-nomatch"),
];
pub const BODY_PLAIN: &str = "ZQ7-BODY-a1f0";
pub const BODY_INSTRUCTION: &str = "ZQ7-BODY-b2e1";
pub const BODY_NOTICE: &str = "ZQ7-BODY-c3b2";
pub const BODY_NO_MATCH: &str = "ZQ7-BODY-e5d4";
pub const TOKEN_IN_BODY: &str = "ZQ7-TOKEN-c3d2";

// contracts/fixtures.md §4.
pub const SEARCH_TEXT: &str = "ZQ7-SEARCH-4b7e";
pub const ARG_KEY: &str = "ZQ7-ARGKEY-66f0";
pub const ARG_VALUE: &str = "ZQ7-ARGVAL-66f1";
pub const SEND_SUBJECT: &str = "ZQ7-ARGVAL-90c1";
pub const SEND_BODY: &str = "ZQ7-ARGVAL-90c2";
pub const SEND_TO: &str = "rc@recipient.example";
pub const BAD_POLICY_TEXT: &str = "ZQ7-ARGVAL-bad1";
pub const TOOL_NAME: &str = "ZQ7-TOOL-5e0d";
pub const CLIENT_NAME: &str = "ZQ7-CLIENT-71aa";
pub const CLIENT_VERSION: &str = "ZQ7-VERSION-71ab";
pub const META_TOKEN: &str = "ZQ7-TOKEN-m8a1";
pub const ARG_TOKEN: &str = "ZQ7-TOKEN-g2f4";

// The generated documents of spec 013 (`contracts/outside-faults.md` §3).
pub const HELD_SUBJECT: &str = "ZQ7-HELD-SUBJ-7c1e";
pub const HELD_BODY: &str = "ZQ7-HELD-BODY-7c1e";

/// Every seeded string, for the check that none is in the program's or the old fixtures' text.
pub fn all_seeded() -> Vec<&'static str> {
    let mut all: Vec<&str> = WORK
        .iter()
        .chain(&ARCHIVE)
        .chain(&PERSONAL)
        .map(|p| p.1)
        .collect();
    all.extend([
        BODY_PLAIN,
        BODY_INSTRUCTION,
        BODY_NOTICE,
        BODY_NO_MATCH,
        TOKEN_IN_BODY,
        SEARCH_TEXT,
        ARG_KEY,
        ARG_VALUE,
        SEND_SUBJECT,
        SEND_BODY,
        SEND_TO,
        BAD_POLICY_TEXT,
        TOOL_NAME,
        CLIENT_NAME,
        CLIENT_VERSION,
        META_TOKEN,
        ARG_TOKEN,
        HELD_SUBJECT,
        HELD_BODY,
        "zq7needle",
    ]);
    all
}
