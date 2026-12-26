# Implementation Plan: Verify the Release Claims

**Branch**: `010-release-verification` | **Date**: 2026-12-25 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/010-release-verification/spec.md`

## Summary

Verify, from outside and from a clean build, what Sammy says about itself, and leave behind a
suite that can do it again and a record that separates what was seen from what was not.

The suite is one new integration-test binary, `tests/release_claims.rs`, that links none of the
program's code. It starts the compiled `sammy serve`, talks to it as an MCP client through
`sammy bridge`, plays the owner by speaking the owner's endpoint protocol, and reads the audit
file. Its expectations are a table written beforehand from `docs/decisions/`, the published
contracts and the fixtures ([contracts/scenario-matrix.md](./contracts/scenario-matrix.md)); none
is taken from an existing test. A second, new fixture set (`fixtures/readiness/`) carries a
unique seeded string in every field, so that a scan of every log surface can say exactly what
leaked where. A reference scenario's sanitized transcript is committed and must be reproduced
byte for byte.

One entry command, `sh docs/verification/readiness.sh`, builds into an empty build directory
with the locked dependencies in release mode, runs the suite against that build, re-runs the
existing gate as a separate class of evidence, and captures versions, commands and outcomes.
CI runs the suite on all six legs with its existing command; no workflow changes.

`docs/verification/readiness.md` is then written from the observations only, with a go, revise
or stop for local synthetic use, Apple Mail, classic Outlook and federation, produced by rules
that are committed now ([contracts/verdict-rules.md](./contracts/verdict-rules.md)).

What this run can show: the fake provider on Linux x86_64 here, and on five more legs once the
pull request has a CI run; Apple Mail only where Mail cannot be reached. What it cannot: anything
native, classic Outlook, federation, a real MCP client, a second account. Those are gaps with a
next test, never passes. **Nothing is published, deployed, tagged or released.**

## Technical Context

**Language/Version**: Rust, edition 2024, the `stable` toolchain of `rust-toolchain.toml`; declared minimum 1.85, unchanged, and the suite must compile on it (the `msrv` job checks `--all-targets`). One POSIX shell script for the entry command.

**Primary Dependencies**: None added. The suite uses `std` and `serde_json` 1 (already a dependency of the root package, available to its integration tests). `Cargo.toml` and `Cargo.lock` do not change (research R17).

**Storage**: None. Each test uses a new owner-only temporary directory and removes it.

**Testing**: `cargo test` in the root workspace. The new binary is `--test release_claims`. Served-path rows are `#[cfg(unix)]`; one row observes the unsupported report elsewhere; static rows run on every target. No test is `#[ignore]`d.

**Target Platform**: The suite is compiled and run on the six CI legs (Linux, macOS, Windows × x86_64, aarch64). The served path, and so most rows, exists on Linux and macOS. The entry script runs on Linux and macOS.

**Project Type**: Cargo workspace of four members plus the probe's own workspace; this feature adds test files, fixtures, one script and documents. No package, no source file under `src/` or `crates/`.

**Performance Goals**: None stated. The suite should finish in well under a minute per leg; four rows wait for the one-second approval timeout (research R12).

**Constraints**: No product code change (FR-002; the one exception is FR-040). No new dependency. No `unsafe`. No workflow, changelog or release-configuration change. Synthetic data only; offline; no mail application contacted, and on macOS no `tools/call` sent to a service with Apple Mail selected (research R13). `clippy::unwrap_used` is denied: tests use `expect`. Warnings are errors. The suite must not hang: every wait is bounded by the reused plumbing.

**Scale/Scope**: 7 fixture files; 1 test binary with about 8 module files; 1 script; 1 committed transcript; 1 record. 158 matrix entries: 113 checks run by the suite or the entry command, 3 re-run only, 6 platform rows (this container and five CI legs), 9 breakages by hand, and 27 reported as not observed, not built, unsupported, documented, an owner decision or an alias of another row (scenario-matrix.md §19). 40 claims in the ledger.

