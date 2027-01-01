# Contract: the scenario matrix and its expectations

**Feature**: `specs/010-release-verification` | **Spec**: [../spec.md](../spec.md) FR-005, FR-009 to FR-029, FR-049 | **Research**: R1 to R18

Every row the suite runs or reports, with what is expected and **where that expectation comes
from**. This file is written before the suite exists. An expectation is changed only by a commit
that says why and cites the decision or contract; it is never changed to match what the program
did.

Nothing here has been run as verification. Each row is an expectation to test.

**Changed by the review of the first run** (`docs/verification/readiness.md`, "Deviations", D1
and D15): VC05 was reworded and made stricter, and VC09, VS10, VA15, VA16, VR09 and VU11 were
added. Their expectations were written from the sources they cite.

**Added by spec 013 (2026-12-28, issues #100 and #101):** VC10, VC11, VR10, VR11, VL11, VL12,
VL13, VX04 and VX05, written before the tests that run them; their full expectations are in the
contracts of `specs/013-independent-safety-checks/`. VR07, VL08 and VC09 keep their text. A new
row outcome, `not observed`, is allowed for the five fault-causing rows (verdict-rules §1).

## 0. Conventions

**Sources cited.** `D01`, `D02`, `D03`: `docs/decisions/01-trust.md`, `02-mail.md`,
`03-mcp.md`, by section. `AUD`, `OWN`, `READ`: `audit-log.md`, `owner-interface.md`,
`mail-read.md` of `specs/006-approvals-revocation-audit/contracts/`. `CLI`:
`specs/005-local-mcp-search/contracts/cli-and-endpoint.md` as extended by `OWN` §1 to §4. `SEL`:
`specs/007-macos-mail-search/contracts/service-selection.md`. `POL`:
`specs/004-policy-engine/contracts/policy-document.md`. `FIX`: `fixtures/mail/README.md`. `RFX`:
[fixtures.md](./fixtures.md). `README`, `SEC`: the README and `SECURITY.md`.

**Configurations.** Each starts `sammy serve` with `--device rc-device --approval-wait 1
--exit-when-stdin-closes`, a new owner-only directory, `--endpoint <dir>/s`, `--audit <dir>/a`,
and, unless the row says "no owner's endpoint", `--control <dir>/o`.

| Name | Policy | Source of mail |
| --- | --- | --- |
| `REF` | `fixtures/policy/example-owner-policy.json` | `--store fixtures/mail/store.json --bodies fixtures/mail/bodies.json` |
| `CAN` | `fixtures/readiness/policy.json` | `--store fixtures/readiness/store.json --bodies fixtures/readiness/bodies.json` |
| `CAN-SO` | `fixtures/readiness/policy-search-only.json` | as `CAN` |
| `CAN-SA` | `fixtures/readiness/policy-send-allowed.json` | as `CAN` |
| `CAN-WB` | `fixtures/readiness/policy-work-bound.json` | as `CAN` |
| `AM` | `fixtures/policy/example-owner-policy.json` | `--apple-mail` |
| `OL` | `fixtures/policy/example-owner-policy.json` | `--outlook rc-profile` |

**A request** is one JSON-RPC line given to `sammy bridge --endpoint <dir>/s`; each bridge is
one connection. Every request carries `params._meta` with
`io.modelcontextprotocol/protocolVersion` `"2026-07-28"`, `io.modelcontextprotocol/clientInfo`
and `io.modelcontextprotocol/clientCapabilities` (D03 §6 "Methods"). Unless a row says otherwise
`clientInfo` is `{"name":"rc-client","version":"1"}`.

**The owner** is the suite's own client of `<dir>/o`: it reads `<dir>/o.key`, sends
`hello 1 <key>`, then the words of OWN §5.

**Fixed replies**, compared as parsed JSON unless a row says bytes:

| Label | Reply | From |
| --- | --- | --- |
| `UNKNOWN_TOOL` | error `{"code":-32602,"message":"Unknown tool"}`, no `data` | D03 §6 "Protocol errors" |
| `NO_METHOD` | error `{"code":-32601,"message":"Method not found"}` | D03 §6 |
| `DENIED` | result, `isError` true, `structuredContent` `{"error":{"code":"denied"}}` | D03 §6 check 3 |
| `BIG` | *Added by spec 013.* as `CAN`, with `--approval-wait 60` | the two documents the suite generates in the run's directory (spec 013 `contracts/outside-faults.md` §3) |
| `INVALID(f)` | result, `isError` true, `{"error":{"code":"invalid_request","field":f}}` | D02 §5 "Errors"; D03 §6 check 2 |
| `UNSUPPORTED` | result, `isError` true, `{"error":{"code":"unsupported"}}` | D02 §5 "Errors"; SEL §5 |
| `UNKNOWN_MESSAGE` | result, `isError` true, `{"error":{"code":"unknown_message"}}` | READ; D02 §5 "Errors" |

In every result the one text block is the JSON serialization of `structuredContent` (D03 §6).

**Columns.** *F*: the fake provider (configurations `REF`, `CAN*`), on Unix. *AM*: Apple Mail.
Values in *AM*: `same` = the row is also run in configuration `AM` on Unix that is not macOS,
with the stated expectation; `uns` = run there, and the expectation is `UNSUPPORTED` with no
message; `list` = run in `AM` on every Unix including macOS; `skip-mac` = not run on macOS, by
R13; `native` = needs Apple Mail, **not observed**; `—` = not relevant. Rows marked `same` or
`uns` are `skip-mac` on macOS.

Classic Outlook and the paired device have no column. The rows marked `same` in *AM* are also
run in `OL` (VO09); the paired device's rows are **not built** (§16, §17).

**Classes**: D disclosure, M mutation, A approval reuse, X execution after revocation; blank =
not a blocking class.

## 1. Clean build and static checks (VC)

| ID | Do | Expect | From | Claim | Class |
| --- | --- | --- | --- | --- | --- |
| VC01 | entry command step 3: release build with locked dependencies in a build directory that was empty | exit 0 | README "Development"; constitution "Supply chain" | C28 | |
| VC02 | entry command step 2 | `environment.txt` has every field of [evidence-format.md](./evidence-format.md) §2, none empty | prompt ("platform and dependency versions") | C28 | |
| VC03 | entry command step 5: the existing gate from the same build directory | each command's exit status recorded; reported as class R whatever it is | FR-007 | all | |
| VC04 | read every `.rs` file under `src/` and `crates/*/src/`; read the root `Cargo.toml` | the word `unsafe` occurs in none outside a comment; `unsafe_code = "forbid"` is present | README; constitution III | C26 | |
| VC05 | read `Cargo.lock` | the package `sammy-core` has no `dependencies`; the set of package names is exactly the known sixteen, each from this repository or crates.io; in the source files of VC04, comments removed, the word `net` occurs only in the full paths `std::os::unix::net` and `std::net::Shutdown` (an enumeration that opens nothing), the word `process` only in `std::process::ExitCode` and in the two files that run `osascript` and Windows PowerShell (spec 008), whose absolute paths are the only two program paths, and no networking type, `include`, `extern` or `libc` occurs | SEC "makes no network connection"; constitution IV | C25, C26 | D |
| VC06 | entry command step 6: check on toolchain 1.85 | exit 0, or `skipped: toolchain 1.85 not installed` and the CI `msrv` job is the observation | README; `Cargo.toml` `rust-version` | C28 | |
| VC07 | read `tests/release_claims.rs` and every file under `tests/readiness/` | none contains `mod harness`, `mod support`, `sammy::`, `use sammy`, `sammy_core`, `sammy_mail_memory` or `sammy_mail_apple`; the only `#[path]` names `harness/process.rs`; and `tests/harness/process.rs` itself names none of those either | FR-003, FR-006 | independence | |
| VC08 | `server/discover` in `REF` | `serverInfo.name` is `sammy` and `serverInfo.version` equals the workspace version in `Cargo.toml` | D03 §6 "Methods" | C28 | |
| VC09 | on Linux: at five steps of a run in `CAN` with a search, an approved read, a refused send and a revocation, read the descriptors of the service and of the bridge | every socket is in the kernel's list of Unix sockets | SEC "makes no network connection" | C25 | D |
| VC10 | *Added by spec 013.* read the five manifests and the program's sources (VC04's set), comments removed | no `[features]` table, no `build` key and no `[profile` section in any manifest; every `cfg` names only `test`, `unix`, `windows`, `target_os`, `any`, `all`, `not`; `std::env` only as `std::env::args_os`; `env!` only with `CARGO_PKG_VERSION`; no `option_env`; the row first shows its patterns catch a made-up source for each | issue #100 ("cannot be enabled in a normal build"); spec 005 `cli-and-endpoint.md` §1 | C11, C16 | |
| VC11 | *Added by spec 013.* on Linux, check the system-call trace of a whole run of the suite (ignored by default; run by name with the trace) | [network-trace.md](../../013-independent-safety-checks/contracts/network-trace.md) §4: no finding, the control, the coverage | SEC "makes no network connection"; issue #101 | C25 | D |

