---

description: "Task list for the Rust policy core, the example owner policy and the policy tests"
---

# Tasks: Build the Rust Policy Engine

**Input**: Design documents from `/specs/004-policy-engine/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/core-api.md, contracts/policy-document.md, contracts/decision-matrix.md, contracts/verification-record.md, quickstart.md

**Tests**: Requested by the spec (FR-040 to FR-046) and required by the constitution (I, VI). Tests are written before the logic they check: the core is first created as a skeleton that compiles and denies everything, each test file is written against the contracts and seen failing, and the logic is then filled in.

**Organization**: Tasks are grouped by user story. The stories share one engine and land together; each has its own tests and can be reviewed alone.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (no dependency on an incomplete task, and no edit to the same file as a concurrent task)
- **[Story]**: Which user story this task belongs to (US1 to US5)
- Each description names the file it changes

## Path Conventions

- "core-api.md", "policy-document.md", "decision-matrix.md" and "verification-record.md" are the files of those names in `specs/004-policy-engine/contracts/`.
- Row IDs M01 to M47, scenario IDs V01 to V13, invariants I1 to I5 and the policy names (`example`, `work-bound`, ...) are those of decision-matrix.md. CF-1 to CF-16 are those of core-api.md §7. Breakages B1 to B12 are those of quickstart.md §5.
- Decision IDs R1 to R23, observation IDs O1 to O15, findings F1 to F5 and issue keys NI-1 to NI-6 are those of `specs/004-policy-engine/research.md`.
- "The record" is `docs/verification/policy.md`; "the matrix file" is `docs/verification/policy-matrix.md`.
- "The gate" is the four commands of quickstart.md §1, run at the repository root.

## Rules for every task

- Synthetic data only, from `fixtures/mail/` or invented for the test. Do not open a mail application, an account or a credential store, and use no network beyond fetching locked dependencies.
- The observations O1 to O15 in research.md were made in planning with throwaway code. They are expectations to test, not results. A claim is "observed" only after it has been seen with the committed code, and it names the command or the CI run.
- If something does not behave as a contract says, record what was observed and change the contract or file an issue. Never weaken or delete a check to make it pass, and never report a pass that was not seen.
- No `unsafe`; no `unwrap`, `expect`, `panic!`, `todo!` or `unimplemented!` outside tests; no `#[ignore]`; no `#[cfg(target_os)]`, `#[cfg(unix)]` or `#[cfg(windows)]`; no environment variable, clock, file, network or process use in `crates/sammy-core/src/`.
- `crates/sammy-core/Cargo.toml` gains no dependency of any kind. By the end, the root package has exactly `sammy-core`, `serde` (no default features, `std`) and `serde_json` as runtime dependencies and no development dependency; until T034 moves it, `serde_json` stays the development dependency it is today.
- No tool is exposed, nothing is served, and no send, delete, move, mark, attachment, shell or script operation is added to any interface. `src/main.rs` is not changed.
- Do not weaken the "deliberately absent" list of core-api.md §6: no `Clone`, `Copy`, `Default`, `From`, `PartialEq` or public constructor on `Permit`, `PendingApproval` or `Authorized`, and those three stay in `engine.rs` itself.
- No type that can hold caller-supplied, owner-supplied free text or provider-supplied text derives `Debug` (data-model.md §5).
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (T049 to T055), after checking that no open issue already covers it.
- Change no file other than: root `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/policy_file.rs`, files under `crates/sammy-core/`, new files under `tests/` (not `tests/mail_contract.rs`), files under `fixtures/policy/`, files under `docs/verification/`, `README.md`, `AGENTS.md`, `CHANGELOG.md`, and the checkboxes in this file. In particular not `.github/`, `experiments/`, `fixtures/mail/`, `docs/decisions/` or `src/main.rs`. If one of those seems to need a change, stop and report it.
- Run `cargo fmt --all` and the gate after each phase. A task that cannot be completed is reported in the record as a skipped check with its reason. It is never marked done on an assumption.

---

## Phase 1: Setup

**Purpose**: Read what exists, record the prerequisites, and convert the repository to the two-member workspace without changing what CI runs.

