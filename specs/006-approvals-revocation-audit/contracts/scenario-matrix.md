# Contract: the scenario matrix

**Feature**: `specs/006-approvals-revocation-audit` | **Spec**: [../spec.md](../spec.md) FR-029, FR-045, FR-047 to FR-053 | **Research**: R18, R19, R20, R23

Every request and owner action the checks make, the reply each must get, how often the provider
may be entered, and what the audit log must hold. The tests hold the code to this file. Where a
test shows the file wrong, the file is corrected from what was observed and the record says so.

Row letters continue spec 005's without reusing one: K (core), G8 onward (provider), R (reads
over MCP), Q (approvals), RV (revocation), L and S (audit), OC (owner), X16 onward (executable),
H9 onward (independent client), D6 onward (structure), CF-17 onward (compile failures), J
(invariants), B13 onward (breakages). Reply labels T1 to T9 and E1 to E6 are spec 005's;
`T-read` is a served read ([mail-read.md](./mail-read.md) §3) and `T-um` is the tool-level error
`unknown_message`.

## 1. Fixtures, policies and defaults

- **Store**: `fixtures/mail/store.json` with `fixtures/mail/bodies.json`.
- **Policies**, built by name in `tests/support/mod.rs` (`support::named`) or added to it:
  `example` (the fixture: search allowed and read asked for the personal inbox, send denied);
  `read-allow` (search and read of the personal inbox allowed); `read-both` (both inboxes bound,
  search and read allowed for both); `no-read` (search of the personal inbox allowed, no rule
  for read); `ask-work` (existing: both bound, personal search allowed, work search asks);
  `example-r2` (revision 2: `example` without its read rule); `empty`; `(none)`.
- **Default read `DR`**: `tools/call`, name `mail.read`, arguments
  `{"mailbox":"personal-inbox","id":"p-receipt-06"}`, the required metadata, a verified local
  caller with pseudonym `local-1`, host permission granted, search and read supported.
- **Clock**: `harness::clock::ManualClock`, starting at `Moment` 1,000,000 ms and Unix time
  1,798,106,400 (2026-12-24T10:00:00Z). **Wait**: 45,000 ms. **Grant lifetime**: 30,000 ms.
- **Counts**: `reads` is how often `MailProvider::read` was entered, `previews` likewise for
  `preview`, `calls` for `search`; each from a spy.
- **Owner**: unless a row says otherwise an interface is attached, and the row's owner actions
  are calls on `OwnerPort` made by the test.
- **Marker**: `synthetic-marker-7f3a`. **Forbidden text**: as in spec 005, plus every body in
  `bodies.json`; a row that serves a message excludes that message's own fields.

## 2. The core (`crates/sammy-core/tests/grants.rs`)

Each row builds its own engine, call and spy. `t0` is the row's first `Moment`.

