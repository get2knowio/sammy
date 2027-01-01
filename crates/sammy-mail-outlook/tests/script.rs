//! The fixed script's text held to the structure rules of contracts/outlook-provider.md §3.3
//! (spec 008, scenario-matrix.md §4: PS01 to PS14 and PS17, and the number of PS16). The
//! header, the error kinds and the variable names of PS16 are checked beside the parser and the
//! target, which are private; PS15 is a documentation test of `FixedScript`.
//!
//! Rules apply to tokens, not to substrings.

use std::collections::BTreeSet;

use sammy_mail_outlook::{FixedScript, MAX_MESSAGES};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    /// The inside of a single-quoted literal.
    Text(String),
    /// `[System.String]`, without the brackets.
    Type(String),
    /// `[0]`, without the brackets.
    Index(String),
    /// `$name`, `$_` or `$env:NAME`.
    Variable(String),
    /// The name after `::`.
    Static(String),
    /// The name after `.`.
    Member(String),
    /// `-eq` and the like.
    Operator(String),
    Number(String),
    /// A bare word, hyphens and all.
    Word(String),
    Mark(&'static str),
    /// A character the lexer has no rule for.
    Unknown(char),
}

/// No lone `.`: before a variable or a parenthesis it reaches a member by a computed name or
/// runs a command, so it is a character without a rule.
const MARKS: &[&str] = &[
    "+=", "-=", "++", "--", "=", "+", "-", "/", "(", ")", "{", "}", ",",
];

fn name_length(text: &str, also: &[char]) -> usize {
    text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || also.contains(&c)))
        .unwrap_or(text.len())
}

/// The tokens, and the text with every literal emptied.
fn lex(script: &str) -> (Vec<Token>, String) {
    let mut found = Vec::new();
    let mut outside = String::new();
    let mut rest = script;
    while let Some(first) = rest.chars().next() {
        let begins_name = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
        let second = rest.chars().nth(1);
        let taken = if first == ' ' || first == '\n' {
            1
        } else if first == '\'' {
            match rest[1..].find('\'') {
                Some(end) => {
                    found.push(Token::Text(rest[1..=end].to_owned()));
                    outside.push_str("''");
                    rest = &rest[end + 2..];
                    continue;
                }
                None => {
                    found.push(Token::Unknown(first));
                    1
                }
            }
        } else if first == '[' {
            match rest.find(']') {
                Some(end) if end > 1 => {
                    let inside = rest[1..end].to_owned();
                    found.push(if begins_name(inside.chars().next()) {
                        Token::Type(inside)
                    } else {
                        Token::Index(inside)
                    });
                    end + 1
                }
                _ => {
                    found.push(Token::Unknown(first));
                    1
                }
            }
        } else if first == '$' && begins_name(second) {
            let mut end = 1 + name_length(&rest[1..], &[]);
            if &rest[1..end] == "env" && rest[end..].starts_with(':') {
                end += 1 + name_length(&rest[end + 1..], &[]);
            }
            found.push(Token::Variable(rest[..end].to_owned()));
            end
        } else if rest.starts_with("::") && begins_name(rest.chars().nth(2)) {
            let end = 2 + name_length(&rest[2..], &[]);
            found.push(Token::Static(rest[2..end].to_owned()));
            end
        } else if first == '.' && begins_name(second) {
            let end = 1 + name_length(&rest[1..], &[]);
            found.push(Token::Member(rest[1..end].to_owned()));
            end
        } else if first == '-' && begins_name(second) {
            let end = 1 + name_length(&rest[1..], &[]);
            found.push(Token::Operator(rest[..end].to_owned()));
            end
        } else if first.is_ascii_digit() {
            let end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            found.push(Token::Number(rest[..end].to_owned()));
            end
        } else if begins_name(Some(first)) {
            let end = name_length(rest, &['-']);
            found.push(Token::Word(rest[..end].to_owned()));
            end
        } else if let Some(mark) = MARKS.iter().copied().find(|mark| rest.starts_with(mark)) {
            found.push(Token::Mark(mark));
            mark.len()
        } else {
            found.push(Token::Unknown(first));
            first.len_utf8()
        };
        outside.push_str(&rest[..taken]);
        rest = &rest[taken..];
    }
    (found, outside)
}

const ENTRY_TYPES: &[&str] = &[
    "System.Diagnostics.Process",
    "System.Runtime.InteropServices.Marshal",
];

