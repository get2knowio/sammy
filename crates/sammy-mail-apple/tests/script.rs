//! The fixed script's text held to the structure rules of contracts/apple-mail-provider.md §3.3
//! (spec 007, scenario-matrix.md §4: S01 to S07 and S09 to S11; spec 011 adds S12 and S13, the
//! script's own time limit). S07's header and error kinds are checked beside the parser, which is
//! private; S08 is a documentation test of `FixedScript`.

use std::collections::BTreeSet;

use sammy_mail_apple::{DEADLINE, FixedScript, MAX_MESSAGES};

const MAIL_TERMS: [&str; 11] = [
    "accounts",
    "mailboxes",
    "messages",
    "id",
    "name",
    "subject",
    "sender",
    "dateReceived",
    "running",
    "byId",
    "at",
];

const LANGUAGE_MEMBERS: [&str; 8] = [
    // `Date.now()` alone (S13).
    "now",
    "length",
    "slice",
    "charCodeAt",
    "toString",
    "getTime",
    "errorNumber",
    "floor",
];

/// The local arrays on which computed access is allowed, and `argv`.
const INDEXED: [&str; 7] = [
    "list", "before", "after", "subjects", "senders", "dates", "argv",
];

const DENIED: [&str; 42] = [
    "content",
    "source",
    "attachment",
    "attachments",
    "mailAttachments",
    "readStatus",
    "flaggedStatus",
    "deletedStatus",
    "junkMailStatus",
    "push",
    "make",
    "delete",
    "move",
    "duplicate",
    "send",
    "open",
    "activate",
    "launch",
    "quit",
    "whose",
    "inbox",
    "ObjC",
    "$",
    "Library",
    "includeStandardAdditions",
    "doShellScript",
    "eval",
    "Function",
    "require",
    "import",
    "Path",
    "currentApplication",
    "delay",
    "this",
    "new",
    "with",
    // Not in the contract's list; each would reach beyond it the same way.
    "constructor",
    "prototype",
    "globalThis",
    "Automation",
    "System",
    "Events",
];

/// The only string literals of the script, as written between their quotes.
const LITERALS: [&str; 22] = [
    "",
    " ",
    "-",
    "0000",
    "=",
    "\\n",
    "\\nend",
    "a:",
    "com.apple.mail",
    "error account-ambiguous",
    "error account-missing",
    "error changed",
    "error event ",
    "error internal",
    "error mailbox-ambiguous",
    "error mailbox-missing",
    "error no-application",
    "error not-running",
    "error timed-out",
    "error too-many",
    "m:",
    "number",
];

/// S09: every name that is not a member. A name that is not here cannot be used, whatever it is.
const NAMES: [&str; 52] = [
    // The language, and what it provides.
    "catch",
    "for",
    "function",
    "if",
    "null",
    "return",
    "true",
    "try",
    "typeof",
    "undefined",
    "var",
    "String",
    "Math",
    // The time, as `Date.now()` alone (S13).
    "Date",
    // The entry line alone (S01).
    "Application",
    // The script's own functions, parameters and variables.
    "absent",
    "account",
    "after",
    "answer",
    "argv",
    "at",
    "before",
    "box",
    "boxes",
    "dates",
    "failure",
    "field",
    "found",
    "hex",
    "i",
    "late",
    "limit",
    "list",
    "locate",
    "mail",
    "mailbox",
    "main",
    "messages",
    "most",
    "ms",
    "only",
    "out",
    "rest",
    "run",
    "senders",
    "spent",
    "started",
    "subjects",
    "text",
    "unit",
    "value",
    "wanted",
];

/// Two literals more, kept apart so that the array above stays readable.
const HEADERS: [&str; 2] = ["ok ", "sammy-apple-mail 1\\n"];

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Name(String),
    Number(String),
    Text(String),
    Mark(&'static str),
}

/// Longest first, so that `===` is not read as `==` and `=`.
const MARKS: [&str; 28] = [
    "===", "!==", "==", "!=", "<=", ">=", "+=", "-=", "++", "--", "&&", "||", "=", "+", "-", "<",
    ">", "!", "(", ")", "{", "}", "[", "]", ";", ",", ".", ":",
];

