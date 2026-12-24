# Implementation Plan: Test MCP Interoperability Before Choosing the Transport

**Branch**: `003-mcp-interoperability` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/003-mcp-interoperability/spec.md`

## Summary

Deliver `docs/decisions/03-mcp.md` and a reproducible prototype under `experiments/mcp/`: the
smallest MCP server over the official Rust SDK (`rmcp` 3.17.0, revision 2026-07-28 only) that
answers `server/discover`, lists `mail.search` and calls it over stdio against the synthetic
fixtures of decision 02; an independent client probe that depends on `serde_json` alone; a
committed transcript that an automated check reproduces byte for byte; and a federation analysis
with separate local and remote recommendations.

Planning already established, with throwaway code outside the repository
([research.md](./research.md), O1 to O22), that the SDK implements the named revision and can
carry the contract, with one failing example (the SDK repeats caller input in two protocol
errors) and three consequences for the contract (errors must be scrubbed on the way out; the
output schema must describe error results; a repeated argument key means its last occurrence).
None of that is a result yet: implementation repeats it with the committed prototype and reports
only what it then observes.

The prototype lives in its own Cargo workspace so that the shipped package keeps no dependencies,
its toolchain floor and no protocol library. CI gains steps that run the prototype's checks on
all six platforms.

## Technical Context

**Language/Version**: Rust, edition 2024, the repository's `stable` toolchain (1.97.0 observed in planning). The root package keeps `rust-version = "1.85"`. The prototype workspace declares `rust-version = "1.89"`, the highest floor in its resolved set (research O20).

**Primary Dependencies**: Prototype only — `rmcp = "=3.17.0"` (`default-features = false`, features `server`, `transport-io`), `tokio` 1 (`rt`, `macros`, `io-std`), `serde_json` 1 for the mock; `serde_json` 1 alone for the probe. The root package gains none.

**Storage**: None. The fixture store is compiled into the mock from `fixtures/mail/store.json`; the transcript is a committed text file.

**Testing**: `cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked` (integration tests that launch the mock binary and drive it with the probe library); the existing root `cargo test --locked` unchanged.

**Target Platform**: Linux, macOS and Windows on x86_64 and aarch64, through the CI matrix. No platform-specific code.

**Project Type**: An experiment (two small Rust packages in a nested workspace) plus a decision document.

**Performance Goals**: None. The checks should finish in seconds after the build.

**Constraints**: Synthetic data only; no network, mail application or account at run time; no `unsafe` in the prototype's own code; `clippy -D warnings`; no `unwrap` outside tests; standard output carries protocol messages only; no caller-supplied value in any error or diagnostic; nothing host-specific in the transcript; builds from a committed lock file.

**Scale/Scope**: One tool, three stand-in grants, ten fixture messages, 23 recorded cases, 18 transcript exchanges in four launches, one decision document of 17 sections.

## What exists in the repository (observed 2026-12-23)

- Root package `sammy` 0.1.0: `src/main.rs` is a placeholder; `[dependencies]` is empty; the one development dependency is `serde_json`; `unsafe_code = "forbid"`; clippy `all` and `unwrap_used` at warn. Not a workspace.
- `tests/mail_contract.rs` (1188 lines): the mail contract's check and its reference evaluator, a test oracle that cannot be imported from another package.
- `fixtures/mail/store.json`, `cases.json`, `README.md`: the fixture contract of decision 02.
- `docs/decisions/01-trust.md`, `02-mail.md`: the prerequisites, both on unmerged branches.
- `.github/workflows/ci.yml`: a lint job (fmt, clippy) on Linux and a test job on six platforms (clippy, test, release build), all at the repository root with `--locked` and `RUSTFLAGS: -D warnings`. Actions are pinned to commit SHAs.
- `.github/dependabot.yml`: cargo updates for directory `/` only.
- `.gitattributes`: `* text=auto eol=lf`.
- No `experiments/` directory. No `docs/decisions/03-mcp.md`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Checked against
constitution v1.0.0.

| Principle | How this plan complies |
| --- | --- |
| I. The owner decides, on the device | Nothing here enforces an owner's policy. The stand-in grant is built in, denies by default (`none`), and is described everywhere as a stand-in. The document states that a client-launched stdio server is not the enforcement point (decision 01, L1) and that choosing the grant at launch is that weakness. The federation analysis keeps the device's decision final and gives a gateway no way to override a denial. |
| II. Identity only from a verified connection | The mock derives nothing from what a caller says: client name and version are ignored, and a test shows replies do not change with them. One grant per server, no per-caller list (research PD9). |
| III. Narrow, typed capabilities | One tool, `mail.search`, with a hand-written schema that admits exactly three arguments (`additionalProperties: false`) and handler validation that rejects everything else. No shell, script, send, delete or attachment tool. No `unsafe` in the prototype's own code (`unsafe_code = "forbid"` in the nested workspace). The SDK's own `unsafe` is recorded (research KD8) and an audit is a tracked issue (NI-8). |
| IV. An independent core, native adapters | No policy core exists yet, and none is created. The SDK, the async runtime and every protocol type stay inside `experiments/mcp/`; the root package's manifest and lock file do not change. The local recommendation requires an adapter boundary so that the future core imports no MCP type. |
| V. Returned data is untrusted; private data stays out of logs | Results are fixture data returned as data; the subject that reads as an instruction is returned verbatim and acted on by nothing. Outbound errors are scrubbed (research R3); diagnostics are a closed set of fixed lines (R4); tests search every error and diagnostic for caller-supplied values and for work-account data. The one specified exception (`data.requested` in the version error) is listed. |
| VI. Evidence over claims | Local interoperability passes only on a transcript the check reproduces. Planning observations are labelled as such and are not results. Each platform is reported as observed only after its CI run is read. Sources carry pins; unread sources are listed as not retrieved. |
| Security and platform requirements | CI runs the prototype's fmt, clippy and tests on all six platforms with `--locked`; added workflow steps use only actions already pinned by SHA and add no permission. No network at run time, no public port. |
| Development workflow | Deliverable in `docs/decisions/`; deferred questions become issues (research, "Issues to file"); `CHANGELOG.md` gets an entry; PR title `feat(mcp): …`. |

**Gate result**: pass, no violation, Complexity Tracking empty.

**Post-design re-check (after Phase 1)**: pass. The design adds two things worth naming, neither a
violation. (1) A second binary in the mock package without the scrubber exists only to reproduce
the failing example; it serves no tool and reads no fixture. (2) The grant `all` exists only so
the 23 recorded cases, which include the work alias, can be sent through the protocol; it is used
by a test and never by the committed transcript, which must contain no work data.

## Project Structure

### Documentation (this feature)

```text
specs/003-mcp-interoperability/
├── plan.md                    # This file
├── research.md                # Sources, findings, planning observations, decisions R1–R16
├── data-model.md              # Wire values, prototype entities, document vocabulary
├── quickstart.md              # How to validate the finished feature
├── contracts/
│   ├── mcp-mapping.md         # mail.search on MCP: tool definition, results, errors, order of checks
│   ├── prototype.md           # Layout, manifests, launch interface, diagnostics, tests, CI
│   ├── transcript.md          # Transcript format, required exchanges, repeatability rules
│   └── decision-document.md   # Required sections of docs/decisions/03-mcp.md
├── checklists/requirements.md
└── tasks.md                   # /speckit-tasks output
```

### Source Code (repository root)

```text
docs/decisions/03-mcp.md                 # the decision document (new)
experiments/mcp/
├── README.md                            # what this is and is not; the commands
├── Cargo.toml                           # [workspace] members = ["mock", "probe"]; lints; no root link
├── Cargo.lock                           # committed
├── mock/
│   ├── Cargo.toml                       # rmcp (exact), tokio, serde_json; dev-dep: probe
│   ├── src/
│   │   ├── main.rs                      # launch argument, serve over stdio, exit status
│   │   ├── server.rs                    # ServerHandler: discover info, list, call; the only rmcp handler code
│   │   ├── scrub.rs                     # transport wrapper: fixed error texts, no data
│   │   ├── schema.rs                    # tool name, description, input and output schema
│   │   ├── grant.rs                     # the three stand-in grants (no rmcp types)
│   │   ├── mail.rs                      # validation and the mock provider over the fixture store (no rmcp types)
│   │   ├── diag.rs                      # the closed set of diagnostic lines
│   │   └── bin/sdk_echo.rs              # smallest server without the scrubber: the failing example
│   └── tests/
│       ├── transcript.rs                # capture == committed transcript; twice; hygiene
│       ├── conformance.rs               # the 23 recorded cases through the protocol
│       ├── enforcement.rs               # hidden tool, forbidden mailbox, self-reported identity
│       ├── privacy.rs                   # no caller value or work data in errors and diagnostics; stdout purity
│       └── sdk_echo.rs                  # the failing example still fails
├── probe/
│   ├── Cargo.toml                       # serde_json only
│   ├── src/
│   │   ├── lib.rs                       # spawn, send line, read line, scenarios, checks, canonical form
│   │   └── main.rs                      # `--server <path> --cases <path>` (or `--scenario sdk-echo`): capture to stdout
│   └── tests/independence.rs            # manifest has one dependency; no source names the SDK
└── transcripts/
    ├── local-stdio.txt                  # the committed transcript
    └── sdk-echo.txt                     # the failing example's exchange