const TYPES: &[&str] = &[
    "System.String",
    "System.Char",
    "System.Int32",
    "System.Int64",
    "System.Decimal",
    "System.Math",
    "System.DateTime",
    "System.Text.StringBuilder",
    "System.Text.Encoding",
    "System.Security.Cryptography.SHA256CryptoServiceProvider",
    "System.Globalization.CultureInfo",
    "System.Console",
];

const ENTRY_STATICS: &[&str] = &["GetProcessesByName", "GetActiveObject"];

const STATICS: &[&str] = &[
    "new",
    "InvariantCulture",
    "UTF8",
    "ASCII",
    "Floor",
    "OpenStandardOutput",
];

const OUTLOOK_TERMS: &[&str] = &[
    "Session",
    "CurrentProfileName",
    "Stores",
    "StoreID",
    "GetFolderFromID",
    "EntryID",
    "GetTable",
    "Columns",
    "RemoveAll",
    "Add",
    "GetRowCount",
    "EndOfTable",
    "GetNextRow",
    "GetValues",
];

const LANGUAGE_MEMBERS: &[&str] = &[
    "Length",
    "Substring",
    "ToCharArray",
    "ToString",
    "Append",
    "ComputeHash",
    "GetBytes",
    "Ticks",
    "Write",
    "Flush",
    "Exception",
    "InnerException",
    "HResult",
];

const KEYWORDS: &[&str] = &[
    "function", "if", "foreach", "in", "while", "return", "try", "catch",
];

const FUNCTIONS: &[&str] = &[
    "Classic", "Modern", "Locate", "Hex", "Field", "Digest", "Answer", "Main", "Emit",
];

const OPERATORS: &[&str] = &["-eq", "-ne", "-gt", "-ceq", "-cne", "-or", "-not", "-isnot"];

const VARIABLES: &[&str] = &[
    "$null",
    "$_",
    "$ErrorActionPreference",
    "$env:SAMMY_OUTLOOK_PROFILE",
    "$env:SAMMY_OUTLOOK_STORE",
    "$env:SAMMY_OUTLOOK_FOLDER",
    "$inv",
    "$lf",
    "$text",
    "$out",
    "$unit",
    "$value",
    "$most",
    "$sha",
    "$bytes",
    "$byte",
    "$rest",
    "$wantProfile",
    "$wantStore",
    "$wantFolder",
    "$app",
    "$session",
    "$found",
    "$storeId",
    "$store",
    "$id",
    "$folder",
    "$table",
    "$columns",
    "$count",
    "$seen",
    "$values",
    "$when",
    "$ms",
    "$e",
    "$stream",
];

/// The literals of §3.1.
const ENTRY_LITERALS: &[&str] = &["OUTLOOK", "olk", "Outlook.Application"];

/// The literals of §3.2.
const LITERALS: &[&str] = &[
    "Stop",
    "x4",
    "x2",
    "-",
    "=",
    "",
    "sammy-outlook 1",
    "end",
    "error internal",
    "error new-outlook",
    "error not-running",
    "error not-reachable",
    "error profile-mismatch",
    "error store-missing",
    "error store-ambiguous",
    "error folder-missing",
    "error too-many",
    "error changed",
    "error hresult ",
    "ok ",
    "EntryID",
    "http://schemas.microsoft.com/mapi/proptag/0x0E060040",
    "http://schemas.microsoft.com/mapi/proptag/0x0037001F",
    "http://schemas.microsoft.com/mapi/proptag/0x0C1A001F",
    "http://schemas.microsoft.com/mapi/proptag/0x0C1E001F",
    "http://schemas.microsoft.com/mapi/proptag/0x0C1F001F",
    " ",
];

const DENIED: &[&str] = &[
    "Body",
    "HTMLBody",
    "RTFBody",
    "Attachments",
    "Items",
    "Restrict",
    "Find",
    "FindRow",
    "Sort",
    "GetArray",
    "GetItemFromID",
    "PropertyAccessor",
    "Recipients",
    "Send",
    "Delete",
    "Move",
    "Copy",
    "Save",
    "SaveAs",
    "Display",
    "Close",
    "UnRead",
    "Categories",
    "Logon",
    "Logoff",
    "Quit",
    "CreateItem",
    "CreateObject",
    "GetDefaultFolder",
    "GetRootFolder",
    "Folders",
    "AddStore",
    "RemoveStore",
    "AdvancedSearch",
    "ActiveExplorer",
    "ActiveInspector",
    "Explorers",
    "Inspectors",
    "SendKeys",
    "AppActivate",
    "Invoke",
    "InvokeMember",
    "Create",
    "ScriptBlock",
    "Activator",
    "Assembly",
    "Reflection",
    "Registry",
    "Start",
    "Shell",
    "WScript",
    "ComObject",
    "File",
    "Net",
    "Http",
    "Web",
    // Not in the contract's list; each would reach beyond it the same way.
    "New-Object",
    "IO",
    "Environment",
    "Management",
    "Automation",
];

