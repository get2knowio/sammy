# Implementation Plan: Validate the Trust Boundary

**Branch**: `001-trust-boundary` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

Produce one decision document, `docs/decisions/01-trust.md`, that settles whose identity Sammy
can enforce. It draws the local stdio flow and the federated gateway flow, marks what each
component knows and accepts as proof, compares a client-launched server with an owner-managed
service, works through five scenarios and three adversaries, and gives an independent
proceed / revise / stop verdict for each of three deployments.

The approach is desk research and written analysis. Sources are fetched and pinned, every claim
is labelled documented, inferred or untested, and the document's structure is fixed in advance
by [contracts/decision-document.md](./contracts/decision-document.md) so that completeness can
be checked mechanically. No product code is written.

## Technical Context

**Language/Version**: Markdown (CommonMark with tables and Mermaid `sequenceDiagram` blocks). No Rust is written. The repository toolchain (stable Rust, edition 2024, `rust-version` 1.85 in `Cargo.toml`) is used only to confirm the existing build is unaffected.

**Primary Dependencies**: None added. Inputs are public documents: the MCP specification (authorization and transports), the OpenClaw gateway handshake, auth, node-host and pairing pages, and the Grok Bot local-execution page. See [research.md](./research.md) for what was and was not retrieved.

**Storage**: One new file in the repository, `docs/decisions/01-trust.md`. `docs/` does not exist yet and is created by this feature.

