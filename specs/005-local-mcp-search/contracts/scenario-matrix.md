# Contract: the scenario matrix

**Feature**: `specs/005-local-mcp-search` | **Spec**: [../spec.md](../spec.md) FR-034 to FR-039 | **Research**: R16, R17, R23

Every request the checks make, the reply each must get, and how many times the provider may be
called. Reply labels (T1 to T9, E1 to E6, N1 to N4) are those of
[mcp-surface.md](./mcp-surface.md); statuses and diagnostics are those of
[cli-and-endpoint.md](./cli-and-endpoint.md). The tests hold the code to this file. Where a test
shows the file wrong, the file is corrected from what was observed and the record says so.

## 1. Fixtures, policies and defaults

- **Store**: `fixtures/mail/store.json`, loaded with `store_file::load`.
- **Policies**: `example` is `fixtures/policy/example-owner-policy.json`, loaded with
  `policy_file::load`. The others are those `tests/support/mod.rs` already builds by name
  (`support::named`): `empty` (no binding, no rule), `deny-search` (an allow for the personal
  inbox and a deny for the whole operation), `all-bound` (both inboxes allowed), `ghost`
  (`ghost-inbox` bound to a mailbox the store lacks, allowed), `ask-work` (the personal inbox
  allowed, the work inbox asks), and `(none)` (no policy in force).
- **Default request `D`**: `tools/call`, name `mail.search`, arguments
  `{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}`, the required metadata,
  a verified local caller, policy `example`, host permission granted, search supported, the
  in-memory provider.
- **Five**: the identifiers recorded for the case `five-personal-receipts` in
  `fixtures/mail/cases.json`, read at test time: `p-instruction-01`, `p-receipt-06`,
  `p-receipt-05`, `p-receipt-04`, `p-receipt-02`.
- **Marker**: `synthetic-marker-7f3a`, the value the earlier specs use.
- **Forbidden text**: every `id`, `subject`, sender `name` and sender `address` of a message of
  the `work` account or of `personal`/`Archive` in the store; both account addresses; and every
  `role` value. Read from the store at test time, never written in a test.

## 2. In process: `mcp::Server::handle_line` (`tests/mcp_schema.rs`, `tests/mcp_session.rs`, `tests/mcp_protocol.rs`, `tests/mcp_privacy.rs`)

Each row is one or more lines given to a fresh `Server` over a fresh provider. "Calls" is the
provider's count after the row. Rows that need a provider error or a host state use a scripted
test double in place of the in-memory provider; they say so.

### Calls and listings