/// What is reached from the objects of Outlook, in order.
const REACHED: &[&str] = &[
    "$app.Session",
    "$session.CurrentProfileName",
    "$session.Stores",
    "$store.StoreID",
    "$session.GetFolderFromID",
    "$folder.EntryID",
    "$folder.StoreID",
    "$folder.GetTable",
    "$table.Columns",
    "$columns.RemoveAll",
    "$columns.Add",
    "$columns.Add",
    "$columns.Add",
    "$columns.Add",
    "$columns.Add",
    "$columns.Add",
    "$table.GetRowCount",
    "$table.EndOfTable",
    "$table.GetNextRow().GetValues",
    "$table.GetRowCount",
];

const OUTLOOK_OBJECTS: &[&str] = &[
    "$app", "$session", "$store", "$folder", "$table", "$columns",
];

const COLUMNS: &[&str] = &[
    "EntryID",
    "http://schemas.microsoft.com/mapi/proptag/0x0E060040",
    "http://schemas.microsoft.com/mapi/proptag/0x0037001F",
    "http://schemas.microsoft.com/mapi/proptag/0x0C1A001F",
    "http://schemas.microsoft.com/mapi/proptag/0x0C1E001F",
    "http://schemas.microsoft.com/mapi/proptag/0x0C1F001F",
];

/// The names of the application and of how it is found, which the body may not use.
const APPLICATION: &[&str] = &[
    "Outlook",
    "OUTLOOK",
    "olk",
    "GetActiveObject",
    "GetProcessesByName",
    "Marshal",
    "Process",
    "Diagnostics",
    "InteropServices",
];

/// Every name a token carries: a word, a member, the parts of a type, a whole literal.
fn names(tokens: &[Token]) -> Vec<String> {
    let mut found = Vec::new();
    for token in tokens {
        match token {
            Token::Word(name) | Token::Member(name) | Token::Static(name) | Token::Text(name) => {
                found.push(name.clone())
            }
            Token::Type(name) => found.extend(name.split('.').map(str::to_owned)),
            _ => {}
        }
    }
    found
}

/// The receiver chains of rule 12.
fn reached(tokens: &[Token]) -> Vec<String> {
    let mut found = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let Token::Variable(root) = token else {
            continue;
        };
        if !OUTLOOK_OBJECTS.contains(&root.as_str()) {
            continue;
        }
        let mut chain = root.clone();
        let mut next = at + 1;
        while let Some(Token::Member(name)) = tokens.get(next) {
            chain = format!("{chain}.{name}");
            next += 1;
            // A call whose result is used again.
            if tokens.get(next) == Some(&Token::Mark("(")) {
                let after = next + 1 + arguments(tokens, next).len() + 1;
                if matches!(tokens.get(after), Some(Token::Member(_))) {
                    chain.push_str("()");
                    next = after;
                }
            }
        }
        if chain != *root {
            found.push(chain);
        }
    }
    found
}

/// The tokens between the parenthesis at `open` and the one that closes it.
fn arguments(tokens: &[Token], open: usize) -> Vec<Token> {
    let mut depth = 0;
    for (at, token) in tokens.iter().enumerate().skip(open) {
        match token {
            Token::Mark("(") => depth += 1,
            Token::Mark(")") => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return tokens[open + 1..at].to_vec();
        }
    }
    tokens[open..].to_vec()
}

/// The arguments of every call of this member.
fn calls(tokens: &[Token], member: &str) -> Vec<Vec<Token>> {
    tokens
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| pair[0] == Token::Member(member.to_owned()))
        .map(|(at, _)| arguments(tokens, at + 1))
        .collect()
}