/// A tokenizer for this script only. Anything it does not know (a comment, a double quote, a
/// backtick, a regular expression, another operator) is an error.
fn tokens(script: &str) -> Result<Vec<Token>, String> {
    let mut found = Vec::new();
    let mut rest = script;
    while let Some(first) = rest.chars().next() {
        if first == ' ' || first == '\n' {
            rest = &rest[1..];
        } else if first == '\'' {
            let mut end = None;
            let mut escaped = false;
            for (at, c) in rest.char_indices().skip(1) {
                if c == '\'' && !escaped {
                    end = Some(at);
                    break;
                }
                escaped = c == '\\' && !escaped;
            }
            let end = end.ok_or("an unclosed literal")?;
            found.push(Token::Text(rest[1..end].to_owned()));
            rest = &rest[end + 1..];
        } else if first.is_ascii_alphabetic() || first == '_' || first == '$' {
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))
                .unwrap_or(rest.len());
            found.push(Token::Name(rest[..end].to_owned()));
            rest = &rest[end..];
        } else if first.is_ascii_digit() {
            let end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            found.push(Token::Number(rest[..end].to_owned()));
            rest = &rest[end..];
        } else {
            let mark = MARKS
                .into_iter()
                .find(|mark| rest.starts_with(mark))
                .ok_or_else(|| format!("an unknown character {first:?}"))?;
            found.push(Token::Mark(mark));
            rest = &rest[mark.len()..];
        }
    }
    Ok(found)
}

fn mark(token: Option<&Token>, marks: &[&str]) -> bool {
    matches!(token, Some(Token::Mark(mark)) if marks.contains(mark))
}

/// S02: every member named is on a list.
fn unlisted_members(tokens: &[Token]) -> Vec<String> {
    tokens
        .windows(2)
        .filter_map(|pair| match pair {
            [Token::Mark("."), Token::Name(name)] => Some(name),
            [Token::Mark("."), _] => None,
            _ => None,
        })
        .filter(|name| {
            !MAIL_TERMS.contains(&name.as_str()) && !LANGUAGE_MEMBERS.contains(&name.as_str())
        })
        .cloned()
        .collect()
}

/// S03: an assignment is to a bare local name, directly before the operator. Whatever else
/// precedes one (a member, an index, a parenthesis, a pattern, or the first half of an operator
/// such as `<<=` or `&&=`, which this tokenizer reads as two) is counted, and so is every `++`
/// and `--`.
fn assignments(tokens: &[Token]) -> usize {
    let mut found = 0;
    for (at, token) in tokens.iter().enumerate() {
        if mark(Some(token), &["++", "--"]) {
            found += 1;
        }
        let local = at >= 1
            && matches!(tokens[at - 1], Token::Name(_))
            && !(at >= 2 && mark(tokens.get(at - 2), &["."]));
        if mark(Some(token), &["=", "+=", "-="]) && !local {
            found += 1;
        }
        // `<<=`, `>>=` and `>>>=` are read as `<` or `>` and a comparison.
        let shifted = at >= 1 && mark(tokens.get(at - 1), &["<", ">"]);
        if mark(Some(token), &["<=", ">="]) && shifted {
            found += 1;
        }
    }
    found
}

/// S04: `x[...]` only for a listed local array, with `i` or a literal number.
fn computed_access(tokens: &[Token]) -> usize {
    let mut found = 0;
    for (at, token) in tokens.iter().enumerate() {
        if !mark(Some(token), &["["]) {
            continue;
        }
        let listed = matches!(
            at.checked_sub(1).and_then(|at| tokens.get(at)),
            Some(Token::Name(name)) if INDEXED.contains(&name.as_str())
        ) && !(at >= 2 && mark(tokens.get(at - 2), &["."]));
        let index = match tokens.get(at + 1) {
            Some(Token::Name(name)) => name == "i",
            Some(Token::Number(_)) => true,
            _ => false,
        };
        if !(listed && index && mark(tokens.get(at + 2), &["]"])) {
            found += 1;
        }
    }
    found
}

