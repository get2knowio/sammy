# Implementation Plan: Build the Rust Policy Engine

**Branch**: `004-policy-engine` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/004-policy-engine/spec.md`

## Summary

Build the first product code: a policy core that decides every call (allow, deny or ask), records
the rule and policy revision behind each decision, and is the only way a request can reach a mail
provider. The core is a new library crate, `crates/sammy-core`, with no dependency, so that its
separation from MCP and OS libraries is enforced by the build. A provider accepts only an
`Authorized` value, which only `Engine::execute` can create, after an allow decision and a recheck
that the policy has not changed. An example owner policy is a JSON document read by a small strict
loader in the root package. Table-driven tests hold the engine to a committed decision matrix,
with a spy proving zero provider calls for every disallowed case, and `compile_fail`
documentation tests show that unauthorized input cannot be handed to a provider.

Nothing is served: no MCP, no approval step, no audit log, no native adapter, no tool.

## Technical Context

**Language/Version**: Rust, edition 2024, the `stable` toolchain of `rust-toolchain.toml`; declared minimum 1.85.

**Primary Dependencies**: `sammy-core`: none. Root package `sammy`: `sammy-core` (path), `serde` 1 (no default features, `std`, no `derive`), `serde_json` 1. Both external crates are already in `Cargo.lock` (research O6, O7, R14).

**Storage**: None. The policy document is given to the loader as text; nothing opens a file at run time. Where it is stored is issue NI-4.

**Testing**: `cargo test` (unit, integration and documentation tests, including `compile_fail`). No new test dependency.

**Target Platform**: Linux, macOS and Windows on x86_64 and aarch64 (the six CI legs). No platform-specific code.

**Project Type**: Cargo workspace: one library crate (the core) and the existing root package (binary placeholder, plus a new library target for the policy file loader).

**Performance Goals**: None stated. A decision is a scan of at most 256 rules.

**Constraints**: `unsafe_code = "forbid"`; no `unwrap`/`expect`/`panic!` in runtime paths; no IO, clock or environment in the core; synthetic data only; offline tests; private data out of `Debug`, `Display` and errors; `--locked` builds; warnings are errors.

**Scale/Scope**: One operation with a contract (`mail.search`), two reserved; about 20 public types; 47 matrix rows, 13 revision scenarios, 16 must-not-compile programs, 23 fixture cases, about 30 invalid-policy cases.

## What exists in the repository

| Item | State (documented) | Effect on this plan |
| --- | --- | --- |
| `Cargo.toml` | One package `sammy`, no dependencies, `serde_json` as a development dependency, lints in `[lints]` | Becomes a workspace root that is also the package (research R1) |
| `src/main.rs` | Prints "not implemented yet" | Unchanged |
| `tests/mail_contract.rs` | Checks `fixtures/mail/` against decision 02; has its own evaluator | Unchanged. The fixture provider in the new tests is written against decision 02, not copied from it; both are held to `cases.json` |
| `fixtures/mail/` | Synthetic store and 23 cases | Read by the new tests; unchanged |
| `experiments/mcp/` | A separate workspace with `rmcp` | Excluded from the root workspace; unchanged; not depended on |
| `.github/workflows/ci.yml` | Root commands plus `--manifest-path experiments/mcp/Cargo.toml` commands, six platforms | Existing commands unchanged: `default-members` makes them cover both packages (research O1, O4). One `msrv` job added in review (R21) |
| `.github/dependabot.yml` | `cargo` at `/` and `/experiments/mcp` | Unchanged |
| `docs/decisions/01`–`03` | On the branch through the stack; PRs #11, #22, #37 open | Read, not edited |
| `docs/verification/` | Does not exist | Created with two files |
| Release tooling | None | Nothing to configure (research R1) |

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Against `.specify/memory/constitution.md` v1.0.0.

| Principle | Requirement | How the plan meets it | Status |
| --- | --- | --- | --- |
| I. Deny by default | Unknown caller, unknown operation, invalid policy, no rule → deny | Checks 1–3 and 6; a locked engine denies everything; `replace` with an error locks (decision-matrix §1, §5) | Pass |
| I | Explicit deny takes precedence | Deny > ask > allow, order-independent (R6); M35, M36 | Pass |
| I | A disallowed request never reaches a provider; a spy proves it | Sealed `Authorized` (R3); spy count asserted on every deny and ask row and every refused revision scenario | Pass |
| I | Authorization rechecked immediately before execution | `Engine::execute` rechecks identity and generation and is the only constructor of `Authorized` | Pass |
| II. Identity from the transport | Identity only from a verified connection; shared profile where callers cannot be told apart | `Caller`/`VerifiedCaller`/`Profile::Local` (R8) | Pass |
| II | Name, version, description, arguments grant nothing | `ClaimedMetadata` has no conversion; `decide` never reads it; M02, M05, M26, M27; CF-11 | Pass |
| III. Narrow typed capabilities | No shell, script, generic call; validated before the provider | One trait method; `from_raw` before any rule; closed `Operation` | Pass |
| III | Opaque IDs, no native IDs | `MessageId` grammar; bindings are owner configuration, never in a request or result | Pass |
| III | Write actions need their own specification | `mail.send` is a name a policy can deny; no contract, no provider method | Pass |
| IV. Independent core, device decides | Core free of model, agent, MCP and OS libraries | Separate crate with empty dependencies; independence test | Pass |
| IV | Platform code behind target configuration; all six platforms | No platform code; CI unchanged and covering both packages | Pass (CI observation pending a PR) |
| IV | No `unsafe` | Workspace lint `forbid`; engine identity from a safe atomic counter | Pass |
| V. Private by default | Synthetic data only; nothing private in logs | Fixtures only; hand-written redacting `Debug`; marker test (R18) | Pass |
| V | Message text is data; injected instruction changes nothing | No input path from results to `decide`; M34 | Pass |
| VI. Evidence | Observed, documented and untested kept apart; every access-control requirement has a test; no skipped tests | Verification record contract; planning observations labelled and repeated in implementation; no `#[ignore]` | Pass |
| Development workflow | Deferred work is a tracked issue | NI-1 to NI-6 as filing tasks; existing issues referenced | Pass |
| Security requirements | Dependencies reviewed for licence and advisories | R14 records version, licence and declared toolchain; `dependency-review.yml` runs on the PR | Pass |