/// Every rule that the text breaks, as `PSnn: what`. PS14, the comparison with the reviewed
/// text, has a test of its own.
fn violations(entry: &str, body: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut add = |rule: &str, what: &str| found.push(format!("{rule}: {what}"));
    let (entry_tokens, entry_outside) = lex(entry);
    let (body_tokens, body_outside) = lex(body);
    let all: Vec<Token> = entry_tokens.iter().chain(&body_tokens).cloned().collect();

    // 1
    if entry != reviewed_entry() {
        add("PS01", "the entry is not the three lines");
    }
    for name in names(&body_tokens) {
        if APPLICATION.contains(&name.as_str()) || name.starts_with("Outlook.") {
            add("PS01", &name);
        }
    }
    // 2 to 4, 7 to 9
    for (tokens, entry) in [(&entry_tokens, true), (&body_tokens, false)] {
        for (at, token) in tokens.iter().enumerate() {
            match token {
                Token::Type(name) => {
                    let listed = TYPES.contains(&name.as_str())
                        || (entry && ENTRY_TYPES.contains(&name.as_str()));
                    if !listed {
                        add("PS02", name);
                    }
                }
                Token::Index(index) => {
                    let after_values =
                        at > 0 && tokens[at - 1] == Token::Variable("$values".to_owned());
                    if !(after_values
                        && matches!(index.as_str(), "0" | "1" | "2" | "3" | "4" | "5"))
                    {
                        add("PS02", index);
                    }
                }
                Token::Static(name) => {
                    let listed = STATICS.contains(&name.as_str())
                        || (entry && ENTRY_STATICS.contains(&name.as_str()));
                    if !listed {
                        add("PS03", name);
                    }
                }
                Token::Member(name) => {
                    if !OUTLOOK_TERMS.contains(&name.as_str())
                        && !LANGUAGE_MEMBERS.contains(&name.as_str())
                    {
                        add("PS04", name);
                    }
                }
                Token::Word(name) => {
                    if !KEYWORDS.contains(&name.as_str()) && !FUNCTIONS.contains(&name.as_str()) {
                        add("PS07", name);
                    }
                }
                Token::Operator(name) => {
                    if !OPERATORS.contains(&name.as_str()) {
                        add("PS08", name);
                    }
                }
                Token::Variable(name) if !VARIABLES.contains(&name.as_str()) => {
                    add("PS09", name);
                }
                _ => {}
            }
        }
    }
    // 5
    for (at, token) in all.iter().enumerate() {
        match token {
            Token::Mark("=") if !(at > 0 && matches!(all[at - 1], Token::Variable(_))) => {
                add("PS05", "an assignment to what is not a variable");
            }
            Token::Mark(mark @ ("+=" | "-=" | "++" | "--")) => add("PS05", mark),
            _ => {}
        }
    }
    // 6
    let whole = format!("{entry}\n{body}");
    let outside = format!("{entry_outside}\n{body_outside}");
    for c in ['"', '`', '\\', ';'] {
        if whole.contains(c) {
            add("PS06", &c.to_string());
        }
    }
    for c in ['|', '&', '<', '>', '%', '?', '@', '#', '~', '!', '^', '*'] {
        if outside.contains(c) {
            add("PS06", &c.to_string());
        }
    }
    // 10
    for (tokens, listed) in [(&entry_tokens, ENTRY_LITERALS), (&body_tokens, LITERALS)] {
        for token in tokens {
            match token {
                Token::Text(text) if !listed.contains(&text.as_str()) => add("PS10", text),
                _ => {}
            }
        }
    }
    // 11
    for name in names(&all) {
        if DENIED
            .iter()
            .any(|denied| denied.eq_ignore_ascii_case(&name))
        {
            add("PS11", &name);
        }
    }
    // 12
    let chains = reached(&all);
    if chains != REACHED {
        add("PS12", "the objects of Outlook are reached differently");
    }
    // 13
    let text = |text: &str| Token::Text(text.to_owned());
    let variable = |name: &str| Token::Variable(name.to_owned());
    let table = vec![vec![
        text(""),
        Token::Mark(","),
        Token::Number("0".to_owned()),
    ]];
    if calls(&all, "GetTable") != table {
        add("PS13", "the arguments of GetTable");
    }
    let columns: Vec<Vec<Token>> = COLUMNS.iter().map(|c| vec![text(c)]).collect();
    if calls(&all, "Add") != columns {
        add("PS13", "the columns");
    }
    let folder = vec![vec![
        variable("$wantFolder"),
        Token::Mark(","),
        variable("$storeId"),
    ]];
    if calls(&all, "GetFolderFromID") != folder {
        add("PS13", "the arguments of GetFolderFromID");
    }
    // 14, the form
    if !whole.is_ascii() || whole.len() > 8 * 1024 {
        add("PS14", "not ASCII or over 8 KiB");
    }
    // 17
    for token in &all {
        if let Token::Unknown(c) = token {
            add("PS17", &c.to_string());
        }
    }
    found
}

