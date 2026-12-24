# Implementation Plan: Deliver the First Local MCP Search

**Branch**: `005-local-mcp-search` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/005-local-mcp-search/spec.md`

## Summary

Join the policy core of spec 004 to MCP, end to end, on synthetic mail. One executable gets two
commands. `sammy serve` is a service the owner starts: it loads the owner's policy and a
synthetic mail store, opens a local endpoint that it restricts to the owner's account and checks,
and answers MCP revision 2026-07-28 requests by asking the policy core and, for an allowed call
only, the provider. `sammy bridge` is what an MCP client launches over stdio: it copies bytes to
and from that endpoint and decides nothing. This is decision 01's L2.

The fake provider is a new crate, `crates/sammy-mail-memory`, that depends on the core alone. The
MCP layer is written by hand over the `serde_json` the root package already has: three methods,
fixed error texts, a strict published schema, and a reader that refuses a repeated key. No MCP
SDK, no async runtime and no registry dependency is added, and the declared minimum Rust version
stays 1.85.

The independent client of decision 03 gains one scenario that drives the compiled executable
through the bridge; its transcript is committed and reproduced by a test. In-process tests hold
the request handling to a committed scenario matrix with a counting provider.

On targets without `cfg(unix)` the two commands report unsupported and serve nothing, because the
endpoint cannot be restricted and checked there without `unsafe`. Everything else builds and is
tested on every platform.

Four of these choices settle questions earlier decisions left open and need the maintainer's
review: the process shape, Windows being unsupported for the served path, the hand-written
protocol layer (which departs from decision 03's recommendation), and refusing a repeated key
(which departs from its CR-3). They are listed in research.md, "Assumptions the maintainer should
review".

## Technical Context

**Language/Version**: Rust, edition 2024, the `stable` toolchain of `rust-toolchain.toml`; declared minimum 1.85, unchanged (research R5).

**Primary Dependencies**: `sammy-core`: none (unchanged). `sammy-mail-memory` (new): `sammy-core` by path, nothing else. Root package `sammy`: `sammy-core`, `sammy-mail-memory` (new, by path), `serde` 1 and `serde_json` 1 (both already there). No package from a registry is added to `Cargo.lock`. `experiments/mcp/probe`: `serde_json` only, unchanged.

**Storage**: None written. The service reads two files the owner names at start (the policy, the store) and holds both in memory. It creates one socket file and removes it on an orderly stop.

**Testing**: `cargo test` in the root workspace (unit, integration and documentation tests) and in `experiments/mcp` (the probe's end-to-end test, which builds the root executable itself). No new test dependency; temporary directories are made with the standard library.

**Target Platform**: Linux, macOS and Windows on x86_64 and aarch64 (the six CI legs). The served path (`serve`, `bridge`) on `cfg(unix)` targets; unsupported elsewhere (research R3).

**Project Type**: Cargo workspace of three members: the core library, the in-memory provider library, and the root package (library plus the `sammy` binary). The probe stays in its own workspace.

**Performance Goals**: None stated. One thread per connection, at most 16 connections; a search scans a store of ten messages.

**Constraints**: `unsafe_code = "forbid"`; no `unwrap`/`expect`/`panic!` in runtime paths; warnings are errors; `--locked` builds; synthetic data only; offline tests; no environment variable read by the product; platform-specific code only under `src/endpoint/`, behind target configuration; replies and diagnostics are fixed text; `CHANGELOG.md` not edited.

**Scale/Scope**: One tool; three MCP methods; 6 protocol errors and 9 call outcomes; 33 call rows, 20 protocol rows, 8 provider rows, 15 executable rows and a 21-exchange transcript (contracts/scenario-matrix.md); about 10 new source files in the root package and 3 in the new crate.

## What exists in the repository

Every item was read on the branch on 2026-12-24.

| Item | State (documented) | Effect on this plan |
| --- | --- | --- |
| `Cargo.toml` | Workspace root and package `sammy`; `members` = `default-members` = `[".", "crates/sammy-core"]`; `exclude = ["experiments/mcp"]`; `rust-version = "1.85"` | Gains the third member and one path dependency (research R21) |
| `crates/sammy-core/` | The policy core: `Engine`, `Call`, `Decision`, `Outcome`, `Authorized`, `MailProvider`, `Disclosure`, `Caller`, `VerifiedCaller::local_endpoint`, `HostState`, `RawArguments`, `SearchRequest`, `MessageSummary`, `MailError` | Used as is. **Not changed** |
| `src/main.rs` | Prints `sammy <version>: not implemented yet` | Replaced by the two commands |
| `src/lib.rs` | `pub mod policy_file;` | Gains the new modules |
| `src/policy_file.rs` | `MAX_BYTES`, `parse`, `load`, `LoadError`; a private JSON tree that keeps repeated keys and discards number values | Used by `serve`. **Not changed** |
| `tests/support/` | Policy builders (`named`, `engine`), a spy, a fixture provider that says it is not SP-005's | Reused for policies. **Not changed** |
| `tests/workspace_layout.rs` | Asserts the member lists and the `msrv` command | Extended for the third member |
| `tests/policy_*.rs`, `tests/mail_contract.rs` | Spec 004's and decision 02's checks | Unchanged; must keep passing |
| `fixtures/mail/` | Synthetic store (10 messages, 2 accounts, 3 mailboxes) and 23 cases | Read; unchanged |
| `fixtures/policy/example-owner-policy.json` | Revision 1: binds `personal-inbox`, allows `mail.search` on it, asks for `mail.read`, denies `mail.send` | The quickstart's policy; unchanged |
| `experiments/mcp/mock/` | The `rmcp`-based prototype and its tests | Read for wire shapes; unchanged; not depended on |
| `experiments/mcp/probe/` | The independent client: `Server::start(program, args)`, scenarios `local-stdio` and `sdk-echo`, its own schemas | Gains scenario `sammy-local`, two flags and one test |
| `experiments/mcp/transcripts/` | `local-stdio.txt`, `sdk-echo.txt` | Gains `sammy-local.txt`; the two existing files unchanged |
| `.github/workflows/ci.yml` | `lint`, `msrv` (`cargo +1.85 check --workspace --all-targets --locked`), `test` on six legs: root clippy, test, release build; experiment clippy and test | **No change expected** (research R21) |
| `docs/decisions/01`–`03` | Merged; choices awaiting acceptance | Read, not edited |
| `docs/verification/` | `policy.md`, `policy-matrix.md` | Gains `local-mcp.md` |
| `CLAUDE.md`, `AGENTS.md` | `CLAUDE.md` is one line importing `AGENTS.md`; neither has Spec Kit pointer markers | No pointer to update; `AGENTS.md` gets the layout and status edits of FR-044 |
| `CHANGELOG.md`, `release-please-config.json` | Written by release-please | Not edited |

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Against `.specify/memory/constitution.md` v1.0.0.

| Principle | Requirement | How the design meets it | Status |
| --- | --- | --- | --- |
| I. The owner decides, on the device | The device decides, denies by default; a spy proves a denied call never reaches a provider; approval only through an owner-only interface | Every call goes through `Engine::decide` in the owner's service. Scenario-matrix invariant I1 asserts a provider count of zero on every refused row, in process. An "ask" is `denied` because no owner interface exists (R10). The service has no policy-changing method on its endpoint | Pass |
| II. Identity from a verified connection | No access from claims; listing and invocation enforced separately | The caller is what the endpoint accepted (R9); `clientInfo` is carried as `ClaimedMetadata` and W32 shows it changes nothing. `tools/list` uses `visible_operations`; `tools/call` is decided on its own, and W12 to W15 call a hidden tool directly | Pass, with a stated limit: the endpoint's restriction is checked, a second account being refused is untested (#4) |
| III. Narrow, typed capabilities | No shell, script, send, delete or attachment tool; strict schemas; unsupported, never an approximation; no `unsafe` | One tool. D5 asserts the tool list for every policy. `additionalProperties: false`, enforced by the core on every call, and a repeated key refused (R12). Windows reports unsupported instead of an unchecked endpoint (R3). `unsafe_code = "forbid"` is inherited by the new crate | Pass |
| IV. Independent core, portable by construction | The core independent of MCP and OS APIs; platform code behind target configuration; green on all legs | The core is unchanged and still has no dependency (D1). The provider depends on the core alone (D2). `cfg` appears only in `src/endpoint/mod.rs` (D3). Both endpoint modules compile on their targets, and all platform-neutral tests run on Windows | Pass |
| V. Returned content is data | Provider text never changes a decision; private data out of logs and errors; synthetic data only | W11 and `A11` follow the injected subject and are refused as before. Replies and diagnostics are fixed text (mcp-surface.md §8, I2, I5, H5). Fixtures only | Pass, with a stated limit: the revision's "sanitize" and "rate limit" requirements are bounded, not settled (R18, #36) |
| VI. Evidence over claims | A test for every access-control requirement; never a skipped test; observed, documented and untested kept apart | The matrix is the test plan. Unix-only tests are selected by `cfg`, not skipped, and have a counterpart asserting the unsupported report. The record's platform table has three states and the outcome is stated per platform group | Pass |

**Engineering constraints**: locked builds, no `unwrap` in runtime paths, fmt and clippy with
warnings as errors, pinned actions (no workflow change), dependencies justified in research R5
and R6 (one path crate, nothing from a registry).

**Post-design re-check (after Phase 1)**: unchanged. The contracts add no tool, no method on the
endpoint beyond the three, no dependency and no platform code outside `src/endpoint/`. Two
limits are carried into the record instead of being designed away: a second account refused at
the endpoint is untested, and Windows has no served path.

## Project Structure

### Documentation (this feature)

```text
specs/005-local-mcp-search/
├── spec.md
├── plan.md
├── research.md              # what was read, planning observations, decisions R1–R23, issues
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── mcp-surface.md       # methods, schemas, replies, protocol errors
│   ├── cli-and-endpoint.md  # the two commands, statuses, diagnostics, the endpoint check
│   ├── memory-provider.md   # the provider crate and the store document
│   ├── scenario-matrix.md   # every row the tests hold the code to
│   └── verification-record.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml                          # changed: third member; path dependency
Cargo.lock                          # changed: one path package
crates/
├── sammy-core/                     # unchanged
└── sammy-mail-memory/              # new
    ├── Cargo.toml
    ├── src/lib.rs                  # StoredMessage, MemoryStore, StoreError, MemoryProvider
    └── tests/independence.rs