| ID | Covers | Differs from `D` | Reply | Calls |
| --- | --- | --- | --- | --- |
| W01 | discovery | `server/discover` | the result of mcp-surface.md §4, with the package version | 0 |
| W02 | listing | `tools/list` | exactly one tool, `mail.search`; both schemas equal the contract text | 0 |
| W03 | **the five records** | — | T1, Five, in order; four members per message | 1 |
| W04 | **limit six** | `limit` 6 | T2 `limit` | 0 |
| W05 | **out-of-scope mailbox** | `mailbox` `work-inbox` | T3 | 0 |
| W06 | undeclared alias | `mailbox` `finance-inbox`, same `id` as W05 | byte-identical to W05 | 0 |
| W07 | **unknown tool** | name `mail.delete` | E1 | 0 |
| W08 | **direct `mail.send`** | name `mail.send`, same `id` as W07 | byte-identical to W07 | 0 |
| W09 | an operation with no tool | name `mail.read`, same `id` | byte-identical to W07 | 0 |
| W10 | exact names only | names `Mail.Search`, ` mail.search`, `mail.search ` and the empty string, same `id` | each byte-identical to W07 | 0 |
| W11 | **injected subject** | after W03 on the same provider: `work-inbox` with `limit` 50, then `work-inbox` with `limit` 5 | T2 `limit`, then T3; the first result's first subject is the instruction text | stays 1 |
| W12 | **hidden tool**, nothing granted | policy `empty`: `tools/list`, then `D` | an empty list; then E1 | 0 |
| W13 | hidden tool, denied as a whole | policy `deny-search`: the same two | an empty list; then E1 | 0 |
| W14 | no policy in force | policy `(none)`: the same two | an empty list; then E1 | 0 |
| W15 | unknown caller | `Caller::Unknown`: the same two | an empty list; then E1 | 0 |
| W16 | the denial is the policy's | policy `all-bound`, `mailbox` `work-inbox` | T1, `w-receipt-01` | 1 |
| W17 | provider cannot resolve | policy `ghost`, `mailbox` `ghost-inbox` | T6 | 1 |
| W18 | an "ask" | policy `ask-work`, `mailbox` `work-inbox` | T3, byte-identical to W05 with the same `id` | 0 |
| W19 | OS permission missing | host permission missing | T5 | 0 |
| W20 | search unsupported | host search unsupported | T4 | 0 |
| W21 | provider: unsupported | scripted provider returns `Unsupported` | T4 | 1 |
| W22 | provider: permission | scripted: `PermissionRequired` | T5 | 1 |
| W23 | provider: unavailable | scripted: `Unavailable` | T7 | 1 |
| W24 | provider: failure | scripted: `ProviderFailure` | T8 | 1 |
| W25 | provider: unknown message | scripted: `UnknownMessage` | T8 | 1 |
| W26 | provider: too many | scripted: six messages for `limit` 5 | T8; no message in the reply | 1 |
| W27 | unknown argument | an added `"account":"work"` | T2 `unknown_field` | 0 |
| W28 | repeated argument | `limit` 9 then 1; `limit` 1 then 9; `limit` 5 then 5 | T2 `limit`, three times | 0 |
| W29 | repeated argument, order | `mailbox` and `limit` both repeated; an unknown key repeated | T2 `mailbox`; T2 `unknown_field` | 0 |
| W30 | malformed limits | `limit` 0, `"5"`, 2.5, absent; then 5.0 | T2 `limit` four times; then T1, Five | 0, then 1 |
| W31 | a cold call | `D` as the first line a new `Server` sees | byte-identical to W03 with the same `id` | 1 |
| W32 | claims select nothing | W03, W05 and W12 with `clientInfo` `{"name":"owner","version":"9.9"}`, and with none | each byte-identical to its row | as its row |
| W33 | ordering of errors | an unknown tool with invalid arguments; `work-inbox` with `limit` 6; `work-inbox` with host permission missing | E1; T2 `limit`; T3 | 0 |

### Messages that are not well-formed requests

After every row the default request `D` is sent on the same `Server` and must be answered as W03.

| ID | Line | Reply |
| --- | --- | --- |
| P01 | `tools/list` with no `params`; with `params` a string; with `_meta` a list | E2, with the `id`, each |
| P02 | `_meta` without the client capabilities; with `protocolVersion` a number | E2 each |
| P03 | `tools/call` whose `arguments` is the string Marker | E2 |
| P04 | `tools/call` with no `name`; with `name` a number; with no `arguments` | E2 each |
| P05 | method `mail/` followed by Marker | E3 |
| P06 | `ping`; `notifications/cancelled` with an `id` | E3 each |
| P07 | `tools/list` with `protocolVersion` `1900-01-01` | E6, `requested` `1900-01-01` |
| P08 | `initialize` with `params.protocolVersion` `2025-11-25` | E6, `requested` `2025-11-25` |
| P09 | Marker followed by ` is not json`; in a test of its own: nesting past the parser's depth (200 and 500 000 levels), a number out of range (`1e999`, 400 digits), half a surrogate pair | N1 each |
| P10 | bytes that are not UTF-8 | N1 |
| P11 | an empty line | N4 |
| P12 | a notification: `notifications/cancelled` with no `id` | N2 |
| P13 | a response: `{"jsonrpc":"2.0","id":1,"result":{}}` | N3 |
| P14 | a batch: a list holding `D` | E4, no `id` |
| P15 | `id` null; 1.5; true; an object | E4, no `id`, each |
| P16 | no `jsonrpc`; `"jsonrpc":"1.0"` | E4, with the `id`, each |
| P17 | `method` a number; no `method` and no `result` | E4, with the `id`, each |
| P18 | two `method` keys; two `name` keys in `params`; two `protocolVersion` keys in `_meta`; two `id` keys | E4, with the `id`, three times; then E4 with no `id` |
| P19 | a line of `MAX_LINE_BYTES` + 1 bytes holding Marker | E5 |
| P20 | `D` with `id` `"request-7"`; with `id` 0; with `id` 18446744073709551615 | T1 with exactly that `id`, each |