fn reviewed_entry() -> &'static str {
    "function Classic { return [System.Diagnostics.Process]::GetProcessesByName('OUTLOOK').Length }\n\
     function Modern { return [System.Diagnostics.Process]::GetProcessesByName('olk').Length }\n\
     function Locate { return [System.Runtime.InteropServices.Marshal]::GetActiveObject('Outlook.Application') }"
}

fn broken() -> Vec<String> {
    let script = FixedScript::search();
    violations(script.entry(), script.body())
}

fn holds(rule: &str) {
    let found: Vec<String> = broken()
        .into_iter()
        .filter(|violation| violation.starts_with(rule))
        .collect();
    assert_eq!(found, Vec::<String>::new());
}

/// The rule finds the addition: it is appended to the body.
fn found_by(extra: &str, rule: &str) {
    let script = FixedScript::search();
    let found = violations(script.entry(), &format!("{}\n{extra}", script.body()));
    assert!(
        found.iter().any(|violation| violation.starts_with(rule)),
        "{extra}: {rule} is not in {found:?}"
    );
}

#[test]
fn ps01_the_entry_alone_names_the_application() {
    holds("PS01");
    let script = FixedScript::search();
    assert_eq!(script.entry(), reviewed_entry());
    assert_eq!(
        script.text(),
        format!("{}\n{}", script.entry(), script.body())
    );
    found_by("$app = 'Outlook.Application'", "PS01");
    found_by(
        "$app = [System.Runtime.InteropServices.Marshal]::GetActiveObject('x')",
        "PS01",
    );
    found_by(
        "$count = [System.Diagnostics.Process]::GetProcessesByName('olk')",
        "PS01",
    );
    let longer = format!("{}\nfunction Extra {{ }}", script.entry());
    assert!(
        violations(&longer, script.body())
            .iter()
            .any(|v| v.starts_with("PS01"))
    );
}

#[test]
fn ps02_every_type_and_index_is_listed() {
    holds("PS02");
    found_by("$x = [System.Activator]", "PS02");
    found_by("$x = [System.IO.File]", "PS02");
    found_by("$x = $values[6]", "PS02");
    found_by("$x = $table[0]", "PS02");
}

#[test]
fn ps03_every_static_member_is_listed() {
    holds("PS03");
    found_by("$x = [System.String]::Join", "PS03");
    found_by("$x = [System.Console]::ReadLine()", "PS03");
}

#[test]
fn ps04_every_instance_member_is_listed() {
    holds("PS04");
    found_by("$x = $folder.Items", "PS04");
    found_by("$x = $row.Body", "PS04");
    found_by("$x = $session.Folders", "PS04");
}

#[test]
fn ps05_nothing_but_a_variable_is_assigned_to() {
    holds("PS05");
    found_by("$folder.UnRead = 0", "PS05");
    found_by("$values[0] = 0", "PS05");
    found_by("$count += 1", "PS05");
    found_by("$count++", "PS05");
    found_by("--$count", "PS05");
}

#[test]
fn ps06_no_forbidden_character() {
    holds("PS06");
    found_by("$x | Out-Null", "PS06");
    found_by("& 'calc'", "PS06");
    found_by("$x = \"$y\"", "PS06");
    found_by("$x = `$y", "PS06");
    found_by("$x = 1 ; $y = 2", "PS06");
    found_by("# a comment", "PS06");
    found_by("$x = 'a\\b'", "PS06");
    found_by("$x = 1 > $null", "PS06");
}

#[test]
fn ps07_no_cmdlet_alias_or_program() {
    holds("PS07");
    for extra in ["Get-Process", "New-Object", "iex $x", "calc"] {
        found_by(extra, "PS07");
    }
}

#[test]
fn ps08_every_operator_is_listed() {
    holds("PS08");
    found_by("$x = $y -replace 'a'", "PS08");
    found_by("$x = $y -join $z", "PS08");
}

#[test]
fn ps09_every_variable_is_listed() {
    holds("PS09");
    for extra in [
        "$x = $env:PATH",
        "$x = $ExecutionContext",
        "$x = $args",
        "$x = $host",
    ] {
        found_by(extra, "PS09");
    }
}

