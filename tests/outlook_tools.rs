//! The two helper scripts of the Windows checklist (spec 008, scenario-matrix.md §9, row E05).
//! They are read here and **never run**: by no test, and never by Sammy.

use std::path::Path;

const SCRIPTS: [&str; 2] = [
    "docs/verification/outlook-identifiers.ps1",
    "docs/verification/outlook-snapshot.ps1",
];

/// What no helper may name, as a whole word: each changes something, shows something, or reads
/// what a snapshot has no need of.
const FORBIDDEN: [&str; 11] = [
    "send",
    "delete",
    "move",
    "save",
    "display",
    "body",
    "attachments",
    "markasread",
    "sendkeys",
    "set-executionpolicy",
    "registry",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        .replace("\r\n", "\n")
}

/// The words of a text, lower case. A hyphen is part of a command's name.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .map(|word| word.trim_matches('-').to_ascii_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

/// The lines that are not comments.
fn code(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

/// The targets of the assignments of a text: what stands before each `=` outside a literal.
/// PowerShell compares with `-eq`, so every `=` assigns.
fn assigned(text: &str) -> Vec<String> {
    let mut targets = Vec::new();
    for line in code(text) {
        let (mut quoted, mut start) = (false, 0);
        for (at, c) in line.char_indices() {
            match c {
                '\'' | '"' => quoted = !quoted,
                ';' | '{' | '(' if !quoted => start = at + 1,
                '=' if !quoted => {
                    let target = line[start..at]
                        .trim_end_matches(['+', '-', '*', '/'])
                        .trim();
                    targets.push(target.to_owned());
                    start = at + 1;
                }
                _ => {}
            }
        }
    }
    targets
}

/// Whether a target is a variable and nothing reached from one.
fn a_variable(target: &str) -> bool {
    target.strip_prefix('$').is_some_and(|name| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

fn defects(text: &str) -> Vec<String> {
    let mut found: Vec<String> = words(text)
        .into_iter()
        .filter(|word| FORBIDDEN.contains(&word.as_str()))
        .collect();
    found.extend(assigned(text).into_iter().filter(|t| !a_variable(t)));
    found
}

#[test]
fn e05_the_helpers_are_read_only_as_far_as_reading_shows() {
    for name in SCRIPTS {
        let script = read(name);
        assert!(script.is_ascii(), "{name}");
        assert_eq!(defects(&script), Vec::<String>::new(), "{name}");
        let head: String = script
            .lines()
            .take_while(|line| line.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n");
        for said in [
            "READ-ONLY",
            "NOT PART OF THE PRODUCT",
            "NEVER RUN BY SAMMY",
            "never been run",
        ] {
            assert!(head.contains(said), "{name} does not say {said}");
        }
        // It attaches to a running Outlook and starts none.
        assert!(script.contains("GetProcessesByName('OUTLOOK')"), "{name}");
        assert!(
            script.contains("GetActiveObject('Outlook.Application')"),
            "{name}"
        );
        for starting in ["New-Object", "Start-Process", "CreateInstance"] {
            assert!(!script.contains(starting), "{name}: {starting}");
        }
    }
}

/// The check finds what it looks for.
#[test]
fn e05_the_check_is_not_vacuous() {
    for (text, expected) in [
        ("$item.Send()", "send"),
        ("$folder.Items.Delete()", "delete"),
        ("$x.Body", "body"),
        ("Set-ExecutionPolicy Bypass", "set-executionpolicy"),
        ("$item.UnRead = $false", "$item.UnRead"),
        ("if ($a) { $b.c += 1 }", "$b.c"),
    ] {
        assert!(
            defects(text).iter().any(|d| d == expected),
            "{text}: {:?}",
            defects(text)
        );
    }
    let allowed = "$a = $columns.RemoveAll()\n$store.DisplayName\n'x = y' -f $b";
    assert_eq!(defects(allowed), Vec::<String>::new());
}

/// The fingerprint a person binds is the one the product computes: the same function, apart
/// from the culture the product passes to a number's text.
#[test]
fn e05_the_identifiers_helper_computes_the_products_fingerprint() {
    let product = sammy_mail_outlook::FixedScript::search();
    let digest = |text: &str| -> Vec<String> {
        let from = text.find("function Digest($text) {").expect("Digest");
        text[from..]
            .lines()
            .map(|line| line.trim().replace("'x2', $inv", "'x2'"))
            .take_while(|line| line != "return $out.ToString()")
            .collect()
    };
    assert_eq!(digest(&read(SCRIPTS[0])), digest(product.body()));
}
