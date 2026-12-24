# Implementation Plan: Add Local Approvals, Revocation and Audit

**Branch**: `006-approvals-revocation-audit` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/006-approvals-revocation-audit/spec.md`

## Summary

Give the served path of spec 005 the three things it said it lacked: an "ask" the owner can
answer, a way to take a grant back while the service runs, and a record of what was decided.

`mail.read` gets a request contract in the policy core (a mailbox alias and a message
identifier) and a method on the provider interface; the in-memory provider answers it from a
synthetic bodies document, resolving the identifier only inside the authorized mailbox.

A call the policy answers "ask" now waits. The owner runs `sammy owner` in a terminal; it reaches
the service over a second owner-only endpoint, admitted by a secret the service wrote for this
run, and shows the request as inert text. An approval becomes a `Grant`, a sealed value of the
core bound to the caller, device, operation, normalized arguments, mailbox, message, rule,
revision and an expiry. The grant is handed only to the call that asked, is consumed by value,
and is rechecked by the core immediately before the provider is called. A denial, the end of the
wait, a missing interface and a revocation all answer `denied` and read nothing.

Dispatch is split from the engine borrow so that the owner can `revoke` or `reload` the policy
while a provider call runs; the core rechecks once more after the provider returns and discards
a result that is no longer permitted.

Every call is written as one line to a required, owner-only, append-only audit file that holds
only values from closed sets, counters and the clock.

No dependency is added and the minimum Rust version stays 1.85. Everything except the two
endpoints, the secret file and the audit file's permissions is platform-neutral and tested on
all six CI legs; the served path stays Unix-only.

Twelve of these choices settle questions earlier decisions left open and need the maintainer's
review. They are listed, most consequential first, in research.md, "Assumptions the maintainer
should review".

## Technical Context

**Language/Version**: Rust, edition 2024, the `stable` toolchain of `rust-toolchain.toml`; declared minimum 1.85, unchanged (research R21).

**Primary Dependencies**: `sammy-core`: none (unchanged). `sammy-mail-memory`: `sammy-core` by path. Root package `sammy`: `sammy-core`, `sammy-mail-memory`, `serde` 1, `serde_json` 1. Nothing is added to any manifest; `Cargo.lock` does not change. `experiments/mcp/probe`: `serde_json` only.

**Storage**: One file appended to (the audit log), one file written at start and removed at an orderly stop (the owner's secret), two socket files. The service reads the policy at start and again on each owner `reload`; the store and the bodies once.

**Testing**: `cargo test` in the root workspace (unit, integration and documentation tests, including the core's `compile_fail` checks) and in `experiments/mcp`. Concurrency tests use `std::thread`; time comes from a manual clock in `tests/harness/`. No new test dependency.

**Target Platform**: Linux, macOS and Windows on x86_64 and aarch64 (the six CI legs). The served path (`serve`, `bridge`, `owner`) on `cfg(unix)` targets; unsupported elsewhere, as in spec 005 (research R18).

**Project Type**: Cargo workspace of three members (the core library, the in-memory provider, the root package with the `sammy` binary); the probe in its own workspace.

**Performance Goals**: None stated. A decision never waits for a provider call; a revocation never waits for one (FR-028).

**Constraints**: `unsafe_code = "forbid"`; no `unwrap`/`expect`/`panic!` in runtime paths (a poisoned lock is a denial); warnings are errors; `--locked`; synthetic data only; offline tests; no environment variable read; `cfg(` only in `src/endpoint/mod.rs`; replies, diagnostics and audit records are fixed text or closed values; `CHANGELOG.md` not edited.

**Scale/Scope**: Two tools; one new command; 30 core rows, 7 provider rows, 15 recorded read cases, 24 MCP rows, 22 approval rows, 12 revocation rows, 15 audit rows, 16 owner rows, 15 executable rows, 3 independent-client rows and 10 compile-failure checks (contracts/scenario-matrix.md); about 6 new source files in the root package, 1 in the core, and changes to `engine.rs`, `mail.rs`, `service.rs`, `mcp/`, `endpoint/`, `cli.rs`, `diag.rs`, `main.rs`.

## What exists in the repository

Every item was read on the branch on 2026-12-24; each path and symbol was checked to exist under
that name.

| Item | State (documented) | Effect on this plan |
| --- | --- | --- |
| `crates/sammy-core/src/engine.rs` | `Engine`, `Call`, `Permit`, `PendingApproval`, `Authorized`, `Outcome`, `Replacement`; `decide`, `execute`, `replace`, `is_current`, `visible_operations`; a private `generation: u64` | Gains `Grant`, `Dispatch`, `ForOwner`, `Preview`, `PreviewError`; `approve`, `redeem`, `begin`, `preview`, `lock`; the generation becomes shared (R4, R5, R11) |
| `crates/sammy-core/src/mail.rs` | `RawArguments`, `SearchRequest`, `MessageId`, `MessageSummary`, `SearchResult`, `Field`, `MailError` (with `UnknownMessage`), `MailProvider::search` | Gains `ReadRequest`, `Request`, `MessageBody`, `ReadResult`, `Field::Id`, `MailProvider::read` and `preview` with defaults (R3) |
| `crates/sammy-core/src/{decision,operation,host}.rs` | `Reason` (12 variants), `Disclosure`; `Operation::has_request_contract`; `ProviderCapabilities::new(search)` | `Reason` gains two; `MailRead` has a contract; `with_read` (R3, R5) |
| `crates/sammy-core/src/{caller,device,policy,grammar}.rs` | `Caller`, `VerifiedCaller::local_endpoint`, `ClaimedMetadata`, `DeviceId`, `Policy`, `Binding`, `RuleId`, `PolicyRevision` | **Not changed** |
| `crates/sammy-core/tests/` | `dispatch.rs`, `independence.rs`, `redaction.rs` | `independence.rs` unchanged and must still pass; `redaction.rs` extended; `dispatch.rs` adjusted for `Request`; new `grants.rs` |
| `crates/sammy-mail-memory/src/lib.rs` | `StoredMessage`, `MemoryStore`, `StoreError`, `MemoryProvider` with `calls()` | Gains bodies, `read`, `preview`, `reads()`, `previews()` |
| `src/service.rs` | `Host`, `MemoryHost`, `CallReply`, `Service<P, H>` owning the `Engine`; an ask is `Denied` | Rewritten around a locked engine, the registry, the clock and the audit sink; two ports (R4, R6, R17) |
| `src/mcp/{mod,schema,reply,wire}.rs` | `Server::handle_line`, `CallClass` (9), one tool, the repeated-key rule for three argument names | Second tool; `CallClass::UnknownMessage`; per-tool argument names; built from a `CallerPort` |
| `src/endpoint/{mod,unix,unsupported}.rs` | `open`, `connect`, `half_close`, `serve`, `SUPPORTED`, `MAX_CONNECTIONS`; the only `cfg` | Gains the owner's listener loop, `random_key`, `private_new`, `private_append`; connections are numbered |
| `src/cli.rs`, `src/diag.rs`, `src/main.rs` | Two commands; seven statuses; a closed `Line` | Third command; options `--audit`, `--bodies`, `--control`, `--approval-wait`; status 77; new lines |
| `src/bridge.rs`, `src/policy_file.rs`, `src/store_file.rs` | — | **Not changed** |
| `tests/independence.rs` | Four dependencies; forbidden names; one `cfg` file; one place for `local_endpoint`; the bridge names nothing that decides | Extended (D6 to D9) |
| `tests/harness/`, `tests/support/` | Request builders, `Spy`, `Scripted`, `HostWith`, process helpers; policy builders | Harness extended (manual clock, gate provider, owner script, audit reader); `support/mod.rs` adjusted for `Request` |
| `tests/mcp_*.rs`, `tests/executable.rs`, `tests/policy_matrix.rs` | Spec 004's and 005's checks | The statements listed in research R19 change; everything else must keep passing |
| `fixtures/mail/store.json`, `cases.json`, `fixtures/policy/` | Ten messages without bodies; 23 cases; the example policy asks for `mail.read` | Unchanged; `bodies.json` and `read-cases.json` are added beside them |
| `experiments/mcp/probe/`, `transcripts/sammy-local.txt` | Scenario `sammy-local`; `A06` expects an unknown tool | Updated and regenerated (R20) |
| `.github/workflows/ci.yml`, `Cargo.toml`, `Cargo.lock` | Six legs, `lint`, `msrv` | **No change** (R21) |
| `docs/decisions/01`–`03`, `docs/verification/policy.md`, `local-mcp.md` | Merged records | Read, not edited |
| `docs/verification/policy-matrix.md` | Generated by `tests/policy_matrix.rs` | Regenerated |
| `CHANGELOG.md` | Written by release-please | Not edited |

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Against `.specify/memory/constitution.md` v1.0.0.

| Principle | Requirement | How the design meets it | Status |
| --- | --- | --- | --- |
| I. The owner decides, on the device | Deny by default; a spy proves a denied call never reaches a provider; approvals through an owner-only interface separate from MCP, bound to the exact request, rechecked for revocation immediately before execution | Every call still goes through `Engine::decide`. An approval is typed on `sammy owner`, which MCP cannot reach (R8, R17). `Grant` binds the request; `Engine::redeem` and `Dispatch::run` recheck before the provider; `run` rechecks again before release (R4, R5). Every no-read row asserts `reads() == 0` on a spy | Pass, with a stated limit: the display is filled by one lookup before the answer (R11), counted apart and never released |
| II. Identity from a verified connection | No access from claims; listing and invocation separate | The grant is bound to the `Caller` the endpoint established; the claimed name is shown as unverified and decides nothing; no argument or metadata can approve (Q20 to Q22). `mail.read` is listed by `visible_operations` and decided on its own | Pass |
| III. Narrow, typed capabilities | No shell, script, send, delete or attachment tool; strict schemas; unsupported, never an approximation; no `unsafe` | One more tool, read-only, two required arguments, `additionalProperties: false`. No attachment data. A provider without bodies answers `unsupported` (R2). The owner's command on a platform without a checked endpoint answers unsupported | Pass |
| IV. Independent core, portable by construction | Core independent of MCP and OS APIs; platform code behind target configuration; green on all legs | The core gains no dependency and reads no clock: time is a `Moment` argument (R15). `crates/sammy-core/tests/independence.rs` is unchanged and still passes. `cfg(` stays in one file (R18) | Pass |
| V. Returned content is data; private data out of logs | Provider text never changes a decision; audit records hold time, pseudonymous caller, tool, decision, reason code, outcome and no content | Bodies are returned as data and shown to the owner as inert text (R10). The audit record has no free-text field (R13); S01 seeds every text position and scans the file, the diagnostics and the errors | Pass |
| VI. Evidence over claims | A test for every access-control requirement; never a skipped test; observed, documented and untested kept apart | The scenario matrix is the test plan; each pass criterion has a breakage shown to fail (R23). Unix-only tests are selected by `cfg` with a counterpart. The compiled `sammy owner` on a terminal is a manual step, reported as such | Pass |

**Engineering constraints**: locked builds, no `unwrap` in runtime paths, fmt and clippy with
warnings as errors, pinned actions (no workflow change), no new dependency.

**Post-design re-check (after Phase 1)**: unchanged. The contracts add one tool, one command, no
MCP method, no dependency and no platform code outside `src/endpoint/`. Three limits are carried
into the record instead of being designed away: the preview lookup precedes the answer; a
process of the owner's account can use the owner's endpoint and edit the audit file; a result
already returned by the core is not recalled.

## Project Structure

### Documentation (this feature)

```text
specs/006-approvals-revocation-audit/
├── spec.md
├── plan.md
├── research.md              # what was read, the code as it is, decisions R1–R24, issues
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── mail-read.md         # the request, the result, the errors, the fixtures
│   ├── core-grants.md       # the core's new API and the seal
│   ├── owner-interface.md   # the command, the owner's endpoint, its protocol, the display
│   ├── audit-log.md         # the file, the record, the closed sets, retention
│   ├── scenario-matrix.md   # every row the tests hold the code to
│   └── verification-record.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/sammy-core/
├── src/clock.rs                    # new: Moment
├── src/engine.rs                   # changed: Grant, Dispatch, ForOwner, Preview; approve, redeem, begin, preview, lock
├── src/mail.rs                     # changed: ReadRequest, Request, MessageBody, ReadResult, Field::Id, read, preview
├── src/{decision,operation,host,lib}.rs   # changed: two reasons; MailRead has a contract; with_read; exports
├── tests/grants.rs                 # new (K01–K30)
└── tests/{dispatch,redaction}.rs   # changed
crates/sammy-mail-memory/src/lib.rs # changed: bodies, read, preview, counters
src/
├── approvals.rs                    # new: the registry
├── audit.rs                        # new: Record, the closed sets, AuditLog<W>, timestamp
├── bodies_file.rs                  # new: bodies document → the store's bodies
├── clock.rs                        # new: Clock, SystemClock
├── control.rs                      # new: the owner's protocol, service side (line in, lines out)
├── owner.rs                        # new: the owner's command behind the terminal check; inert
├── service.rs                      # changed: locked engine, ports, ask → wait → redeem
├── mcp/{mod,schema,reply}.rs       # changed: mail.read
├── endpoint/{mod,unix,unsupported}.rs   # changed: owner's listener, key, private files
├── cli.rs, diag.rs, main.rs, lib.rs     # changed
└── bridge.rs, policy_file.rs, store_file.rs, mcp/wire.rs   # unchanged
tests/
├── harness/{mod,matrix,process}.rs # changed; harness/{clock,owner}.rs new
├── read_contract.rs                # new (fixtures; C-read cases)
├── read_session.rs                 # new (R01–R24)
├── approvals.rs                    # new (Q01–Q22)
├── revocation.rs                   # new (RV01–RV12)
├── audit_log.rs                    # new (L01–L14, S01)
├── owner_console.rs                # new (OC01–OC16)
├── approvals_executable.rs         # new (X16–X30)
├── bodies_file.rs                  # new
└── independence.rs, mcp_*.rs, executable.rs, memory_provider.rs, policy_matrix.rs   # changed as R19 lists
fixtures/mail/{bodies.json,read-cases.json}   # new; README.md changed
experiments/mcp/probe/src/{scenario,schema}.rs, probe/tests/sammy_local.rs, transcripts/sammy-local.txt, README.md   # changed (R20)
docs/verification/approvals.md      # new
docs/verification/policy-matrix.md  # regenerated
README.md, AGENTS.md                # changed: status, the owner's command, the audit log
```

**Structure Decision**: no new crate. What must be sealed goes into the core beside `Permit`,
where the existing seal is reviewed (spec 004 R17). What blocks threads, writes files or parses a
protocol stays in the root package, one module per concern, each testable without a socket.
Not changed: `src/bridge.rs`, `src/policy_file.rs`, `src/store_file.rs`, `src/mcp/wire.rs`,
`fixtures/mail/store.json`, `fixtures/mail/cases.json`, `fixtures/policy/`,
`experiments/mcp/mock/`, `.github/`, `Cargo.toml`, `Cargo.lock`, `docs/decisions/`,
`docs/verification/policy.md`, `docs/verification/local-mcp.md`, `CHANGELOG.md`.

## Design notes

- **Contracts are binding**: [mail-read.md](./contracts/mail-read.md), [core-grants.md](./contracts/core-grants.md), [owner-interface.md](./contracts/owner-interface.md), [audit-log.md](./contracts/audit-log.md), [scenario-matrix.md](./contracts/scenario-matrix.md), [verification-record.md](./contracts/verification-record.md).
- **Layering**: the core knows values and a provider, no time source and no thread. `approvals` knows the core, a lock and a clock. `service` joins the engine, the registry, the provider, the clock and the audit sink, and shows two ports. `mcp` holds the caller's port; `control` holds the owner's port; neither knows sockets. `endpoint` knows sockets and files and nothing of either protocol. `owner` knows the owner's protocol and a terminal's two streams.
- **One call, in order** (`Service`): refuse if the audit has failed → read lock → `decide` → for an allow, `begin`; for an ask with an interface attached, unlock → `preview` with no lock held → read lock → still current? then register → unlock → wait (ask only) → read lock → `redeem` → unlock → `Dispatch::run` with no lock held → write the audit record → release the reply, or `denied` if the record could not be written.
- **Lock order**: the engine's lock, then the registry's, never the reverse; the audit sink's lock is taken last and held for one write. A revocation takes the engine's write lock, changes the state, and closes the registry's entries before releasing it.
- **Tests first**: each story's matrix rows are written against the contracts and seen failing before the logic is filled in. The core's rows (K) come before everything that uses them.
- **Concurrency tests are deterministic about outcomes, not schedules**: they start N threads behind a barrier, join them all, and assert counts that must hold for every interleaving. Each runs many repetitions. None sleeps.
- **A provider the test can hold**: `tests/harness` gains a gate provider that blocks inside `read` or `search` until the test opens it, which is how "revocation during a provider call" is made certain instead of likely.
- **Process tests** keep spec 005's rules: a fresh temporary directory, short socket names, readiness by `sammy: serving`, bounded waits, children killed on drop.
- **Order of work**: the core (read request, then dispatch and rechecks, then grants) → the provider and fixtures → the clock, the audit record and the registry → the service and its ports → the MCP layer's second tool → the owner's protocol and display → the endpoints, the command line and `main` → the executable tests and the probe → the record, documents and issues.
- **Mapping to the spec**: US1 = K01–K12, R01–R05, Q01–Q08, OC06, OC11, OC16, X16, X17; US2 = K13–K24, Q09–Q19, X18; US3 = K25–K30, RV01–RV12, X19, X20; US4 = L01–L14, S01, X21–X23; US5 = Q20–Q22, OC01–OC05, OC07–OC10, OC12–OC15, D6–D9, X24–X30; US6 = the read cases, G8–G14, R06–R24, CF-17 to CF-26, H9–H11, the record.

## Risks

| Risk | Mitigation |
| --- | --- |
| The maintainer rejects the owner's interface as designed | It is three modules and three endpoint functions; the registry and the core do not know what answers them. The fallback (the service's own terminal) is described in R8. Flagged first in the hand-off |
| The core's seal is loosened by accident while it is extended | New types are added in `engine.rs`, in the same module, with private fields; every new guarantee has a `compile_fail` documentation test with its error code beside a compiling twin; none of the sixteen existing ones is touched; `independence.rs` is unchanged |
| A concurrency test passes by luck | Outcomes are asserted for every interleaving, behind a barrier, over many repetitions; breakage B13 (hand out the grant without removing the entry) must make one fail |
| A deadlock between the engine's lock and the registry's | One lock order, stated above and in the module documentation; the wait holds only the registry's lock; a test revokes while sixteen calls wait and joins them all with a bounded wait |
| Waiting calls exhaust the sixteen connections | Stated as a limit; the wait is bounded; #53 is commented on |
| The compiled `sammy owner` is never run by automation on a terminal | Its refusal without one is tested; everything behind the check is a library function tested in process and over the real endpoint; a manual step is in the quickstart; NI-5 |
| The random source or `0600` creation behaves differently on macOS | Both go through `src/endpoint/unix.rs`; the macOS legs run the same tests; their result is read from CI and reported as observed or not |
| Changing the tests of specs 004 and 005 hides a regression | R19 lists every changed statement with its before and after; nothing else in those files may change; the final check diffs them |
| The audit file leaks something through a field nobody thought of | `audit::Record` has no `String` field for text: every field is an enum, a number or an owner-written identifier type; the scan seeds every caller- and message-controlled position |
| A poisoned lock panics a runtime path | Every `lock()` result is matched; poison answers `denied` and the audit failure flag is set |
| The transcript breaks | Regenerated by the probe and reproduced by its test, as in spec 005 |

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| A second endpoint, a secret file and a third command | The approval must be owner-only and separate from MCP, and a client that chooses the bridge's arguments must not be able to answer | Answers on the MCP endpoint are forbidden (decision 01 §7); an unauthenticated second socket is reachable through the bridge (R8) |
| `Dispatch` beside `Permit` and `execute` | A revocation must not wait for a provider call, and the recheck before release must be the core's | Holding the engine's lock across the provider call makes revocation as slow as the slowest call; rechecking in the service would put an access-control step outside the seal |
| A provider method (`preview`) used before the owner answers | The prompt requires the sender and subject on the owner's display | Showing the owner only an opaque identifier makes the approval uninformed |
| A registry with blocking waits | The prompt's "deny on timeout" is an outcome of the call that asked; the protocol is stateless | "Ask again" would let any local client spend the approval (R6) |
| Changing tests of specs 004 and 005 | They assert that `mail.read` has no contract, which this feature ends | Leaving them would require keeping `mail.read` unreachable |