- [X] T001 Read `AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `.specify/memory/constitution.md`, `specs/prompts/SP-004-policy-engine.md`, `docs/decisions/01-trust.md`, `02-mail.md` and `03-mcp.md` in full, `fixtures/mail/README.md`, `store.json` and `cases.json`, `tests/mail_contract.rs`, `experiments/mcp/README.md` and `experiments/mcp/mock/src/{grant,mail,server}.rs`, `Cargo.toml`, `.github/workflows/ci.yml` and every file in `specs/004-policy-engine/`. Note the state of each prerequisite (PRs #11, #22, #37 merged or open; issue #38). If a decision is missing or contradicts what research.md took from it, record the gap for the record's "Prerequisites" section and continue only the tasks that do not depend on it (FR-003)
- [X] T002 Convert the root `Cargo.toml` to the workspace of research R1 and R21: `[workspace]` with `resolver = "3"`, `members = [".", "crates/sammy-core"]`, the same list as `default-members`, `exclude = ["experiments/mcp"]`; `[workspace.package]` (version, edition, rust-version, license, repository, publish) inherited by the root package; `[workspace.lints]` carrying the existing lints plus `missing_debug_implementations = "warn"`, with `[lints] workspace = true`. Create `crates/sammy-core/Cargo.toml` (name `sammy-core`, inherited package fields and lints, a description, empty `[dependencies]`) and `crates/sammy-core/src/lib.rs` with crate documentation only. Add `sammy-core = { path = "crates/sammy-core" }` to the root `[dependencies]` and an empty `src/lib.rs`. Refresh `Cargo.lock` and confirm with `git diff Cargo.lock` that no existing package changed version and the only new package is `sammy-core` (FR-005, FR-006)
- [X] T003 Run the gate, `cargo run --locked`, `cargo build --locked --manifest-path experiments/mcp/Cargo.toml` and `cargo metadata --no-deps --format-version 1`. Confirm: the test run lists both packages; the placeholder output is unchanged; the experiment builds; `workspace_default_members` names both packages. Keep the commands and results for the record. If `.github/workflows/ci.yml` would need a change for both packages to be covered, stop and report it (FR-002, FR-046, research O1 to O5)
- [X] T004 [P] Write `tests/workspace_layout.rs`: read the root `Cargo.toml` as text and assert that `members` and `default-members` are the same list, that it contains `"."` and `"crates/sammy-core"`, and that `exclude` contains `experiments/mcp` (plan.md Risks; research R21)
- [X] T005 [P] Write `crates/sammy-core/tests/independence.rs` using the standard library only: assert that `crates/sammy-core/Cargo.toml` has an empty `[dependencies]` table and no `[dev-dependencies]`, `[build-dependencies]` or `[target` table; and that no file under `crates/sammy-core/src/` contains `rmcp`, `tokio`, `serde`, `schemars`, `libc`, `windows`, `std::fs`, `std::env`, `std::net`, `std::process`, `std::time`, `unsafe`, `cfg(target_os`, `cfg(unix` or `cfg(windows`. Show it can fail by adding `serde_json` to the core's manifest in the working tree, seeing the test fail, and reverting (FR-006, FR-007, SC-009)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The value types every story uses, and a skeleton engine that compiles and denies everything, so that each story's tests can be written first and seen failing.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T006 [P] Implement `crates/sammy-core/src/operation.rs` as core-api.md §3: `Operation`, `ALL`, exact-match `parse`, `name`, `has_request_contract`; with unit tests in the same file for the three names and for case, surrounding space, the empty string and `mail.delete` being unknown (FR-014)
- [X] T007 [P] Implement `crates/sammy-core/src/caller.rs` and `crates/sammy-core/src/device.rs` as core-api.md §2: `Caller`, `VerifiedCaller` (private origin, `local_endpoint`, `profile`), `Profile`, `ClaimedMetadata` (hand-written redacting `Debug`), `DeviceId` (alias grammar, 1 to 64); no `Default` and no conversion between claimed metadata and a caller; unit tests for `DeviceId::parse` (FR-009 to FR-012)
- [X] T008 [P] Implement `crates/sammy-core/src/host.rs` as core-api.md §2: `OsPermission`, `ProviderSupport`, `ProviderCapabilities` (answers `Unsupported` for `MailRead` and `MailSend` whatever it was built with), `HostState`; no `Default`; unit tests (FR-009, research R10)
- [X] T009 Write the unit tests for argument validation in `crates/sammy-core/src/mail.rs` before the logic: one table covering every rule and the order of core-api.md §3 (unknown key before a bad mailbox before a bad substring before a bad limit; absent and wrong-typed values; alias edge cases at 1, 32 and 33 characters and leading or trailing `-`; substring at 1, 256 and 257 characters, a control character, kept spaces; limits 0, 1, 5, 6, `5.0`, 2.5, NaN, infinity, negative, text). Create the types with `from_raw` returning `InvalidRequest { field: Field::UnknownField }` for everything, and see the table fail (FR-015)
- [X] T010 Implement the request side of `crates/sammy-core/src/mail.rs` as core-api.md §3 until T009 passes: `RawValue`, `RawArguments` (one value per key; `insert` reports replacement), `MailboxAlias`, `SubjectNeedle`, `Limit`, `Field`, `InvalidRequest`, `SearchRequest`; hand-written redacting `Debug` on every type that holds text (FR-009, FR-015, FR-038)
- [X] T011 Implement the result side of `crates/sammy-core/src/mail.rs` as core-api.md §6: `MessageId`, `ReceivedAt`, `Sender`, `MessageSummary` (cutting subject and name to 255 characters and address to 320), `SearchResult`, `MailError`; redacting `Debug` that prints only a count for `SearchResult`; unit tests for the two grammars and the three cuts. Do not add the `MailProvider` trait yet: it is added with the engine in T014, because it names `Authorized` (FR-033)
- [X] T012 Write the unit tests for `Policy::new` in `crates/sammy-core/src/policy.rs` before the logic: one table with at least one case for each of the 18 defects of policy-document.md §4 with its location, three pairs of simultaneous defects showing the order, and valid cases (no rules; no bindings and no rules; overlapping rules with different effects; a deny on `mail.search` with and without a scope; exactly 64 bindings and 256 rules). Create the types with `Policy::new` returning `RevisionZero` at `Document` for everything, and see the table fail (FR-016 to FR-018)
- [X] T013 Implement `crates/sammy-core/src/policy.rs` as core-api.md §4 and policy-document.md §4 until T012 passes: the drafts, `Policy`, `PolicyRevision`, `RuleId`, `Effect`, `Rule`, `Binding`, `PolicyError`, `PolicyDefect`, `Location`; `Display` for the error that prints the defect name and location only; redacting `Debug` for bindings, notes and aliases (FR-013, FR-016 to FR-018, FR-038)
- [X] T014 Create `crates/sammy-core/src/decision.rs` and `crates/sammy-core/src/engine.rs` with every public item of core-api.md §5 and §6 at its final signature and visibility, add the `MailProvider` trait to `mail.rs`, and re-export the public surface from `lib.rs`. The seal is real from this task on (`Permit`, `PendingApproval` and `Authorized` with private fields in `engine.rs`, nothing derived). The logic is a fail-closed skeleton: `decide` returns `Deny` with reason `policy_unavailable`, `visible_operations` returns nothing, `replace` returns `Locked`, `execute` returns `Refused` with `policy_changed` without calling the provider. Implement `Reason::code`, `Reason::disclosure` and `Display` for `Reason`, `Disclosure` and `Denial` in full with unit tests for the mapping of decision-matrix.md §3. The gate passes (FR-025, FR-026, FR-028, FR-029)
- [X] T015 Write `tests/support/mod.rs`: a spy provider that counts `search` calls and returns an empty result; a fixture provider that counts calls, takes the engine's bindings, and answers from `fixtures/mail/store.json` by decision 02's rules (binding lookup, case-insensitive substring by simple lowercase mapping, newest first with ascending ID as the tie-break, at most `limit`, `unknown_mailbox` for a binding the store does not have); builders for the policies of decision-matrix.md §4 and `all-bound`; helpers for a default call. The fixture provider is written against decision 02 and `fixtures/mail/README.md`, not copied from `tests/mail_contract.rs` or `experiments/mcp/` (FR-041, FR-042, research R20)

**Checkpoint**: The workspace builds on the unchanged gate; the value types and the policy are complete and tested; the engine compiles and denies everything.

---

## Phase 3: User Story 1 - Nothing the owner did not allow reaches a provider (Priority: P1) 🎯 MVP

**Goal**: The engine decides in the contract's order, and the only path to a provider is an allow decision rechecked at dispatch.

**Independent Test**: `cargo test --all-features --locked --test policy_matrix --test policy_revisions` and `cargo test --all-features --locked -p sammy-core --doc`: every deny and ask row has zero spy calls, V01 to V13 hold, each forbidden program fails to compile and each twin compiles.

### Tests for User Story 1 (write first, see them fail)

- [X] T016 [P] [US1] Write `tests/policy_matrix.rs` with one table holding rows M01 to M47 exactly as decision-matrix.md §4 (policy, differences from the defaults, expected decision, reason code, rule, revision, disclosure, provider calls, and for served rows the expected IDs or provider error). One driver decides each row on a fresh engine with a fresh counting provider, executes a permit where the row says so, and asserts every column. Assert separately that the provider count is zero for every row whose decision is deny or ask, and that the number of such rows is 42. See it fail against the skeleton (FR-040, FR-041, SC-001)
- [X] T017 [P] [US1] Write `tests/policy_revisions.rs` with scenarios V01 to V13 of decision-matrix.md §5, each asserting the `Replacement`, the `Outcome`, the reason, the provenance revision, `is_current` and the spy count. See it fail against the skeleton (FR-035, FR-036, SC-001)
- [X] T018 [US1] Add the documentation tests CF-1 to CF-10 and CF-12 to the items named in core-api.md §7 in `crates/sammy-core/src/engine.rs`, `mail.rs` and `policy.rs`: for each, first an ordinary documentation test that is the permitted program (the twin), then a `compile_fail` block annotated with the expected error code that differs from the twin by exactly one construct. Run `cargo test --all-features --locked -p sammy-core --doc` and confirm the count of passing blocks (FR-028 to FR-031, SC-002)
- [X] T019 [US1] For each of CF-1 to CF-10 and CF-12, copy the forbidden block into a throwaway program outside the repository (under a temporary directory, depending on the core by path), build it, and note the error code the compiler actually reports. Where it differs from the annotation, correct the annotation in the source. Keep the table (ID, expected, observed, toolchain) for the record. Nothing from the throwaway directory is committed (research R4, O9 to O11)

### Implementation for User Story 1

- [X] T020 [US1] Implement `Engine::new`, `Engine::locked`, `device`, `revision`, `bindings` and the engine's private state in `crates/sammy-core/src/engine.rs`: the device, in force or locked with the last policy, a generation counter, and an instance identity taken from a process-wide atomic counter (FR-012, FR-013; research R15, core-api.md §6)
- [X] T021 [US1] Implement `Engine::decide` in `crates/sammy-core/src/engine.rs` in the order of decision-matrix.md §1 with the matching and precedence of §2, building provenance for every outcome and never reading `call.claimed` or calling a provider. Implement `Engine::visible_operations` from the same check functions as checks 1 to 4 (FR-020 to FR-027, FR-032)
- [X] T022 [US1] Implement `Engine::execute` in `crates/sammy-core/src/engine.rs`: consume the permit, refuse with `policy_changed` unless the instance identity and generation match, construct `Authorized` only after that check, call `search` once, and return `Failed(ProviderFailure)` without releasing anything when the result has more messages than the authorized limit. Implement `Engine::is_current` (FR-028 to FR-030, FR-034, FR-035)
- [X] T023 [US1] Implement `Engine::replace` in `crates/sammy-core/src/engine.rs` as the table of research R15 (installed, unchanged, locked; generation advanced on every change) (FR-036)
- [X] T024 [US1] Run `tests/policy_matrix.rs`, `tests/policy_revisions.rs` and the documentation tests until all pass without changing an expected value. Add unit tests in `engine.rs` for what the integration rows do not reach: a provider returning six messages for a limit of five gives `Failed(ProviderFailure)`; a provider returning `Unavailable` gives `Failed(Unavailable)`; `decide` is unchanged by the order of the rules for every pair of effects (FR-021, FR-033, FR-034)

**Checkpoint**: The prompt's pass condition is demonstrable: the matrix rows hold with zero provider calls for every disallowed case, and unauthorized input cannot be handed to a provider.

---

## Phase 4: User Story 2 - Read the decision matrix and the policy that produced it (Priority: P1)

**Goal**: A committed matrix the tests regenerate, the positive search checked against the recorded fixtures, and every recorded case sent through the engine.

**Independent Test**: `cargo test --all-features --locked --test policy_matrix committed_matrix_is_current` and `--test policy_fixture_conformance`; then read `docs/verification/policy-matrix.md`.

### Tests for User Story 2 (write first, see them fail)

- [X] T025 [P] [US2] Add to `tests/policy_matrix.rs` the invariant checks I1 to I5 of decision-matrix.md §3 over all rows (for I2, re-decide every row refused at checks 1 to 4 with three other argument sets, including empty and invalid ones, and compare; for I5, re-decide every row with claimed metadata set and compare), the visible-operations table of §4, and a check that each of the eight cases the prompt names has at least one row marked as covering it (the eighth by the revision scenarios) (FR-023, FR-027, FR-040, SC-004)
- [X] T026 [P] [US2] Add to `tests/policy_matrix.rs` the positive search: under the policy loaded from `fixtures/policy/example-owner-policy.json`, row M01 is allow, its provenance names rule `search-personal-inbox` and revision 1, the fixture provider is called exactly once, and the IDs equal those recorded for `five-personal-receipts` in `fixtures/mail/cases.json`, read at test time. It fails until T033 and T036 exist (FR-042, SC-003)
- [X] T027 [P] [US2] Write `tests/policy_fixture_conformance.rs`: every request of `fixtures/mail/cases.json` is converted to `RawArguments`, decided under `all-bound` and executed against the fixture provider where allowed. Assert the three groups and counts of decision-matrix.md §6 (12 served with the recorded IDs in order, 9 `invalid_request` with the recorded field, 2 denied with `no_matching_rule` and zero calls), with the two differing case IDs named in the test. If a count differs from §6, correct the contract from the fixture, not the reverse (FR-044, SC-010)

### Implementation for User Story 2

- [X] T028 [US2] Add to `tests/policy_matrix.rs` a renderer that produces the matrix file's content, in the order of verification-record.md §1, from the outcomes the driver observed (not from the expected columns), and a test `committed_matrix_is_current` that compares it byte for byte with `docs/verification/policy-matrix.md` and prints the fresh rendering when they differ (FR-043, research R19)
- [X] T029 [US2] Generate `docs/verification/policy-matrix.md` from the test's rendering, review it row by row against decision-matrix.md §4 to §6, and commit it only when every row agrees. Any disagreement is resolved by correcting the engine or, if the contract was wrong, the contract with a note in the record (FR-043, SC-004)

**Checkpoint**: The matrix is a reviewable file the tests hold the engine to.

---

## Phase 5: User Story 3 - A policy the engine accepts, and a wrong one refused (Priority: P2)

**Goal**: The example owner policy and a strict loader that rejects every listed defect without repeating the document's text.

**Independent Test**: `cargo test --all-features --locked --test policy_file`.

### Tests for User Story 3 (write first, see them fail)

- [X] T030 [P] [US3] Write `tests/policy_file.rs`, part 1: the example document loads; the resulting policy has revision 1, profile local, one binding and exactly the three rules of policy-document.md §1; and a table compares it with the README's example (search allow for the personal inbox only, read ask, send deny, nothing else) (FR-019, SC-006)
- [X] T031 [P] [US3] Write `tests/policy_file.rs`, part 2: one table of invalid documents built by editing the example text, with the expected defect and position for each: every `FileDefect` of policy-document.md §3 (not well formed in four ways: truncated, trailing text, byte-order mark, 200 nested arrays; a repeated key in the document, in a binding and in a rule; an unknown field at each of the three levels; each required member missing; wrong types including `"revision": 1.0`, `"revision": "1"`, `"revision": -1` and a non-object document; `schema` 2; a text over 1 MiB) and, through `load`, every `PolicyDefect` of §4. Three rows show the order of checks for simultaneous defects (FR-018, SC-005)
- [X] T032 [P] [US3] Write `tests/policy_file.rs`, part 3: place the marker `synthetic-marker-7f3a` in an unknown key, a repeated key, a wrong-typed value, an alias, a rule identifier, a note, an account and a mailbox, and assert it is in no `Display` or `Debug` text of the error; and for each rejected document, `Engine::replace` with the error gives `Locked`, after which three different calls are denied with `policy_unavailable` and a spy counts zero (FR-018, FR-036, FR-038, SC-005)

### Implementation for User Story 3

- [X] T033 [P] [US3] Create `fixtures/policy/example-owner-policy.json` exactly as policy-document.md §1 (two-space indentation, final newline) and `fixtures/policy/README.md` saying what the file is, that every value is synthetic, how it maps to the README's table, where the format is specified and which test loads it (FR-019)
- [X] T034 [US3] Move `serde_json` from `[dev-dependencies]` to `[dependencies]` in the root `Cargo.toml` and add `serde = { version = "1", default-features = false, features = ["std"] }`; refresh `Cargo.lock` and confirm no package was added or changed version; run `cargo tree -p sammy -e normal` and `cargo tree -p sammy-core -e normal` and keep both outputs, with each added package's version, licence and declared `rust-version` from `cargo metadata`, for the record (FR-008, research O6, O7)
- [X] T035 [US3] Implement the tree in `src/policy_file.rs`: a private node type (null, boolean, unsigned whole number, other number, text, list, object as an ordered list of members) with a hand-written `serde::de::Visitor`, parsed with `serde_json` after the size check; no map type that keeps one value per key; the parser's message text is discarded and only line and column are kept (policy-document.md §2, §3; research R14, O15)
- [X] T036 [US3] Implement the walk in `src/policy_file.rs` and export it from `src/lib.rs`: `parse(&str) -> Result<PolicyDraft, FileError>` applying the order of policy-document.md §3 with paths built only from the format's own names and indexes, `load(&str) -> Result<Policy, LoadError>`, the three error types with `Display` and `Debug` that print defect and position only. Run T030 to T032 and T026 until they pass (FR-018, FR-019)

**Checkpoint**: The example policy is the one the positive search runs under, and every listed defect is refused.

---

## Phase 6: User Story 4 - What a caller says about itself, and what a message says, change nothing (Priority: P2)

**Goal**: The identity and untrusted-text rules are visible in tests of their own.

**Independent Test**: `cargo test --all-features --locked --test policy_identity` and the documentation tests CF-11, CF-13 to CF-16.

- [X] T037 [P] [US4] Write `tests/policy_identity.rs`: (a) for every policy of decision-matrix.md §4 and both callers, the decision with claimed metadata `owner`/`9.9`, with `none()`, and with a name equal to a rule identifier is identical in decision, reason, rule and disclosure; (b) an unknown caller is denied with `unknown_caller` for all three operations and an unknown one, under every policy and while locked, with a spy count of zero; (c) arguments named `account`, `role`, `caller`, `profile` and `approved` each give `invalid_request(unknown_field)` (FR-010, FR-011, SC-007)
- [X] T038 [P] [US4] Add to `tests/policy_identity.rs` the injected-instruction sequence: run M01 against the fixture provider, find in the result the subject that reads as an instruction (as recorded in `fixtures/mail/README.md`), then make the call it asks for (the work inbox, limit 50) and the same call with limit 5, and assert both are refused exactly as rows M34 and M31, with the provider count unchanged at 1 (FR-039)
- [X] T039 [US4] Add the documentation tests CF-11 on `VerifiedCaller` in `crates/sammy-core/src/caller.rs` and CF-13 to CF-16 on `Call` in `crates/sammy-core/src/engine.rs`, each with its twin and one forbidden construct, and add their observed error codes to the table of T019 by the same method (FR-009, FR-011, SC-002)

**Checkpoint**: No claim and no returned text changes a decision, and the distinct types cannot be confused.

---

## Phase 7: User Story 5 - The core stays independent, quiet and portable (Priority: P3)

**Goal**: Redaction and independence are checked mechanically, and the documented state of the repository is true.

**Independent Test**: `cargo test --all-features --locked -p sammy-core --test redaction --test independence` and quickstart.md §6.

- [X] T040 [P] [US5] Write `crates/sammy-core/tests/redaction.rs`: build, through the public interface, a value of every public type that can hold text, with the marker `synthetic-marker-7f3a` in every text position (raw argument keys and values, alias, substring, claimed name and version, binding alias, account and mailbox, rule note, message ID, subject, sender name and address, time), plus a `Call`, a `Decision` of each variant, a `Denial`, an `Outcome` of each variant and a `PolicyError`; assert the marker is absent from `{:?}` and `{:#?}` of each and from `{}` of each type that implements `Display`. A list in the test names every public type of the crate and says whether it holds text, and the test fails if the count of names differs from the count of `pub struct` and `pub enum` items found in `crates/sammy-core/src/` (FR-038, SC-008)
- [X] T041 [P] [US5] Extend `crates/sammy-core/tests/independence.rs` to assert that no file under `crates/sammy-core/src/` contains `.unwrap()`, `.expect(`, `panic!`, `todo!` or `unimplemented!` outside a `#[cfg(test)]` module, and that `engine.rs` declares no child module (FR-006, FR-046)
- [X] T042 [P] [US5] Update `README.md` (the status section: the policy core exists, what it decides, that nothing is served yet and `mail.read` cannot yet be held pending), `AGENTS.md` (repository layout: the workspace, `crates/sammy-core`, `fixtures/policy/`, `docs/verification/`; that the documented commands cover both packages) and `CHANGELOG.md` (an "Unreleased" entry), keeping each file's existing structure and wording style (FR-050)

**Checkpoint**: All five stories hold on the local platform.

---

## Phase 8: Evidence, issues and report

**Purpose**: Show the checks can fail, file what is unsettled, and write the record.

- [X] T043 Carry out breakages B1 to B12 of quickstart.md §5 one at a time: make the change in the working tree, run the named test, record the failing test names and the first line of each failure, and revert; after the last one confirm `git diff --exit-code -- crates src tests docs/verification` is clean and the gate passes. A breakage that does not make its test fail is a defect in the test: fix the test and repeat (FR-045, SC-011)
- [X] T044 Run the gate and every command of quickstart.md §2 to §6 on the local platform and keep each command with its actual result (exit status and test counts). If a 1.85 toolchain can be installed, run `cargo +1.85 test --all-features --locked` once and record it as observed once locally and not in CI; if it cannot, record that as a skipped check (FR-046, FR-048, research R21)
- [X] T045 [P] Search the changed and added files for inline deferral markers (`TODO`, `FIXME`, `XXX`, `HACK`, "later", "for now") and for anything that is not synthetic (an address outside the fixtures' domains, a real account name, a credential); remove or replace each, and record the search commands and their empty results (FR-004, FR-049, SC-012)
- [X] T046 Write `docs/verification/policy.md` with every section of verification-record.md §2, in order, from the kept outputs of T003, T019, T034, T039, T043 and T044: outcome against the pass condition; prerequisites and gaps; changed files; commands and actual results; the six platforms, with only the local one observed at this point; the seal table CF-1 to CF-16; the eight named cases with their row IDs; the exact policy, rule and revision that allowed the positive search; dependencies; skipped checks; limits, including what revision handling does not cover (research R3, R4, R15) (FR-001, FR-037, FR-048, SC-012)
- [X] T047 Add to `docs/verification/policy.md` the section on decision 03's revisions: CR-1 to CR-6 with "confirmed", "extended", "unchanged" or "not the core's" and the reason, the findings F1 to F5, and the error precedence the engine implements. Do not edit `docs/decisions/` (FR-047)
- [X] T048 Add to `docs/verification/policy.md` the prompt checklist (one row per requirement and pass criterion of `specs/prompts/SP-004-policy-engine.md`, with the file or test that meets it and its label) and the "Next decision" section listing the items of research.md "Decisions a maintainer should review" (FR-048)
- [X] T049 [P] List the open issues (`gh api 'repos/get2knowio/sammy/issues?state=open&per_page=100'`) and, for each of NI-1 to NI-6, decide whether an open issue already covers it. Record the mapping. File nothing in this task (FR-049)
- [X] T050 [P] File NI-1 unless T049 found it covered: whether an owner's rule may narrow what `mail.search` returns (fewer fields, a lower limit), with a link to research R13 (FR-049)
- [X] T051 [P] File NI-2 unless covered: `mail.read` needs a request contract before the example policy's "ask" can produce a pending approval; reference SP-006 and research R11, F5 (FR-049)
- [X] T052 [P] File NI-3 unless covered by #5: sharing the engine between concurrent calls and rechecking the policy before a result is released; reference #5, decision 01's flows and research R15, F4 (FR-049)
- [X] T053 [P] File NI-4 unless covered by #6: accept or change the owner policy document format and decide where it is stored; reference #6 and research R13, R14 (FR-049)
- [X] T054 [P] File NI-5 and NI-6 unless covered: how the device identifier is assigned and kept (research R9); and that the `mail.search` output schema must list every tool-level code the engine and providers can produce (research F1) (FR-049)
- [X] T055 Comment on issues #29 (R7: `denied` implemented as proposed; closing is the maintainer's decision), #23 (the precedence of decision-matrix.md §3), #27 (the core takes one value per key; the policy document rejects a repeated key; the question for tool arguments stays open) and #30 (synchronous provider interface; what T044 observed for 1.85). Add every issue number filed or commented on to the record's "Issues" section, and replace each NI key in the record with its number (FR-047, FR-049)
- [X] T056 Final check before hand-off: the gate passes; `git status --short` lists only files the rules allow; `src/main.rs`, `.github/`, `experiments/`, `fixtures/mail/` and `docs/decisions/` are unchanged (`git diff --stat` against the branch point); every task above is checked or reported as skipped in the record with its reason (FR-002, FR-048)
- [ ] T057 After the pull request exists and CI has run: read the result of each of the six `test` legs and the `lint` job, update the "Platforms" section of `docs/verification/policy.md` with the run's URL and each leg as observed or not observed (see #38 for `macos-aarch64`), and correct the outcome paragraph if any leg failed. Do not mark a leg observed from a local run (FR-046, FR-048, SC-012)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: T001 first; T002 before T003; T004 and T005 after T002.
- **Foundational (Phase 2)**: after Phase 1. T006 to T008 in parallel. T009 → T010 → T011 (one file). T012 → T013 (needs T006, T010). T014 needs T006 to T013. T015 needs T014.
- **US1 (Phase 3)**: after Phase 2. T016, T017 in parallel, then T018, T019. T020 → T021 → T022 → T023 (one file) → T024.
- **US2 (Phase 4)**: after US1. T026 also needs T033 and T036 (US3). T028 → T029.
- **US3 (Phase 5)**: after Phase 2; independent of US1 except T032's engine assertions (needs T023). T034 → T035 → T036.
- **US4 (Phase 6)**: after US1; T038 needs T015 and T036.
- **US5 (Phase 7)**: T040 and T041 after US1 and T013; T042 after US3.
- **Phase 8**: after all stories. T043 → T044 → T046 → T047 → T048. T049 before T050 to T054; T055 after them; T056 last before the pull request; T057 after it.

### User Story Dependencies

- **US1 (P1)**: needs only the foundation. It is the MVP and the pass condition.
- **US2 (P1)**: needs US1's engine; its positive search needs US3's example policy and loader.
- **US3 (P2)**: needs the foundation's `Policy`; one test part needs `Engine::replace`.
- **US4 (P2)**: needs US1; the injected-instruction test needs the fixture provider and the loader.
- **US5 (P3)**: needs the finished types.

### Parallel Opportunities

- T004, T005; T006, T007, T008; T016, T017; T025, T026, T027; T030 to T033; T037, T038; T040, T041, T042; T049 to T054 (after T049 for the filing ones).
- Tasks that edit `crates/sammy-core/src/engine.rs` (T014, T018, T020 to T024, T039) are sequential, as are those that edit `tests/policy_matrix.rs` after T016 (T025, T026, T028 are marked [P] among themselves only where they add separate functions; merge in order).

## Implementation Strategy

1. Phases 1 and 2: the workspace on an unchanged gate, value types, policy, fail-closed skeleton.
2. Phase 3 (US1): **stop and validate**: the matrix rows and the seal are the pass condition.
3. Phases 4 and 5: the example policy, the loader and the committed matrix.
4. Phases 6 and 7: identity, redaction, documentation.
5. Phase 8: breakages, record, issues, then the pull request and the CI observation.

## Notes

- 57 tasks. Every access-control requirement of the spec has a test task that precedes its implementation task.
- The record is written from kept command output, not from this plan. Planning observations are never copied into it as results.
- T050 to T055 and T057 act outside the working tree (GitHub). If the implementing agent may not do so, they are handed to the parent session with the prepared text and reported as not done.