src/
├── main.rs                         # changed: parse, dispatch, exit status
├── lib.rs                          # changed: declares the modules below
├── policy_file.rs                  # unchanged
├── cli.rs                          # new: Command, parse, statuses
├── diag.rs                         # new: the closed set of diagnostic lines
├── store_file.rs                   # new: store document → MemoryStore
├── service.rs                      # new: Host, MemoryHost, Service, CallReply
├── mcp/
│   ├── mod.rs                      # new: Server, Reply, CallClass, the three methods
│   ├── wire.rs                     # new: the JSON reader that keeps repeated keys; message shape
│   ├── schema.rs                   # new: the tool entry and both schemas
│   └── reply.rs                    # new: result and error lines
├── endpoint/
│   ├── mod.rs                      # new: the interface; the only file with cfg
│   ├── unix.rs                     # new: bind, restrict, check, accept, connect
│   └── unsupported.rs              # new: every operation is Unsupported
└── bridge.rs                       # new: the byte copy
tests/
├── support/                        # unchanged
├── harness/mod.rs                  # new: request builders, Spy, Scripted, process helpers
├── workspace_layout.rs             # changed
├── independence.rs                 # new (D3)
├── store_file.rs                   # new
├── memory_provider.rs              # new (G0–G7)
├── mcp_schema.rs                   # new (W01, W02, D5, I4)
├── mcp_session.rs                  # new (W03–W33, I1, I3, I6)
├── mcp_protocol.rs                 # new (P01–P20)
├── mcp_privacy.rs                  # new (I2, I5)
└── executable.rs                   # new (X01–X14; X15 is a unit test in src/bridge.rs)
experiments/mcp/
├── README.md                       # changed: the new scenario
├── probe/src/{lib,main,scenario,schema}.rs   # changed: scenario sammy-local, two flags
├── probe/tests/sammy_local.rs      # new (H1–H8)
└── transcripts/sammy-local.txt     # new, written by the probe
docs/verification/local-mcp.md      # new
README.md, AGENTS.md                # changed: status, layout, how to run
```

**Structure Decision**: a third workspace member for the provider, because its independence from
MCP must be enforced by the build (research R6); everything that needs JSON or the operating
system stays in the root package, with platform code confined to `src/endpoint/`. Not changed:
`crates/sammy-core/`, `src/policy_file.rs`, `tests/support/`, the existing tests,
`fixtures/`, `experiments/mcp/mock/`, the two existing transcripts, `.github/`,
`docs/decisions/`, `CHANGELOG.md`.

## Design notes

- **Contracts are binding**: [mcp-surface.md](./contracts/mcp-surface.md), [cli-and-endpoint.md](./contracts/cli-and-endpoint.md), [memory-provider.md](./contracts/memory-provider.md), [scenario-matrix.md](./contracts/scenario-matrix.md), [verification-record.md](./contracts/verification-record.md).
- **Layering**: `bridge` and `endpoint` know bytes and sockets, not JSON. `mcp` knows JSON and `Service`, not sockets. `service` knows the core and a provider, not JSON. The provider crate knows the core only. `tests/independence.rs` asserts the parts of this a build does not.
- **One entry point for requests**: `mcp::Server::handle_line`. The executable and the in-process tests call the same function, which is what lets the spy-based rows speak for the served path.
- **Tests first**: the constitution (VI) requires a test for every access-control requirement. Each story's matrix rows are written against the contracts and seen failing against a skeleton that answers nothing, before the logic is filled in.
- **The end-to-end test builds its own subject**: `experiments/mcp/probe/tests/sammy_local.rs` runs `env!("CARGO") build --locked --bin sammy --manifest-path <root>/Cargo.toml --target-dir <CARGO_TARGET_TMPDIR>/sammy-root` and uses the binary from that directory, so it needs no earlier step and no assumption about where the root workspace's target directory is (research R16).
- **Process tests are hermetic**: a fresh directory under the system's temporary directory per test, a short socket name (`s`), readiness by reading `sammy: serving`, a bounded wait that fails with a fixed message, children killed on drop.
- **Order of work**: the crate and manifests → the provider and store loader (US4) → `Service`, the MCP layer and the allowed call in process (US1 in process) → the refusals (US2) → the endpoint, the bridge and the command line (US3) → the probe scenario and transcript (US1 end to end) → schema, privacy and independence checks (US5) → record, docs, issues.
- **Mapping to the spec**: US1 = W01–W03, W31, `A01`–`A03`, `C01`, H1; US2 = W04–W30, W32, W33, I1, H3–H6; US3 = X01–X15, D3; US4 = G0–G7, store loader, D2; US5 = D4, D5, P01–P20, I2–I5, the record.

## Risks

| Risk | Mitigation |
| --- | --- |
| The maintainer rejects the hand-written layer, or Windows as unsupported | Both are isolated (`src/mcp/`, `src/endpoint/unsupported.rs`), flagged first in the hand-off, and reversible as research R3 and R4 describe |
| The hand-written layer drifts from the revision | It is held to the probe, which was written from the specification text and already passed against the SDK; issue NI-3 asks how conformance is rechecked; NI-4 asks for a real client |
| Readers take "endpoint restricted" for "another account is refused" | The contract, the quickstart and the record each state the limit; NI-5 and #4 |
| A test that runs `cargo build` for another workspace is slow or unreliable on some platform (research R16, untested) | Its own target directory avoids lock contention with the outer build; if it fails for that reason, add a build step before the experiment's tests in `ci.yml` and report the change |
| Socket paths exceed the platform's limit in CI's temporary directory (research O5) | Short names; a test failure names the cause; `endpoint cannot be created` covers it at run time |
| Process tests are flaky (start-up races, leaked children, fixed delays) | Readiness line, bounded waits, kill on drop, no shared path (FR-039) |
| macOS behaves differently from the Linux planning host (modes, half-close) | Planning observations are expectations; the macOS legs' result is read from CI and reported as observed or not |
| A served path only on Unix hides a Windows regression | X14 and H8 assert the unsupported report on Windows; every platform-neutral test runs there |
| The transcript breaks on a version bump | The version is checked and written as `<version>` (research R16) |
| A diagnostic leaks an argument or a path | `diag::Line` has no free-text variant (data-model.md §7); I2, H5 and X03 search for the marker |
| The placeholder output of `src/main.rs` is expected somewhere | Searched in planning (`grep -rn "not implemented yet"`): outside `specs/`, only `src/main.rs` itself and `docs/verification/policy.md`, which records what spec 004 observed and is not edited. No test asserts it |

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| A third workspace crate for ten messages of fake mail | "Keep the provider independent of MCP" must be enforced by the build (FR-032) | A module of the root package shares its dependencies; the boundary would rest on review alone |
| Two processes and a socket for a demonstration on synthetic data | Decision 01 stops a client-launched server as an enforcement point; the prompt asks for the selected boundary | Serving on stdio would ship the stopped shape |
| A hand-written JSON-RPC layer and JSON reader | No SDK at the declared minimum Rust; a repeated key must be visible; replies must be fixed text | The SDK raises the minimum to 1.89, adds an async runtime and 55 packages, and needs a scrubber (research R4) |
| A second private JSON tree beside `policy_file`'s | The policy tree discards numbers, which arguments need | Changing `policy_file.rs` would touch spec 004's reviewed loader for this feature's convenience |
| An end-to-end test that invokes `cargo build` | The independent client must stay outside the root workspace and still run against the compiled executable in one command | A root dev-dependency on the probe would put 1.89-declared code under the root's minimum-version check |