/// S05: the denied identifier tokens that occur.
fn denied(tokens: &[Token]) -> Vec<String> {
    tokens
        .iter()
        .filter_map(|token| match token {
            Token::Name(name) if DENIED.contains(&name.as_str()) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

/// S09: the names, other than members, that are not on the list.
fn unlisted_names(tokens: &[Token]) -> Vec<String> {
    tokens
        .iter()
        .enumerate()
        .filter(|(at, _)| !(*at >= 1 && mark(tokens.get(at - 1), &["."])))
        .filter_map(|(_, token)| match token {
            Token::Name(name) if !NAMES.contains(&name.as_str()) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

/// S10: the members reached from each use of a Mail object, with arguments left out:
/// `mail.accounts.byId(account).mailboxes` is `mail.accounts.byId.mailboxes`.
fn asked_of_mail(tokens: &[Token]) -> Vec<String> {
    let mut found = Vec::new();
    // Between `var` and the end of its statement a name alone is a declaration.
    let mut declaring = false;
    for (at, token) in tokens.iter().enumerate() {
        match token {
            Token::Name(name) if name == "var" => declaring = true,
            Token::Mark(";") => declaring = false,
            _ => {}
        }
        let Token::Name(root) = token else { continue };
        let member = at >= 1 && mark(tokens.get(at - 1), &["."]);
        if member || !["mail", "boxes", "box", "messages"].contains(&root.as_str()) {
            continue;
        }
        let mut chain = root.clone();
        let mut next = at + 1;
        loop {
            if let (true, Some(Token::Name(name))) =
                (mark(tokens.get(next), &["."]), tokens.get(next + 1))
            {
                chain = format!("{chain}.{name}");
                next += 2;
            } else if mark(tokens.get(next), &["("]) {
                let mut depth = 0;
                while next < tokens.len() {
                    depth += i32::from(mark(tokens.get(next), &["("]));
                    depth -= i32::from(mark(tokens.get(next), &[")"]));
                    next += 1;
                    if depth == 0 {
                        break;
                    }
                }
            } else {
                break;
            }
        }
        // Declared, or assigned to: the only uses of the name alone.
        let alone = !chain.contains('.') && next == at + 1;
        if !(alone && (declaring || mark(tokens.get(next), &["="]))) {
            found.push(chain);
        }
    }
    found
}

/// Everything the script asks of Mail, in order.
const ASKED: [&str; 13] = [
    "mail.running",
    "mail.accounts.id",
    "mail.accounts.byId.mailboxes",
    "boxes.name",
    "boxes.at",
    "box.name",
    "box.messages",
    "messages.id",
    "messages.subject",
    "messages.sender",
    "messages.dateReceived",
    "messages.id",
    "boxes.name",
];

fn literals(tokens: &[Token]) -> BTreeSet<String> {
    tokens
        .iter()
        .filter_map(|token| match token {
            Token::Text(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The members of Mail that are requests of it: each call of one sends an event. The other
/// members of `ASKED` name objects and ask nothing.
const REQUESTS: [&str; 6] = ["running", "id", "name", "subject", "sender", "dateReceived"];

/// The statement that must stand before every request (S12).
const CHECK: &str = "if (late(started, limit)) { return answer('error timed-out'); }";

/// Where `part` begins in `tokens`.
fn positions(tokens: &[Token], part: &[Token]) -> Vec<usize> {
    tokens
        .windows(part.len())
        .enumerate()
        .filter_map(|(at, window)| (window == part).then_some(at))
        .collect()
}

/// S12: there are ten requests of Mail; the start is noted in `main`; and after it a check
/// stands before the first request and between every two.
fn unchecked_requests(script: &[Token]) -> Vec<String> {
    let part = |text: &str| tokens(text).expect("tokenized");
    let check = part(CHECK);
    let requests: Vec<usize> = script
        .windows(3)
        .enumerate()
        .filter_map(|(at, three)| match three {
            [Token::Mark("."), Token::Name(name), Token::Mark("(")]
                if REQUESTS.contains(&name.as_str()) =>
            {
                Some(at)
            }
            _ => None,
        })
        .collect();
    let mut found = Vec::new();
    if requests.len() != 10 {
        found.push(format!("{} requests", requests.len()));
    }
    let started = positions(script, &part("started = Date.now();"));
    let main = positions(script, &part("function main"));
    let ([main], [started]) = (main.as_slice(), started.as_slice()) else {
        found.push("the start is not noted once, in main".to_owned());
        return found;
    };
    let mut from = *started;
    if from < *main {
        found.push("the start is not noted in main".to_owned());
    }
    for (n, at) in requests.into_iter().enumerate() {
        if at < from || positions(&script[from..at], &check).is_empty() {
            found.push(format!("no check before request {}", n + 1));
        }
        from = at;
    }
    found
}

/// S13: the one number over 5000 is the deadline, and `Date` is used only as `Date.now()`.
fn loose_time(script: &[Token]) -> Vec<String> {
    let mut found = Vec::new();
    let large: Vec<&str> = script
        .iter()
        .filter_map(|token| match token {
            Token::Number(n) if n.parse::<u128>().map_or(true, |n| n > 5_000) => Some(n.as_str()),
            _ => None,
        })
        .collect();
    if large != [DEADLINE.as_millis().to_string()] {
        found.push(format!("the numbers over 5000 are {large:?}"));
    }
    let part = |text: &str| tokens(text).expect("tokenized");
    let whole = positions(script, &part("Date.now()"));
    let date = positions(script, &part("Date"));
    let now = positions(script, &part(".now"));
    if date != whole || now.iter().map(|at| at - 1).collect::<Vec<_>>() != whole {
        found.push("Date or now is used otherwise than as Date.now()".to_owned());
    }
    found
}

/// Everything the rules S02 to S06, S09, S10, S12 and S13 hold against a script, as one list.
fn violations(script: &str) -> Vec<String> {
    let tokens = match tokens(script) {
        Ok(tokens) => tokens,
        Err(why) => return vec![format!("S06: {why}")],
    };
    let mut found = Vec::new();
    found.extend(
        unlisted_members(&tokens)
            .into_iter()
            .map(|n| format!("S02: {n}")),
    );
    if assignments(&tokens) > 0 {
        found.push("S03".to_owned());
    }
    if computed_access(&tokens) > 0 {
        found.push("S04".to_owned());
    }
    found.extend(denied(&tokens).into_iter().map(|n| format!("S05: {n}")));
    let allowed: BTreeSet<String> = LITERALS
        .into_iter()
        .chain(HEADERS)
        .map(str::to_owned)
        .collect();
    if !literals(&tokens).is_subset(&allowed) {
        found.push("S06: an unlisted literal".to_owned());
    }
    found.extend(
        unlisted_names(&tokens)
            .into_iter()
            .map(|n| format!("S09: {n}")),
    );
    if asked_of_mail(&tokens) != ASKED {
        found.push("S10".to_owned());
    }
    found.extend(
        unchecked_requests(&tokens)
            .into_iter()
            .map(|n| format!("S12: {n}")),
    );
    found.extend(loose_time(&tokens).into_iter().map(|n| format!("S13: {n}")));
    if !script.is_ascii() || script.contains('`') || script.len() > 8 * 1024 {
        found.push("S06: not ASCII, a backtick or over 8 KiB".to_owned());
    }
    found
}

fn script_tokens() -> Vec<Token> {
    tokens(&FixedScript::search().text()).expect("the script is tokenized")
}

#[test]
fn s01_one_entry_line_names_the_application() {
    let script = FixedScript::search();
    assert_eq!(
        script.entry(),
        "function run(argv) { return main(argv, function () { \
         return Application('com.apple.mail'); }, 30000); }"
    );
    assert!(!script.body().contains("Application"));
    assert_eq!(
        script.text(),
        format!("{}\n{}", script.entry(), script.body())
    );
}

#[test]
fn s02_every_member_is_on_the_list() {
    assert_eq!(unlisted_members(&script_tokens()), Vec::<String>::new());
}

#[test]
fn s03_nothing_is_assigned_through_a_member() {
    assert_eq!(assignments(&script_tokens()), 0);
}

#[test]
fn s04_computed_access_is_on_local_arrays_only() {
    assert_eq!(computed_access(&script_tokens()), 0);
}

#[test]
fn s05_no_denied_token() {
    assert_eq!(denied(&script_tokens()), Vec::<String>::new());
}

#[test]
fn s06_ascii_bounded_and_no_other_literal() {
    let text = FixedScript::search().text();
    assert!(text.is_ascii());
    assert!(!text.contains('`'));
    assert!(text.len() <= 8 * 1024);
    let listed: BTreeSet<String> = LITERALS
        .into_iter()
        .chain(HEADERS)
        .map(str::to_owned)
        .collect();
    assert_eq!(literals(&script_tokens()), listed);
    assert_eq!(violations(&text), Vec::<String>::new());
}

#[test]
fn s07_the_bound_is_the_crates() {
    // The one comparison of the message count with a number.
    let bounds: Vec<Token> = script_tokens()
        .windows(3)
        .filter(|three| {
            three[0] == Token::Name("length".to_owned()) && three[1] == Token::Mark(">")
        })
        .map(|three| three[2].clone())
        .collect();
    assert_eq!(bounds, [Token::Number(MAX_MESSAGES.to_string())]);
}

#[test]
fn s09_every_other_name_is_on_the_list() {
    let tokens = script_tokens();
    assert_eq!(unlisted_names(&tokens), Vec::<String>::new());
    // The list holds nothing that the script does not use.
    for name in NAMES {
        assert!(tokens.contains(&Token::Name(name.to_owned())), "{name}");
    }
}

#[test]
fn s10_mail_is_asked_these_things_in_this_order() {
    assert_eq!(asked_of_mail(&script_tokens()), ASKED);
}

#[test]
fn s12_the_limit_is_checked_before_every_request() {
    assert_eq!(unchecked_requests(&script_tokens()), Vec::<String>::new());
}

#[test]
fn s13_the_limit_is_the_deadline_and_the_clock_is_used_for_nothing_else() {
    assert_eq!(loose_time(&script_tokens()), Vec::<String>::new());
    let entry = tokens(FixedScript::search().entry()).expect("tokenized");
    let limit = Token::Number(DEADLINE.as_millis().to_string());
    assert!(entry.contains(&limit), "{entry:?}");
}

/// S11: the script is, character for character, the one in the contract and in the record, so
/// that what was reviewed is what runs. This is what holds the parts no rule above can judge: a
/// comparison turned round, a check left out.
#[test]
fn s11_the_script_is_the_reviewed_text() {
    let read = |path: &str| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
            .replace("\r\n", "\n")
    };
    let block = |text: &str| format!("```javascript\n{text}\n```\n");
    let script = FixedScript::search();
    let contract = read("specs/007-macos-mail-search/contracts/apple-mail-provider.md");
    assert!(contract.contains(&block(script.entry())), "contract §3.1");
    assert!(contract.contains(&block(script.body())), "contract §3.2");
    let record = read("docs/verification/macos.md");
    assert!(record.contains(&block(&script.text())), "the record");
}

/// SC-005: the checks can fail. Each forbidden addition is found, by the rule that is there for
/// it. The additions use only names of the script itself, so that no other rule does the work.
#[test]
fn every_forbidden_addition_is_found() {
    let text = FixedScript::search().text();
    let found_by = |extra: &str, rule: &str| {
        let found = violations(&format!("{text}\n{extra}"));
        assert!(
            found.iter().any(|violation| violation.starts_with(rule)),
            "{extra}: {rule} is not in {found:?}"
        );
    };
    for name in DENIED {
        found_by(&format!("out = {name};"), "S05");
        found_by(&format!("out = {name};"), "S09");
    }
    for (extra, rule) in [
        ("messages.content();", "S02"),
        ("mail.outgoingMessages;", "S02"),
        ("messages[0].readStatus = true;", "S03"),
        ("box.name = out;", "S03"),
        ("box.name += out;", "S03"),
        ("box.name++;", "S03"),
        ("++box.name;", "S03"),
        ("(box.name) = out;", "S03"),
        ("(box.name)++;", "S03"),
        ("++(box.name);", "S03"),
        ("({ length: box.name } = out);", "S03"),
        ("[box.name] = out;", "S03"),
        ("box.name <<= 1;", "S03"),
        ("box.name >>= 1;", "S03"),
        ("box.name >>>= 1;", "S03"),
        ("box.name &&= out;", "S03"),
        ("box.name ||= out;", "S03"),
        ("list[i] = 1;", "S03"),
        ("for (box.name in out) { }", "S09"),
        ("for (box.name of out) { }", "S09"),
        ("mail['send']();", "S04"),
        ("box['de' + 'lete']();", "S04"),
        ("box[name];", "S04"),
        ("list[out]();", "S04"),
        ("out = 'Finder';", "S06"),
        ("out = '\\u0041';", "S06"),
        ("out = \"y\";", "S06"),
        ("// a comment", "S06"),
        ("/* a comment */", "S06"),
        ("out = `y`;", "S06"),
        ("box.d\\u0065lete();", "S06"),
        ("box.name **= 2;", "S06"),
        ("box.name ??= out;", "S06"),
        ("Reflect;", "S09"),
        ("Ref();", "S09"),
        ("unescape(out);", "S09"),
        ("out = mail.messages.subject();", "S10"),
        ("out = mail.accounts.mailboxes.messages.subject();", "S10"),
        (
            "out = mail.accounts.at(0).mailboxes.at(0).messages.id();",
            "S10",
        ),
        ("only(mail, out);", "S10"),
        ("only(out, messages, out);", "S10"),
        ("list = box;", "S10"),
        ("box();", "S10"),
        ("out = new Date();", "S05"),
        ("out = Date.parse(out);", "S02"),
        ("out = Date.parse(out);", "S13"),
        ("out = Date;", "S13"),
        ("out = 600000;", "S13"),
    ] {
        found_by(extra, rule);
    }
    // Each of the ten checks, left out.
    let checks: Vec<usize> = text.match_indices(CHECK).map(|(at, _)| at).collect();
    assert_eq!(checks.len(), 10);
    for (n, at) in checks.into_iter().enumerate() {
        let mut without = text.clone();
        without.replace_range(at..at + CHECK.len(), "");
        let found = violations(&without);
        assert!(
            found.iter().any(|violation| violation.starts_with("S12")),
            "without check {}: {found:?}",
            n + 1
        );
    }
}

#[path = "../../../tests/support/plain_sha256.rs"]
mod plain_sha256;

/// S14 (spec 015, row SA03): the script is the one from before the owner scope. The constants are
/// the SHA-256 of the text as it is handed to the transport, taken at commit `b48ce70` and
/// recorded in `docs/verification/owner-scope.md` §6.
#[test]
fn s14_the_script_is_the_one_from_before_the_owner_scope() {
    let script = FixedScript::search();
    assert_eq!(
        plain_sha256::hex(script.entry()),
        "3a22463837eb2ba469e594136b7d7fb3211992a0e6ea872a12bdcc70636033bc"
    );
    assert_eq!(
        plain_sha256::hex(script.body()),
        "4e4f5373454ddf6a2f264aa0e448f1ab204ffd53a0372be79af1979caa0e47c6"
    );
    assert_eq!(
        plain_sha256::hex(&script.text()),
        "bc05533f26c5cd4863b22b6c43605cd3d3b80a4ae825e0e2ac248c5237dc5cfc"
    );
}

/// The digest the two rows use, against the published vectors of FIPS 180 and the lengths at
/// which its padding changes.
#[test]
fn the_digest_of_the_script_rows_is_sha_256() {
    for (text, digest) in [
        (
            String::new(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            "abc".to_owned(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq".to_owned(),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
        (
            "a".repeat(1_000_000),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
        ),
        (
            "a".repeat(55),
            "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
        ),
        (
            "a".repeat(64),
            "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
        ),
    ] {
        assert_eq!(plain_sha256::hex(&text), digest, "{} bytes", text.len());
    }
}