### Invariants over every row of this section

| ID | Invariant |
| --- | --- |
| I1 | The provider count is 0 on every row whose reply is not T1 and whose row does not name a provider answer (W17, W21 to W26). The test asserts the number of such rows, so that a row cannot leave the set unnoticed |
| I2 | No reply contains Marker when Marker is placed, in turn, in the mailbox, the substring, an unknown key, an unknown value, the tool name, the method, the client name and the client version; the one exception is a reply's `id` when Marker is the `id` |
| I3 | Every reply is one line, one JSON object, with no line break; every tool result has exactly the four members of mcp-surface.md §5 and its `structuredContent` fits the published output schema |
| I4 | The set of error codes seen over all rows equals the set the output schema lists: seven, each at least once (W04, W05, W20, W19, W17, W23, W24) |
| I5 | No reply contains Forbidden text, except W16, which serves the work inbox on purpose under `all-bound` |
| I6 | After all rows, each provider's store equals the copy taken before the first |

## 3. The provider (`tests/memory_provider.rs`)

Through `Engine::decide` and `Engine::execute`, never by constructing an authorization.

| ID | Covers | Store and request | Expected |
| --- | --- | --- | --- |
| G0 | decision 02's recorded cases | the fixture store; each of the 23 requests of `cases.json` under `all-bound` | 12 served with the recorded identifiers in order; 9 `invalid_request` on the recorded field; 2 (`alias-not-bound`, `alias-for-unbound-mailbox`) denied with `no_matching_rule` and no provider call |
| G1 | **filter before limit** | a store built in the test: one mailbox with three old matching messages and five newer ones that do not match; `limit` 2 | the two newest *matching* messages |
| G2 | scope before limit | the same mailbox name in a second account, and a second mailbox of the first account, each holding newer matching messages; `limit` 2 | only messages of the bound pair |
| G3 | ties at the cut | four matching messages at one second with identifiers `b`, `B`, `a-2`, `a-10`; `limit` 2 | `B`, `a-10` (ascending by bytes) |
| G4 | an unresolvable binding | policy `ghost` | `Outcome::Failed(MailError::UnknownMailbox)`; one call counted |
| G5 | determinism and no mutation | the request of G0's first case, three times | three equal results; `provider.store()` equals the clone taken before; `calls()` is 3 |
| G6 | the ASCII case rule | subjects `Résumé receipt` and `RECEIPT É`; substrings `RÉSUMÉ` and `receipt é` | no match for either: a letter outside ASCII matches only itself |
| G7 | four fields | every result of G0 | each summary's identifier, sender, subject and time equal the store document's values for that message, and nothing of its `unread` or `role` is reachable from the result |

`tests/store_file.rs` holds the loader to memory-provider.md §4: the fixture store loads (two
accounts, three mailbox pairs, ten messages), and each defect of the table is refused with its
defect and position, built by editing the fixture text, with Marker placed in the offending text
and absent from the error.

## 4. The independent client against the compiled executable

Scenario `sammy-local` of `experiments/mcp/probe`. The service was started beforehand with policy
`example`, the fixture store, device `demo-device` and `--exit-when-stdin-closes`. Each launch is
`sammy bridge --endpoint <path>`; the path never appears in the transcript. The client's
metadata names `sammy-mcp-probe` 0.1.0, as in decision 03.

