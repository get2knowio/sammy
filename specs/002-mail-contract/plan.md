# Implementation Plan: Prove the Mail Contract Works Across Platforms

**Branch**: `002-mail-contract` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

Define the `mail.search` contract and the `MailProvider` it is served by, and show that the
contract is exact enough to be checked by a machine. Three things are delivered: the decision
document `docs/decisions/02-mail.md`; a synthetic fixture set under `fixtures/mail/` with ten
messages, two aliases and twenty-three recorded requests, including the five-result search and
its expected ordered IDs; and one Rust integration test, `tests/mail_contract.rs`, that loads
the fixtures, applies the contract's written rules through a small reference evaluator, and
confirms every recorded outcome together with determinism, scope and the ability to fail.

The native side is desk research. What Apple and Microsoft document about automation, consent
and the object model is recorded with labels; Apple Mail and classic Outlook are compared with
the contract rule by rule; new Outlook is assessed on its own. No macOS or Windows host and no
authorized test profile are available, so no probe is run: each native platform is reported as
unverified, with the exact probe steps and a tracked issue.

The reference evaluator is a **test oracle**. It is not the mail provider, it is not compiled
into the binary, and nothing in `src/` changes. The policy engine, the fake provider, the MCP
server and the native adapters belong to SP-004, SP-005, SP-007 and SP-008.

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain (`rust-toolchain.toml`), `rust-version = "1.85"` in `Cargo.toml`; Rust 1.97.0 is installed in the planning environment (observed). Markdown for the document, JSON for the fixtures.

**Primary Dependencies**: One new **development** dependency, `serde_json`, used untyped (`serde_json::Value`) and only by the integration test. `[dependencies]` stays empty, so the shipped binary still has none. `Cargo.lock` is regenerated and committed because every build and CI job uses `--locked`. Justification and alternatives: [research.md](./research.md), R10.

**Storage**: Files in the repository only: `docs/decisions/02-mail.md`, `fixtures/mail/README.md`, `fixtures/mail/store.json`, `fixtures/mail/cases.json`. Nothing is written at run time.

**Testing**: `cargo test --all-features --locked`, which picks up `tests/mail_contract.rs` automatically; thirteen test functions, C1 to C13 of [contracts/conformance.md](./contracts/conformance.md). The repository gate is `cargo fmt --all -- --check && cargo clippy --all-targets --all-features --locked -- -D warnings && cargo test --all-features --locked`. Reviewer validation is [quickstart.md](./quickstart.md).

**Target Platform**: The test runs on all six CI platforms (Linux, macOS and Windows, each on x86_64 and aarch64) with no platform-specific code, no network, no mail application and no account. The subject matter covers Apple Mail on macOS and Outlook on Windows, but nothing is run against them.

**Project Type**: Design decision with a machine-checkable fixture contract, inside a single-crate Rust project whose `src/main.rs` is a placeholder.

**Performance Goals**: Not applicable. Ten messages and twenty-three cases; the test is expected to take well under a second after compilation.

**Constraints**: Synthetic data only; no inbox, account or credential. No `unsafe`; no `unwrap` (the crate warns on `clippy::unwrap_used`, and CI denies warnings for all targets, tests included); no dead code (`RUSTFLAGS=-D warnings` in CI). No `#[cfg(target_os)]`, no `#[ignore]`, no randomness, no clock, no environment variable other than `CARGO_MANIFEST_DIR`. A source that cannot be opened is recorded as not retrieved and nothing is attributed to it. No claim of an unobserved pass: a native platform without a probe record is unverified, and a CI platform whose run was not read is not observed. No cloud route to mail is introduced or proposed. No shell, script, send, delete or attachment tool. Deferred work becomes a tracked issue.

**Scale/Scope**: One document of seventeen sections; three fixture files; one test file (a few hundred lines); one line in `Cargo.toml`; a regenerated `Cargo.lock`; one `CHANGELOG.md` entry. Three platforms assessed, two native applications compared rule by rule.

### What exists in the repository (observed 2026-12-23)

- `src/main.rs` is a placeholder that prints "not implemented yet". `Cargo.toml` has an empty `[dependencies]` table, forbids `unsafe_code`, and warns on `clippy::all` and `clippy::unwrap_used`. `Cargo.lock` lists the one package.
- There is no `tests/` directory and no `fixtures/` directory. `docs/decisions/` holds `01-trust.md` only. There is no `docs/verification/`.
- `.github/workflows/ci.yml` runs fmt and clippy on Linux, then clippy, `cargo test --all-features --locked` and a release build on Linux x86_64 and aarch64, macOS aarch64 and x86_64, and Windows x86_64 and aarch64, with `RUSTFLAGS=-D warnings`. `dependency-review.yml` fails a pull request on a moderate or higher advisory. Dependabot covers cargo.
- `.gitattributes` sets `* text=auto eol=lf`, so fixture files have LF line endings on every platform.
- This branch is built on `001-trust-boundary`, which is not merged to `main`. `docs/decisions/01-trust.md` is therefore present here and absent from `main`.
- `.specify/feature.json` (ignored by git) points at `specs/002-mail-contract`. There is no `.specify/extensions.yml`, so no Spec Kit hooks run.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Checked against `.specify/memory/constitution.md` version 1.0.0.