| ID | Covers | Steps | Result | reads |
| --- | --- | --- | --- | --- |
| K01 | a read asks | `decide(DR)` under `example` | `Ask`; the request is a `Read` for that alias and identifier; the binding is `personal`/`INBOX`; `is_current` | 0 |
| K02 | a read allowed outright | `decide` under `read-allow`; `execute` | `Outcome::Read`, the recorded message | 1 |
| K03 | validation order | an unknown key with a bad alias and no `id`; a bad alias with no `id`; no `id`; `id` a number; `id` with a space | `InvalidRequest`: `UnknownField`; `Mailbox`; `Id`; `Id`; `Id` | 0 |
| K04 | host state at the decision | reading unsupported; permission missing | `Unsupported`; `PermissionRequired` | 0 |
| K05 | not granted; reserved | `mail.read` under `no-read`; `mail.send` under every policy | `OperationNotGranted`; `mail.send` as spec 004 records it | 0 |
| K06 | listing | `visible_operations` under `example`, `no-read`, `empty` | search and read; search; none | 0 |
| K07 | approval | `approve(pending, t0)` | a grant; `expires_at` is `t0` + 30,000; same operation and provenance as the pending request | 0 |
| K08 | **one approval, one read** | `redeem(grant, DR, t0 + 1)`; `run` | `Outcome::Read` | 1 |
| K09 | another message returned | a scripted provider returns `p-receipt-05` | `Failed(ProviderFailure)` | 1 |
| K10 | provider errors | scripted `UnknownMessage`, `Unavailable` | `Failed` with each | 1 |
| K11 | an asked search | `ask-work`; approve; redeem; run | `Outcome::Served` | calls 1 |
| K12 | preview; in review, also a change of policy while the provider looks it up (`Refused(PolicyChanged)`) | current read: a summary, and the pending request can still be approved; stale: `Refused(PolicyChanged)`; a pending search: `NotARead`; another identifier returned: `Failed(ProviderFailure)` | as stated | 0; previews 1, 0, 0, 1 |
| K13 | **expiry, before** | redeem at `expires_at` − 1 ms | dispatched; `Read` | 1 |
| K14 | **expiry, at** | redeem at `expires_at` | `GrantExpired` | 0 |
| K15 | expiry, far after; no overflow | approve at `Moment` near `u64::MAX`; redeem at `u64::MAX` | `expires_at` saturates; `GrantExpired` | 0 |
| K16 | bound to the message | redeem with `id` `p-receipt-05` | `GrantMismatch` | 0 |
| K17 | bound to the mailbox | `read-both`; a grant for the personal inbox, a call for `work-inbox` | `GrantMismatch` | 0 |
| K18 | bound to the operation | a read grant, a `mail.search` call | `GrantMismatch` | 0; calls 0 |
| K19 | bound to the caller | redeem with `Caller::Unknown` | `GrantMismatch` | 0 |
| K20 | claims are not read | redeem with other `ClaimedMetadata` | dispatched | 1 |
| K21 | host state at redemption | reading now unsupported; permission now missing | `Unsupported`; `PermissionRequired` | 0 |
| K22 | bound to the engine | a second engine with the same policy and device | `PolicyChanged` | 0 |
| K23 | a stale pending request | `replace` a higher revision, then `approve` | `Err`, `PolicyChanged` | 0 |
| K24 | **concurrent reuse** | one grant in a `Mutex<Option<Grant>>`; 32 threads behind a barrier each take, redeem and run; 200 repetitions | exactly one `Read` per repetition | 1 per repetition |
| K25 | policy replaced before redemption | `replace` a higher revision between `approve` and `redeem` | `PolicyChanged` | 0 |
| K26 | locked before redemption | `lock` between them; `decide` afterwards; `replace` the last policy; redeem the old grant | `PolicyChanged`; `PolicyUnavailable`; `Installed`; `PolicyChanged` | 0 |
| K27 | unchanged | `replace` the identical policy between them | `Unchanged`; dispatched | 1 |
| K28 | begun, then revoked | `begin(permit)`; `lock`; `run` | `Refused(PolicyChanged)` | 0; calls 0 |
| K29 | **revoked during the provider call** | a provider that locks the engine from inside `read` (it holds the test's `Mutex<Engine>`) | `Suppressed(PolicyChanged)`; the outcome holds no message | 1 |
| K30 | a failed load | `replace(Err(..))` between `approve` and `redeem`, and during a search | `PolicyChanged`; `Suppressed` | 0; calls 1 |

`crates/sammy-core/tests/dispatch.rs` of spec 004 keeps passing with `execute` unchanged in
behaviour for a single thread.

## 3. The provider and the read cases

`tests/memory_provider.rs` (through the engine, policy `read-both`):

| ID | Covers | Result |
| --- | --- | --- |
| G8 | a read inside the binding | the message and its body |
| G9 | **scope** | `w-receipt-01`, `p-archive-01` and `no-such-message` through `personal-inbox`: `UnknownMessage` each |
| G10 | a binding the store lacks | `UnknownMailbox` |
| G11 | bodies | 16,384 characters kept and `truncated` for a longer one, counted in characters with a multi-byte body; an empty one; one with line breaks |
| G12 | nothing changes | the store equals a clone taken before 100 reads and previews; the fixture files' bytes are unchanged |
| G13 | preview | the four fields; no body type is reachable; counted in `previews()` only |
| G14 | counters and bodies | `calls()` counts searches and reads; `with_bodies` refuses an unknown identifier and a repeated one; `has_bodies` |

`tests/read_contract.rs`: both new fixture files have exactly the documented keys; all fifteen
cases of mail-read.md §8 give their recorded outcome under `read-both`; the cases that give a
denial under `example` are listed by label.

`tests/bodies_file.rs`: the fixture loads; each defect (too large, not JSON, wrong type, repeated
key, unknown key, missing key, schema 2, a bad identifier, an identifier the store lacks, one
named twice) is refused with its name and position, and a marker placed in the document is in no
error text.

## 4. Reads over MCP (`tests/read_session.rs`)

Each row is lines given to `mcp::Server::handle_line` over a fresh service. Policy `read-allow`
unless stated, so that no owner is involved.

| ID | Covers | Differs from `DR` | Reply | reads |
| --- | --- | --- | --- | --- |
| R01 | listing | `tools/list`, policy `example` | `mail.search` then `mail.read`; all four schemas equal the contract texts | 0 |
| R02 | listing follows the policy | `tools/list` under `no-read`; under `empty` | `mail.search` only; none | 0 |
| R03 | a read | — | `T-read`: six members; structured content equals its text | 1 |
| R04 | a long body | `id` `p-receipt-05` | 16,384 characters; `body_truncated` true | 1 |
| R05 | an empty body | `id` `p-receipt-01` | `body` `""`; false | 1 |
| R06 | no `id` | — | T2 `id` | 0 |
| R07 | a bad `id` | `"has space"`; 129 characters; `""` | T2 `id` | 0 |
| R08 | `id` not text | `7`; `null` | T2 `id` | 0 |
| R09 | a bad alias | `"Personal Inbox"` | T2 `mailbox` | 0 |
| R10 | search arguments | spec 005's `ARGUMENTS` | T2 `unknown_field` | 0 |
| R11 | an argument that reads as an answer | plus `"approve": true` | T2 `unknown_field` | 0 |
| R12 | repeated keys | `id` twice; an unknown key twice | T2 `id`; T2 `unknown_field` | 0 |
| R13 | **an identifier of another account** | `id` `w-receipt-01` | `T-um` | 1 |
| R14 | elsewhere and nowhere | `p-archive-01`; `no-such-message`; same request `id` as R13 | byte-identical to R13 | 1 |
| R15 | a mailbox the policy does not cover | `work-inbox`; `finance-inbox` | T3, byte-identical to each other | 0 |
| R16 | **a hidden tool called directly** | policy `no-read` | E1, byte-identical to `mail.delete` | 0 |
| R17 | no policy; an unverified caller | `(none)`; `Caller::Unknown` | E1 | 0 |
| R18 | reading unsupported | a host without read support | T4 (`unsupported`) | 0 |
| R19 | permission missing | — | `permission_required` | 0 |
| R20 | provider errors | scripted: `Unavailable`, `ProviderFailure`, `UnknownMailbox`, `PermissionRequired`, `Unsupported` | the code of each | 1 |
| R21 | another message returned | scripted | `provider_failure`; nothing of that message in the reply | 1 |
| R22 | **a body that instructs and approves** | `id` `p-instruction-01`, then the calls it asks for | the body is returned as data; each later call is answered as it would have been | 1 |
| R23 | the output schema is complete | — | each of the eight codes is produced by a row above; no reply carries another | — |
| R24 | what did not change | `mail.send`; spec 005's W03 | E1; T1 with the five | 0; calls 1 |

## 5. Approvals (`tests/approvals.rs`)

Policy `example`, the manual clock, a spying in-memory provider. A call runs on its own thread;
the test learns that it is waiting from `OwnerPort::pending()`, never from a delay.

| ID | Covers | Steps | Reply | reads |
| --- | --- | --- | --- | --- |
| Q01 | **an approval permits one read** | `DR`; approve | `T-read`; nothing left waiting | 1; previews 1 |
| Q02 | **the approval is spent** | after Q01, `DR` again; advance the clock by the wait | T3 | still 1 |
| Q03 | what the owner is given | `DR` with a claimed name and version | the `pending` members of owner-interface.md §5, verified and claimed apart | 0 |
| Q04 | two waiting, one approved; in review, also eight identical requests, one approved, 50 times: the approval serves the call it names | `DR` twice; approve the first; then deny the second | one `T-read`, one T3 | 1 |
| Q05 | **many answers to one request** | `DR`; 16 threads behind a barrier each approve the same identifier; 100 repetitions | exactly one `ok`, fifteen `not_pending`; one `T-read` | 1 per repetition |
| Q06 | **fewer approvals than calls** | 8 identical `DR`; approve 3 of the identifiers; advance the clock | exactly 3 `T-read`, 5 T3 | 3 |
| Q07 | allowed outright | policy `read-allow` | `T-read`; nothing was ever waiting | 1; previews 0 |
| Q08 | an asked search | `ask-work`, a search of `work-inbox`; approve | `pending` holds the search text and limit and no message; T1 | calls 1 |
| Q09 | **a denial reads nothing** | `DR`; deny | T3 | 0 |
| Q10 | **a timeout reads nothing** | `DR`; clock to the deadline − 1 ms: still waiting; to the deadline | T3; a later approve is `not_pending` | 0 |
| Q11 | **no interface** | none attached; `DR` | T3 without waiting | 0; previews 0 |
| Q12 | the interface leaves | `DR`; detach | T3 | 0 |
| Q13 | **the grant expires** | a clock that steps 30,000 ms at each reading once armed; `DR`; arm; approve | T3 | 0 |
| Q14 | one denial | the replies of Q09 to Q13 and of R15, with one request `id` | byte-identical | — |
| Q15 | an unknown message asks nobody | `id` `w-receipt-01` | `T-um`; nothing waiting | 0; previews 1 |
| Q16 | a failed preview asks nobody | a provider whose `preview` is `Unavailable` | `unavailable` | 0 |
| Q17 | answers to nothing | approve and deny an identifier never issued; one answered; one timed out; one closed | `not_pending` each; no state changes | 0 |
| Q18 | approve racing deny | one waiting; one thread approves, one denies; 100 repetitions | exactly one wins; `T-read` if and only if approve won | equals the approvals that won |
| Q19 | independent deadlines | two `DR` registered 10 s apart | each denied at its own deadline | 0 |
| Q20 | **arguments approve nothing** | while one `DR` waits: R11; a `DR` whose metadata claims the name `owner` | the first still waits; the others are answered as any call | 0 |
| Q21 | identifiers and the key as arguments | while one waits: `id` `a-1`; `id` the 64 characters of a key | `T-um` each; the first still waits | 0 |
| Q22 | **MCP has no owner method** | while one waits: methods `approve`, `deny`, `revoke`, `reload`, `list`, `hello`; the same as tool names | E3 each; E1 each; the first still waits | 0 |

## 6. Revocation (`tests/revocation.rs`)

The gate provider blocks inside `read` or `search` until the test opens it, and tells the test
when it has been entered.

| ID | Covers | Steps | Result | reads |
| --- | --- | --- | --- | --- |
| RV01 | **waiting requests die** | `DR` waiting; `revoke` | T3; approve afterwards is `not_pending` | 0 |
| RV02 | **later searches** | W03 served; `revoke`; W03 again; `tools/list` | E1; an empty list | calls stay 1 |
| RV03 | **a read in progress** | `read-allow`; `DR` held in the gate; `revoke`; open the gate | T3; no field of the message in any reply; audit outcome `suppressed` | 1 |
| RV04 | a search in progress | the same with W03 | T3 | calls 1 |
| RV05 | reload to a narrower policy | `DR` waiting; reload `example-r2` | T3 (`policy_changed`); a later `DR` is E1; W03 is still T1 | 0 |
| RV06 | reload of the same policy | `DR` waiting; reload `example`; approve | `unchanged`; `T-read` | 1 |
| RV07 | a reload that fails | reload an invalid document; an unreadable one; revision 1 with other content | `locked` each; every call E1 | 0 |
| RV08 | after a revoke | `revoke`; reload `example` | `installed`; W03 is T1; a request that waited before is `not_pending` | — |
| RV09 | idempotent | `revoke` twice; `revoke` with nothing waiting | `ok` each | 0 |
| RV10 | **revoke racing approve** | one waiting; one thread approves, one revokes; 200 repetitions | either (`T-read` and reads 1) or (T3 and nothing of the message released); the number of `T-read` equals the number of results released | at most 1 per repetition |
| RV11 | many waiting | 16 `DR` waiting; `revoke` | 16 T3, all joined within a bound | 0 |
| RV12 | **nothing waits for a provider** | a read held in the gate; on other threads a search, then `revoke` | both complete while the gate is closed | — |
| RV13 | nothing waits for a preview either (added in review) | a read's preview held in the gate; `revoke`, or a reload of a policy that still asks | the change completes and another call is decided while the gate is closed; then T3 (`policy_changed`), and nothing was put before the owner | 0; previews 1 |
| RV14 | a reload spares what comes after it (added in review) | reads asked on eight threads while a policy that still asks is reloaded, 300 times | no request decided under the new revision is closed `policy_changed` | — |
| RV15 | a revocation leaves nothing waiting (added in review) | eight asked searches racing `revoke`, 300 times | none ends as `approval_timeout` | calls 0 |

## 7. The audit log (`tests/audit_log.rs`)

Written to memory through `audit::AuditLog<W>` with the manual clock.

| ID | Covers | Assertion |
| --- | --- | --- |
| L01 | the line | a scripted session's lines equal audit-log.md §7 byte for byte |
| L02 | one record per call | for each of: an allowed search; an approved read; denied by the owner; a timeout; no interface; revoked; policy changed; a grant expired; a failed preview; an invalid request; an unknown tool; denied by a rule; no matching rule; unsupported; permission missing; a provider failure; a suppressed result: the `decision`, `reason`, `outcome` and `error` of audit-log.md §6 |
| L03 | the other events | each event of audit-log.md §4 with its fields |
| L04 | the pseudonym | two connections give `local-1` and `local-2`, each constant; neither is a substring of anything sent, and nothing sent is in either |
| L05 | concurrency | 16 threads, 50 calls each: every line parses, `seq` runs 1 to n with no gap or repeat |
| L06 | the time | Unix 0; 951,782,400 (2000-02-29); 1,798,761,599 (2026-12-31T23:59:59Z); the clock's start |
| L07 | the bound | the longest rule identifier, revision, counters and identifiers give a line of at most 512 bytes |
| L08 | **a write fails** | a writer that fails: that call's reply is T3 with no result; the next calls are T3 with `calls` and `reads` unchanged; the diagnostic once |
| L09 | a write fails on an approved read | as L08: the reply holds no message, and the provider is not asked, because the approval could not be recorded |
| L10 | the closed set | every `audit::ReasonCode` is named in audit-log.md, and every `Reason::code()` of the core maps to one |
| L11 | the tool | an unknown name is `other`; `mail.send` is `mail.send` |
| L12 | what is not recorded | `server/discover`, `tools/list` and spec 005's E2, E4, E6 write nothing; a repeated-key refusal writes one `call` |
| L13 | separate from diagnostics | the diagnostics of the session are spec 005's closed set, and none is an audit line |
| L14 | appending | a log opened over existing bytes keeps them and continues after them |
| S01 | **the seeded scan** | audit-log.md §9 |

## 8. The owner's side (`tests/owner_console.rs`)

`control::Session` and `owner::run`, in process, with no socket.

| ID | Covers | Assertion |
| --- | --- | --- |
| OC01 | the greeting | the right key attaches; the reply names the device and the wait |
| OC02 | **no key, no entry** | a wrong key; a key one character short; `list` first; an empty line; an MCP request line: closed, nothing sent, nothing changed, one `owner_rejected` record each; the key is in no output |
| OC03 | one at a time | a second right greeting is `busy` and closed; the first still works |
| OC04 | strict words | upper case; two spaces; a trailing space; a second `hello`: `invalid`; a 257-byte line: closed |
| OC05 | identifiers | `a-01`, `a-`, `a-99999999999`, `b-1`: `invalid` |
| OC06 | `pending` | exactly the members of owner-interface.md §5, for a read and for a search |
| OC07 | `list` | each waiting request again, then the count |
| OC08 | `closed` | one line for each reason |
| OC09 | `revoke`, `reload` | the replies; a reload of a document containing the marker says `locked` and nothing else |
| OC10 | leaving | when the session ends, waiting requests are closed as unavailable and a new session can attach |
| OC11 | the display | a read and a search render exactly as owner-interface.md §6 |
| OC12 | **inert text** | for a subject, sender, claimed name, account and search text containing: `ESC [2J`; a carriage return and line feed; U+202E; U+200B; U+0000; `"`; `\`; a line feed followed by `  answer    approve a-9`; 400 letters: the expected escapes, and the display has exactly its ten lines |
| OC13 | what the owner types | each command sends its line; surrounding spaces are ignored; anything else prints `not a command; type help` and sends nothing; `help`; `quit` |
| OC14 | a service that misbehaves | a line that is not one of the contract's objects; an identifier outside its grammar: `(unreadable line from the service)`; `(invalid)` |
| OC15 | ending | the end of input: 0; the service's end closing: 74 and its line |
| OC16 | the whole loop | a service, a session and `owner::run` with the typed line `approve a-1`: the waiting read is served |

## 9. The executable (`tests/approvals_executable.rs`)

`cfg(unix)`, with spec 005's process rules. The owner's side is spoken by the test over the real
owner's endpoint with the real key file, using `sammy::owner`'s line encoder.

| ID | Covers | Assertion |
| --- | --- | --- |
| X16 | start | with `--audit`, `--bodies`, `--control`: `sammy: serving`; both sockets, the key file and the audit file exist with no group or other permission; a `service_started` record |
| X17 | **the approved read, compiled** | a read through the bridge; the test greets, receives `pending`, approves; the bridge's reply is `T-read`; the stop line says `provider_calls=1` |
| X18 | the wait, compiled | `--approval-wait 1`; a read nobody answers | T3 after a bounded wait; `provider_calls=0` |
| X19 | **revoke, compiled** | W03 served; `revoke`; W03 again | E1; a `revoked` record |
| X20 | reload, compiled | the test's own copy of the policy rewritten to revision 2; `reload` | `installed`; `mail.read` no longer listed |
| X21 | the audit file | after a session: every line parses; `call` records equal the calls made; no seeded marker |
| X22 | a bad audit file | group-readable: `sammy: audit file not restricted`, 73; a directory: `sammy: audit file cannot be opened`, 73; no `--audit`: usage, 64 |
| X23 | a restart | a second run on the same file keeps the first run's lines |
| X23 | a torn last line (added in review) | a run on a file whose last line was cut short leaves that line as it was and writes whole lines after it |
| X24 | **no terminal, no owner** | `sammy owner` with piped input: `sammy: owner terminal required`, 77; the service's audit file has no `owner_attached` and no `owner_rejected` |
| X25 | **the bridge is not an owner** | `sammy bridge --endpoint <the owner's endpoint>` given `approve a-1`, then an MCP request | nothing on its standard output; an `owner_rejected` record; the waiting read still waits |
| X26 | paths in the way | the owner's endpoint path exists; its key file exists: `sammy: control endpoint path exists`, 73; `--control` equal to `--endpoint`: usage |
| X27 | an orderly stop | both sockets and the key file are gone; the audit file remains and ends with `service_stopped` |
| X28 | usage | `--approval-wait` 0, 601, `abc`, twice; `owner` with no path, a stray word, `approve a-1`, `--endpoint` |
| X29 | a caller that leaves | the bridge is killed while its read waits; the owner hears `closed` with `caller_gone`; `approve` is `not_pending`; nothing is read; the service keeps serving and the next call is answered. *Amended by spec 011 (2026-12-27): the row was "the test approves; the service keeps serving". The rows of [spec 011's matrix](../../011-no-orphaned-work/contracts/scenario-matrix.md) add to it.* |
| X30 | not Unix | `cfg(not(unix))`: `serve` and `owner` report `sammy: unsupported on this platform`, 69 |

By hand, not automated (quickstart.md §5): `sammy owner` on a real terminal.

## 10. The independent client (`experiments/mcp/probe`)

| ID | Covers | Assertion |
| --- | --- | --- |
| H9 | two tools | the list holds `mail.search` then `mail.read`, each schema equal to the probe's own copy |
| H10 | `mail.read` from outside | `A06` with search arguments: `invalid_request`, `unknown_field`; a proper read with no owner's interface: `denied` |
| H11 | counts and text | the stop line's count equals the served calls; no body and no forbidden text in the transcript or the diagnostics; the transcript is reproduced byte for byte twice |

## 11. Structure

| ID | Check | Where |
| --- | --- | --- |
| D6 | no file under `src/mcp/` names `OwnerPort`, `owner_port`, `crate::control`, `crate::owner` or `crate::approvals` | `tests/independence.rs` |
| D7 | `src/bridge.rs` names none of them, nor `audit` | the same |
| D8 | `IsTerminal` is named in `src/main.rs` and nowhere else under `src/`; `owner::run` is called from `src/main.rs` only | the same |
| D9 | only files under `src/endpoint/` name `std::os`, `urandom` or the `.key` suffix; the root has exactly four dependencies; `cfg(` is in one file | the same |
| D1 (spec 004) | the core lists no dependency and names no clock, thread, file or operating-system interface | `crates/sammy-core/tests/independence.rs`, unchanged |
| CF-17 to CF-26 | the compile failures of core-grants.md §7 | documentation tests |

## 12. Invariants, asserted across the rows above

| ID | Invariant |
| --- | --- |
| J1 | In every row whose reply is T2, T3, E1, E3 or `T-um` from a preview, `reads` did not change |
| J2 | No error reply, diagnostic or audit record of any row contains the marker or forbidden text |
| J3 | The provider's store after each test equals its store before; the fixture files' bytes are unchanged |
| J4 | Every `tools/call` of every row that names a tool has exactly one `call` record |
| J5 | In every row, the number of `T-read` replies is at most the number of approvals that were applied plus the reads allowed outright |
| J6 | No test sleeps for a fixed time: a test waits on a thread's end, a gate, a line or the registry's state |

## 13. Rows of earlier specs that change (research R19)

| Row | Was | Is |
| --- | --- | --- |
| spec 005 W02 | exactly one tool | R01 |
| spec 005 W09 | `mail.read` byte-identical to an unknown tool | R10 |
| spec 005 X-rows on usage | the usage text and options of spec 005 | X28 and the text of owner-interface.md §3; every `serve` in a test gains `--audit` |
| spec 005 `A06`, H-rows on the list | unknown tool; one tool | H9, H10 |
| spec 004 M16 and the rows with `Op("mail.read")` | `operation_unavailable` | regenerated from the engine's observed answers |

## 14. Breakages (research R23)

Each is made, seen to fail the rows named, and reverted. None is committed.

| ID | Breakage | Must fail |
| --- | --- | --- |
| B13 | (corrected: a `Grant` is not `Clone`, so it cannot be handed out and also kept) `Registry::approve` reports success for an entry already approved | Q05 |
| B14 | `Engine::redeem` skips the expiry comparison | K14, K15, Q13 |
| B15 | `Engine::redeem` skips the comparison with the call | K16 to K19 |
| B16 | `Registry::approve` accepts an entry whose deadline has passed | the Q10 test in which nothing else looks at the entry (the matrix rows Q10 and Q17 do not fail: the waiting thread has closed the entry first) |
| B17 | `Dispatch::run` skips the recheck after the provider returns | K29, K30, RV03, RV04 |
| B18 | `revoke` does not close waiting entries | RV01, RV11 |
| B19 | (corrected: `Record::tool` is a closed enum) a record gains a text member holding the name as sent | S01, L01, L11 |
| B20 | `main` runs the owner's command without the terminal check | X24 |
| B21 | `control::Session` treats a missing greeting as accepted | OC02, X25 |
| B22 | `MemoryProvider::read` looks the identifier up in every mailbox | G9, R13, R14 |
