# Implementation Plan: Implement Windows Mail Search

**Branch**: `008-windows-mail-search` | **Date**: 2026-12-26 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/008-windows-mail-search/spec.md`

## Summary

Add the second native mail provider: read-only `mail.search` over one owner-bound folder of
classic Outlook, built so that everything except the conversation with Outlook itself is tested
on every platform, and leave native support marked **unverified** with an exact checklist for a
person on a prepared Windows host. No Windows host exists in this run; nothing about Outlook is
observed, and the prompt's pass criterion is not claimed.

A new crate, `sammy-mail-outlook`, depends on the policy core alone and mirrors
`sammy-mail-apple`. Its provider checks the form of the authorized binding (a store fingerprint
and a folder identifier, both hexadecimal), hands them and the owner's profile name with one
fixed script to a `Transport`, parses a strict, self-delimiting answer, and applies decision 02's
normalization, matching, ordering, tie-break and limit in Rust. The search text never leaves the
process. The real transport, compiled into the product only for Windows, starts Windows
PowerShell by absolute path with six fixed arguments, a fixed environment, a deadline and an
output bound; it is the only route to COM that needs neither `unsafe` code nor a new dependency,
and whether to keep it is the maintainer's decision (research R1). The script attaches to a
running classic Outlook and never starts one, requires the open profile to be the owner's,
resolves exactly one store by fingerprint and the folder by identifier, reads six header columns
of a read-only table of that folder with an empty filter, and names nothing else; a structural
test holds its text to an allow-list.

The shared contract suite of spec 007 runs against the new provider unchanged, through one hook
for binding values. The service gains `--outlook <profile>`. Off Windows the service starts and
answers `unsupported`. **On Windows the service still does not start (issue #48), so no agent can
reach Outlook through Sammy yet**; the provider runs there only under a verification example that
goes through the policy engine. The Windows CI legs compile, lint and test the gated code and run
the script's logic under the real PowerShell against a PowerShell stand-in, without starting or
addressing Outlook. `docs/verification/windows.md` records all of it and carries the native
checklist, every row "not observed". The release-claims suite and readiness record of spec 010
are amended from "not built" to "built, natively not observed"; the verdict stays "revise".

## Hard invariants (binding on every task)

Copied from the request that started this work. A task that cannot be done within them stops and
reports.

1. Use synthetic data only. Never query a personal inbox or use live credentials.
2. Never claim an unobserved pass. Report observed, documented and untested results separately.
3. The device makes the final access decision. Keep the core independent of any model or agent
   runtime.
4. No `unsafe` code (the workspace forbids it). Expose no shell, generic script, send, delete or
   attachment tool.
5. Platform-specific code stays behind Rust target configuration; CI must stay green on Linux,
   macOS and Windows: six test legs including Windows x86_64 and aarch64, MSRV 1.85, clippy with
   `-D warnings` on the latest stable (currently 1.101, which is newer and stricter than the
   local toolchain).
6. Deferred work becomes a tracked GitHub issue, never an inline TODO.
7. No test against a real machine or a real mail application is available; synthetic automated
   tests are. Nobody has a prepared Windows and Outlook host. Native support therefore ships
   marked **unverified**, with the exact checklist in `docs/verification/windows.md`.
8. `CHANGELOG.md` is not edited. `release-please-config.json` gains the `Cargo.lock` extra-file
   entry for the new crate.
9. Never dismiss, answer or avoid a security prompt automatically; never change a security
   setting of Outlook, PowerShell or Windows; never start Outlook.

## Technical Context

**Language/Version**: Rust, edition 2024, the `stable` toolchain of `rust-toolchain.toml`; declared minimum 1.85, unchanged. One constant of Windows PowerShell 5.1 text, run by Windows's own `powershell.exe` (research R1).

**Primary Dependencies**: `sammy-core`: none (not edited). `sammy-mail-memory`, `sammy-mail-apple`: not edited. New `sammy-mail-outlook`: `sammy-core` by path, nothing else. Root package `sammy`: the four crates by path, `serde` 1, `serde_json` 1. **No registry dependency is added**; `Cargo.lock` gains one path package.

**Storage**: None added. The provider keeps no message between calls.

**Testing**: `cargo test` in the root workspace and in `experiments/mcp`. A stand-in `Transport` for every rule that does not need Outlook; `std::thread` for concurrency; ordinary system programs for the bounded runner (`/bin/echo`, `/bin/sleep`, `/usr/bin/yes`, `/usr/bin/env` on Unix; `cmd.exe`, `waitfor.exe` on Windows); `powershell.exe` against a PowerShell stand-in on the Windows legs. No new test dependency. No test contacts Outlook, a network or a real account.

**Target Platform**: Linux, macOS and Windows on x86_64 and aarch64 (the six CI legs). The provider can serve only on Windows; elsewhere it reports `unsupported`. The service does not run on Windows (#48). Native behaviour is unverified.

**Project Type**: Cargo workspace, now of five members; the probe in its own workspace.

**Performance Goals**: None stated. Each search starts one PowerShell process and reads the headers of the whole bound folder, bounded at 5,000 rows and 30 seconds (research R4, R14; to be measured natively, NW18).

**Constraints**: `unsafe_code = "forbid"`; no `unwrap`/`expect`/`panic!` in runtime paths; warnings are errors; `--locked`; synthetic data only; offline tests; no environment variable read; under `src/`, `cfg(` only in `src/endpoint/mod.rs` and no process start; in the new crate, `cfg(` only in `src/transport/mod.rs` and `src/lib.rs`, one `Command::new`; `crates/sammy-core`, `crates/sammy-mail-memory`, `crates/sammy-mail-apple`, `.github/`, `CHANGELOG.md` and `docs/decisions/` are not edited.

**Scale/Scope**: One new crate of about nine source files; four changed files under `src/`; one example; two helper scripts; 15 shared contract rows (P00 to P14), 35 provider rows, 17 script rows, 14 runner rows, 8 harness rows, 4 command-line rows, 5 executable rows, 3 tool rows, 7 structure rows, 17 breakages, 27 native rows, 6 new and 5 changed release rows (contracts/scenario-matrix.md, native-checklist.md, service-selection.md §7).

## What exists in the repository

Read on the branch at `a194101`; each path and symbol was checked to exist (research, "The code
as it is").

| What | Where | Used how |
| --- | --- | --- |
| The provider interface | `crates/sammy-core/src/mail.rs` | Implemented, not changed |
| The binding and its bound | `crates/sammy-core/src/policy.rs` (`Binding`, `MAX_TARGET = 256`, `is_target`) | The reason the store is bound by fingerprint |
| The first native provider | `crates/sammy-mail-apple/` | The model, file for file; **not edited and not depended on** |
| The provider and host enums | `src/provider.rs` (`Provider`, `ProviderHost`, `AppleMailHost`) | One more variant each; `OutlookHost` |
| The command line and diagnostics | `src/cli.rs` (`USAGE`, `Source`, `parse`), `src/diag.rs` (`Line::AppleMailUnsupported`) | One option with a value; one line |
| `serve` | `src/main.rs`: refuses first where `!endpoint::SUPPORTED`; builds the provider from `Source`; emits the unsupported line | One more match arm in each of the last two; the first is untouched |
| The shared contract suite | `tests/support/provider_contract.rs` (`ProviderUnderTest`, `contract!`), `tests/provider_contract.rs` | One hook; two instantiations |
| The Apple stand-in | `tests/support/apple_stand_in.rs` | The model for the Outlook stand-in |
| Named policies | `tests/support/mod.rs` (`named`, `engine`) | The hook rebuilds a named policy with mapped bindings |
| Structural tests | `tests/independence.rs`, `tests/workspace_layout.rs`, `crates/sammy-mail-apple/tests/independence.rs` | Two edited as listed; the third is the model |
| The Apple executable tests and example | `tests/apple_mail_executable.rs`, `examples/apple_mail_native_check.rs` | Models |
| The release-claims suite | `tests/release_claims.rs`, `tests/readiness/`, `specs/010-release-verification/contracts/`, `docs/verification/readiness.{md,sh}` | Amended as service-selection.md §7 |
| Release configuration | `release-please-config.json` | One entry |
| CI | `.github/workflows/ci.yml` | Not edited; the new default member is covered by the existing steps on all six legs |

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | How |
| --- | --- | --- |
| I. The device owner decides | Pass | The provider runs only with `Authorized`; its scope is the binding of the policy that allowed the call and the profile the owner named; denied and invalid calls make zero transport calls (O01). A rebinding or revocation takes effect through the core's existing checks (O30). |
| II. Authorization depends on verified identity | Pass, unchanged | Nothing about callers changes. No Windows endpoint is added, so no unchecked endpoint is introduced (#48). |
| III. Capabilities are narrow, typed and local | Pass, with a decision for the maintainer | One typed operation. No shell, no script supplied by anyone, no file path, no network. `unsafe` stays forbidden. The fixed script is sent to the system's PowerShell: a second process start in the workspace, confined to one crate, one file and Windows (FR-016; D17, D20). Research R1 sets out why, and NI-1 asks the maintainer to keep or replace it. |
| IV. Independent core, platform code at the edges | Pass | `sammy-core` is not edited. Platform choice is behind `cfg` in the new crate's `transport/mod.rs`; `src/` gains none (D18). |
| V. Returned data is untrusted; private data stays out of records | Pass | Header text is data, never formatted into an error, diagnostic or audit record (O29, J10). The search text, the profile and the binding's values are not logged; the helper's diagnostic output is discarded unread. |
| VI. Evidence over claims | Pass | Native support is recorded as unverified; observed, documented, inferred and untested are separated; every native row starts "not observed" (FR-050 to FR-059). No test is skipped or weakened; platform-specific tests are compiled per target. "No mutation by reads ... MUST be verified on each native platform" is **not yet met** and is stated as such. |

**Engineering constraints**: locked builds, no `unwrap` in runtime paths, fmt and clippy with
warnings denied, MSRV 1.85, synthetic data, no inline deferral markers (proposed issues NI-1 to
NI-8 are tasks), `CHANGELOG.md` untouched.

**Post-design re-check (after Phase 1)**: unchanged. The contracts add one crate, one option and
one diagnostic line; no tool, no code, no audit field, no endpoint. The tensions are principle
III and the process start, and that the feature ships a provider nothing can yet reach; both are
under Complexity Tracking and in research, "Assumptions the maintainer should review".

## Project Structure

### Documentation (this feature)

```text
specs/008-windows-mail-search/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/requirements.md
├── contracts/
│   ├── outlook-provider.md        # crate surface, transport, script, answer, normalization, outcomes
│   ├── service-selection.md       # --outlook, start-up, the policy binding, release-claims amendments
│   ├── scenario-matrix.md         # every test row, changed earlier tests, breakages
│   ├── native-checklist.md        # NW01-NW27, all "not observed"
│   └── verification-record.md     # what docs/verification/windows.md must contain
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml                          # + member and default member; + path dependency
Cargo.lock                          # + one path package
release-please-config.json          # + Cargo.lock extra-file entry for sammy-mail-outlook
crates/sammy-mail-outlook/          # NEW
├── Cargo.toml                      # sammy-core by path, nothing else
├── src/
│   ├── lib.rs                      # exports; SUPPORTED
│   ├── provider.rs                 # OutlookProvider: one search (contract §7); the shape check
│   ├── profile.rs                  # Profile
│   ├── script.rs                   # FixedScript: the entry and the body, the only Outlook text
│   ├── answer.rs                   # the strict parser
│   ├── normalize.rs                # decoding, sender rule, UTC time
│   ├── ids.rs                      # IdSource, ProcessKey
│   └── transport/
│       ├── mod.rs                  # Transport, TransportError, Target, SystemTransport; the cfg
│       ├── runner.rs               # bounded process runner; the one Command::new; TR rows
│       └── system.rs               # Windows: the path, the arguments, the environment; HW rows
└── tests/
    ├── independence.rs             # D16, D17, D21
    └── script.rs                   # PS01-PS17
src/
├── provider.rs                     # + Provider::Outlook, ProviderHost::Outlook, OutlookHost (no cfg)
├── cli.rs                          # + Source::Outlook; --outlook <profile>; USAGE
├── diag.rs                         # + Line::OutlookUnsupported
└── main.rs                         # + one arm building the provider; + one arm for the line
examples/
└── outlook_native_check.rs         # NEW: the comparison tool (run by a person)
tests/
├── provider_contract.rs            # + outlook_ascending, outlook_descending
├── outlook_provider.rs             # NEW: O-rows
├── outlook_executable.rs           # NEW: X41-X45
├── outlook_tools.rs                # NEW: E05
├── support/provider_contract.rs    # + the binding hook (P00)
├── support/outlook_stand_in.rs     # NEW: the stand-in transport
├── independence.rs                 # D15, D18, D20 (edited)
├── workspace_layout.rs             # D19 (edited)
├── executable.rs, apple_mail_executable.rs   # the usage text they quote
└── release_claims.rs, readiness/{expect,service}.rs   # VO rows
docs/verification/
├── windows.md                      # NEW: the record
├── outlook-identifiers.ps1         # NEW: read-only helper, run by a person
├── outlook-snapshot.ps1            # NEW: read-only helper, run by a person
└── readiness.md, readiness-transcript.txt     # regenerated
specs/010-release-verification/contracts/{scenario-matrix,verdict-rules}.md   # amended
README.md, AGENTS.md, SECURITY.md, fixtures/mail/README.md   # status and pointers
```

**Structure Decision**: a new crate, for the reasons of spec 007: the root package may not start
a program or choose code by target, and the core may depend on nothing. It depends on the core
alone and shares no code with `sammy-mail-apple`; the bounded runner is written a second time
rather than moved into a shared crate, so that spec 007's code is not touched by this feature
(NI-8 proposes sharing it later).

## Design notes

- **One seam.** `Transport` is the only thing that differs between a test and a Windows host.
- **The needle stays home.** `Authorized::request()` is not read until the transport has
  returned; checked by a recording stand-in (O03).
- **Digits only.** The three values that leave the process are hexadecimal text, checked in Rust
  before anything starts (O04, O07), and they travel in the environment, never as arguments,
  because PowerShell treats arguments after `-Command` as code.
- **A narrow dialect.** The script uses no pipeline, cmdlet, double-quoted string or comment, so
  that a small lexer can hold every token to a list (PS01 to PS17). It contains no double quote
  or backslash, so that argument quoting has nothing to escape.
- **Attach, never start.** The script counts processes first and uses the running object; it has
  no term that creates one.
- **All or nothing.** An answer is parsed whole before any message is used.
- **Three different stand-ins.** The Rust stand-in transport encodes answers with its own
  encoder; the PowerShell stand-in on Windows runs the real script body; SHA-256 is checked
  against published vectors in the PowerShell harness, and the Rust side never computes it.
- **The suite's hook is an identity for everyone else.** Rows are untouched.
- **The runner is testable where this work happens.** It is compiled into unit tests on every
  target, with the environment and directory as parameters; only the product build is gated.
- **Where the service runs, the provider does not; where the provider runs, the service does
  not.** `serve --outlook` is therefore fully tested as "unsupported" on Linux and macOS and as
  "does not start" on Windows, and nothing else can be said about it.
- **Verification tools are not product.** The two helper scripts read more than the product may,
  live in `docs/verification/`, and are run by a person.
- **The first CI run is a measurement.** The Windows-only code and the HW rows are first compiled
  and run on CI. The pre-authorized corrections are: additional user-independent environment
  constants (research R2); script corrections within the rules of outlook-provider.md §3.3, made
  in the contract and the code together. Anything beyond those stops and is reported.

## Risks

| Risk | Effect | Mitigation |
| --- | --- | --- |
| An Outlook term or property tag in the script is wrong (five tags are from familiarity) | Every native search fails with `provider_failure` | NW02 checks the terms before anything else; the script, its allow-list and the contract change together |
| PowerShell does not start, or cannot reach COM, with the fixed environment | The transport fails on every host | HW01 observes the first half on CI; NW21 the second; research R2's correction; NI-2 |
| The script text does not survive argument quoting | Every search fails | HW01, HW02 on CI |
| Security software blocks or flags PowerShell started with a long command | `provider_failure` or `unavailable` for the owner; alarm | Stated; NW24; NI-1, NI-7 |
| A store identifier's text is not stable, or exact comparison rejects the right folder | Bindings stop resolving (`unknown_mailbox`) | Fails closed; NW03, NW19; `CompareEntryIDs` as the documented correction |
| Reading a table marks messages read or mounts a store | A read mutates | Untestable without Outlook; NW11 to NW13; if observed, the provider must report `unsupported` |
| Table text is cut by bytes (#18) | Missed matches for long non-ASCII subjects | Stated; NW17 |
| The Object Model Guard prompts, and the deadline passes | `unavailable`, with a prompt left on screen | Stated; never answered by Sammy; NW04, NW23; NI-5 |
| New Outlook answers to the classic name (#15) | The script treats it as classic | NW07 before anything else on such a host; stated as untested |
| The hosted Windows runners (notably ARM64) lack PowerShell 5.1 at the path or cannot run it | HW rows fail on a leg | HW01 says why; rows are reported not observed, never removed |
| CI's clippy is newer than the local one | The lint job fails on first push | Expected (spec 007 met it); fix forward; the cross-target clippy of quickstart §2 reduces it |
| The feature is read as "Outlook works" | A false claim | Every status line says unverified and unreachable on Windows; VO rows pin it |
| A leaked child process | Resource leak | The runner kills and reaps on every path; TR02, TR03, TR10, TR12 |

## Complexity Tracking

| Violation | Why needed | Simpler alternative rejected because |
| --- | --- | --- |
| A second process start (`Command::new`), to run a script interpreter (principle III: "no shell or generic script") | The only route to COM without `unsafe` code or a new dependency | The script is fixed, compiled in, and held to an allow-list; nothing supplies or alters it. A native binding relaxes a harder rule and is the maintainer's to authorize (NI-1). Returning `unsupported` everywhere would deliver no provider |
| A fifth workspace member, with its own copy of the bounded runner | Each provider depends on the core alone; spec 007's crate is not edited | A shared runner crate changes CI-verified code of spec 007 for no behaviour; proposed as NI-8 |
| PowerShell source text inside a Rust crate | The script must be reviewable in one place and testable as text | An external file could be replaced on disk, and would be subject to the execution policy |
| A provider no agent can reach on any platform | The prompt asks for the provider; the endpoint on Windows is a separate, undecided security design (#48) | Building an endpoint blind, without `unsafe` or a dependency, has no small safe form (research R12) |
| Amending the contracts of spec 010 and one trait of spec 007's test support | Their statements ("not built", literal bindings) become false or unusable | Leaving VO01 as it is would make the release-claims suite fail by design on a true change |
| An example program and two helper scripts that exist only for verification | The native steps must be mechanical and cannot be done in this run | Prose alone would leave the comparison to hand and eye |