**Testing**: No automated test is added, because nothing executable is built. Verification is the reviewer checklist in [quickstart.md](./quickstart.md) (structural checks with `grep` and `git diff`, then a read-through against the spec's success criteria), plus the repository's existing gate, `cargo fmt --all -- --check && cargo clippy --all-targets --all-features --locked -- -D warnings && cargo test --all-features --locked`, to show the change broke nothing.

**Target Platform**: Readers on the repository host. The subject matter covers Linux, macOS and Windows, but nothing is run on them here.

**Project Type**: Documentation deliverable (design decision) inside a single-crate Rust project.

**Performance Goals**: Not applicable. The one time-based target is the spec's SC-001: a new reader finds the local answer in under ten minutes.

**Constraints**: Synthetic data only. No live account, inbox or credential. No vendor product is installed or signed in to. A source that cannot be opened is recorded as not retrieved and nothing is attributed to it. No claim of an unobserved pass. During implementation the only files that change are `docs/decisions/01-trust.md`, `CHANGELOG.md` and the checkboxes in this feature's `tasks.md`.

**Scale/Scope**: One document. Three deployments, three flow diagrams (two local, one federated), five scenarios, three adversaries, three required primary sources.

### What exists in the repository (observed 2026-12-23)

- `src/main.rs` is a placeholder that prints "not implemented yet". `Cargo.toml` has no dependencies and forbids `unsafe_code`.
- There is no `docs/` directory, no `fixtures/`, no `experiments/`, and no `tests/`.
- `specs/` holds only `prompts/` (ten prompt files and a README) and this feature's directory.
- Governance files are present: `AGENTS.md`, `CLAUDE.md` (one line, `@AGENTS.md`), `.specify/memory/constitution.md` version 1.0.0, `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`.
- `.github/workflows/` holds `ci.yml`, `codeql.yml`, `dependency-review.yml` and `pr-title.yml`.
- There is no `.specify/extensions.yml`, so no Spec Kit hooks run.

No earlier decision or verification document exists, so this feature has no prior work to reconcile with beyond `README.md` and the constitution.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Checked against `.specify/memory/constitution.md` version 1.0.0.

| Principle | What it requires here | Status |
| --- | --- | --- |
| I. The Owner Decides, on the Device | The decision must keep the final say on the device, let a gateway narrow but not override, and place approvals on an owner-only channel separate from MCP. Carried by spec FR-007, FR-011(d), FR-017. | Pass |
| II. Identity Comes Only from a Verified Connection | No model-supplied name selects privileges; indistinguishable callers share a least-privilege profile or are denied; listing and calling are separate. Carried by FR-011(a)–(c), (e). | Pass |
| III. Narrow, Typed Capabilities | The feature adds no tool, and must not propose a shell, script, send, delete or attachment tool. FR-001 forbids adding any; the document's bypass section (FR-010) describes such access only as something outside Sammy. | Pass |
| IV. An Independent Core, Native Adapters | The decision must not tie the core to a model, agent runtime, MCP library or OS library. Carried by FR-011(f). No code is written, so nothing can violate the dependency direction. | Pass |
| V. Returned Data Is Untrusted, Private Data Stays Out of Logs | Scenario FR-008(e) treats a message subject as untrusted. The document itself must contain no real content (FR-021, SC-007). | Pass |
| VI. Evidence Over Claims (NON-NEGOTIABLE) | Synthetic data only; observed, documented and untested reported separately; unretrieved sources never cited as read. Carried by FR-013, FR-014, FR-019, FR-021–FR-023. | Pass |
| Security: threat boundary | "Documentation MUST state this limit and MUST NOT imply otherwise." Carried by FR-010. | Pass |
| Security: federation is opt-in | Local mode works with the gateway down; no public listening port. Carried by the offline scenario FR-008(c) and the independent federated verdict FR-018. | Pass |
| Workflow: decisions are written down | Deliverable is in `docs/decisions/`. | Pass |
| Workflow: deferred work becomes a tracked issue | FR-024; tasks file the issues. | Pass |
| Workflow: user-visible changes in `CHANGELOG.md` | A task adds an "Unreleased" entry for the decision document. | Pass |

**One point that is not a deviation but needs saying.** Principle VI requires that "every
access-control requirement MUST have an automated test". This feature implements no
access-control requirement: it decides what later specs must enforce. It therefore adds no
automated test, and the obligation attaches to the specs that build enforcement (SP-004 onward).
The decision document must say so rather than suggest its conclusions were tested.

**Gate result**: Pass. No violations, so Complexity Tracking is empty.

**Post-design re-check (after Phase 1)**: Pass. The design artifacts add no code, tool,
dependency or data, and the document contract requires every section the principles call for
(limits, labels, per-deployment verdicts, closing report).

## Project Structure

### Documentation (this feature)

```text
specs/001-trust-boundary/
├── plan.md              # This file
├── research.md          # Phase 0: source register, documented vs inferred, planning decisions
├── data-model.md        # Phase 1: information model of the decision document
├── quickstart.md        # Phase 1: reviewer validation guide
├── contracts/
│   └── decision-document.md   # Phase 1: required structure of docs/decisions/01-trust.md
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Applicability of the Phase 1 artifacts

- **research.md**: applicable and produced.
- **data-model.md**: applicable in an adapted form. There are no program types. It defines the entities the document describes and the closed sets of values some of their fields may take (claim label, source status, verdict, knowledge cell, threat scope), which is what makes the document checkable.
- **contracts/**: applicable in an adapted form. The project exposes no API in this feature. The one interface is the document itself, which later specs read, so the contract fixes its sections and the minimum content of each.
- **quickstart.md**: applicable as a validation guide. There is nothing to run end to end; it lists the checks a reviewer performs.
- **Agent context file**: the plan workflow in this Spec Kit version does not update one, and this feature introduces no technology to record. `CLAUDE.md` and `AGENTS.md` are unchanged.

### Source Code (repository root)

```text
docs/
└── decisions/
    └── 01-trust.md      # NEW: the deliverable (written at the implementation stage)

CHANGELOG.md             # CHANGED: one "Unreleased" entry

src/
└── main.rs              # UNCHANGED placeholder
```

**Structure Decision**: Documentation only. The single deliverable lives at
`docs/decisions/01-trust.md`, the location the constitution assigns to design decisions, and
`docs/decisions/` is created for it. `src/`, `Cargo.toml` and `Cargo.lock` are not touched, and
no `tests/`, `fixtures/` or `experiments/` directory is created.

## Phase 0: Research

Complete. See [research.md](./research.md). There were no NEEDS CLARIFICATION markers in the
Technical Context. Outcomes that shape the tasks:

- The MCP authorization and transports pages and four OpenClaw pages were retrieved, from their
  source repositories rather than the published sites, and pinned by commit.
- The Grok Bot documentation was **not retrieved**. Nothing is attributed to it, and retrieving
  it is a task.
- The published pages were not compared with the repository text. That comparison is a task.
- Three hypotheses (one per deployment) are recorded as inferred starting points, not verdicts.

## Phase 1: Design

Complete. See [data-model.md](./data-model.md),
[contracts/decision-document.md](./contracts/decision-document.md) and
[quickstart.md](./quickstart.md).

## Risks

| Risk | Effect | Handling |
| --- | --- | --- |
| The Grok Bot documentation stays unreachable during implementation. | One of three required primary sources is missing. | Record it as not retrieved, attribute nothing to it, and file an issue. FR-019 prevents a proceed verdict resting on it. |
| The repository text differs from the published pages. | A "documented" claim could be wrong about what the site says. | Cite the commit-pinned repository URL as the thing actually read, and say the published page was not compared if it still cannot be opened. |
| Operating-system claims about restricted local IPC are untested. | The L2 verdict could look stronger than its evidence. | Label them inferred or untested, name the evidence in the verdict table, and file an issue for the spec that builds it. |
| The analysis drifts into designing the product. | Scope creep and unreviewed design choices. | The contract limits the document to the decision and its basis; anything else becomes an issue. |

## Complexity Tracking

No constitution violations. Nothing to justify.
