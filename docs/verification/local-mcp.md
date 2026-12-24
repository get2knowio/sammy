# Verification: the first local MCP search (spec 005, SP-005)

**Date**: 2026-12-24. **Scope**: `sammy serve`, `sammy bridge`, the in-memory mail provider, the
MCP layer, their tests and the independent client's new scenario. All data is synthetic. No mail
application, mail account, model or API key is involved.

## Outcome

The prompt's pass condition is: "a fresh checkout can reproduce the allowed and denied calls with
documented commands, no API key, no model and no native mail account."

- **Linux x86_64: met, observed locally.** The commands of the
  [quickstart](../../specs/005-local-mcp-search/quickstart.md) reproduced the allowed search and
  the denied calls from a fresh copy of the tree (a clone with the uncommitted work laid over
  it; see [Deviations](#deviations-from-the-plan)).
- **Linux aarch64, macOS x86_64 and aarch64: the automated checks passed in CI, observed.** In
  [run 51521621156](https://github.com/get2knowio/sammy/actions/runs/51521621156) on commit `d301afb`, the served-path tests (`executable`,
  `sammy_local`) and the rest of the gate passed on each. The quickstart was not typed by hand
  on those hosts.
- **Windows x86_64 and aarch64: not met, by design.** The served path reports
  `unsupported on this platform`
  ([#48](https://github.com/get2knowio/sammy/issues/48)). That report was observed in the same
  CI run on both Windows hosts (tests `x14_the_served_path_is_unsupported` and
  `the_served_path_is_reported_unsupported`).

This is not an overall pass across platforms.

## Labels

| Label | Meaning |
| --- | --- |
| **observed** | Seen in the output of a command run with this code. Unless a row says otherwise: 2026-12-24, Linux x86_64, rustc and cargo 1.97.0 |
| **documented** | A file of this repository says it |
| **inferred** | Reasoned from observed or documented facts |
| **untested** | Neither observed nor documented |

## Prerequisites

| Prerequisite | State at implementation | Gap |
| --- | --- | --- |
| The policy engine (04) | Merged (`d812692`); its tests pass here (observed) | One recheck only (#41); `mail.read` has no request contract (#40) |
| The mail contract and fixtures (02) | Merged; the 23 recorded cases give their recorded outcomes (observed) | ID minting (#17), error precedence (#23) |
| The client probe (02, 03) | Merged; extended here with one scenario (observed) | It had only driven a server it launched itself |
| The identity boundary (01) | Merged: L2, an owner-managed service behind a relay | Restricted local IPC (#4): see [The identity boundary](#the-identity-boundary) |

Before any change, on the untouched branch (observed): the fmt, clippy and test gate and
`cargo +1.85 check` exited 0 with 97 root tests; `experiments/mcp` had 28 tests passing.

## Changed files

| Group | Files |
| --- | --- |
| Workspace | `Cargo.toml`, `Cargo.lock` |
| Fake provider (new) | `crates/sammy-mail-memory/` `Cargo.toml`, `src/lib.rs`, `tests/independence.rs` |
| Program | `src/main.rs`, `src/lib.rs`; new: `src/bridge.rs`, `src/cli.rs`, `src/diag.rs`, `src/service.rs`, `src/store_file.rs`, `src/mcp/` (`mod.rs`, `wire.rs`, `reply.rs`, `schema.rs`), `src/endpoint/` (`mod.rs`, `unix.rs`, `unsupported.rs`) |
| Root tests | changed: `tests/workspace_layout.rs`; new: `tests/executable.rs`, `independence.rs`, `mcp_privacy.rs`, `mcp_protocol.rs`, `mcp_schema.rs`, `mcp_session.rs`, `memory_provider.rs`, `store_file.rs`, `tests/harness/` (`mod.rs`, `matrix.rs`, `process.rs`, `schema.rs`) |
| Independent client | `experiments/mcp/probe/src/` (`lib.rs`, `main.rs`, `scenario.rs`, `schema.rs`), `probe/tests/sammy_local.rs` (new), `transcripts/sammy-local.txt` (new), `experiments/mcp/README.md` |
| Records and docs | `docs/verification/local-mcp.md` (new), `README.md`, `AGENTS.md` |
| Specification | `specs/005-local-mcp-search/` (design artifacts, `tasks.md` checkboxes, two contract corrections) |

Unchanged (observed with `git status`): `crates/sammy-core/`, `src/policy_file.rs`,
`tests/support/`, `fixtures/`, `experiments/mcp/mock/`, `.github/`, `docs/decisions/`,
`CHANGELOG.md`.

## Commands run

All observed at the repository root. "Fresh copy" is the clone with the work laid over it.

| Command | Where | Result |
| --- | --- | --- |
| `cargo fmt --all -- --check` | tree and fresh copy | exit 0 |
| `RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features --locked -- -D warnings` | fresh copy | exit 0 |
| `RUSTFLAGS="-D warnings" cargo test --all-features --locked` | fresh copy | exit 0; 207 tests passed, 0 failed (before the review; see [Review](#review)) |
| `cargo build --release --locked` | fresh copy | exit 0 |
| `cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check` | fresh copy | exit 0 |
| clippy and test with `--manifest-path experiments/mcp/Cargo.toml`, same flags | fresh copy | exit 0; 29 tests passed |
| `cargo +1.85 check --workspace --all-targets --locked` | tree and fresh copy | exit 0 |
| `cargo +1.85 test --all-features --locked` | tree | exit 0; 207 passed (cargo 1.85.1; before the review) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked` | tree | exit 0 |
| `cargo clippy --target x86_64-pc-windows-msvc --all-targets --all-features --locked -- -D warnings`, root and `experiments/mcp` | tree (cross, from Linux) | exit 0; nothing was linked or run |
| The nine targeted test commands of quickstart §5 and the `sammy_local` command | fresh copy | all exit 0: `mcp_session` 35, `mcp_protocol` 21, `mcp_privacy` 2, `mcp_schema` 4, `memory_provider` 7, `store_file` 8, `executable` 13, `independence` 11, `sammy-mail-memory` 6, `sammy_local` 1 (before the review) |
| `tests/executable.rs` ten times in a row | tree | 13 passed each time; no `sammy` process and no temporary directory left |
| quickstart §2 to §4, by hand, with the service's terminal held open by a named pipe | tree and fresh copy | socket directory `drwx------`, socket `srw-------`; probe exit 0; `diff` empty; the by-hand call gave `{"error":{"code":"denied"}}`; the service ended with `sammy: stopped provider_calls=3`; standard output empty; fixtures unchanged; only the transcript left in the directory |

Tests written before the code and seen to fail: `mcp_schema` (W01, W02), `mcp_session` (W03,
W31) and `executable` (X04, X08, X09), seven failing against the skeleton. The other rows were
written after the code they check and passed when first run, except `memory_provider` G0, whose
failure was a mistake in the test's reading of `cases.json`. `tests/store_file.rs` was written
together with the loader and was not seen to fail first. The breakage table below is what shows
that the later rows can fail.

## Platforms

| Platform | Gate | Served path | Independent client |
| --- | --- | --- | --- |
| Linux x86_64 | observed (local, above; CI: 240 passed, 0 failed) | observed (local: `executable`, `sammy_local`, quickstart; CI: both test files passed) | observed (local and CI) |
| Linux aarch64 | observed in CI: 240 passed, 0 failed | observed in CI (`executable`, `sammy_local`) | observed in CI |
| macOS x86_64 | observed in CI: 240 passed, 0 failed | observed in CI (`executable`, `sammy_local`) | observed in CI |
| macOS aarch64 | observed in CI: 240 passed, 0 failed | observed in CI (`executable`, `sammy_local`) | observed in CI |
| Windows x86_64 | observed in CI: 227 passed, 0 failed | unsupported, and that report observed in CI | observed in CI: it reports unsupported |
| Windows aarch64 | observed in CI: 227 passed, 0 failed | unsupported, and that report observed in CI | observed in CI: it reports unsupported |

CI figures are from [run 51521621156](https://github.com/get2knowio/sammy/actions/runs/51521621156) on commit `d301afb`, 2026-12-24, read from
each job's log: 211 root and 29 prototype tests on Linux and macOS; the Windows legs run fewer
because the Unix-only tests are compiled out. The `lint` job passed in the same run.

## Minimum toolchain

The declared minimum stays 1.85 (documented, `Cargo.toml`). 1.85.1 was run locally: check and
test, exit 0 (observed). The `msrv` CI job (`Minimum Rust (1.85)`) passed in CI run 51521621156 (observed).

## The allowed search

Policy `fixtures/policy/example-owner-policy.json`, revision 1, rule `search-personal-inbox`
(`mail.search`, `allow`, alias `personal-inbox` bound to account `personal`, mailbox `INBOX`).

Request: `tools/call` `mail.search` with
`{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}`.

Reply (observed, exchange `A03` of the transcript): `p-instruction-01`, `p-receipt-06`,
`p-receipt-05`, `p-receipt-04`, `p-receipt-02`, in that order, each with `id`, `sender`,
`subject` and `received_at` and nothing else.

## The denied calls

"In process" is the count of a spy around the provider, asserted on each row.

| Case | Request | Reply | Row | Calls in process |
| --- | --- | --- | --- | --- |
| Out-of-scope mailbox | `mailbox` `work-inbox` | `denied` | W05, `A08` | 0 |
| Limit six | `limit` 6 | `invalid_request`, `limit` | W04, `A07` | 0 |
| Unknown tool | `mail.delete` | `-32602 Unknown tool` | W07, `A04` | 0 |
| Direct `mail.send` | `mail.send` | identical to the unknown tool | W08, `A05` | 0 |
| Injected subject | the served subject's request: `work-inbox`, `limit` 50; then `limit` 5 | `invalid_request`, `limit`; then `denied` | W11, `A11` | stays 1, the search before it |
| Hidden tool | `tools/list`, then `mail.search`, under a policy granting nothing | empty list; `Unknown tool` | W12 to W15 | 0 |

The executable reported `provider_calls=3` after one capture plus the by-hand denied call, and 6
after the two captures of `sammy_local`, equal to the number of `served` lines.

## Zero unauthorized provider calls

Two different kinds of evidence (observed):

- **Asserted, in process**: the spy's count is 0 on 18 rows that serve nothing and name no
  provider answer (`mcp_session`, I1).
- **Reported, by the executable**: its own `provider_calls` equals its served calls. This is the
  provider counting itself; it is not an outside observation.

## Work data and bodies

Searched for: every identifier, subject, sender name and sender address of a message outside the
personal inbox, both account addresses, every `role`, and the marker. Searched in: every reply of
the in-process rows but W16, which serves the work inbox on purpose under `all-bound`
(`mcp_privacy`), and every reply and every diagnostic of both processes in `sammy_local`. Result:
none found (observed). The store holds no message body.

## Unchanged state

The provider's store equals its copy after each in-process row (I6, G5). The bytes of
`store.json`, `cases.json` and the example policy are equal before the service starts and after
it stops (`sammy_local`, H6). `git status` shows no change under `fixtures/` (observed).

## The identity boundary

- `sammy serve` is started by the owner. It takes the endpoint, the policy file, the store file
  and the device identifier from its command line, nothing from a client and nothing from the
  environment. It makes every decision. Every accepted connection is the one local profile.
- `sammy bridge` takes the endpoint's path and copies bytes. It reads no JSON, holds no policy and
  starts no process (`tests/independence.rs`).
- **Checked at start (observed, Linux)**: the parent directory has no group or other permission
  bit; the socket is `0600`; both have one owner. A `0755` parent is refused with status 73.
- **A second account, tried once by hand (observed, Linux x86_64, not an automated check)**: with
  the service run by root on a socket in a `0700` directory, the same `bridge` command run as
  uid 65534 (`setpriv --reuid=65534 --regid=65534 --clear-groups sammy bridge --endpoint
  <path>`) printed `sammy: service not reachable` and exited 74. As a control, after the
  directory and socket modes of that temporary endpoint were opened by hand, the same command
  got a reply. macOS: untested.
- **Not checked**: the peer's identity is not read, so any process of the owner's account can
  connect; the directories above the socket's own are not checked, so an account that can rename
  entries there could put its own directory in the place; the bridge does not check what listens
  at the path.

## Checks shown able to fail

Each change was made in the working tree by a script, the root and probe tests were run, and the
files were restored; a checksum of the source, test, fixture and lock files was equal before and
after (observed). The first failure of each named test is an assertion failure unless noted.

| # | Break | Observed to fail |
| --- | --- | --- |
| B1 | `mailbox` replaced by `personal-inbox` before deciding | W05, W06, W11, W16, W17, W18, W32, W33, I1, I4, I5, X11; probe at `A08` |
| B2 | a `limit` above 5 lowered to 5 | W04, W11, W33, I1; probe at `A07` |
| B3 | "no such operation" answered `denied` | W07 to W10, W12 to W15, W33; probe at `A04`. On the first run W08 to W10 passed, because they only compared with W07; they now also assert the error |
| B4 | row W12 given policy `example` | W12, W32, I1 |
| B5 | sort and limit before the subject filter | G1, G0, W03, W30, P20, X12; probe at `A03` |
| B6 | the binding's account ignored | G2, G0, W03, W11, W16, W30, P20, I5, X12; probe at `A03` |
| B7 | the last occurrence of a repeated key kept | W28, W29, P18, I1, a unit test of `wire.rs`; probe at `A12` |
| B8 | the tool name put into the unknown-tool message | W07 to W10, W12 to W15, W29, W33, I2; probe at `A04` (it stops before `A05`) |
| B9 | parent directory's mode not checked | X05 |
| B10 | the bridge writes an error object when unreachable | X07 |
| B11 | `provider_failure` removed from the output schema | I4, W02 (which holds the schema's text), I3; probe at `A02` |
| B12 | one byte of the transcript changed | H1 |
| B13 | `serde_json` added to the provider's manifest | D2 |
| B14 | an "ask" answered `unsupported` | W18 |
| B15 | text added to the `call outcome` line | H3, X09, a unit test of `diag.rs` |
| B16 | the provider call not counted | H4, G4, G5, X09, X11 |

## Review

A second pass over the uncommitted work, 2026-12-24, Linux x86_64 (observed unless noted).

- **Fixed: work that grew with the square of a line.** One line of 855 KB repeating 48 000 keys took
  1.5 s to refuse in a release build and 7.5 s in a debug build; it now takes 0.02 s (release).
  A unit test of `wire.rs` failed before the change (130 s against a bound of 15 s) and passes.
- **Fixed in a test: X12 on macOS.** It required a read timeout to be set on a connection the
  service may already have closed. That macOS refuses this is from knowledge of its kernel, not
  observed here.
- **Tests added** for: JSON the parser does not read (P09), a parent that is a link, the directory
  checked before the path (X05), a file put in place of the socket (X09), files over the bound
  (X02), places given back (X12). `independence` now also sees names imported by a grouped `use`.
- **Breakages tried**: 18, by script, each restored and checked by checksum. Four passed
  unnoticed at first; three of them (no check of the directory before the bind, places never given
  back, the file bound of `main.rs`) are now caught. The fourth, the comparison of the socket's and
  the directory's owner, has no automated check, because it needs a second account. By hand, a
  service run by root on a `0700` directory owned by uid 65534 reported `endpoint not restricted`,
  exited 73 and left no socket.
- **Repeated**: the second-account command of [The identity boundary](#the-identity-boundary),
  with the same result.

After the review, in the tree: fmt and clippy (root and `experiments/mcp`), clippy for
`x86_64-pc-windows-msvc` and `aarch64-apple-darwin` (both, cross, nothing run) and `cargo +1.85 check` exited 0;
`cargo test --all-features --locked` passed three times in a row with 211 tests (`executable` 15,
`mcp_protocol` 22), `experiments/mcp` with 29; `tests/executable.rs` passed 20 times in a row.

## Dependencies

| Package | Version | Licence | Declared Rust | Why |
| --- | --- | --- | --- | --- |
| `sammy-mail-memory` (path) | 0.1.0 | AGPL-3.0-only | 1.85 | the fake provider, apart from the protocol |

`Cargo.lock` gained that package and one edge from `sammy`; nothing from a registry was added or
changed. `experiments/mcp/Cargo.lock` is unchanged (observed with `git diff`).

## Deviations from the plan

- The policy refusal line is composed from the error's defect and position; `LoadError`'s own
  text begins differently. `contracts/cli-and-endpoint.md` is corrected.
- D3's "`cfg(` only in `endpoint/mod.rs`" excepts `#[cfg(test)]` on unit-test modules.
  `contracts/scenario-matrix.md` is corrected.
- A repeated argument key on a tool the caller cannot call is answered `Unknown tool`, following
  the contract's order (T9 before T2). One row was added for it.
- The fresh-checkout run used a clone with the uncommitted files copied over it, because the
  implementer does not commit.
- Restoration after the breakages was verified by checksum, not by `git diff --exit-code`,
  because the work was uncommitted.

## Decision 03

| Item | Here | Reason |
| --- | --- | --- |
| Local recommendation: `rmcp` 3.17.0 behind a scrubbing adapter, as an L2 service | **Differs** on the SDK; L2 and "the core names no SDK type" followed | research R4, R5; [#50](https://github.com/get2knowio/sammy/issues/50) |
| CR-1: scrub library errors | Met by construction: no library produces a reply | R4 |
| CR-2: structured tool errors in the output schema | Confirmed and extended to seven codes | R11, #44 |
| CR-3: a repeated argument key means the last | **Differs**: refused | R12, #27 |
| CR-4: a denial is `denied` | Confirmed; also the reply to an "ask" | R10, #29 |
| CR-5: an ungranted tool is indistinguishable from an unknown one | Confirmed | R10 |
| CR-6: stateless requests | Confirmed, and applied to `initialize` and `ping` | R13 |

Findings:

- **F1.** The earlier local probe pass was for a server the probe launched. This is the first
  run across the L2 boundary.
- **F2.** The served path is unsupported on Windows under the workspace's rules.
- **F3.** Two exchanges of the prototype's transcript change meaning (`A12`, `A13`).
- **F4.** A second account being refused is not observed by any automated check.
- **F5.** The revision's rate-limit requirement is not met.
- **F6.** A policy that asks cannot be told apart from one that denies, until SP-006.

## Open questions touched

| Issue | State | Reason |
| --- | --- | --- |
| #4 local IPC | left open | Unix restriction checked; second account tried once by hand; Windows unsupported (R2, R3) |
| #26 SDK echoes input | left open | does not arise while no SDK is linked (R4) |
| #27 repeated key | settled here, pending acceptance | refused (R12) |
| #28 parse error | left open | still no reply, now this project's choice (R13) |
| #30 SDK cost | settled differently, pending acceptance | written by hand; minimum unchanged (R4, R5) |
| #32 SDK logging and `unsafe` | left open | not linked |
| #33 SDK departures | left open | not inherited while not linked (R13) |
| #34 client revisions | left open | only 2026-07-28 is served; no client run |
| #36 rate limit, sanitizing | left open | bounds only (R18) |
| #41 shared engine, recheck | left open | the engine is never replaced here; not exercised (R8) |
| #42 policy storage | left open | a path given at start (R15) |
| #43 device identifier | left open | given at start; nothing assigns or keeps it (R15) |
| #44 codes in the schema | settled here | seven codes, each produced by `tests/mcp_schema.rs` (R11); closing is the maintainer's |

## Skipped checks

- The quickstart typed by hand on any platform but Linux x86_64: no host. CI ran the automated checks there.
- A second account on macOS or in CI: no account a test may assume.
- A real MCP client, and the MCP Inspector, against `sammy bridge` (#51).

## Limits

- No real MCP client was run; only the repository's probe.
- No automated second-account check.
- No rate limit. Requests are bounded at 1 MiB, connections at 16.
- A connection that idles holds one of the 16 places; there is no read timeout (#53).
- Diagnostics are written to standard error as they occur. If it is a pipe that nobody reads, the
  service stalls once the pipe is full: seen here after 1985 calls, for every connection, and the
  orderly stop then did not end (observed, by hand; #52).
- An "ask" cannot be approved.
- A killed service leaves its socket, and the next start refuses the path.
- The bridge cannot tell a service that closed a connection after the client's input ended from a
  normal end.
- A request `id` that is a whole number too large for 64 bits is refused without an `id`.
- Windows is unsupported for the served path.
- The diagnostics are not an audit record.

## Issues

| Issue | What |
| --- | --- |
| #48 | filed: a restricted, checked endpoint on Windows |
| #49 | filed: how the service is run |
| #50 | filed: the hand-written layer or the SDK, and rechecking conformance. #30 asks the first half; it was filed so that the second is not lost when #30 closes |
| #51 | filed: run a real client through the bridge |
| #4 | already covers observing that a second account is refused; nothing filed for it, the CI point is in the comment |
| #4, #26, #27, #28, #30, #32, #33, #34, #36, #41, #42, #43, #44 | commented on; none closed |

## Prompt checklist

| Requirement of SP-005 | Met by | Label |
| --- | --- | --- |
| `MailProvider` and a deterministic in-memory provider | `crates/sammy-mail-memory`; `memory_provider` G0 to G7 | observed (Linux) |
| Core connected to an MCP stdio server through 01's boundary, thin bridge | `serve`, `bridge`; `executable`, `independence` | observed (Linux and macOS); unsupported on Windows, observed in CI |
| Provider independent of MCP | the provider's `tests/independence.rs` | observed |
| Strict schema, unknown keys rejected | `mcp_schema` W02; `mcp_session` W27 | observed |
| No shell, script, send, delete or attachment tool | `mcp_schema` D5; `mcp_session` W07 to W10 | observed |
| Independent client against the compiled executable | `sammy_local`; the transcript | observed (Linux) |
| List tools; latest five personal receipts | `A02`, `A03` | observed (Linux) |
| Only ID, sender, subject, time | W03, `A03` | observed |
| Filter before sorting and limiting | G1, breakage B5 | observed |
| Enforcement on direct calls to a hidden tool | W12 to W15 | observed |
| Returned text treated as untrusted | the tool description; W11, `A11` | observed |
| Out-of-scope mailbox, limit six, unknown tool, direct send, injected subject | [The denied calls](#the-denied-calls) | observed |
| Five records in order | W03, `A03` | observed |
| Zero unauthorized provider calls | I1, H4 | observed, two kinds of evidence |
| No work data or bodies in output | `mcp_privacy`, H5 | observed |
| Unchanged fixtures | H6, I6 | observed |
| Pass: a fresh checkout reproduces the calls with no key, model or account | [Outcome](#outcome) | observed on Linux x86_64 only; not met on Windows |

## Next decision

For the maintainer, the choices this feature made that an earlier decision left open. The first
two matter most.

1. Windows is unsupported for the served path, so the pass condition is not met there (R3, #48).
2. The MCP layer is hand-written, against decision 03's recommendation of `rmcp` (R4, #50).
3. L2 is built: `serve` decides, `bridge` carries, one executable (R1).
4. A Unix socket in an owner-only directory; the peer's identity is not read (R2).
5. Minimum Rust stays 1.85; no registry dependency (R5).
6. The fake provider is a third workspace crate (R6).
7. An "ask" is answered `denied` until SP-006 (R10).
8. A repeated key is refused, unlike CR-3 (R12).
9. `initialize` and `ping` are answered statelessly; 1 MiB line bound; no reply to non-JSON (R13).
10. Policy, store, device and endpoint are command-line arguments (R15).
11. The probe gained a scenario with a version placeholder; the end-to-end check lives in the
    experiment's workspace (R16).
12. No rate limit (R18).