| Principle | What it requires here | Status |
| --- | --- | --- |
| I. The Owner Decides, on the Device | The contract must leave every access decision to the owner's policy and never let a provider decide. FR-018 and FR-020: only an already authorized request enters a provider; a policy denial is not a provider error and never reaches one; an ID grants no authority (FR-014). This feature builds no enforcement, so the principle's spy test attaches to SP-004. | Pass |
| II. Identity Comes Only from a Verified Connection | The request carries no caller or agent, and no argument names an account (FR-006, FR-020). The alias means only what the owner bound it to (FR-007). | Pass |
| III. Narrow, Typed Capabilities | A typed request, result and error (FR-018); unknown arguments rejected (FR-006); `unsupported` instead of a cloud fallback (FR-019, FR-036); no send, delete, attachment or script operation in the contract (FR-002); no `unsafe`. | Pass |
| IV. An Independent Core, Native Adapters | The contract is defined without reference to a model, an agent runtime, an MCP library or an OS library; the same rules on every platform, `unsupported` rather than approximation (FR-019). The test has no platform-specific code. No core or adapter code is written. | Pass |
| V. Returned Data Is Untrusted, Private Data Stays Out of Logs | Returned text cannot change a search or authorize anything (FR-017), shown by the instruction-like fixture. Errors carry no content, search term or identifier (FR-015). The test prints fixture labels on failure, which are synthetic. | Pass |
| VI. Evidence Over Claims (NON-NEGOTIABLE) | Synthetic data only (FR-005); observed, documented and untested reported separately per platform (FR-040); a missing host leaves the adapter unverified with exact remaining steps (FR-037, FR-038); every testable requirement of the contract has an automated test (FR-027 to FR-031); no test is skipped or weakened (conformance contract). | Pass |
| Security: least privilege | The smallest native permission is recorded per application (FR-034); the probe procedure forbids changing security settings. | Pass |
| Security: no mutation by reads | FR-016 makes the search read-only and requires `unsupported` where that cannot be guaranteed. Verification on each native platform is a probe step and stays untested here; the document must say so. | Pass |
| Security: supported platforms, toolchain, supply chain | The test runs on all six platforms; fmt and clippy pass; the one new dependency is locked, development-only, and reviewed by the existing workflow. No workflow file changes. | Pass |
| Workflow: decisions are written down | The deliverable is in `docs/decisions/`. Verification evidence for native platforms will go to `docs/verification/` when SP-007 and SP-008 produce it. | Pass |
| Workflow: deferred work becomes a tracked issue | FR-038, FR-041, FR-043; tasks file the issues. | Pass |
| Workflow: user-visible changes in `CHANGELOG.md` | A task adds an "Unreleased" entry. | Pass |

**Two points that are not deviations but need saying.**

1. Principle VI requires an automated test for "every access-control requirement". The scope of
   `mail.search` is an access-control requirement, and this feature tests it against the
   reference evaluator and the fixtures. That shows the contract is checkable and the fixtures
   discriminate; it does not show that any real provider enforces scope. Each provider must pass
   the same cases (SP-005, SP-007, SP-008), and the document must not present the oracle's pass as
   a provider's.
2. "No mutation by reads … MUST be verified on each native platform." It cannot be verified
   here. The requirement is carried as probe steps A5, A8, W4 and W10 and as a tracked issue per
   platform, and both native platforms are reported as unverified.

**Gate result**: Pass. No violations, so Complexity Tracking is empty.

**Post-design re-check (after Phase 1)**: Pass. The design adds one test file, one development
dependency and data files. It adds nothing to `src/`, no tool, no adapter, no network use and no
workflow change. The contracts require every section the principles call for (labels,
per-platform evidence, unverified status, unsupported cases, closing report).

## Project Structure

### Documentation (this feature)

```text
specs/002-mail-contract/
├── plan.md              # This file
├── research.md          # Phase 0: source register, documented vs inferred, decisions R1 to R14
├── data-model.md        # Phase 1: contract values, fixture entities, document vocabulary
├── quickstart.md        # Phase 1: reviewer validation guide
├── contracts/
│   ├── mail-search.md         # The mail.search and MailProvider contract
│   ├── fixtures.md            # Format and full content of fixtures/mail/
│   ├── conformance.md         # The automated checks C1 to C13
│   ├── native-probe.md        # Probe procedure for a prepared host
│   └── decision-document.md   # Required structure of docs/decisions/02-mail.md
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Applicability of the Phase 1 artifacts

- **research.md**: applicable and produced.
- **data-model.md**: applicable. Part A gives the contract's value shapes and validation rules; part B the fixture entities; part C the closed vocabularies of the document.
- **contracts/**: applicable. The feature exposes three interfaces to later specs: the `mail.search` contract, the fixture set, and the decision document. A fourth file fixes what the automated check must do, and a fifth the probe procedure.
- **quickstart.md**: applicable as a validation guide with runnable commands.
- **Agent context file**: the plan workflow in this Spec Kit version does not update one. `AGENTS.md` already says fixtures live under `fixtures/`; no edit is needed.

### Source Code (repository root)

```text
docs/
└── decisions/
    ├── 01-trust.md      # UNCHANGED (prerequisite)
    └── 02-mail.md       # NEW: the decision document