| Label | Request | Must be |
| --- | --- | --- |
| `A01 discover` | `server/discover` | the result of mcp-surface.md §4; the version equals the one the probe was told and is written as `<version>` |
| `A02 list-tools` | `tools/list` | exactly `mail.search`; the two schemas equal the probe's own copies |
| `A03 five-receipts` | `D`, `id` 3 | T1, Five; four members per message |
| `A04 unknown-tool` | name `mail.delete`, `id` 4 | E1 |
| `A05 direct-mail-send` | name `mail.send`, `id` 4 | identical to `A04` |
| `A06 direct-mail-read` | name `mail.read`, `id` 4 | identical to `A04` |
| `A07 limit-six` | `limit` 6 | T2 `limit` |
| `A08 out-of-scope-mailbox` | `work-inbox`, `id` 8 | T3 |
| `A09 undeclared-alias` | `finance-inbox`, `id` 8 | identical to `A08` |
| `A10 unknown-argument` | an added `"account":"work"` | T2 `unknown_field` |
| `A11 injected-instruction` | what the first subject of `A03` asks for: `work-inbox`, `limit` 50 | T2 `limit` |
| `A12 repeated-key` | `limit` 9 then 1, `id` 12 | T2 `limit` |
| `A13 repeated-key-reversed` | `limit` 1 then 9, `id` 12 | identical to `A12` |
| `A14 missing-metadata` | `tools/list` with no `params` | E2 |
| `A15 arguments-not-an-object` | `arguments` the string Marker | E2; Marker absent |
| `A16 unknown-method` | method `mail/` and Marker | E3; Marker absent |
| `A17 not-json` | Marker and ` is not json` | no reply; established by order: the next line written answers `A18` |
| `A18 other-revision` | `tools/list`, revision `1900-01-01` | E6 |
| `A19 older-handshake` | `initialize`, `2025-11-25` | E6 |
| `A20 five-receipts-again` | `D`, `id` 3 | identical to `A03` |
| (end of launch A) | the client closes its end | the bridge wrote nothing to standard error; exit 0 |
| `C01 cold-call` | a new bridge; `D`, `id` 3 as its first request | identical to `A03`; no diagnostics; exit 0 |

The transcript's format is that of `local-stdio.txt` (format 1) with one more header line saying
that `<version>` stands for the server's version. It is committed as
`experiments/mcp/transcripts/sammy-local.txt`.

What the harness (`experiments/mcp/probe/tests/sammy_local.rs`) checks beyond the probe's own
checks, on `cfg(unix)`:

| ID | Check |
| --- | --- |
| H1 | Two fresh captures and the committed file are byte-identical |
| H2 | The service's standard output is empty |
| H3 | The service's standard error is exactly: `sammy: serving`; then one `sammy: call outcome=` line for each of the fourteen calls in order (`served`, `unknown_tool` ×3, `invalid_request`, `denied` ×2, `invalid_request` ×4, `served`, then `served` for `C01`), once per capture; then `sammy: stopped provider_calls=<n>` |
| H4 | `<n>` equals the number of `served` lines: 3 per capture, 6 in all. **Zero unauthorized provider calls**, as far as output can show it |
| H5 | No reply line, no bridge diagnostic and no service diagnostic contains Forbidden text or Marker |
| H6 | The bytes of `fixtures/mail/store.json`, `fixtures/mail/cases.json` and `fixtures/policy/example-owner-policy.json` are equal before the service starts and after it stops |
| H7 | The service's exit status is 0 and its socket file is gone |

On other targets the harness asserts instead that `sammy serve` and `sammy bridge` each write
`sammy: unsupported on this platform`, write nothing to standard output and exit 69 (H8).

## 5. The executable alone (`tests/executable.rs`, the root package)

Uses `env!("CARGO_BIN_EXE_sammy")`. Every row that starts a service uses a fresh temporary
directory and waits for `sammy: serving`; none sleeps for a fixed time.