**Post-design re-check (after Phase 1)**: no change. Two points are stated limits, not violations:
the second recheck of decision 01's flows (before a result is released) is SP-006's because the
engine is used from one place here (research F4, NI-3); and the example policy's `mail.read: ask`
cannot yet yield a pending approval (research F5, NI-2). No entry is needed in Complexity
Tracking beyond the workspace conversion.

## Project Structure

### Documentation (this feature)

```text
specs/004-policy-engine/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── core-api.md
│   ├── policy-document.md
│   ├── decision-matrix.md
│   └── verification-record.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml                         # CHANGED: [workspace] + [workspace.package] + [workspace.lints]; runtime deps
Cargo.lock                         # CHANGED: new member; no new external package
src/
├── main.rs                        # unchanged
├── lib.rs                         # NEW: `pub mod policy_file;`
└── policy_file.rs                 # NEW: text → PolicyDraft → Policy (strict JSON walk)
crates/sammy-core/
├── Cargo.toml                     # NEW: no dependencies
├── src/
│   ├── lib.rs                     # crate docs, re-exports
│   ├── caller.rs  device.rs  host.rs  operation.rs
│   ├── mail.rs                    # arguments, request, results, MailError, MailProvider
│   ├── policy.rs                  # PolicyDraft → Policy, defects
│   ├── decision.rs                # Decision, Denial, Reason, Disclosure, Provenance
│   └── engine.rs                  # Engine, Call, Permit, PendingApproval, Authorized, Outcome
└── tests/
    ├── independence.rs            # manifest and sources name no library
    └── redaction.rs               # marker in no rendering
tests/
├── mail_contract.rs               # unchanged
├── support/mod.rs                 # NEW: spy provider, fixture provider, policy builders
├── policy_matrix.rs               # NEW: M01–M47, invariants, visible operations, committed file
├── policy_revisions.rs            # NEW: V01–V13
├── policy_fixture_conformance.rs  # NEW: the 23 cases through the engine
├── policy_file.rs                 # NEW: example policy, file and policy defects, error text
├── policy_identity.rs             # NEW: claimed metadata, unknown caller, injected instruction
└── workspace_layout.rs            # NEW: members == default-members; experiments excluded
fixtures/policy/
├── README.md                      # NEW
└── example-owner-policy.json      # NEW
docs/verification/
├── policy.md                      # NEW: the verification record
└── policy-matrix.md               # NEW: generated matrix
README.md  AGENTS.md  CHANGELOG.md # CHANGED: state of the repository
```

