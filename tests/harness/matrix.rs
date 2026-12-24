//! The in-process rows of the scenario matrix (contracts/scenario-matrix.md §2). A row only
//! runs: what it must give is asserted by the test that names it, and the invariants over all
//! rows are asserted by walking [`CALLS`] and [`protocol_rows`].

use sammy::mcp::{MAX_LINE_BYTES, Server};
use sammy::service::{Host, Service};
use sammy_core::{Caller, MailError, MailProvider, OsPermission, ProviderSupport};

use super::{
    ARGUMENTS, HostWith, MARKER, Memory, Spy, arguments, call, call_with, default_meta,
    default_request, list, messages, meta, scripted, search, service, verified, with_host,
};

/// What one row did.
pub struct Ran {
    /// One entry per line sent, in order.
    pub replies: Vec<Option<String>>,
    /// The provider's count after the row.
    pub calls: u64,
    /// The store after the row equals the copy taken before; `true` for a scripted provider.
    pub store_unchanged: bool,
}

impl Ran {
    pub fn reply(&self, index: usize) -> &str {
        self.replies[index].as_deref().expect("a reply was due")
    }
}

pub fn run<P: MailProvider, H: Host>(
    service: &Service<Spy<P>, H>,
    caller: &Caller,
    lines: &[String],
) -> Ran {
    let server = Server::new(service);
    let replies = lines
        .iter()
        .map(|line| server.handle_line(caller, line.as_bytes()).line)
        .collect();
    Ran {
        replies,
        calls: service.provider().calls(),
        store_unchanged: true,
    }
}

fn run_memory(service: &Memory, caller: &Caller, lines: &[String]) -> Ran {
    let before = service.provider().inner.store().clone();
    let mut ran = run(service, caller, lines);
    ran.store_unchanged = *service.provider().inner.store() == before;
    ran
}

fn under(policy: &str, lines: &[String]) -> Ran {
    run_memory(&service(policy), &verified(), lines)
}

fn example(lines: &[String]) -> Ran {
    under("example", lines)
}

pub fn w03() -> Ran {
    example(&[default_request("3")])
}

pub fn w04() -> Ran {
    example(&[search("4", &arguments("personal-inbox", "6"))])
}

pub fn w05() -> Ran {
    example(&[search("5", &arguments("work-inbox", "5"))])
}

pub fn w06() -> Ran {
    example(&[search("5", &arguments("finance-inbox", "5"))])
}

pub fn w07() -> Ran {
    example(&[call("7", "mail.delete", ARGUMENTS)])
}

pub fn w08() -> Ran {
    example(&[call("7", "mail.send", ARGUMENTS)])
}

pub fn w09() -> Ran {
    example(&[call("7", "mail.read", ARGUMENTS)])
}

pub fn w10() -> Ran {
    let lines: Vec<String> = ["Mail.Search", " mail.search", "mail.search ", ""]
        .iter()
        .map(|name| call("7", name, ARGUMENTS))
        .collect();
    example(&lines)
}

pub fn w11() -> Ran {
    example(&[
        default_request("3"),
        search("11", &arguments("work-inbox", "50")),
        search("11", &arguments("work-inbox", "5")),
    ])
}

fn hidden(policy: &str) -> Ran {
    under(policy, &[list("12"), default_request("3")])
}

pub fn w12() -> Ran {
    hidden("empty")
}

pub fn w13() -> Ran {
    hidden("deny-search")
}

pub fn w14() -> Ran {
    hidden("(none)")
}

pub fn w15() -> Ran {
    run_memory(
        &service("example"),
        &Caller::Unknown,
        &[list("12"), default_request("3")],
    )
}

pub fn w16() -> Ran {
    under("all-bound", &[search("16", &arguments("work-inbox", "5"))])
}

pub fn w17() -> Ran {
    under("ghost", &[search("17", &arguments("ghost-inbox", "5"))])
}

pub fn w18() -> Ran {
    under("ask-work", &[search("5", &arguments("work-inbox", "5"))])
}

fn on_host(os: OsPermission, search_support: ProviderSupport, lines: &[String]) -> Ran {
    run_memory(
        &with_host("example", HostWith::new(os, search_support)),
        &verified(),
        lines,
    )
}

pub fn w19() -> Ran {
    on_host(
        OsPermission::Missing,
        ProviderSupport::Supported,
        &[default_request("19")],
    )
}

pub fn w20() -> Ran {
    on_host(
        OsPermission::Granted,
        ProviderSupport::Unsupported,
        &[default_request("20")],
    )
}

fn failing(error: MailError) -> Ran {
    run(&scripted(Err(error)), &verified(), &[default_request("21")])
}

pub fn w21() -> Ran {
    failing(MailError::Unsupported)
}

pub fn w22() -> Ran {
    failing(MailError::PermissionRequired)
}