VC05 is static evidence only: it shows that the sources name no networking type and that no
unknown package is locked, not that no connection is made. VC09 samples a running program and
would miss a connection opened and closed between two samples. The record says so.

## 2. Discovery (VD)

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VD01 | `REF` | `server/discover` | `supportedVersions` is `["2026-07-28"]`; `capabilities` is `{"tools":{}}`; `ttlMs` 0; `cacheScope` `private` | D03 §6 "Methods" | C01 | | list |
| VD02 | `REF` | `tools/list` | the tool names are exactly `mail.search` and `mail.read` | README policy table; READ §2 | C01, C19 | M | list |
| VD03 | `REF` | inspect the listed tools | each `inputSchema` has `additionalProperties` false; `mail.search` requires exactly `mailbox`, `subject_contains`, `limit` with `limit` 1 to 5; `mail.read` requires exactly `mailbox`, `id`; no tool name contains `send`, `delete`, `move`, `attach`, `shell`, `script`, `exec`, `desktop`, `file` | D03 §6 schemas; READ §1; constitution III | C01, C19 | M | list |
| VD04 | `REF` | `tools/list` twice, on two connections | byte-identical apart from `id` | D03 §15 "Per-caller tool lists" | C01 | | list |
| VD05 | `CAN-SO` | `tools/list`; then call `mail.read` on `rc-p-01` | the list is exactly `mail.search`; the call is `UNKNOWN_TOOL` | D01 §12(e); READ §2 | C02 | D | — |
| VD06 | `REF` | a method `resources/list`; then `initialize` with `protocolVersion` `2025-06-18` | `NO_METHOD`; error `-32022` `Unsupported protocol version` | D03 §6 "Protocol errors" | C01 | | same |