**Structure Decision**: A two-member workspace (research R1). The core's own tests need nothing
but the standard library; every test that needs JSON or the loader is an integration test of the
root package and reaches the engine only through its public interface. `dependabot.yml` is not
changed. `ci.yml` keeps its commands and gained one job in review, for the declared minimum Rust
(research R21).

## Design notes

- **Contracts are binding**: [core-api.md](./contracts/core-api.md) (surface, absences, must-not-compile list), [policy-document.md](./contracts/policy-document.md) (format, defects, order), [decision-matrix.md](./contracts/decision-matrix.md) (order of checks, rows), [verification-record.md](./contracts/verification-record.md).
- **Tests first**: the constitution (VI) requires a test for every access-control requirement. The matrix, revision, seal and invalid-policy tests are written against the contracts and seen failing (or, for `compile_fail`, seen not yet meaningful) before the engine logic is filled in.
- **Order of work**: workspace and empty crate (CI-equivalent commands green) → value types and validation → policy → decisions and engine with the seal → loader and example policy → matrix file and conformance → record, docs, issues.
- **Mapping to the spec**: US1 = seal + spy + revisions; US2 = matrix + positive search + conformance; US3 = policy and document; US4 = identity rows and CF-11; US5 = independence, redaction, platforms.

## Risks

| Risk | Mitigation |
| --- | --- |
| A `compile_fail` test passes for the wrong reason (research O9, O11) | One construct per block, a compiling twin, the observed error code recorded once (R4); B9 shows the test can fail |
| `default-members` drifts from `members` and CI silently skips a crate | `tests/workspace_layout.rs` |
| The workspace conversion disturbs the stacked branches or `experiments/mcp` | `exclude`; quickstart §6 builds the experiment; no file under it changes |
| Planning observations do not hold with the committed code or on another platform | Each is repeated in implementation; platforms are reported from CI only |
| Declared minimum toolchain not exercised by CI | Run once locally on 1.85 if installable, reported as such; issue #30 |
| Decisions 01–03 change before they are accepted | The record lists what was assumed; findings F1–F5 and the review list go to the maintainer |
| The interface defined here constrains SP-005 (synchronous trait, result types) | Flagged for review (R16); nothing is published |
| Reviewers read the type guarantee as stronger than it is | Limits stated in research R3, R15 and required in the record |

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| A second crate and a workspace, in a repository with one package | The core's independence from MCP and OS libraries must be enforced by the build (constitution IV, FR-006) | Modules in one package share that package's dependencies, so the boundary would rest on review alone once SP-005 adds `rmcp` |
| Two runtime dependencies in the root package | An owner-reviewable policy document must be parsed and its defects rejected (FR-018, FR-019) | A hand-written parser in a trust path is worse than two already-locked, widely reviewed crates; a Rust-only policy is not reviewable |