## What exists in the repository

Read on the branch; each path was checked to exist (research, "What was read").

| What | Where | Used how |
| --- | --- | --- |
| The decisions | `docs/decisions/01-trust.md`, `02-mail.md`, `03-mcp.md` | the source of every expectation |
| The published contracts | `specs/006-…/contracts/audit-log.md`, `owner-interface.md`, `mail-read.md`; `specs/005-…/contracts/cli-and-endpoint.md`, `mcp-surface.md`; `specs/007-…/contracts/service-selection.md`; `specs/004-…/contracts/policy-document.md` | the source of expectations the decisions do not reach (record format, owner's protocol, exit statuses) |
| The mail fixtures | `fixtures/mail/store.json`, `bodies.json`, `cases.json` | configuration `REF`; **not changed** |
| The example policy | `fixtures/policy/example-owner-policy.json` | configuration `REF` and `AM`; **not changed** |
| The program | `target/<profile>/sammy`: `serve`, `bridge`, `owner` | the only thing under test |
| Process plumbing | `tests/harness/process.rs` (`TempDir`, `Process`, bounded waits, drained output, kill on drop; imports `std` only) | **reused** by `#[path]`, unchanged (research R2) |
| The existing tests' oracles | `tests/harness/mod.rs`, `tests/support/`, `tests/*.rs` | **not used**; re-run as class R |
| The independent probe | `experiments/mcp/probe` and `transcripts/sammy-local.txt` | re-run as class R; the precedent for a committed transcript |
| Earlier records | `docs/verification/policy.md`, `local-mcp.md`, `approvals.md`, `macos.md` | cited for class `Doc` and for the native checklist; **not edited** |
| CI | `.github/workflows/ci.yml`: `cargo test --all-features --locked` on six legs, `msrv`, `lint` | runs the suite as it is; **not edited** |

Nothing of SP-008 or SP-009 exists: no provider for Outlook, no gateway, no pairing.

## Constitution Check

*GATE: checked before research and again after design. Both passes: no violation.*

| Principle | How this feature stands |
| --- | --- |
| I. The owner decides, on the device | Verified, not changed. Rows VA, VR, VU and VT test it from outside. "A disallowed request never reaches a provider … proved with a spy": the spy proof stays with the existing tests (class R); the suite adds the outside view through the provider count (research R7) and says which is which. |
| II. Identity only from a verified connection | Rows VI01 to VI09 and VD05, VU01. |
| III. Narrow, typed capabilities | No tool is added. Rows VD02, VD03, VU01 pin the absence of shell, script, send, delete and attachment tools. No `unsafe` (VC04). No cloud fallback: VN02 checks `unsupported` and a provider count of zero. |
| IV. An independent core, native adapters | No source under `src/` or `crates/` changes. `cfg(unix)` appears only in test files, as in the existing tests. Every platform keeps building: the suite compiles on all six legs. |
| V. Untrusted returned data; private data out of logs | Rows VT and VK. The suite's own evidence is held to the same rule: the committed transcript is sanitized and the key is never written (fixtures.md §6). |
| VI. Evidence over claims | The purpose of the feature. Synthetic data only (FR-050). Outcomes and classes are never merged (verdict-rules.md §1, §2). A missing host is `not observed` with the next test. No test is skipped, ignored or weakened; a row that cannot run on a platform is not selected there and is reported from the matrix as `unsupported` or `skipped` with its reason. A defect is pinned, not hidden (research R16). |
| Security and platform requirements | Threat boundary stated as RR1. "No mutation by reads … verified on each native platform": reported as not observed natively (VM05, VN08). Supply chain: `--locked` everywhere; no workflow edit. |
| Development workflow | Spec, plan and tasks precede implementation. Evidence goes to `docs/verification/`. Deferred work becomes proposed issues in the record (FR-048), not inline markers. `CHANGELOG.md` is release-please's and is not edited. |

**Re-check after design**: the design adds a shell script (not product code, runs no product
shell), reuses one test-plumbing file, and commits a transcript of synthetic data. None touches a
principle. One point is recorded under Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/010-release-verification/
├── spec.md
├── plan.md
├── research.md              # probes, the five-receipt search, the claims ledger, R1–R18, issues, assumptions
├── data-model.md            # claim, row, outcome, class, seeded string, surface, verdict, evidence
├── quickstart.md            # the entry command and how to read what it produces
├── contracts/
│   ├── scenario-matrix.md   # every row, its expectation and the citation for it
│   ├── fixtures.md          # fixtures/readiness and every seeded string
│   ├── evidence-format.md   # the entry command, environment capture, the transcript
│   ├── verdict-rules.md     # outcomes, classes, the rules, gaps, residual risks
│   └── readiness-record.md  # the outline of docs/verification/readiness.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
fixtures/readiness/                      # NEW, synthetic
├── README.md
├── store.json
├── bodies.json
├── policy.json
├── policy-search-only.json
├── policy-send-allowed.json
└── policy-work-bound.json

tests/
├── release_claims.rs                    # NEW: the suite's one binary; every test names its rows
├── readiness/                           # NEW: its modules (not a test target)
│   ├── mod.rs                           # declarations; #[allow(dead_code)] #[path = "../harness/process.rs"] mod process
│   ├── expect.rs                        # the expectation table, each entry with its citation
│   ├── wire.rs                          # request lines (decision 03 §6); reply readers
│   ├── service.rs                       # start/stop a configuration; bridges; the stop line; file modes
│   ├── owner.rs                         # the owner's endpoint client (owner-interface.md §5); holds the key
│   ├── audit.rs                         # the audit checker (audit-log.md §3–§6)
│   ├── canary.rs                        # seeded strings, surfaces, the scanner
│   └── evidence.rs                      # the transcript builder and sanitizer; rows.tsv; leak-scan.txt
└── harness/process.rs                   # EXISTING, unchanged, reused as plumbing

docs/verification/
├── readiness.sh                         # NEW: the entry command
├── readiness-transcript.txt             # NEW: generated by the suite, committed, reproduced byte for byte
└── readiness.md                         # NEW: the record, written from observations

README.md, AGENTS.md                     # one pointer each to the record and the entry command
```

**Structure Decision**: Everything is added beside the existing tests of the root package, so
the existing CI command runs it. No package is added and `src/`, `crates/`, `experiments/`,
`.github/`, `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` and the release configuration are not
touched. `tests/workspace_layout.rs` and the `independence` tests read `src/` and the manifests,
not `tests/` or `fixtures/`, so the new files do not disturb them (checked: the only directory
listings in tests are of `src/` trees and `fixtures/mail/eml/`).

## Design notes

- **One test, one or more rows; every row named.** Each test function's name starts with the
  rows it covers (`vs01_…`, `va01_va02_va03_…`), and reports them to `rows.tsv` when an evidence
  directory is set. The record's "Results by row" is filled from that file and from the matrix,
  never from memory.
- **One service per test.** Each test starts its own service in its own directory and stops it
  in order, so tests run in parallel and no row depends on another's state. The exception is the
  reference scenario, which is one test.
- **Expectations are data.** `tests/readiness/expect.rs` holds them as constants and small
  tables, each with a comment giving the citation the matrix gives. A reviewer can diff that file
  against scenario-matrix.md.
- **Replies are compared as parsed JSON for content and as bytes for sameness.** "The same
  refusal" (VU01, VI01, VT03) is a byte comparison after the request identifier is normalized,
  because a refusal that differs by one byte is a way to tell tools apart.
- **The owner client** reads `o.key`, greets, and exposes `send(line)`, `next()` with a bounded
  wait, and `expect_silence()` (a bounded short wait used only where the contract says nothing is
  sent). The key lives in one private field with no `Debug`.
- **The scanner** takes every surface's bytes as the test collected them (the plumbing already
  keeps a process's output), and a table of (string, name, allowed surfaces). It reports names.
- **Waiting.** `--approval-wait 1`. A row that expects "denied after the wait" waits for the
  reply. A row that expects "denied at once" (VA06) asserts the reply arrives and that no
  `approval_requested` record exists, not a duration.
- **Apple Mail.** `#[cfg(all(unix, not(target_os = "macos")))]` for the `same` and `uns` rows;
  `#[cfg(target_os = "macos")]` for VN04. The reason for the split is written above each
  attribute.
- **Windows.** `#[cfg(not(unix))]`: VP07. Static rows (VC04, VC05, VC07, VO01, VF01, VK13, VX)
  have no attribute. VO01 and VF01 read the usage line, which every platform prints.
- **The entry script** follows evidence-format.md §1 exactly. It is the only thing that runs
  `cargo` on the person's behalf.
- **The transcript** is produced by the suite, never written by hand. Its first version is
  committed only after it has been read line by line against the matrix (a task).
- **The record** is written last, from `rows.tsv`, `commands.tsv`, `environment.txt`,
  `leak-scan.txt` and the transcript of one cited run with a clean tree.

## Risks

| Risk | Handling |
| --- | --- |
| The suite finds a blocking defect | That is a result. Research R16: recorded, pinned, issue proposed, verdict `stop`. Product code changes only under FR-040, in its own task |
| An expectation written from a decision is wrong about the program, and the decision is ambiguous | The row fails; the task adjudicates against the cited text. If the decision is ambiguous the row is reported as a finding and the expectation is changed only with the citation (readiness-record.md §26) |
| The suite is flaky on a slow CI leg (timeouts, races) | Bounded waits of the reused plumbing (60 s); no fixed sleeps; racing rows assert only interleaving-independent facts and are out of the transcript |
| The committed transcript differs between Linux and macOS | It holds only the fake provider's exchanges, which the decisions make platform-neutral. If a leg differs, that is a finding about the program, recorded per platform |
| macOS: a defect makes a denied call reach Mail | No `tools/call` is sent to `--apple-mail` on macOS (R13) |
| A hang in CI | Every child is killed on drop; every wait is bounded; the service's diagnostics are always drained (#52) |
| The suite's own leak: the key in a failure message or in the transcript | The key has no `Debug`, the scanner reports names, the sanitizer writes the greeting literally, and VE02 scans the committed transcript for a 64-hex run |
| The verification is mistaken for an acceptance of the decisions or a statement of safety | The record's rules and the fixed `go` sentence (verdict-rules.md §6) |
| SP-008 or SP-009 lands and VO01 or VF01 fails | Intended (R14); proposed issue NI-3 says what to do |
| Running as uid 0 hides permission failures | Recorded in `environment.txt`; mode bits are asserted; refusal between accounts is gap G1 |
| The existing gate fails when re-run from the clean build | Recorded as a class-R failure and a prerequisite gap; the independent rows continue |

## Complexity Tracking

| Item | Why it is needed | Simpler alternative rejected because |
| --- | --- | --- |
| A second fixture set (`fixtures/readiness/`) beside `fixtures/mail/` | A scan that can name the leaked field needs a unique string in every field, and rule identifiers without an alias | Adding strings to `fixtures/mail/` would change the contract decision 02 fixed and every recorded case |
| A shell script as the entry command | "From a clean build" and "capture versions and commands" are steps around `cargo`, not inside a test | A Rust task runner would add a package and change `Cargo.lock`; a documented list of eight commands is not one command and would not be run the same way twice |
| Reuse of `tests/harness/process.rs` by `#[path]` | Robust process handling (drained output, bounded waits, kill on drop) already exists and is not an oracle | Rewriting it adds risk of hangs and no independence |
| A committed transcript that must be reproduced byte for byte | It is what makes "repeatable" checkable and shows a reader exactly what was returned | A record alone cannot be re-checked by a machine |
| Known-defect tests that pin observed behaviour (only if a defect is found) | The suite must stay runnable in CI while the defect drives the verdict | A failing test blocks every later pull request; an ignored test is forbidden by the constitution |
