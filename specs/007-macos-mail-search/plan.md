# Implementation Plan: Implement macOS Mail Search

**Branch**: `007-macos-mail-search` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/007-macos-mail-search/spec.md`

## Summary

Add the first native mail provider: read-only `mail.search` over one owner-bound mailbox of
Apple Mail, built so that everything except the conversation with Mail itself is tested on every
platform, and leave native support marked **unverified** with an exact checklist for a person
on a prepared Mac. No macOS host exists in this run; nothing about Apple Mail is observed, and
the prompt's pass criterion is not claimed.

A new crate, `sammy-mail-apple`, depends on the policy core alone. Its provider takes the
account and mailbox of the authorized binding, hands them with one fixed script to a
`Transport`, parses a strict, self-delimiting answer, and applies decision 02's normalization,
matching, ordering, tie-break and limit in Rust. The search text never leaves the process. The
real transport, compiled into the product only for macOS, starts `/usr/bin/osascript` (JavaScript
for Automation) by absolute path with an empty environment, a deadline and an output bound; it is
the only route to Apple Events that needs neither `unsafe` code nor a new dependency, and whether
to keep it is the maintainer's decision (research R1). The script resolves exactly one account by
identifier and one mailbox by exact name, reads four header properties of that mailbox's
messages, and names nothing else; a structural test holds its text to an allow-list.

A provider contract suite is written once and run against the in-memory provider and the new
one. The service gains `--apple-mail` in place of `--store`. Off macOS the service starts and
answers `unsupported`. The macOS CI legs compile, lint and test the gated code and run the
script's logic under the real script runner against a JavaScript stand-in, without starting or
addressing Mail. `docs/verification/macos.md` records all of it and carries the native
checklist, every row "not observed".

## Technical Context

**Language/Version**: Rust, edition 2024, the `stable` toolchain of `rust-toolchain.toml`; declared minimum 1.85, unchanged (research R19). One constant of JavaScript for Automation, run by macOS's own `osascript` (research R3).

**Primary Dependencies**: `sammy-core`: none (unchanged, not edited). `sammy-mail-memory`: unchanged. New `sammy-mail-apple`: `sammy-core` by path, nothing else. Root package `sammy`: the three crates by path, `serde` 1, `serde_json` 1. **No registry dependency is added**; `Cargo.lock` gains one path package.

**Storage**: None added. The provider keeps no message between calls.

**Testing**: `cargo test` in the root workspace and in `experiments/mcp`. A stand-in `Transport` for every rule that does not need Mail; `std::thread` for concurrency; ordinary system programs (`/bin/echo`, `/bin/sleep`, `/usr/bin/yes`, `/usr/bin/env`, `/usr/bin/printf`) for the bounded runner on Unix; `/usr/bin/osascript` against a JavaScript stand-in on the macOS legs. No new test dependency. No test contacts Mail.

**Target Platform**: Linux, macOS and Windows on x86_64 and aarch64 (the six CI legs). The provider serves only on macOS; elsewhere it reports `unsupported`. Native behaviour on macOS is unverified.

**Project Type**: Cargo workspace, now of four members (the core, the two providers, the root package with the `sammy` binary); the probe in its own workspace.

**Performance Goals**: None stated. Each search reads the headers of the whole bound mailbox, bounded at 5,000 messages and 30 seconds (research R4, R14; to be measured natively, N18).

**Constraints**: `unsafe_code = "forbid"`; no `unwrap`/`expect`/`panic!` in runtime paths (a poisoned lock is `provider_failure`); warnings are errors; `--locked`; synthetic data only; offline tests; no environment variable read; under `src/`, `cfg(` only in `src/endpoint/mod.rs` and no process start; in the new crate, `cfg(` only in `src/transport/mod.rs` and `src/lib.rs`, one `Command::new`; replies, diagnostics and audit records are fixed text or closed values; `CHANGELOG.md`, `.github/`, `docs/decisions/` and `crates/sammy-core/` not edited; CI never starts, addresses or scripts Mail.

**Scale/Scope**: One new crate of about eight source files; one new file and four changed files under `src/`; one example; 14 shared contract rows, 35 provider rows, 8 script rows, 9 transport rows, 6 harness rows, 4 command-line rows, 5 executable rows, 4 tool rows, 5 structure rows, 12 breakages, 22 native rows (contracts/scenario-matrix.md, contracts/native-checklist.md).

## What exists in the repository

Read on the branch; each path and symbol was checked to exist (research, "The code as it is").

| What | Where | Used how |
| --- | --- | --- |
| The provider interface | `crates/sammy-core/src/mail.rs`: `MailProvider`, `MailError`, `SearchRequest`, `SearchResult`, `MessageSummary`, `Sender`, `MessageId`, `ReceivedAt` | Implemented, not changed |
| The authorized request and its binding | `crates/sammy-core/src/engine.rs` (`Authorized`, `Dispatch::run`), `policy.rs` (`Binding`) | `Authorized::binding()` is the provider's only source of scope |
| Capability and permission as decision inputs | `crates/sammy-core/src/host.rs` (`HostState`, `OsPermission`, `ProviderCapabilities`), `src/service.rs` (`Host`, `MemoryHost`) | A second `Host` |
| The generic service | `src/service.rs` (`Service<P, H>`), `src/main.rs` (`serve`) | Instantiated with an enum of two providers |
| The command line and diagnostics | `src/cli.rs` (`Serve`, `USAGE`, `parse`), `src/diag.rs` (`Line`) | One option, one line |
| Replies and audit for every `MailError` | `src/mcp/reply.rs`, `src/audit.rs` | Unchanged |
| The in-memory provider | `crates/sammy-mail-memory/src/lib.rs` | The model for filtering and ordering; the second subject of the contract suite |
| The fixtures and the oracle | `fixtures/mail/{store,cases}.json`, `tests/mail_contract.rs`, `tests/support/` | Reused unchanged |
| Structural tests | `tests/independence.rs`, `tests/workspace_layout.rs`, `crates/sammy-mail-memory/tests/independence.rs` | Two edited as listed; the third is the model for the new crate's |
| Test harness | `tests/harness/` (`Spy`, `Gate`, `Gated`, `HostWith`, process helpers) | Reused |
| CI | `.github/workflows/ci.yml` | Not edited; the new default member is covered by the existing steps |

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | How |
| --- | --- | --- |
| I. The device owner decides | Pass | The provider runs only with `Authorized`; its scope is the binding of the policy that allowed the call; denied and invalid calls make zero transport calls (A01). A rebinding or revocation takes effect through the core's existing checks (A31). |
| II. Authorization depends on verified identity | Pass, unchanged | Nothing about callers changes. The provider never sees a caller identity. |
| III. Capabilities are narrow, typed and local | Pass, with a decision for the maintainer | One typed operation. No shell, no script supplied by anyone, no file path, no network. `unsafe` stays forbidden. The fixed script is sent to the system's script runner: a new process start, confined to one crate, one file, and macOS (FR-015; D12). Research R1 sets out why this was chosen over `unsafe` or a dependency and that the choice is the maintainer's. A missing platform capability returns `unsupported` (FR-017, FR-025). |
| IV. Independent core, platform code at the edges | Pass | `sammy-core` is not edited and gains no dependency. Platform choice is behind `cfg` in the new crate's `transport/mod.rs`; `src/` gains none (D13). |
| V. Returned data is untrusted; private data stays out of records | Pass | Header text is carried as data, never formatted into an error, diagnostic or audit record (A30, J5). The search text and the binding's values are not logged; the runner's diagnostic output is discarded unread. |
| VI. Evidence over claims | Pass | Native support is recorded as unverified; observed, documented, inferred and untested are separated; every native row starts "not observed" (FR-040 to FR-048). No test is skipped or weakened; platform-specific tests are compiled per target, not skipped at run time. "No mutation by reads ... MUST be verified on each native platform" is **not yet met** and is stated as such (N10 to N12). |

**Engineering constraints**: locked builds, no `unwrap` in runtime paths, fmt and clippy with
warnings denied, MSRV 1.85, synthetic data, no inline deferral markers (proposed issues NI-1 to
NI-6 are tasks), `CHANGELOG.md` untouched.

**Post-design re-check (after Phase 1)**: unchanged. The contracts add one crate, one option and
one diagnostic line; no tool, no code, no audit field. The one tension is principle III and the
process start, recorded under Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/007-macos-mail-search/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/requirements.md
├── contracts/
│   ├── apple-mail-provider.md     # crate surface, transport, script, answer, normalization, outcomes
│   ├── service-selection.md       # --apple-mail, start-up, the policy binding
│   ├── scenario-matrix.md         # every test row, changed earlier tests, breakages
│   ├── native-checklist.md        # N01-N22, all "not observed"
│   └── verification-record.md     # what docs/verification/macos.md must contain
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml                          # + member and default member; + path dependency
Cargo.lock                          # + one path package
crates/sammy-mail-apple/            # NEW
├── Cargo.toml                      # sammy-core by path, nothing else
├── src/
│   ├── lib.rs                      # exports; SUPPORTED
│   ├── provider.rs                 # AppleMailProvider: one search (contract §7)
│   ├── script.rs                   # FixedScript: the entry and the body, the only Mail text
│   ├── answer.rs                   # the strict parser
│   ├── normalize.rs                # decoding, sender rule, UTC time
│   ├── ids.rs                      # IdSource, ProcessKey
│   └── transport/
│       ├── mod.rs                  # Transport, TransportError, Target, SystemTransport; the cfg
│       ├── runner.rs               # bounded process runner; the one Command::new
│       └── system.rs               # macOS: the path, the six arguments; harness unit tests
└── tests/
    ├── independence.rs             # D11, D12
    └── script.rs                   # S01-S08
src/
├── provider.rs                     # NEW: Provider, ProviderHost, AppleMailHost (no cfg)
├── cli.rs                          # Source; --apple-mail; USAGE
├── diag.rs                         # Line::AppleMailUnsupported
├── main.rs                         # builds Service<Provider, ProviderHost>
└── lib.rs                          # mod provider
examples/
└── apple_mail_native_check.rs      # NEW: the comparison tool (run by a person)
tests/
├── provider_contract.rs            # NEW: P01-P14 for both providers
├── apple_mail_provider.rs          # NEW: A-rows
├── apple_mail_executable.rs        # NEW: X31-X35
├── mail_eml.rs                     # NEW: F01, F02
├── support/provider_contract.rs    # NEW: the shared suite
├── support/apple_stand_in.rs       # NEW: the stand-in transport and fixed id sources
├── independence.rs                 # D10, D13 (edited)
└── workspace_layout.rs             # D14 (edited)
fixtures/mail/eml/                  # NEW: ten generated message files
docs/verification/
├── macos.md                        # NEW: the record
└── apple-mail-snapshot.js          # NEW: read-only snapshot helper, run by a person
README.md, AGENTS.md, fixtures/mail/README.md   # status and pointers
```

**Structure Decision**: a new crate, because the root package may not start a program or choose
code by target (`tests/independence.rs`) and the core may depend on nothing. The crate depends on
the core alone, like the in-memory provider, so SP-008 can follow the same shape. The enum in
`src/provider.rs` keeps the service generic and the choice at run time.

## Design notes

- **One seam.** `Transport` is the only thing that differs between a test and a Mac. Everything
  above it is the same code on every platform; everything below it is twenty lines and
  `osascript`.
- **The needle stays home.** `Authorized::request()` is not read until the transport has
  returned. This is checked by a recording stand-in (A03), not by review alone.
- **All or nothing.** An answer is parsed whole before any message is used. A wrong count, a
  missing `end` or one bad digit discards it.
- **Two different stand-ins.** The Rust stand-in transport encodes answers with its own encoder,
  so the parser is not tested against itself. The JavaScript stand-in on macOS runs the real
  script body, so the script is not tested against a Rust imitation of itself.
- **The shared suite compares by message.** A provider with its own identifiers cannot be
  compared by label; subjects are unique in the fixtures and serve as the key. The tied pair is
  checked by rule.
- **The host cannot know about consent in advance** (research R10). It says "granted" and lets the
  provider report a refusal.
- **Verification tools are not product.** The snapshot script reads read state, so it lives in
  `docs/verification/`, is never compiled in, and is run by a person. The example program goes
  through `Engine` and the real provider only.

## Risks

| Risk | Effect | Mitigation |
| --- | --- | --- |
| A Mail term in the script is wrong (the dictionary was never retrieved) | Every native search fails with `provider_failure` | N02 reads the dictionary before anything else; the script and its allow-list change together in one reviewed place |
| The consent is attributed to the launching program, not Sammy | The OS grant is wider than Sammy | Stated, not hidden; N04, N05, N17; NI-1, NI-2 |
| Reading headers marks messages read | A read mutates | Untestable without Mail; N10 to N12; if observed, the provider must report `unsupported` |
| `osascript` does not behave as assumed (arguments, output, empty environment) | The transport fails on every Mac | H01 to H06 observe it on the macOS CI legs without Mail |
| Hosted macOS runners refuse or hang on `osascript` | A CI leg fails or stalls | The harness runs under a deadline of 120 seconds (the product's is 30); if it cannot run there, that is recorded and rows H are reported as not observed, not removed silently (research, assumption 11) |
| A real mailbox exceeds the bound or the deadline | `unsupported` or `unavailable` for the owner's actual inbox | Stated as a limit; N18; NI-3 |
| The first search times out behind the consent prompt | One `unavailable` | Stated; N04 records the timing; NI-5 |
| The script is later edited to do more | The read-only guarantee erodes | S01 to S08 fail; B9, B10 show they can |
| Fixture loading on the Mac changes received times (#19) | The expected order differs | The checklist says how to adjust and record |
| A leaked child process | Resource leak | The runner kills and reaps on every path; T02, T03 |

## Complexity Tracking

| Violation | Why needed | Simpler alternative rejected because |
| --- | --- | --- |
| A process start (`Command::new`) in a workspace that had none, to run a script interpreter (principle III: "no shell or generic script") | The only route to Apple Events without `unsafe` code or a new dependency | The script is fixed, compiled in, and held to an allow-list; nothing supplies or alters it. Returning `unsupported` on macOS would deliver no provider. A native binding relaxes a harder rule and is the maintainer's to allow (research R1) |
| A fourth workspace member | The root package may not hold platform code or start programs; the core may hold no I/O | Putting it in `src/` would mean weakening `tests/independence.rs` |
| JavaScript source text inside a Rust crate | The script must be reviewable in one place and testable as text | An external file could be replaced on disk |
| An example program and a snapshot script that exist only for verification | The native steps must be mechanical and cannot be done in this run | Prose instructions alone would leave the comparison to hand and eye |