#[test]
fn ps10_the_only_literals_are_the_reviewed_ones() {
    holds("PS10");
    let script = FixedScript::search();
    let (tokens, _) = lex(script.body());
    let used: BTreeSet<&str> = tokens
        .iter()
        .filter_map(|token| match token {
            Token::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    let listed: BTreeSet<&str> = LITERALS.iter().copied().collect();
    assert_eq!(used, listed);
    found_by("$x = 'calc'", "PS10");
    found_by("$x = 'OUTLOOK'", "PS10");
}

#[test]
fn ps11_no_denied_term() {
    holds("PS11");
    for extra in [
        "$x = $folder.Items",
        "$x = $table.Restrict('x')",
        "$x = $row.Body",
        "$x = $session.Folders",
        "$x = $session.GetDefaultFolder(6)",
        "$x = $app.Quit()",
        "$x = $app.quit()",
        "New-Object",
        "$x = [System.Activator]",
        "$x = [System.IO.File]",
    ] {
        found_by(extra, "PS11");
    }
}

#[test]
fn ps12_the_objects_of_outlook_are_reached_one_way() {
    holds("PS12");
    found_by("$x = $session.Stores", "PS12");
    found_by("$x = $folder.GetTable('', 0)", "PS12");
    found_by("$null = $columns.Add('EntryID')", "PS12");
}

#[test]
fn ps13_the_arguments_are_constant() {
    holds("PS13");
    found_by("$x = $folder.GetTable($wantFolder, 0)", "PS13");
    found_by(
        "$null = $columns.Add('http://schemas.microsoft.com/mapi/proptag/0x0037001F')",
        "PS13",
    );
    found_by(
        "$x = $session.GetFolderFromID($wantStore, $storeId)",
        "PS13",
    );
}

/// The script is, character for character, the one in the contract and in the record, so that
/// what was reviewed is what runs.
#[test]
fn ps14_the_script_is_the_reviewed_text() {
    holds("PS14");
    let read = |path: &str| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
            .replace("\r\n", "\n")
    };
    let block = |text: &str| format!("```powershell\n{text}\n```\n");
    let script = FixedScript::search();
    let contract = read("specs/008-windows-mail-search/contracts/outlook-provider.md");
    assert!(contract.contains(&block(script.entry())), "contract §3.1");
    assert!(contract.contains(&block(script.body())), "contract §3.2");
    let record = read("docs/verification/windows.md");
    assert!(record.contains(&block(&script.text())), "the record");
    found_by(&format!("$x = ${}", "a".repeat(9_000)), "PS14");
}

#[test]
fn ps16_the_bound_is_the_crates() {
    let (tokens, _) = lex(FixedScript::search().body());
    let bounds: Vec<&Token> = tokens
        .windows(3)
        .filter(|three| {
            three[0] == Token::Variable("$count".to_owned())
                && three[1] == Token::Operator("-gt".to_owned())
        })
        .map(|three| &three[2])
        .collect();
    assert_eq!(bounds, [&Token::Number(MAX_MESSAGES.to_string())]);
}

#[test]
fn ps17_the_lexer_accounts_for_every_character() {
    holds("PS17");
    for extra in ["# c", "\"a\"", "`", "$x = @()", "[", "'open"] {
        found_by(extra, "PS17");
    }
    // A member by a computed name, and dot sourcing, of listed names and literals alone.
    for extra in [
        "$found = $session.$wantFolder",
        "$found = $session.($wantFolder)",
        "$found = $session.('EntryID')",
        ". $wantProfile",
        ". 'end'",
    ] {
        found_by(extra, "PS17");
    }
}

#[path = "../../../tests/support/plain_sha256.rs"]
mod plain_sha256;

/// Spec 015, row SK03: the script is the one from before the owner scope. The constants are the
/// SHA-256 of the text as it is handed to the transport, taken at commit `b48ce70` and recorded
/// in `docs/verification/owner-scope.md` §6.
#[test]
fn sk03_the_script_is_the_one_from_before_the_owner_scope() {
    let script = FixedScript::search();
    assert_eq!(
        plain_sha256::hex(script.entry()),
        "05388cf8199e0838f50f614a09f3be67e6e3b1be2ef0e24d63d28850b176f7f3"
    );
    assert_eq!(
        plain_sha256::hex(script.body()),
        "92604711a17bbb198f631f975bacd12bff24ad87c0590c2e6dfb9c57b7cbdb99"
    );
    assert_eq!(
        plain_sha256::hex(&script.text()),
        "9bbaad4d6cb85c187e7d011253fd366f20e7b4ff806e7abcf0c328df1441f3f9"
    );
}