.github/workflows/ci.yml                 # + steps for experiments/mcp (lint job and test matrix)
.github/dependabot.yml                   # + cargo entry for /experiments/mcp
CHANGELOG.md                             # + entry
```

Not changed: `Cargo.toml`, `Cargo.lock`, `src/`, `tests/`, `fixtures/`, decisions 01 and 02.

**Structure Decision**: A nested, self-contained Cargo workspace (research R14, observed to work
in O21). `mail.rs` and `grant.rs` import nothing from the SDK, which is a small rehearsal of the
adapter boundary the local recommendation asks for, and lets the provider spy be a plain unit
test. The probe is a separate package so that its independence is a fact about its manifest.

## Design notes

- **Launch interface** (`contracts/prototype.md`): `sammy-mcp-mock [--grant none|personal|all]`, default `none`. Nothing else is configurable. An unknown argument is a fixed diagnostic and a non-zero exit.
- **Order of checks** (`contracts/mcp-mapping.md`): tool granted? → arguments valid? → mailbox within the grant? → provider. The first failure is the outcome.
- **Spy** (FR-023): the provider is reached through one function behind a counter; unit tests in `mail.rs` assert the count is zero for refused, hidden, unknown and invalid calls and one for a served call. The integration-level cross-check is the fixed diagnostic line that reports each call's outcome class.
- **Transcript** (`contracts/transcript.md`): four launches (grant `personal`; grant `none`; a cold call; the older handshake), 18 exchanges. Requests recorded as sent, replies in canonical form.
- **The failing example** (FR-008): `sdk_echo` plus `transcripts/sdk-echo.txt`, using an obviously synthetic marker string as the value that comes back.
- **CI**: in `lint`, add `cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check` and the clippy line with `--manifest-path`; in `test`, add clippy and `cargo test` with `--manifest-path experiments/mcp/Cargo.toml --all-features --locked`. `Swatinem/rust-cache` is given both workspaces. No new action, no new permission.
- **Phase 1 artifacts**: all four kinds apply. `data-model.md` holds wire values and vocabulary; `contracts/` holds the mapping, the prototype's interface, the transcript format and the document structure; `quickstart.md` is the validation guide.
- **Agent context**: `AGENTS.md` has no Spec Kit marker block and names no plan; it is not edited.

## Risks

| Risk | Handling |
| --- | --- |
| A planning observation does not reproduce with the committed prototype or on another platform | It is reported as it is observed. A required exchange that cannot be produced means local interoperability does not pass; the document says so and the contract revision or issue follows. No expectation is weakened to obtain a pass. |
| Reply text differs between platforms (number formatting, key order) | Canonical re-serialization removes key order; all numbers in the mapping are small integers. A difference that survives is a finding. |
| The mock, on Windows, treats a closed pipe differently | Each launch ends by closing standard input and waiting for exit; the exit status is asserted. A hang is bounded by the CI job's time limit and reported as not observed for that platform. |
| The scrubber hides a useful SDK message | It keeps codes and uses fixed texts; the mapping lists them. |
| The cross-check client is unavailable at implementation time | Recorded as not run with the reason (FR-032); not part of the pass. |
| Decisions 01 or 02 change before merge | The document names what it takes from each; the affected sections are listed in research. |

## Complexity Tracking

No constitution violation to justify.