fixtures/
└── mail/
    ├── README.md        # NEW: what the set is, format, inventory, the five-result answer
    ├── store.json       # NEW: 2 accounts, 2 aliases, 10 messages
    └── cases.json       # NEW: 23 recorded requests with expected outcomes

tests/
└── mail_contract.rs     # NEW: loader, reference evaluator (test oracle), checks C1 to C13

Cargo.toml               # CHANGED: [dev-dependencies] serde_json
Cargo.lock               # CHANGED: regenerated for the new development dependency
CHANGELOG.md             # CHANGED: one "Unreleased" entry

src/
└── main.rs              # UNCHANGED placeholder
```

**Structure Decision**: Single crate, unchanged layout. The only new code is one integration
test at `tests/mail_contract.rs`, which Cargo discovers without configuration and which cannot
be linked into the binary. Fixtures live at `fixtures/mail/`, the location `AGENTS.md` and the
prompt name. No module is added under `src/`, no library target is created, and no `MailProvider`
trait is compiled (research.md, R11): crate layout is SP-004's decision.

## Phase 0: Research

Complete. See [research.md](./research.md). There were no NEEDS CLARIFICATION markers in the
Technical Context. Outcomes that shape the tasks:

- **Apple**: eleven pages on `developer.apple.com` were retrieved directly. They document the
  consent model for Apple events and AppleScript's filter and text comparison. **Mail's scripting
  dictionary was not retrieved** (it ships inside the application), so nothing is attributed to
  Mail's scripting interface and every Apple Mail mapping is untested.
- **Microsoft**: `learn.microsoft.com` and `support.microsoft.com` were refused. Twenty-four pages
  of the Outlook object model reference and one page on new Outlook were read from Microsoft's
  public documentation repositories, pinned by commit. They document a folder-scoped read-only
  table with a subject filter, the Object Model Guard and its protected members (sender fields
  among them), entry IDs, and that COM add-ins are not supported in new Outlook.
- **JMAP**: RFC 8621 and RFC 8620 were read from the authors' repository, not from the RFC
  Editor, which was refused. Used for vocabulary only.
- **MCP**: the 2026-07-28 "Tools" page, at the commit `01-trust.md` pins, for the shape of
  schemas and errors.
- Fourteen planning decisions (R1 to R14) fix the matching rule, the time format, the order, the
  ID, the errors, the fixture format, where the check lives, the one dependency, the trait as
  prose, and the probe as a procedure.
- Three per-platform hypotheses are recorded as inferred starting points, not conclusions.

## Phase 1: Design

Complete. See [data-model.md](./data-model.md), the five files under [contracts/](./contracts/)
and [quickstart.md](./quickstart.md).

## Risks

| Risk | Effect | Handling |
| --- | --- | --- |
| The test confirms only what its author wrote into it. | A pass that means nothing. | Expected lists are derived by hand before the first run (FR-025); the five-result list is also a literal in the test (C2); wrong-rule variants must change an answer (C10); the quickstart has three edits that must fail. |
| The oracle is mistaken for the provider, or its pass for a native result. | A later spec skips its own tests, or a release claim overstates. | The plan, the conformance contract and the document all say "test oracle"; C13 is described as saying nothing about a native application; platform status needs a probe record. |
| Mail's scripting dictionary stays unread. | Apple Mail coverage stays `open`; SP-007 starts without knowing whether a one-mailbox subject query exists. | Recorded as not retrieved; first step of the macOS probe; tracked issue. |
| Outlook returns sender fields only behind the Object Model Guard, or cuts subjects shorter than 255 characters. | The contract's result fields or length bound may be unmeetable on Windows without a prompt. | Documented as gaps with sources; probe steps W8 and W11; if confirmed, the Windows adapter reports `unsupported` or the contract is revised by a later decision. |
| The mirror text differs from the published pages. | A `documented` claim could be wrong about what the site says. | Commit-pinned URLs are cited as the thing read; the comparison is a tracked issue. |
| The new dependency fails the dependency review, or resolves differently under `rust-version = "1.85"`. | A red check on the pull request. | The implementer records what resolves and runs the gate with `--locked`; an advisory is fixed at its cause, not waived. |
| A check passes on Linux and fails on Windows or macOS (path handling, line endings). | Red CI on platforms that cannot be reproduced locally. | Paths from `CARGO_MANIFEST_DIR` with `Path::join`; JSON does not depend on line endings; `.gitattributes` forces LF; the other five platforms are `not-observed` until the CI run is read. |
| The trust decision changes after this lands. | IDs and bindings per profile may need to become per client. | The dependency table in research.md says what would change; the search rules would not. |

## Complexity Tracking

No constitution violations. Nothing to justify.