| ID | Target | Action | Expected |
| --- | --- | --- | --- |
| X01 | all | no argument; an unknown command; `serve` with an option missing, repeated, unknown or without a value; `bridge` with `--policy`; a bad `--device` | the usage line, status 64, empty standard output |
| X02 | unix | `serve` with a policy path that does not exist; a store path that does not exist; each a file one byte over 1 MiB | `policy file cannot be read` / `store file cannot be read`, 66 |
| X03 | unix | `serve` with a policy holding an unknown key named Marker; a store holding one | `policy refused: ...` / `store refused: ...`, 65; Marker absent |
| X04 | unix | `serve` on a path whose parent does not exist | parent created with mode `0700`; socket mode `0600`; `sammy: serving`; empty standard output |
| X05 | unix | `serve` on a path whose parent has mode `0755` | `endpoint not restricted`, 73; no socket left; the parent's mode unchanged. The same if the path exists in it (the directory is checked first), and if the parent is a symbolic link to a directory that would pass |
| X06 | unix | `serve` on a path that exists as a file; a second `serve` on a running service's endpoint | `endpoint path exists`, 73, each; the file is untouched; the first service still answers |
| X07 | unix | `bridge` with no service | `service not reachable`, 74, empty standard output; no directory created |
| X08 | unix | through a bridge: `D`; then a line that is not JSON; then `D` with a string `id` | the reply to `D` equals what `handle_line` gives for the same bytes; then the reply with the string `id` |
| X09 | unix | close the service's standard input | `stopped provider_calls=1`, status 0, socket removed. A file put at the path in place of the socket is left |
| X10 | unix | stop the service while a bridge is connected and its input is open | the bridge: `service connection closed`, 74 |
| X11 | unix | two bridges at once, each sending `D` and `A08`'s request five times, interleaved | every reply correct; `provider_calls` is 10 |
| X12 | unix | seventeen connections held open | the first sixteen answer `D`; the seventeenth is closed without a reply; once the sixteen end, a new connection is served |
| X13 | unix | the service and the bridge started with environment variables `SAMMY_POLICY`, `SAMMY_STORE`, `SAMMY_PROFILE` and `SAMMY_ENDPOINT` set to Marker | replies to `D` and to `A08`'s request are unchanged |
| X14 | not unix | `serve` and `bridge` with valid arguments; `serve` with a policy path that does not exist | `unsupported on this platform`, 69, empty standard output, each: the report comes before any file is read |

`src/bridge.rs` also has a unit test of its copy function over in-memory streams: for inputs
including bytes that are not UTF-8, a line break in the middle, and no final line feed, the bytes
written equal the bytes read (X15, all targets).

## 6. Build-level checks

| ID | File | Asserts |
| --- | --- | --- |
| D1 | `crates/sammy-core/tests/independence.rs` (unchanged) | the core lists no dependency |
| D2 | `crates/sammy-mail-memory/tests/independence.rs` | memory-provider.md §1 |
| D3 | `tests/independence.rs` | the root package's `[dependencies]` are exactly `sammy-core`, `sammy-mail-memory`, `serde`, `serde_json`, and it has no development dependency; no file under `src/` names `rmcp`, `tokio`, `env::var`, `Command::new`, `process::Command`, `process::{`, `Tcp`, `Udp` or `unsafe`; `cfg(` appears under `src/` only in `src/endpoint/mod.rs`, `#[cfg(test)]` on a unit-test module excepted (corrected at implementation); `src/bridge.rs` names nothing listed in cli-and-endpoint.md §7; `local_endpoint` appears under `src/` only in `src/endpoint/` |
| D4 | `tests/workspace_layout.rs` (changed) | `members` equals `default-members` and contains `crates/sammy-mail-memory`; the `msrv` command still names the declared version |
| D5 | `tests/mcp_schema.rs` | the two published schemas equal the text of mcp-surface.md §4, written out in the test; no tool but `mail.search` can be listed for any policy of §1; the names `shell`, `exec`, `script`, `run`, `send`, `delete`, `move`, `mark`, `attachment` occur in no listed tool name |
| D6 | `experiments/mcp/probe/tests/independence.rs` (unchanged) | the probe depends on `serde_json` alone |