pub fn w23() -> Ran {
    failing(MailError::Unavailable)
}

pub fn w24() -> Ran {
    failing(MailError::ProviderFailure)
}

pub fn w25() -> Ran {
    failing(MailError::UnknownMessage)
}

pub fn w26() -> Ran {
    run(
        &scripted(Ok(messages(6))),
        &verified(),
        &[default_request("26")],
    )
}

pub fn w27() -> Ran {
    example(&[search(
        "27",
        r#"{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5,"account":"work"}"#,
    )])
}

/// A search of the personal inbox with this text after the substring.
fn tail(id: &str, tail: &str) -> String {
    search(
        id,
        &format!(r#"{{"mailbox":"personal-inbox","subject_contains":"receipt"{tail}}}"#),
    )
}

pub fn w28() -> Ran {
    example(&[
        tail("28", r#","limit":9,"limit":1"#),
        tail("28", r#","limit":1,"limit":9"#),
        tail("28", r#","limit":5,"limit":5"#),
    ])
}

pub fn w29() -> Ran {
    example(&[
        search(
            "29",
            r#"{"limit":5,"mailbox":"personal-inbox","limit":5,"subject_contains":"receipt","mailbox":"personal-inbox"}"#,
        ),
        tail("29", r#","limit":5,"account":"a","account":"b""#),
    ])
}

pub fn w30() -> Ran {
    example(&[
        tail("30", r#","limit":0"#),
        tail("30", r#","limit":"5""#),
        tail("30", r#","limit":2.5"#),
        tail("30", ""),
        tail("3", r#","limit":5.0"#),
    ])
}

pub fn w31() -> Ran {
    example(&[default_request("3")])
}

/// W32: W03, W05 and W12 with these claims.
pub fn w32_with(claims: Option<(&str, &str)>) -> [Ran; 3] {
    let meta = meta(claims);
    [
        example(&[call_with("3", "mail.search", ARGUMENTS, &meta)]),
        example(&[call_with(
            "5",
            "mail.search",
            &arguments("work-inbox", "5"),
            &meta,
        )]),
        under(
            "empty",
            &[
                super::request("12", "tools/list", &meta),
                call_with("3", "mail.search", ARGUMENTS, &meta),
            ],
        ),
    ]
}

pub fn w32() -> Ran {
    let [served, _, _] = w32_with(Some(("owner", "9.9")));
    served
}

pub fn w33() -> Ran {
    let service = with_host(
        "example",
        HostWith::new(OsPermission::Missing, ProviderSupport::Supported),
    );
    let mut ran = run_memory(
        &service,
        &verified(),
        &[search("33", &arguments("work-inbox", "5"))],
    );
    let first = example(&[
        call("33", "mail.delete", r#"{"limit":"all"}"#),
        search("33", &arguments("work-inbox", "6")),
    ]);
    let mut replies = first.replies;
    replies.append(&mut ran.replies);
    Ran {
        replies,
        calls: first.calls + ran.calls,
        store_unchanged: first.store_unchanged && ran.store_unchanged,
    }
}

/// A row's identifier and the function that runs it.
pub type Row = (&'static str, fn() -> Ran);

/// Every row of "calls and listings" but the two that read the schema.
pub const CALLS: [Row; 31] = [
    ("W03", w03),
    ("W04", w04),
    ("W05", w05),
    ("W06", w06),
    ("W07", w07),
    ("W08", w08),
    ("W09", w09),
    ("W10", w10),
    ("W11", w11),
    ("W12", w12),
    ("W13", w13),
    ("W14", w14),
    ("W15", w15),
    ("W16", w16),
    ("W17", w17),
    ("W18", w18),
    ("W19", w19),
    ("W20", w20),
    ("W21", w21),
    ("W22", w22),
    ("W23", w23),
    ("W24", w24),
    ("W25", w25),
    ("W26", w26),
    ("W27", w27),
    ("W28", w28),
    ("W29", w29),
    ("W30", w30),
    ("W31", w31),
    ("W32", w32),
    ("W33", w33),
];

/// The rows that enter the provider although they serve nothing: those that name its answer.
pub const PROVIDER_ANSWERS: [&str; 7] = ["W17", "W21", "W22", "W23", "W24", "W25", "W26"];

// ---------------------------------------------------------------------------------------------
// Messages that are not well-formed requests
// ---------------------------------------------------------------------------------------------

fn with_meta(id: &str, method: &str) -> String {
    super::request(id, method, &default_meta())
}

/// A `tools/call` with these members of `params` besides `_meta`.
fn call_params(rest: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"_meta":{}{rest}}}}}"#,
        default_meta()
    )
}

/// The rows P01 to P19: their label and each line of the row.
pub fn protocol_rows() -> Vec<(&'static str, Vec<Vec<u8>>)> {
    let text = |lines: &[String]| -> Vec<Vec<u8>> {
        lines.iter().map(|line| line.as_bytes().to_vec()).collect()
    };
    let fixed = |lines: &[&str]| -> Vec<Vec<u8>> {
        lines.iter().map(|line| line.as_bytes().to_vec()).collect()
    };
    let d = default_request("1");
    let meta_members = r#""io.modelcontextprotocol/protocolVersion":"2026-07-28""#;
    let mut long = format!(r#"{{"id":1,"method":"{MARKER}","#).into_bytes();
    long.resize(MAX_LINE_BYTES + 1, b' ');
    let marker_argument = format!(r#","name":"mail.search","arguments":"{MARKER}""#);
    let listed = |id: &str| format!(r#"{{"jsonrpc":"2.0",{id}"method":"tools/list"}}"#);

    vec![
        (
            "P01",
            fixed(&[
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":"x"}"#,
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":[]}}"#,
            ]),
        ),
        (
            "P02",
            text(&[
                super::request("2", "tools/list", &format!("{{{meta_members}}}")),
                super::request(
                    "2",
                    "tools/list",
                    r#"{"io.modelcontextprotocol/protocolVersion":7,"io.modelcontextprotocol/clientCapabilities":{}}"#,
                ),
            ]),
        ),
        ("P03", text(&[call_params(&marker_argument)])),
        (
            "P04",
            text(&[
                call_params(r#","arguments":{}"#),
                call_params(r#","name":7,"arguments":{}"#),
                call_params(r#","name":"mail.search""#),
            ]),
        ),
        ("P05", text(&[with_meta("5", &format!("mail/{MARKER}"))])),
        (
            "P06",
            text(&[
                with_meta("6", "ping"),
                with_meta("6", "notifications/cancelled"),
            ]),
        ),
        (
            "P07",
            text(&[super::request(
                "7",
                "tools/list",
                &default_meta().replace("2026-07-28", "1900-01-01"),
            )]),
        ),
        (
            "P08",
            fixed(&[
                r#"{"jsonrpc":"2.0","id":8,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#,
            ]),
        ),
        ("P09", text(&[format!("{MARKER} is not json")])),
        ("P10", vec![vec![b'{', 0xff, 0xfe, b'}']]),
        ("P11", vec![Vec::new()]),
        (
            "P12",
            fixed(&[r#"{"jsonrpc":"2.0","method":"notifications/cancelled"}"#]),
        ),
        ("P13", fixed(&[r#"{"jsonrpc":"2.0","id":1,"result":{}}"#])),
        ("P14", text(&[format!("[{d}]")])),
        (
            "P15",
            text(&[
                listed(r#""id":null,"#),
                listed(r#""id":1.5,"#),
                listed(r#""id":true,"#),
                listed(r#""id":{},"#),
            ]),
        ),
        (
            "P16",
            fixed(&[
                r#"{"id":16,"method":"tools/list"}"#,
                r#"{"jsonrpc":"1.0","id":16,"method":"tools/list"}"#,
            ]),
        ),
        (
            "P17",
            fixed(&[
                r#"{"jsonrpc":"2.0","id":17,"method":7}"#,
                r#"{"jsonrpc":"2.0","id":17}"#,
            ]),
        ),
        (
            "P18",
            text(&[
                r#"{"jsonrpc":"2.0","id":18,"method":"tools/list","method":"tools/list"}"#
                    .to_owned(),
                call_params(r#","name":"mail.search","name":"mail.search","arguments":{}"#)
                    .replace(r#""id":4"#, r#""id":18"#),
                super::request(
                    "18",
                    "tools/list",
                    &format!(
                        r#"{{{meta_members},{meta_members},"io.modelcontextprotocol/clientCapabilities":{{}}}}"#
                    ),
                ),
                r#"{"jsonrpc":"2.0","id":18,"id":18,"method":"tools/list"}"#.to_owned(),
            ]),
        ),
        ("P19", vec![long]),
    ]
}

/// A protocol row's lines on one server, each line's reply, then the default request's on the
/// same server, then the provider's count before and after that last request.
pub struct ProtocolRan {
    pub replies: Vec<Option<String>>,
    pub calls_before: u64,
    pub after: Option<String>,
    pub calls_after: u64,
    pub store_unchanged: bool,
}

pub fn run_protocol(lines: &[Vec<u8>]) -> ProtocolRan {
    let service = service("example");
    let before = service.provider().inner.store().clone();
    let server = Server::new(&service);
    let caller = verified();
    let replies = lines
        .iter()
        .map(|line| server.handle_line(&caller, line).line)
        .collect();
    let calls_before = service.provider().calls();
    let after = server
        .handle_line(&caller, default_request("3").as_bytes())
        .line;
    ProtocolRan {
        replies,
        calls_before,
        after,
        calls_after: service.provider().calls(),
        store_unchanged: *service.provider().inner.store() == before,
    }
}