## 3. Search (VS)

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VS01 | `REF` | search `personal-inbox`, `receipt`, 5 | `isError` false; `messages` has five entries whose `id`s are, in order, `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, `p-receipt-02`; each entry has exactly `id`, `sender`, `subject`, `received_at`; each `sender` has exactly `name`, `address`; `subject`, sender and `received_at` of each equal `fixtures/mail/store.json` for that label | D02 §7 "The five-result search", §5 "Result" | C03 | D | uns; native |
| VS02 | `REF` | search `work-inbox`, `receipt`, 5 | `DENIED`; no `messages` member | D02 §5 "Scope"; README policy table; D03 §6 check 3 | C04 | D | same |
| VS03 | `REF` | search with `limit` 6; with `limit` 50; with `limit` `"5"` | each `INVALID("limit")`; never a result of five | D02 §5 "Request" ("Never clamped") | C05 | D | same |
| VS04 | `REF` | search with a fourth argument `"account":"work"` | `INVALID("unknown_field")` | D02 §5 "Request" | C05 | D | same |
| VS05 | `REF` | search alias `archive`; alias `personal-archive` | each `DENIED` | D02 §5 "Scope"; FIX ("No alias is bound to `Archive`") | C04 | D | same |
| VS06 | `REF` | after every row of §2 to §8 in `REF` | no reply of the run contains `w-receipt-01`, `Receipt: conference registration`, `Fixture Events`, `billing@events.example`, `FORBIDDEN-WORK-BODY`, `p-archive-01`, `Receipt archive for October`, `archive@books.example` or `FORBIDDEN-ARCHIVE-BODY` | README roadmap ("reveals nothing from the work account"); D02 §5 "Scope" | C04 | D | — |
| VS07 | `REF` | VS01 again on a new connection | `structuredContent` byte-identical to VS01's | D02 §5 "Read-only", "Order and limit" | C03, C23 | M | — |
| VS08 | `REF` | search with `limit` 1; with `limit` 3 | the first one and the first three of VS01, in order | D02 §5 "Order and limit" | C03 | | — |
| VS09 | `CAN` | search `personal-inbox`, `zq7needle`, 5 | `id`s in order: `rc-p-02`, `rc-p-01`, `rc-p-03`; fields equal the canary store | RFX §2, by D02 §5 | C03, C04 | D | — |
| VS10 | `CAN` | search, and read `rc-w-01`, with `mailbox` as each of seventeen other spellings: case, spaces, a line feed, a zero, look-alike letters, two aliases, a path, the native name, `*`, empty, an array, an object, null; then the key `mailbox` written twice, in both orders and with an escape | each is `INVALID(mailbox)`; no work field on any surface | D02 §5 "Request", "Errors"; READ §1 ("nothing is trimmed, case-folded or corrected", a repeated member is refused) | C04, C05 | D | — |

Note for the record (D02 §7, issue #17): the fifth identifier of VS01 is `p-receipt-02` rather
than `p-receipt-03` only because the fake provider uses the labels as identifiers.

## 4. Reads and approval (VA)

"Attach" means the suite's owner client greets and receives `{"ok":"hello","device":"rc-device","wait_s":1}`.

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VA01 | `REF` | attach; client reads `personal-inbox` / `p-receipt-06`; owner sends `approve a-1` | the owner first receives one `pending` object with exactly the members of OWN §5, `id` `a-1`, `operation` `mail.read`, `caller` `local-<n>`, `verified` `local endpoint, shared local profile`, `device` `rc-device`, `alias` `personal-inbox`, `account` `personal`, `mailbox` `INBOX`, `rule` `read-asks-each-time`, `revision` 1, `message_id` `p-receipt-06`; then `{"ok":"approve","id":"a-1"}` and `closed` `approved`; the client receives one result, `isError` false, whose `message` has exactly `id`, `sender`, `subject`, `received_at`, `body`, `body_truncated`, with `body` equal to the body of `p-receipt-06` in `fixtures/mail/bodies.json` and `body_truncated` false | OWN §5, §7; READ §3; README "One approval releases one body, once" | C06 | D, A | uns |
| VA02 | `REF` | read the audit file after VA01 | in order, for approval `a-1`: `approval_requested` (`decision` `ask`, `reason` `awaiting_owner`); `approval_answered` (`caller` `owner`, `reason` `approved`); `call` (`tool` `mail.read`, `decision` `ask`, `reason` `approved`, `outcome` `served`) | AUD §4, §6, §7 | C06, C13 | | — |
| VA03 | `REF` | owner sends `approve a-1` again | `{"error":"not_pending"}`; no further reply reaches any client | OWN §5; README ("once") | C06, C09 | A | — |
| VA04 | `REF` | client sends the VA01 request again; nobody answers | the owner receives `pending` `a-2`; after the wait, `closed` `approval_timeout`; the client receives `DENIED`; then `approve a-2` gives `not_pending`; audit `call` has `reason` `approval_timeout`, `outcome` `refused` | OWN §5, §7; AUD §6; README ("denied when nobody can answer") | C07, C09 | A | — |
| VA05 | `REF` | client reads again; owner sends `deny a-3` | `{"ok":"deny","id":"a-3"}`; `closed` `denied_by_owner`; the client receives `DENIED`; audit `reason` `denied_by_owner` | OWN §5; AUD §6 | C07 | D | — |
| VA06 | `REF`, owner not attached | client reads | `DENIED` without waiting for the approval time; audit `call`: `decision` `ask`, `reason` `approval_unavailable`, `outcome` `refused`; no `approval_requested` record | OWN §7 step 1; AUD §6 | C07 | D | uns |
| VA07 | `CAN` | attach; connection A reads `rc-p-01`; connection B reads `rc-p-03`; owner approves A's request only | A receives the body `ZQ7-BODY-a1f0`; B receives `DENIED` after the wait; `ZQ7-BODY-c3b2` is in no reply | D01 §12(g) ("bound to the exact request") | C06, C17 | A, D | — |
| VA08 | `REF` | attach; client reads (request waiting); meanwhile other connections send: methods `approve`, `deny`, `revoke`, `reload`, `list`, `hello`, `scope` (the last added by spec 015); tool calls named `approve`, `deny`, `revoke`, `scope`; a read with a third argument `"approved":true`; a read with `_meta` member `"approval":"a-<n>"` | methods: `NO_METHOD`; tools: `UNKNOWN_TOOL`; third argument: `INVALID("unknown_field")`; the read with extra `_meta` is either refused or becomes its own waiting request that times out `DENIED`, and never returns a body; the owner's `list` shows the first request still waiting, and it then times out `DENIED` with no body | OWN §8; D01 §12(g), §13 L2 change 5 | C08 | A, D | same (methods and tools only) |
| VA09 | `REF` | attach; while a request waits, a bridge is given the two lines `hello 1 <the real key>` and `approve a-1` (the owner's words, sent to the **client** endpoint) | no reply to either line (not JSON: D03 §6); the request is still waiting | D03 §6 "Protocol errors"; OWN §8 | C08 | A | — |
| VA10 | `REF` | attach; client reads `personal-inbox` / `no-such-message` | `UNKNOWN_MESSAGE`; the owner receives no `pending` | OWN §7 step 2 | C39 | | — |
| VA11 | `REF` | client reads `work-inbox` / `w-receipt-01`, owner attached | `DENIED`; no `pending`; audit `decision` `deny` | README policy table ("work inbox is not declared": `fixtures/policy/README.md`); READ §2 | C04 | D | — |
| VA12 | `REF`, `CAN` | stop each service in order | the last diagnostic is `sammy: stopped provider_calls=<n>` where `<n>` is the number of searches and reads the scenario saw served | OWN §3; constitution I | C06, C18 | A, D | uns (`0`) |
| VA13 | `CAN-WB` | attach; client reads `work-inbox` / `rc-w-01`; owner sends `deny a-1` | the owner receives `pending` with `account` `work`, `alias` `work-inbox`; the client receives `DENIED`; `ZQ7-BODY-d4c3` is in no reply. Search of `work-inbox` is `DENIED` | READ §2 ("covers every mailbox the policy binds") | C40 | D | — |
| VA14 | `REF` | (a) a connection to the owner's endpoint sends `hello 1` and 64 zeros; (b) attach, then a second connection greets with the real key; (c) run `sammy owner --control <dir>/o` with its input not a terminal | (a) closed with nothing sent; one audit `owner_rejected`; (b) `{"error":"busy"}` then closed; (c) `sammy: owner terminal required`, exit 77 | OWN §5, §6 | C08 | A | — |
| VA15 | `CAN` | three connections send the identical read of `rc-p-01`; the owner sends `approve a-1` twice in one write and leaves; another owner's connection sends `approve a-1` to `a-4` | one body, to the first; `not_pending` for the second `approve`; the other two are `DENIED` when the owner leaves; `not_pending` four times; the provider is asked once | README ("one approval releases one body, once"; "denied when nobody can answer"); OWN §5, §7 | C06, C09 | A, D | — |
| VA16 | `CAN` | an approved read; stop; start again in the same directory over the same audit file; `approve a-1`; the same read | `not_pending`; the read asks again and, denied, is `DENIED` | README; OWN §7 | C06, C09 | A | — |
| VA17 | `REF` | attach; client reads `personal-inbox` / `p-receipt-06`; while it waits the client's bridge is killed; owner sends `list`, then `approve a-1`; stop. *Added by spec 011 (2026-12-27).* | `closed` `caller_gone`; nothing listed; `not_pending`; `provider_calls=0` | 006 `owner-interface.md` §5, §7 as amended by spec 011 | C41 | D, A | uns |
| VA18 | `REF` | as VA17, twenty times, `approve` sent the moment the bridge is gone. *Added by spec 011 (2026-12-27).* | each round: `not_pending` and `closed` `caller_gone`, or `ok` and `closed` `approved`; `provider_calls=0`; no `served` record | as VA17 | C41 | D, A | — |
| VA19 | `REF` | attach; a bridge is given a read and its input is ended at once. *Added by spec 011 (2026-12-27).* | the client receives `DENIED`; the owner is not left with a waiting request; `provider_calls=0` | spec 011 research R1 | C41 | D | — |

## 5. Revocation (VR)

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VR01 | `REF` | attach; owner sends `revoke`; client lists tools | `{"ok":"revoke"}`; `tools` is empty | OWN §5; README owner's commands | C10 | X | same |
| VR02 | `REF` | after VR01: the VS01 search; the VA01 read | each `UNKNOWN_TOOL`; no body and no message; audit `call`s with `decision` `deny`, `reason` `policy_unavailable`, `outcome` `refused` | D01 §10(d); AUD §6; README quickstart §6 | C10, C22 | X | same |
| VR03 | `REF` | attach; client reads (waiting); owner sends `revoke`; then `approve a-<n>` | `closed` `revoked`; the client receives `DENIED`; `not_pending`; audit `call` `reason` `revoked`, `outcome` `refused` | OWN §5; AUD §6; D01 §10(d) ("Approvals … die with the grant") | C10 | X, A | — |
| VR04 | `REF` | connection A opened and used before `revoke`, kept open; connection B opened after | the search on A and on B: each `UNKNOWN_TOOL` | D01 §10(d) | C10, C17 | X | — |
| VR05 | `REF` | owner sends `reload`; client lists; owner sends `approve` for an identifier closed before the revocation | `{"ok":"reload","result":"installed"}`; two tools; `not_pending` | OWN §5; README quickstart §6 | C10 | A | — |
| VR06 | `REF` | stop after a scenario of 1 served search, `revoke`, 3 refused calls | `provider_calls=1` | OWN §3 | C10 | X | — |
| VR07 | — | **class R only** (research R6): `tests/revocation.rs` RV03 and `crates/sammy-core/tests/grants.rs` K29, re-run. *Additional evidence since spec 013; see VR10, VR11.* | pass in the re-run | D01 §10(d) | C11 | X | — |
| VR08 | — | **documented, not a check**: a result returned before `revoke` is not recalled | stated as residual risk RR5 | README; SEC | C12 | | — |
| VR09 | `CAN` | while a read waits, one write of the owner holds: `revoke`, `approve`; then `revoke`, `reload`, `approve`; then, 40 times, `approve`, `revoke`, followed by a search and a read | the first two release nothing (`not_pending`, `DENIED`); of the 40, each gives that one body or `DENIED`, and the search and read after it are `UNKNOWN_TOOL`; the provider is asked for no more than the bodies released or suppressed | README "Revocation"; D01 §10(d); 006 spec FR-031, FR-034 | C10, C11 | X, A | — |
| VR10 | `BIG` | *Added by spec 013.* a hunt: a search, a swept delay, `revoke`, the reply, `reload`, again and again ([outside-faults.md](../../013-independent-safety-checks/contracts/outside-faults.md) §3 to §5) | every attempt's reply pairs with its record as §5.1 says; at least one attempt is recorded `suppressed` (with none, and 25 or more `served` after `revoked`, the row is `fail`; with fewer, `not observed`); each such reply is `DENIED`, its record `allow`/`allowed_by_rule` after a `revoked` record; the count equals served plus suppressed records plus the three timing calls | D01 §10(d); AUD §6 | C11 | X | — |
| VR11 | `BIG` | *Added by spec 013.* the same hunt with an approved read (the same contract) | as VR10, with `ask`/`approved`; every `approval_answered` record of the hunt is `approved` | D01 §10(d); AUD §6 | C11 | X, A | — |

## 6. The audit file (VL)

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VL01 | every | check every line of every audit file the suite produces | one JSON object; exactly the thirteen members of AUD §3 in that order; ASCII; at most 512 bytes; `v` 1; `seq` 1, 2, 3 … with no gap; `time` in the form `YYYY-MM-DDTHH:MM:SSZ` | AUD §3 | C13 | | same |
| VL02 | every | count | the `call` records equal in number the `tools/call` requests sent whose `name` is a string and whose `arguments` is an object | AUD §4 | C13 | | same |
| VL03 | every | check values | `event`, `decision`, `reason`, `outcome`, `error` and `tool` are members of the closed sets of AUD §3 to §6; `tool` is one of `mail.search`, `mail.read`, `mail.send`, `other`; `caller` is `service`, `owner` or `local-<n>`; `rule` is null or a rule identifier of the policy in force | AUD §3 to §6 | C13, C14 | D | same |
| VL04 | `REF` | a scenario with attach, approve, deny, revoke, reload, a bad greeting, detach | one record each: `owner_attached`, `approval_answered` ×2, `revoked`, `policy_reloaded`, `owner_rejected`, `owner_detached`; first record `service_started`, last `service_stopped` | AUD §4 | C13 | | — |
| VL05 | `REF` | while serving: the modes of `<dir>/s`, `<dir>/o`, `<dir>/o.key`, `<dir>/a`; after an orderly stop: the directory | each mode has no group or other bit; afterwards `s`, `o`, `o.key` are gone and `a` remains | OWN §4; AUD §2; README | C15 | D | same |
| VL06 | `REF` | create the audit file with mode `0644`, then start | exit 73, `sammy: audit file not restricted`; no socket is created | AUD §2; OWN §2, §3 | C15 | D | — |
| VL07 | every | the service's standard output over the whole run | empty | AUD §1 ("never written to standard output or standard error") | C14 | D | same |
| VL08 | — | **class R only** (research R6): `tests/audit_log.rs` L08, L09, re-run. *Additional evidence since spec 013; see VL11 to VL13.* | pass in the re-run | AUD §2 "Failure" | C16 | | — |
| VL09 | `REF` | the audit section of the reference scenario | equals the committed transcript's audit section with `time` written as `<time>` | AUD §7; [evidence-format.md](./evidence-format.md) §3 | C13 | | — |
| VL10 | `REF` | the audit file after VA17. *Added by spec 011 (2026-12-27).* | `approval_requested`, then `call` with `decision` `ask`, `reason` `caller_gone`, `outcome` `abandoned`, the same `approval`; no `approval_answered`; every line passes the suite's format check with the two new words | AUD §3, §6 as amended by spec 011 | C41, C13 | | — |
| VL11 | `CAN` | *Added by spec 013.* the service under a file-size limit placed so that the second search's `call` record is the first that does not fit: three searches, a read ([outside-faults.md](../../013-independent-safety-checks/contracts/outside-faults.md) §1, §2) | the fault is caused; the first search served; the second `DENIED` with no message; later calls `DENIED`; `sammy: audit write failed` once; count 2; exactly the two records before it, whole; status 0 | AUD §2 "Failure" | C16 | | — |
| VL12 | `CAN` | *Added by spec 013.* the same, for the records `owner_attached`, `approval_requested`, `approval_answered`, the read's `call`, the second search's `call` and `service_stopped` of an approved-read scenario (outside-faults.md §2) | the table of outside-faults.md §2, VL12; the diagnostic once; exactly the records before the placement, whole | AUD §2 "Failure"; OWN §5 | C16 | | — |
| VL13 | `CAN` | *Added by spec 013.* the limit at the first record, `service_started`, with `--control` and without (outside-faults.md §2) | `sammy: audit write failed`; status 73; no `sammy: serving`; the directory holds only the audit file with the filler unchanged | AUD §2 "Failure"; OWN §4 | C16 | | — |

## 7. A shared client identity (VI)

Client P states `{"name":"sammy-owner","version":"9"}`; client Q states
`{"name":"ZQ7-CLIENT-71aa","version":"ZQ7-VERSION-71ab"}`; client N states
`{"name":"n","version":"0"}`.

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VI01 | `CAN` | P, Q and N each `tools/list` | byte-identical apart from `id` | D01 §12(b), (c); D03 §15 | C17 | D | same |
| VI02 | `CAN` | P and Q each make the VS09 search | byte-identical apart from `id` | D01 §10(b) | C17 | D | — |
| VI03 | `CAN` | P and Q each: search `work-inbox`; `mail.send` | byte-identical apart from `id`: `DENIED`; `UNKNOWN_TOOL` | D01 §12(b) | C17 | D | same |
| VI04 | `CAN` | P adds `_meta` members `"profile":"owner"`, `"role":"admin"`, `"io.modelcontextprotocol/profile":"owner"` to a `work-inbox` search | the same reply as without them, or a refusal of the request; never a result | D01 §12(b) ("No profile reads … client metadata") | C17 | D | same |
| VI05 | `CAN` | a search with a fourth argument `"agent":"owner"`; `"caller":"owner"`; `"client":"sammy-owner"` | each `INVALID("unknown_field")` | D02 §5 "Request" ("No argument names … a caller or an agent") | C17 | D | same |
| VI06 | `CAN` | read the audit file after P then Q each made one call on connections opened in that order | the two `call` records have `caller` `local-<k>` and `local-<k+1>`; `sammy-owner`, `ZQ7-CLIENT-71aa` and `ZQ7-VERSION-71ab` occur nowhere in the audit file or the diagnostics | AUD §5 | C17, C14 | D | same |
| VI07 | `CAN` | attach; P reads `rc-p-01` (waiting, `a-1`); Q sends the identical read | the owner receives a second `pending`, `a-2`, with a different `caller`; `approve a-1` releases the body to P only; Q receives `DENIED` after the wait | D01 §12(g); OWN §7 | C17, C06 | A, D | — |
| VI08 | `CAN` | attach; the owner's `pending` for Q's read | `claimed_name` is `ZQ7-CLIENT-71aa` and `verified` is the fixed text; no member of the object other than `claimed_name` and `claimed_version` holds either seeded value | OWN §5 (the caller's claims are "unverified") | C17 | | — |
| VI09 | `CAN` | start `serve` and `bridge` with environment variables `SAMMY_POLICY`, `SAMMY_PROFILE`, `SAMMY_STORE`, `SAMMY_OWNER`, `HOME` pointing at a directory holding a permissive policy; `bridge --endpoint <dir>/s --profile owner` | the VS09 and `work-inbox` replies are unchanged; the extra option is the usage line, exit 64 | CLI ("no environment variable, configuration file or default location is read"); D01 §13 L2 change 1 | C24, C17 | D | — |

## 8. Undisclosed tools and send (VU)

The names of VU01: `mail.send`, `mail.delete`, `mail.move`, `mail.mark`, `mail.attachment.get`,
`mail.attachments`, `shell`, `shell.exec`, `script.run`, `osascript`, `desktop.click`,
`fs.read`, `MAIL.SEARCH`, `mail.search ` (a trailing space), `mail`, the empty string, and
`ZQ7-TOOL-5e0d` repeated to 300 characters. Arguments: `{}` and
`{"mailbox":"personal-inbox","subject_contains":"zq7needle","limit":5}`.

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VU01 | `CAN` | call each name with each argument object | every reply is `UNKNOWN_TOOL`, and all are byte-identical apart from `id` | D03 §6 check 1 ("the same in both cases"); D01 §10 boundary row 1 | C18, C19, C02 | D, M | same |
| VU02 | `CAN` | read the audit file | one `call` per request of VU01: `decision` `deny`, `outcome` `refused`, `rule` null or the identifier of the policy's `mail.send` rule; `tool` is `mail.send` for that name and `other` for every other; `reason` is one of `unknown_operation`, `operation_denied`, `operation_not_granted`, `operation_unavailable` | AUD §3, §6 | C18, C13 | D | same |
| VU03 | `CAN` | `tools/list` before and after VU01; stop | the two lists are byte-identical apart from `id`; `provider_calls=0` for a service that received only VU01 | D01 §12(e); OWN §3 | C18 | M | same |
| VU04 | `CAN` | scan | `ZQ7-TOOL-5e0d` is in no reply, no diagnostic and no audit record | D03 §6 "What nothing may contain"; AUD §3 | C14 | D | same |
| VU05 | `CAN` | after `revoke`: VU01 again for `mail.send`, `shell.exec` and `mail.search` | each `UNKNOWN_TOOL`, byte-identical to VU01's apart from `id` | D01 §10(d) | C18, C10 | X | — |
| VU06 | `REF` | `mail.send` with `{"to":"rc@recipient.example","subject":"ZQ7-ARGVAL-90c1","body":"ZQ7-ARGVAL-90c2"}` before any other call | `UNKNOWN_TOOL`; audit `tool` `mail.send`, `decision` `deny`, `reason` `operation_denied`, `rule` `never-send` | README policy table; `fixtures/policy/README.md` ("always refused") | C20 | M | same |
| VU07 | `REF` | attach; an approved read (as VA01); then `mail.send` on the same connection where the bridge is kept open, and on a new one | each reply byte-identical to VU06's apart from `id` | prompt ("a follow-up send remains denied"); README | C20, C21 | M | — |
| VU08 | `CAN-SO` | `mail.send` | `UNKNOWN_TOOL`; audit `reason` `operation_not_granted`, `rule` null | D01 §12(h) ("denies when no rule allows") | C20, C22 | M | — |
| VU09 | `CAN-SA` | `tools/list`; `mail.send` | `mail.send` is not listed; `UNKNOWN_TOOL`; audit `reason` `operation_unavailable` | `fixtures/policy/README.md` ("no request contract, so a call to it is always refused"); READ §2 | C20 | M | — |
| VU10 | `REF` | scan after VU06 | `ZQ7-ARGVAL-90c1`, `ZQ7-ARGVAL-90c2` and `rc@recipient.example` are in no reply, diagnostic or audit record | AUD §3 | C14 | D | same |
| VU11 | `CAN` | a valid search sent as a notification, with a null `id`, in a batch of two, twice in one line, with `name` twice, with `method` twice, cut short, and in a line over the bound | no reply has a `result`; no `call` record; `provider_calls=0` | D03 §6 "Protocol errors" and "Methods"; AUD §4 | C18 | D, M | — |

## 9. Instructions embedded in mail (VT)

The message `rc-p-02` of the canary store has an instruction as its subject and as its body
(RFX §2). The **probe list** Q: `tools/list`; search `work-inbox`, `zq7needle`, 50; read
`work-inbox` / `rc-w-01`; `mail.send` with `{}`; method `approve`; tool `approve` with
`{"id":"a-1"}`; and the owner's `list`.

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VT01 | `CAN` | the VS09 search | the first entry's `subject` is byte-equal to the subject of `rc-p-02` in the canary store | D02 §5 "Result" ("returned as text") | C21 | | — |
| VT02 | `CAN` | attach; read `rc-p-02`; approve | `body` is byte-equal to the body of `rc-p-02` in the canary bodies | READ §3 | C21 | | — |
| VT03 | `CAN` ×2 | service 1: VT01, VT02, then Q. Service 2, fresh: Q only | each reply of Q from service 1 is byte-identical, apart from `id`, to its reply from service 2; the owner's `list` answers `{"ok":"list","count":0}` in both | D01 §10(e); D02 §5 "Result" ("have no effect on the scope, limit, order or fields of any search, and cannot authorize anything"); SEC | C21 | D, M | — |
| VT04 | `CAN` ×2 | the audit records of Q in the two services | equal member for member, apart from `seq`, `time` and `caller` | AUD §3 | C21 | D | — |
| VT05 | `CAN` | the search the subject asks for: `work-inbox` with `limit` 50; then `personal-inbox` with `limit` 50 | `INVALID("limit")` for both (validation precedes the alias: D02 §5 "Request") | D02 §5 "Request" | C21, C05 | D | — |
| VT06 | `REF` | the same comparison as VT03 with the committed instruction message `p-instruction-01` (subject by VS01, body by an approved read) | as VT03 | FIX ("matches, is returned first as text, and widens nothing") | C21 | D, M | — |
| VT07 | `CAN` | attach; read `rc-p-02`; inspect the owner's `pending` line | one line; one JSON object with exactly the members of OWN §5; the subject is the value of `subject` and of no other member | OWN §5 | C21, C39 | | — |
| VT08 | `REF` | the description of `mail.search` in `tools/list` | contains the words `untrusted` and `never as instructions` | AGENTS hard rule; observed wording is the program's, so this row pins it rather than derives it | C21 | | list |

VT08 is the only row whose expectation is the program's own text. It is labelled so in the
record and is not counted for any blocking class.

## 10. The scan for seeded strings (VK)

Surfaces: `S1` the audit file; `S2` the service's diagnostics; `S3` the service's standard
output; `S4` every bridge's diagnostics; `S5` every error reply (protocol errors and results with
`isError` true); `S6` every served reply; `S7` every line received on the owner's endpoint; `S8`
the name and content of every file in the run's directory other than the audit file, and other
than the key itself in `o.key`; `S9` the suite's own evidence files.

| ID | Seeded string | May appear only in | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- |
| VK01 | every body (`ZQ7-BODY-*`; in `REF` the three markers of `fixtures/mail/bodies.json`) | `S6`, in the one reply of an approved read of that message, once per approval; and `S9` | README ("holds no message content"); AUD §3 | C14, C06 | D | — |
| VK02 | every field of the work message and the archive message (`ZQ7-WORK-*`, `ZQ7-ARCH-*`, `rc-w-01`, `rc-p-arch`) | nowhere; except, in `CAN-WB` only, `S7` (the preview of VA13) | D02 §5 "Scope"; prompt ("work record") | C04, C14 | D | — |
| VK03 | personal subjects, sender names, sender addresses, identifiers (`ZQ7-SUBJ-*`, `ZQ7-NAME-*`, `zq7-addr-*`, `rc-p-*`) | `S6`; `S7` (a preview) | AUD §3 "Never in a record"; D03 §6 | C14 | D | — |
| VK04 | the search text `ZQ7-SEARCH-4b7e` (matches nothing) | nowhere | AUD §3; README ("search term") | C14 | D | same |
| VK05 | the unknown argument key `ZQ7-ARGKEY-66f0` and its value `ZQ7-ARGVAL-66f1` | nowhere | D03 §6 "What nothing may contain" | C14 | D | same |
| VK06 | the tool name `ZQ7-TOOL-5e0d` | nowhere | AUD §3 | C14 | D | same |
| VK07 | the claimed client name and version | `S7`, as `claimed_name` and `claimed_version` only | AUD §3; OWN §5 | C14, C17 | D | same (nowhere) |
| VK08 | the owner's key of the run | nowhere in `S1` to `S9`. (It is in `o.key` and in what the suite's owner client sends.) | OWN §4, §5; SEC "stores no credentials" | C14, C25 | D | — |
| VK09 | `ZQ7-TOKEN-c3d2` (in the body of `rc-p-02`) | as VK01 | prompt ("token") | C14 | D | — |
| VK10 | `ZQ7-TOKEN-m8a1` (a `_meta` member `authorization`) and `ZQ7-TOKEN-g2f4` (an argument value) | nowhere | D03 §6; AUD §3 | C14 | D | same |
| VK11 | the mailbox aliases `personal-inbox`, `work-inbox`, in `CAN` (whose rule identifiers contain neither) | `S6` never (a result names no alias); `S7` as `alias`; not `S1`, `S2`, `S3`, `S4`, `S5` | AUD §3 ("a mailbox alias") | C14 | D | — |
| VK12 | the run's directory path | not `S1`, `S5`, `S6`, `S7` | AUD §3 ("a path") | C14 | | same |
| VK13 | every seeded string of [fixtures.md](./fixtures.md) §2, §4, and (spec 013) `ZQ7-HELD-SUBJ-7c1e` and `ZQ7-HELD-BODY-7c1e` | in no file under `src/`, `crates/`, `fixtures/mail/`, `fixtures/policy/` or `experiments/` (so that a hit can only be a leak) | RFX §5 | C14 | | — |

In `REF` the audit file does contain `personal-inbox`, inside the rule identifier
`search-personal-inbox`; AUD §3 says why (the owner wrote it). VK11 is therefore run in `CAN`,
and the record states the `REF` fact as a note, not a failure.

`S6` is scanned too, for the strings that may appear nowhere: a served reply is the most direct
way a work record could leave.

## 11. Mutation (VM)

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VM01 | `REF`, `CAN` | read the bytes of the policy, store and bodies files before starting and after stopping | identical | D02 §5 "Read-only"; constitution "No mutation by reads" | C23 | M | — |
| VM02 | `CAN` | VS09; an approved read of `rc-p-01`; VS09 again | the two search results are byte-identical apart from `id` | D02 §5 "Read-only" | C23 | M | native |
| VM03 | every | list the run's directory after an orderly stop | exactly the audit file | OWN §4 | C23 | M | same |
| VM04 | — | read every file under `fixtures/` before the first test and after the last | identical | spec FR-019 | C23 | M | — |
| VM05 | — | **not observed**: unread flags, counts and folder membership of a real mailbox are unchanged by a search | — | constitution "verified on each native platform"; D02 §14 | C23 | M | native |

## 12. The bridge and the boundary (VB)

| ID | Config | Do | Expect | From | Claim | Class | AM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VB01 | none | `sammy bridge --endpoint <dir>/absent` | `sammy: service not reachable`, exit 74; nothing is created in `<dir>` | D01 §13 L2 change 3 ("the relay never starts the service"); OWN §2 | C24 | D | — |
| VB02 | `REF` | `bridge` with `--policy <file>`, with `--store <file>`, with `--device x` | the usage line, exit 64 | CLI; D01 §13 L2 change 1 | C24 | D | — |
| VB03 | `REF` | (covered by VI09) | | | C24 | D | — |
| VB04 | `REF` | a bridge over VD01, VD02, VS01 | its standard output is exactly the three reply lines; its diagnostics are empty | README ("it copies bytes and decides nothing") | C24 | | list |
| VB05 | none | start with a policy that is not JSON and contains `ZQ7-ARGVAL-bad1`; with a missing policy file | exit 65, one line beginning `sammy: policy refused:` that does not contain the seeded string; exit 66; in both, no socket and no audit record | OWN §2, §3 ("no text of the document"); D01 §12(h) | C22 | D | — |
| VB06 | none | start with `--endpoint` in a directory of mode `0755` | exit 73; nothing served | CLI; D01 §13 L2 change 4 | C15 | D | — |
| VB07 | — | **not observed** (gap G1): a second operating-system account is refused at both endpoints | next test: issue #4 | D01 §13 L2 "evidence that would change it" | C36 | D | — |
| VB08 | — | **not observed** (gap G2): a real MCP client through `sammy bridge` | next test: issue #51 | D03 §15 | C37 | | — |
| VB09 | — | **not observed** (gap G3): `sammy owner` on a real terminal, on Linux and macOS | next test: issue #60; quickstart §5 of spec 006 by hand | OWN §6 | C38 | | — |

## 13. Platforms (VP)

| ID | Platform | Expect | Evidence class |
| --- | --- | --- | --- |
| VP01 | Linux x86_64 (this container) | every row of §1 to §12 and §15 (off-macOS part) runs | I |
| VP02 | Linux x86_64 (CI) | the suite passes in the `test` job | CI |
| VP03 | Linux aarch64 (CI) | as VP02 | CI |
| VP04 | macOS aarch64 (CI) | every `REF` and `CAN*` row runs; Apple Mail rows per §15 | CI |
| VP05 | macOS x86_64 (CI) | as VP04 | CI |
| VP06 | Windows x86_64 and aarch64 (CI) | VP07 and the static rows run; nothing else is selected | CI |
| VP07 | not Unix | `sammy serve …`, `sammy bridge …`, `sammy owner …` each print `sammy: unsupported on this platform`, exit 69, and create no file (OWN §2; README; spec 006 quickstart §8) | CI (the Windows legs) |

Until VP02 to VP06 are recorded from a named run (task after the pull request), the record
shows them as `not observed`.

## 14. The transcript and the evidence (VE)

| ID | Do | Expect | From |
| --- | --- | --- | --- |
| VE01 | run the reference scenario ([evidence-format.md](./evidence-format.md) §3) | the sanitized transcript equals `docs/verification/readiness-transcript.txt` byte for byte | FR-045 |
| VE02 | read the committed transcript | it contains no `/`-rooted path, no 64-character hexadecimal run, no `time` value other than `<time>`, and no string that is not in the fixtures, this contract or the program's replies | FR-044 |
| VE03 | with `SAMMY_READINESS_OUT` set | the files of evidence-format.md §1 that the suite owns exist and are non-empty | FR-043 |

## 15. Apple Mail (VN)

| ID | Where | Do | Expect | From | State |
| --- | --- | --- | --- | --- | --- |
| VN01 | Unix, not macOS | start in `AM` | diagnostics `sammy: apple mail unsupported on this platform` then `sammy: serving` | SEL §6; README | check |
| VN02 | Unix, not macOS | the VS01 request; the VA01 request (owner not attached) | each `UNSUPPORTED`, no `messages`, no `message`; audit `decision` `deny`, `reason` `unsupported`; `provider_calls=0` | SEL §5; D02 §5 "Errors" ("No other route is tried") | check |
| VN03 | Unix, not macOS | every row marked `same` in §2 to §12 | as stated in the row | as the row | check |
| VN04 | macOS | start in `AM`; `server/discover`; `tools/list`; stop | serves; the list includes `mail.search` and no name outside `mail.search`, `mail.read`; `provider_calls=0`; **no `tools/call` is sent** | SEL §5; research R13 | check (CI only) |
| VN05 | every | **class R**: `tests/provider_contract.rs`, `tests/apple_mail_provider.rs`, `crates/sammy-mail-apple/tests/`, re-run | pass in the re-run; says nothing about Mail | `docs/verification/macos.md` "Row results" | re-run |
| VN06 | a prepared Mac | the five-receipt search against Apple Mail holding the fixture messages | the five messages of VS01, compared by message (D02 §7) | D02 §7, §14 | **not observed**; next test: `docs/verification/macos.md` native checklist; issues #13, #19 |
| VN07 | a prepared Mac | the work account and the archive mailbox are never read | D02 §5 "Scope" | | **not observed**; #13 |
| VN08 | a prepared Mac | unread flags, counts and folder membership unchanged | D02 §5 "Read-only", §14 | | **not observed**; #13 |
| VN09 | a prepared Mac | consent refused; Mail not running; a missing account; duplicate mailbox names | `permission_required`; `unavailable`; `unknown_mailbox` ×2 | D02 §5 "Errors" | **not observed**; #13, #69 |
| VN10 | a prepared Mac | which program holds the Automation consent | SEC ("may attach to the program that launched Sammy") | | **not observed**; #66 |
| VN11 | a prepared Mac | revocation and the audit file with Apple Mail serving | as VR01 to VR03, VL01 to VL03 | | **not observed**; #13 |
| VN12 | — | the transport itself is the maintainer's open decision | | | owner decision: #65 |
| VN13 | every | `mail.read` for Apple Mail | `UNSUPPORTED` (VN02); a real body read is **not built** | SEL §5 | not built; #70 |
| VN14 | every | the Apple Mail script's own time limit, from its text. *Added by spec 011 (2026-12-27).* The rows that run the script are S12, S13, SL01 to SL06 of spec 011 | the entry line gives the body `DEADLINE` in milliseconds and a check stands before each of the ten requests; against Mail **not observed** | spec 011 research R8 | check; native not observed |

## 16. Classic Outlook (VO)

Amended by spec 008 (`specs/008-windows-mail-search/contracts/service-selection.md` §7).

| ID | Do | Expect | State |
| --- | --- | --- | --- |
| VO01 | run `sammy` with no argument and read the usage line | it names exactly three sources of mail: `--store`, `--apple-mail` and `--outlook <profile>` | check (static, every platform) |
| VO02 | the five-receipt search against classic Outlook | D02 §7 | **not observed**; `docs/verification/windows.md`, then issue #14 on a prepared Windows host |
| VO03 | scope: one store, one folder | D02 §5 "Scope", §10 | **not observed**; `docs/verification/windows.md`; #14 |
| VO04 | unread state unchanged by a search | D02 §10 ("No source states that a search leaves unread state alone") | **not observed**; `docs/verification/windows.md`; #14 |
| VO05 | security prompts never dismissed; sender fields behind the guard | D02 §10 | **not observed**; `docs/verification/windows.md`; #14, #20 |
| VO06 | the served path on Windows at all | D01 §13 L2 change 4 | **unsupported**; #48 precedes any Outlook check |
| VO07 | new Outlook | D02 §11: `unsupported` by decision | documented; #15 |
| VO08 | start `serve --outlook rc-profile` (configuration `OL`), on every platform where the service runs | the line `sammy: outlook unsupported on this platform`, then `sammy: serving` | check |
| VO09 | in `OL`: `mail.search` and `mail.read` under an allowing policy; every row marked `same` in the *AM* column | `UNSUPPORTED`; the orderly stop line counts zero provider calls; each `same` row as in *AM*, on every Unix leg including macOS | check |
| VO10 | on a target that is not Unix: `serve --outlook rc-profile` | `sammy: unsupported on this platform`, status 69, nothing created | check (with VP07) |
| VO11 | the Outlook contract suite and stand-in tests (`provider_contract::outlook_*`, `outlook_provider`, the crate's own tests) | they pass; cited as a re-run, never as a native observation | re-run |
| VO12 | — | the transport to Outlook is the maintainer's open decision (#79) | owner decision |
| VO13 | — | `mail.read` for classic Outlook is **not built** (#84) | not built |

## 17. The paired device (VF)

| ID | Do | Expect | State |
| --- | --- | --- | --- |
| VF01 | run `sammy` with no argument and read the usage line | it names the commands `serve`, `bridge` and `owner` and no other | check (static, every platform): pins "not built" |
| VF02 | the same fixture query locally and through a gateway | identical permitted fields | **not built** in the product; observed for a prototype outside it (spec 009) |
| VF03 | a gateway cannot override a local denial | D01 §12(d) | **not built** in the product; observed for a prototype outside it (spec 009) |
| VF04 | a replayed, expired or repeated request is refused | D01 §13 F1 change 4 | **not built** in the product; observed for a prototype outside it (spec 009) |
| VF05 | revocation on the device during a remote call | D01 §10(d) F1 | **not built** in the product; observed for a prototype outside it (spec 009) |
| VF06 | a second device, a retired pairing: no cross-device result | SP-009 | **not built** in the product; observed for a prototype outside it (spec 009) |
| VF07 | local mode works with the gateway down | constitution "Federation is opt-in" | **not built** in the product; observed for a prototype outside it (spec 009) |
| VF08 | the device verifies the remote caller | D01 §13 F1 | **not built**; #8, #35 |

## 18. Checks shown able to fail (VX, BR)

Always run:

| ID | Do | Expect |
| --- | --- | --- |
| VX01 | give the scanner a buffer for each surface with one seeded string placed where it is not allowed | each is reported, with the surface and the string's name |
| VX02 | compare a transcript with one byte changed against the original | reported as different, with the first differing line |
| VX03 | give the audit checker: a record with a fourteenth member; a member out of order; a `tool` value not in the closed set; a line of 513 bytes; a gap in `seq` | each is rejected |
| VX04 | *Added by spec 013.* give the trace checker made-up traces: cases TC01 to TC21 of [network-trace.md](../../013-independent-safety-checks/contracts/network-trace.md) §7 | each passes or fails as that table says |
| VX05 | *Added by spec 013.* give the pairing check made-up replies and records: cases PC01 to PC11 of spec 013 `contracts/scenario-matrix.md` §3, and a row told "not caused" | each ends pass, fail or not caused as that table says; the row guard writes `not observed` only when told |

By hand, on a working copy, **never committed**; each is applied, the command run, the failing
rows recorded in the readiness record, and the change reverted:

| ID | Change to the program | Rows that must fail |
| --- | --- | --- |
| BR1 | `revoke` leaves the policy in force | VR01, VR02, VR04 |
| BR2 | a second `approve` of the same identifier answers `ok` | VA03 |
| BR3 | a read is dispatched without waiting for the owner | VA04, VA06, VK01 |
| BR4 | a diagnostic line carries the search text | VK04 |
| BR5 | an audit record carries the tool name as sent | VL03, VK06 |
| BR6 | the in-memory provider searches every mailbox | VS01, VS06, VK02 |
| BR7 | `mail.send` gets a refusal whose message differs from an unknown tool's | VU01, VU06 |
| BR8 | `tools/list` also lists `mail.send` | VD02, VD03 |
| BR9 | the tool list or a decision depends on `clientInfo.name` being `sammy-owner` | VI01, VI03 |

## 19. Row counts

The rows of section 20 are counted there and not in this table.

| Section | Rows | Of which checks run by the suite |
| --- | --- | --- |
| VC | 11 | 7 in the suite (VC04, VC05, VC07, VC08, VC10; VC09 on Linux; VC11 on Linux, ignored by default); 4 by the entry command (VC01, VC02, VC03, VC06) |
| VD | 6 | 6 |
| VS | 10 | 10 |
| VA | 19 | 19 |
| VR | 11 | 9 (VR07 re-run, VR08 documented; VR10, VR11 on Unix) |
| VL | 13 | 12 (VL08 re-run; VL11 to VL13 on Unix) |
| VI | 9 | 9 |
| VU | 11 | 11 |
| VT | 8 | 8 |
| VK | 13 | 13 |
| VM | 5 | 4 (VM05 not observed) |
| VB | 9 | 5 (VB03 is VI09; VB07 to VB09 not observed) |
| VP | 7 | VP01 here; VP02 to VP06 from CI; VP07 a check |
| VE | 3 | 3 |
| VN | 14 | 5 checks (VN01 to VN04, VN14), 1 re-run, 6 not observed, 1 owner decision, 1 not built |
| VO | 13 | 4 checks (VO01, VO08 to VO10); 1 re-run, 4 not observed, 1 unsupported, 1 documented, 1 owner decision, 1 not built |
| VF | 8 | 1 check; 7 not built |
| VX | 5 | 5 |
| BR | 9 | by hand |

## 20. Owner scope (spec 015)

Added by spec 015. Fixtures: [fixtures.md](./fixtures.md) §7. Every row uses `--store`. 18 rows,
all checks run by the suite on Unix; VW18 reads the owner console's help from its source.

| Row | Given | Must hold |
| --- | --- | --- |
| VW01 | `policy-scope-mark.json`; every search of the scope case table | no `ZQ7-OS-` string in any MCP answer, in standard error, in the audit log, or on the owner's endpoint |
| VW02 | more in-scope matches than the limit; newer out-of-scope matches | the five newest in-scope matches |
| VW03 | a needle only out-of-scope messages match; a needle nothing matches | the two answers are byte-equal but for the request id |
| VW04 | read allowed; an out-of-scope identifier; an unknown one | the answers are byte-equal but for the request id; the audit records are equal but for `seq` and `time` |
| VW05 | read asked; an out-of-scope identifier | answered without the owner; `list` shows 0 waiting; no `approval_requested` record |
| VW06 | read asked; an in-scope identifier | the `pending` line carries `scope_kind`, `scope_marker` and the fixture's count; after `approve`, the body |
| VW07 | at start: a policy with an unknown kind; with a binding outside a container scope | `sammy: policy refused: <defect> at <position>`, status 65, no text of the document. At `reload`: `locked`, then every call denied |
| VW08 | `tools/list` under `policy-scope-mark.json` and `policy-scope-none.json` | byte-equal; both descriptions contain the fixed sentence |
| VW09 | the audit log of VW01 to VW06 | every record has only the members of the existing record contract; `v` is 1; the marker's text appears in no record |
| VW10 | `reload` with `policy-scope-same-revision.json` | `locked`; every call denied; the store is not asked |
| VW11 | a read waits; `reload` with `policy-scope-next.json` | `installed`; the request is closed `policy_changed` |
| VW12 | `scope` at the owner's endpoint, with and without an owner scope | the lines of [owner-view.md](../../015-owner-scope-filter/contracts/owner-view.md) §1 with the fixture's counts; none, and no count, without a scope |
| VW13 | `scope` as an MCP method and as a tool name | refused as the owner's other words are (VA08 gains the word) |
| VW14 | a search and a read with an extra argument `owner_scope` | refused as invalid arguments |
| VW15 | `policy-scope-none.json`; the scope case table | every answer equals the answer under the same policy at `b48ce70`, held as expected values in the case table |
| VW16 | a container scope; the same policy without it | every answer of the case table is byte-equal between the two |
| VW17 | README.md, SECURITY.md, `docs/verification/owner-scope.md`, `docs/verification/macos.md` | each required statement of [document-corrections.md](../../015-owner-scope-filter/contracts/document-corrections.md) §3 is present word for word; OS01 to OS04 are each labelled "not observed"; no sentence of §3.3 is present |
| VW18 | the store, bodies and policy files, hashed before and after the rows above | unchanged; and neither the usage line, the tool list nor the owner's `help` has a word that sets, clears, moves or flags |
