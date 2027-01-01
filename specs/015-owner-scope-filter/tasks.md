# Tasks: Owner Scope

**Input**: Design documents from `specs/015-owner-scope-filter/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [options.md](./options.md) (the fourteen decisions), [research.md](./research.md) (§11, R-P1 to R-P14), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: required. The constitution (Principle VI) asks for an automated test of every
access-control requirement, including each refusal, and the spec asks that each check be shown
able to fail (FR-074). Tests are written first and seen to fail for the right reason before the
code that makes them pass.

**What this run can show**: Linux x86_64, here. Linux aarch64, macOS and Windows only through CI,
after a pull request exists. **Nothing about Apple Mail or Outlook, on any platform.** A task
that cannot be done in a run says so and stays unchecked.

**Pull requests**: Phases 1 to 6 are **PR 1**. Phases 7 to 9 are **PR 2**. Phase 10 is the parent
session's. The "Follow-on" phase is later work, one pull request per item, never part of PR 1 or
PR 2.

**Issues**: none is filed by these tasks. The follow-on issues are filed by the parent session
(T104), from the titles in [contracts/follow-on.md](./contracts/follow-on.md).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story of spec.md the task serves (US1 to US7)
- Every task names the files it changes

## Path Conventions

- The product: `src/`, `crates/`; tests in `tests/` and `crates/*/tests/`
- Fixtures: `fixtures/scope/` (new), `fixtures/readiness/`
- Rows (SP01, SS02, VW04, …) are defined in [contracts/scenario-matrix.md](./contracts/scenario-matrix.md); breakages (B1 to B18) in its §13

## Rules for every task

1. Synthetic data only. Never a personal mailbox, a real account or a live credential.
2. Never claim a pass that was not observed. Keep "observed", "read in code", "stand-in" and
   "not observed" apart in every document.
3. `crates/sammy-core` gains no dependency and no word about mail in `scope.rs`.
4. No tool, no tool argument, no command-line option. No function, word or script step that
   sets, changes or clears a marker.
5. `crates/sammy-mail-apple/src/script.rs`, `crates/sammy-mail-outlook/src/script.rs`,
   `Cargo.lock`, `CHANGELOG.md` and every file under `fixtures/mail/` and `fixtures/policy/` stay
   byte-equal to `b48ce70`.
6. No `unsafe`. Platform code stays behind target configuration.
7. Say "owner scope". "Marker" means a container or a mark. Call nothing a "gateway".
8. After every task that changes code: `cargo fmt --all -- --check` and
   `cargo clippy --all-targets --all-features --locked -- -D warnings`.
9. A test task is done when the test has been run and seen to **fail for the reason it names**.
   An implementation task is done when those tests pass and no other test fails.

---

## Phase 1: Setup (PR 1)

**Purpose**: fix the starting point before anything changes.

- [X] T001 Branch from `main`. Run every gate of plan.md "Gates" on the untouched tree and note the results (commit, date, platform) for `docs/verification/owner-scope.md`. If a gate fails before any change, stop and report it
- [X] T002 Before any other change, compute the SHA-256 of the Apple Mail script's entry line and of its body, and of the Outlook script, each as the bytes handed to the transport (`crates/sammy-mail-apple/src/script.rs`, `crates/sammy-mail-outlook/src/script.rs`). Write the three values and the commit into a new `docs/verification/owner-scope.md`, section "The Apple Mail script is unchanged" ([contracts/release-verification.md](./contracts/release-verification.md) §4). Every other section of that file reads "not run"
- [X] T003 Read each requirement of spec.md against [contracts/scenario-matrix.md](./contracts/scenario-matrix.md) §15, one by one. Correct the table where a requirement has no row or the wrong one. A requirement with no automated row and no stated reason is a gap to fix now
- [X] T004 [P] Search the tests for anything that pins the heading "Scope" of README's policy table (`tests/readiness/expect.rs`, `tests/release_claims.rs`). Note the result in `specs/015-owner-scope-filter/contracts/document-corrections.md` §3.1

---

## Phase 2: Foundational — the clause in the core, failing closed from the first commit (PR 1)

**Purpose**: the core holds the scope, carries it in every authorization, refuses a kind the
provider cannot apply, and rechecks every answer. This comes before any provider applies a
scope, so that no commit on the way serves an unfiltered answer under one.

**⚠️ CRITICAL**: no user-story phase starts before this one is complete.

### Tests first

- [X] T005 Write `crates/sammy-core/tests/scope.rs` with a small inline provider: rows SP04, SP05, SP06, SP07, SP08, SP09 ([contracts/policy-owner-scope.md](./contracts/policy-owner-scope.md) §6)
- [X] T006 In the same file: a provider is handed `scope()` equal to the policy's on `search`, `read` and `preview`, and `None` without one; rows SF01, SF02, SF03, SF07, SF08 (the kind check, in `decide` and in `redeem`)
- [X] T007 In the same file: rows SC01 to SC06 (the recheck for search, read and preview) and ST04, ST05, ST06 (a change of scope)
- [X] T008 [P] Extend `crates/sammy-core/tests/independence.rs`: `src/scope.rs` names no word of a list (`mail`, `mailbox`, `flag`, `colour`, `color`, `folder`, `apple`, `outlook`, `imap`), and the engine still declares no child module
- [X] T009 [P] Extend `crates/sammy-core/tests/redaction.rs`: `OwnerScope`, `Marker`, `Observed` and every value that holds them print no marker text through `Debug`

### Implementation

- [X] T010 Create `crates/sammy-core/src/scope.rs`: `MarkerKind`, `Marker`, `OwnerScope`, `OwnerScopeDraft`, `Observed`, `MarkerSupport` ([data-model.md](./data-model.md) §2). Export the names in `crates/sammy-core/src/lib.rs`
- [X] T011 In `crates/sammy-core/src/policy.rs`: `PolicyDraft.owner_scope`; `Policy::owner_scope()`; equality; `Location::OwnerScope`; defects 20 to 22 in the stated order; the module's doctest and unit tests. Give every existing `PolicyDraft` literal `owner_scope: None`: the 17 in the 11 files of research R-P11 (`crates/sammy-core/src/policy.rs`, `crates/sammy-core/tests/{dispatch,grants,redaction,remote_profile}.rs`, `crates/sammy-mail-memory/src/lib.rs`, `examples/apple_mail_native_check.rs`, `examples/outlook_native_check.rs`, `src/policy_file.rs`, `tests/support/mod.rs`, `tests/support/scenarios.rs`)
- [X] T012 In `crates/sammy-core/src/host.rs`: `ProviderCapabilities.markers`, default unsupported for both kinds, and `with_markers`
- [X] T013 In `crates/sammy-core/src/mail.rs`: `MessageSummary::observed` and `observation`; `new` leaves it unset
- [X] T014 In `crates/sammy-core/src/engine.rs`: the scope in `Permit`, `PendingApproval`, `Grant`, `Dispatch`; `Authorized::scope()` and `ForOwner::scope()`; the compile-fail doctest that names `Authorized`'s fields lists the new one and still fails for its documented reason
- [X] T015 In `crates/sammy-core/src/engine.rs`: the kind check in `decide` and in `redeem` ([contracts/enforcement.md](./contracts/enforcement.md) §2)
- [X] T016 In `crates/sammy-core/src/engine.rs`: the recheck in `Dispatch::run` and `PendingApproval::preview` ([contracts/enforcement.md](./contracts/enforcement.md) §3)
- [X] T017 Build the three nested workspaces (`experiments/mcp`, `experiments/remote`, `http`) and correct whatever the compiler names; change nothing else in them

**Checkpoint**: T005 to T009 pass. Every test that passed at T001 passes. With no scope, nothing
behaves differently. With a scope, every provider in the tree is refused as `unsupported`,
because none reports marker support yet.

---

## Phase 3: User Story 1 — The agent sees only what the owner marked (P1) (PR 1) 🎯 MVP

**Goal**: a policy document can carry an owner scope; the synthetic store applies both kinds to a
search, before matching, ordering and the limit.

**Independent Test**: serve `fixtures/scope/store.json` under `fixtures/scope/policy-mark.json`;
a search many messages match returns only marked ones, and the five newest of them.

### Tests first

- [X] T018 [P] [US1] Create `fixtures/scope/`: `store.json`, `bodies.json`, the six policies, `refused/*.json`, `cases.json`, `read-cases.json`, `README.md` ([contracts/synthetic-store.md](./contracts/synthetic-store.md) §3). Every out-of-scope message carries its own `QX4-` strings; nothing else does
- [X] T019 [P] [US1] In `tests/policy_file.rs`: rows SP01, SP02, SP03, and SP04, SP05, SP07 through the loader, from `fixtures/scope/`
- [X] T020 [P] [US1] In the tests of `src/store_file.rs` (or `tests/store_file.rs` if it exists): the `marks` member, each refusal with its defect and position, and a document without `marks` equal to today's store (part of SS06)
- [X] T021 [US1] Create `tests/harness/scope.rs`: `Swapping` and `Faulty` ([contracts/synthetic-store.md](./contracts/synthetic-store.md) §5), and a helper that collects every byte written to MCP, to the audit log, to standard error and to the owner's endpoint and searches it for a list of strings. Register it in `tests/harness/mod.rs`
- [X] T022 [US1] Create `tests/owner_scope.rs`: rows SS01 to SS06
- [X] T023 [US1] In `tests/support/provider_contract.rs`: the non-leak cases of [contracts/enforcement.md](./contracts/enforcement.md) §6, run for the synthetic store with both kinds (SS07); the search cases now, the read cases marked to be enabled by T030

### Implementation

- [X] T024 [US1] In `src/policy_file.rs`: the optional `owner_scope` member, strict
- [X] T025 [US1] In `src/store_file.rs`: the optional `marks` member, strict
- [X] T026 [US1] In `crates/sammy-mail-memory/src/lib.rs`: `StoredMessage` marks; `MARKERS`; the scope applied to `search` as the second step; the stamp taken from the stored item. No function that changes a mark
- [X] T027 [US1] In `src/provider.rs`: `MemoryHost` reports `sammy_mail_memory::MARKERS`. `AppleMailHost` and `OutlookHost` report no marker support (they change in PR 2)
- [X] T028 [P] [US1] Add §8 to `specs/004-policy-engine/contracts/policy-document.md` and a pointer in `specs/002-mail-contract/contracts/fixtures.md`, each marked "Changed by spec 015" and pointing to this spec's contracts

**Checkpoint**: SP01 to SP09 and SS01 to SS07 (search cases) pass.

---

## Phase 4: User Story 2 — A hidden message cannot be read, or even detected (P1) (PR 1)

**Goal**: a read or a preview of an out-of-scope item equals one of an unknown identifier on
every surface; the owner is not asked; the tool descriptions carry the fixed sentence.

**Independent Test**: under `policy-mark.json`, read an unmarked message's identifier and an
identifier that names nothing; compare the answers, the audit records and the provider's
counters.

### Tests first

- [X] T029 [US2] In `tests/owner_scope.rs`: rows SR01 to SR06
- [X] T030 [US2] In `tests/owner_scope.rs`: rows ST01 and ST02 with `Swapping`; enable the read cases of T023
- [X] T031 [US2] In `tests/owner_scope.rs`: rows SN01 to SN04. Change the pinned copies of the descriptions in `tests/mcp_schema.rs` and `tests/read_session.rs` to the texts of [contracts/document-corrections.md](./contracts/document-corrections.md) §1
- [X] T032 [US2] In `tests/owner_scope.rs`: rows SX01 to SX04

### Implementation

- [X] T033 [US2] In `crates/sammy-mail-memory/src/lib.rs`: the scope applied to `read` and `preview` before the identifier is looked up; the stamp
- [X] T034 [US2] In `src/mcp/schema.rs`: the fixed sentence in `DESCRIPTION` and `READ_DESCRIPTION`
- [X] T035 [US2] Change line 2 of `fixtures/remote/local-calls-before.txt` to the new `tools/list` answer. Show with `git diff --stat` and a line count that no other line changed
- [X] T036 [US2] Regenerate `experiments/mcp/transcripts/sammy-local.txt` by the steps of `experiments/mcp/README.md`. The diff must show the two descriptions and nothing else
- [X] T037 [P] [US2] Change the quoted descriptions in `specs/005-local-mcp-search/contracts/mcp-surface.md` and `specs/006-approvals-revocation-audit/contracts/mail-read.md`, each marked "Changed by spec 015"

**Checkpoint**: SR, ST01, ST02, SN and SX rows pass; the nested workspaces' tests pass.

---

## Phase 5: User Story 3 — When Sammy cannot be sure, it serves nothing (P1) (PR 1)

**Goal**: every fail-closed case is shown through the service, with the faulty providers.

**Independent Test**: serve with `Faulty::Ignores` under a mark scope; every search and read is
`provider_failure`, and no seeded string is on any surface.

### Tests first

- [X] T038 [US3] Create `tests/owner_scope_faults.rs`: rows SC01 to SC06 through a service, one per `Faulty` mode, each also searching every surface for `QX4-`
- [X] T039 [US3] In `tests/owner_scope_faults.rs`: row SC07 (`Faulty::Lies` is released), with a comment and a test name that say what it records
- [X] T040 [US3] In `tests/owner_scope_faults.rs`: rows SF01, SF02, SF04, SF05, SF07 through a service
- [X] T041 [US3] In `tests/owner_scope.rs`: rows ST03, ST04 and ST06 through a service, with the held provider of `tests/harness/mod.rs`
- [X] T042 [P] [US3] In `crates/sammy-mail-memory/src/lib.rs` unit tests: row SF06

### Implementation

- [X] T043 [US3] Make T038 to T042 pass. No product change is expected beyond Phase 2 to 4: if a row fails, the defect is in the engine, the service or the store, and is fixed there. Record in the pull request which rows needed a change and why

**Checkpoint**: every PR 1 row of the matrix passes.

---

## Phase 6: The checks can fail; documents; PR 1

**Purpose**: show each PR 1 check failing, say honestly what PR 1 delivers, open the pull request.

### The checks can fail

Each task: make the change in a scratch copy, run the named rows, see them fail, note the first
failing assertion, throw the change away. Write one line into `docs/verification/owner-scope.md`,
"The checks can fail". A breakage that fails no row is a gap: add the missing assertion first.

- [X] T044 [P] [US1] **B1**: the store applies the scope after the limit. Must fail: SS02
- [X] T045 [P] [US1] **B2**: the store does not filter a search by the scope. Must fail: SS01, SS05
- [X] T046 [P] [US2] **B3**: the store does not check the scope on a read and stamps the authorized scope. Must fail: SR01, SR06
- [X] T047 [P] [US2] **B4**: the same on a preview. Must fail: SR03
- [X] T048 [P] [US3] **B5**: the core's recheck is removed for a search. Must fail: SC01, SC02, SC03
- [X] T049 [P] [US3] **B6**: the same for a read. Must fail: SC04
- [X] T050 [P] [US3] **B7**: the same for a preview. Must fail: SC05
- [X] T051 [P] [US3] **B8**: the recheck accepts an answer if any item is stamped. Must fail: SC02
- [X] T052 [P] [US3] **B9**: the kind check is removed from `decide`. Must fail: SF01, SF02, SF08
- [X] T053 [P] [US3] **B10**: the kind check is removed from `redeem`. Must fail: SF03
- [X] T054 [P] [US1] **B11**: check 22 is removed. Must fail: SP07
- [X] T055 [P] [US3] **B12**: policy equality ignores the scope. Must fail: SP09, ST04
- [X] T056 [P] [US1] **B13**: the loader accepts an unknown member in `owner_scope`. Must fail: SP03

### Documents

- [X] T057 [US1] README.md: the subsection "Owner scope" with the PR 1 wording of [contracts/document-corrections.md](./contracts/document-corrections.md) §3.1; the column heading, if T004 allows
- [X] T058 [US2] SECURITY.md: the items of [contracts/document-corrections.md](./contracts/document-corrections.md) §3.1, the two required statements word for word
- [X] T059 [US1] Fill `docs/verification/owner-scope.md` sections 1 to 5 and 8 for PR 1: rows with where each ran and the result seen in this run; B1 to B13. Sections about the owner's view and the native providers say "not built yet (PR 2)"
- [X] T060 Search every document changed in PR 1 for the sentences of [contracts/document-corrections.md](./contracts/document-corrections.md) §3.3. None may be present

### Gate

- [X] T061 Run every gate of plan.md "Gates", including the `git diff --exit-code b48ce70` line. Record commands and results for the pull request
- [X] T062 Open PR 1 with a `feat:` title in the form release-please reads (AGENTS.md). The description lists: what is delivered, the rows and where each ran, B1 to B13, what is not built (the owner's view, native providers), and that nothing was observed with Apple Mail. **Not done by the implementing run if it was told not to push**; then it is the parent session's

---

## Phase 7: User Story 4 — The owner can see what is in scope (P2) (PR 2)

**Goal**: the `scope` word at the owner's endpoint; the scope and a count in each approval; none
of it reachable by a caller.

**Independent Test**: at the owner console type `scope` under `policy-mark.json`; the counts
equal the fixture's known numbers. Read an unmarked message under `ask`: the provider's `count`
is never called.

### Tests first

- [X] T063 [US4] In `crates/sammy-core/tests/scope.rs`: `Engine::census` gives one count request per binding of the policy in force and none without a scope or a policy; `PendingApproval::count` reaches the provider with `ForOwner`; neither can be built outside the engine (a compile-fail doctest)
- [X] T064 [US4] Create `tests/owner_scope_view.rs`: rows SV01 to SV10
- [X] T065 [US4] Change the pinned expectations of [contracts/document-corrections.md](./contracts/document-corrections.md) §2.3 in `tests/owner_console.rs`, `tests/approvals.rs` and `tests/readiness/expect.rs`: 22 members, `null` under the existing policies; the word `scope` in the help text; the line `owner scope: none`

### Implementation

- [X] T066 [US4] In `crates/sammy-core/src/scope.rs`, `mail.rs` and `engine.rs`: `ItemCount`, `CountRequest`, `MailProvider::count` (default unsupported), `Engine::census`, `PendingApproval::count`
- [X] T067 [US4] In `crates/sammy-mail-memory/src/lib.rs`: `count`
- [X] T068 [US4] In `src/service.rs` and `src/approvals.rs`: `OwnerPort::scope()` with the 30-second budget; the three members of `Shown`, the count made after a successful preview only
- [X] T069 [US4] In `src/control.rs`: the word `scope` and its lines; the three members of the `pending` line
- [X] T070 [US4] In `src/owner.rs`: `PENDING_MEMBERS` (22), the help text, the lines the owner sees, inert text for the marker
- [X] T071 [P] [US4] Amend `specs/006-approvals-revocation-audit/contracts/owner-interface.md` §5 and §6 with a pointer to [contracts/owner-view.md](./contracts/owner-view.md), marked "Changed by spec 015"

**Checkpoint**: SV01 to SV10 pass; every test of the owner's endpoint passes.

---

## Phase 8: User Story 5 — Apple Mail: a mailbox as the marker (P2) (PR 2)

**Goal**: Apple Mail accepts a container scope with its script unchanged and refuses a mark;
Outlook refuses any scope. All shown with stand-ins. **Nothing is observed with Apple Mail.**

**Independent Test**: with the Apple Mail stand-in, a search under a container scope hands the
transport the same script and arguments as without a scope.

### Tests first

- [X] T072 [P] [US5] In `crates/sammy-mail-apple/tests/script.rs`: S14, with the two constants of T002 (row SA03). In the Outlook crate's script test: the same for its script (SK03)
- [X] T073 [US5] In `tests/apple_mail_provider.rs` (and `tests/support/apple_stand_in.rs` where the stand-in needs a counter): rows SA01, SA02, SA04, SA05, SA06, SA07
- [X] T074 [P] [US5] In `tests/outlook_provider.rs` (and `tests/support/outlook_stand_in.rs`): rows SK01, SK02

### Implementation

- [X] T075 [US5] In `crates/sammy-mail-apple/src/lib.rs` and `src/provider.rs`: `MARKERS`; the container check; `unsupported` for a mark before the transport; the stamp; `count`. `src/script.rs` is not opened for writing
- [X] T076 [P] [US5] In `crates/sammy-mail-outlook/src/lib.rs` and `src/provider.rs`: `MARKERS` (neither); `unsupported` for any scope before the transport. `src/script.rs` is not opened for writing
- [X] T077 [US5] In `src/provider.rs`: `AppleMailHost` and `OutlookHost` report their providers' `MARKERS`
- [X] T078 [US5] In `examples/apple_mail_native_check.rs`: the `scoped <account-id> <mailbox>` mode ([contracts/native-providers.md](./contracts/native-providers.md) §3). It compiles on every platform as the other modes do
- [X] T079 [US5] In `docs/verification/macos.md`: OS01 to OS04 as four rows after N26, each "not observed", with the added step for the `scoped` mode and the snapshots of N10 and N12; one sentence in the Outcome
- [X] T080 [P] [US5] A pointer in `specs/007-macos-mail-search/contracts/apple-mail-provider.md` to [contracts/native-providers.md](./contracts/native-providers.md), outside its §3; S11 must still pass

**Checkpoint**: SA and SK rows pass; S01 to S14 pass; `git diff --exit-code b48ce70` on the two scripts is clean.

---

## Phase 9: Release rows, claims, the record; PR 2

**Purpose**: the compiled program is shown to keep the claims; the documents say exactly what was
and was not observed.

### Tests first

- [X] T081 [P] [US1] Create the scope fixtures of `fixtures/readiness/` ([contracts/synthetic-store.md](./contracts/synthetic-store.md) §4) with `ZQ7-OS-` strings. No existing file there changes
- [X] T082 [US1] In `tests/release_claims.rs` (and `tests/readiness/` helpers): rows VW01 to VW03, VW15, VW16
- [X] T083 [US2] In `tests/release_claims.rs`: rows VW04, VW05, VW08, VW09, VW14
- [X] T084 [US3] In `tests/release_claims.rs`: rows VW07, VW10, VW11
- [X] T085 [US4] In `tests/release_claims.rs`: rows VW06, VW12, VW13; add `scope` to both lists of VA08
- [X] T086 [US1] In `tests/release_claims.rs`: rows VW17 and VW18

### Documents

- [X] T087 [P] Amend `specs/010-release-verification/contracts/scenario-matrix.md` (heading "Owner scope (spec 015)", VW01 to VW18, VA08) and `.../contracts/fixtures.md` (the new fixtures)
- [X] T088 `docs/verification/readiness.md`: claims C48 to C56 and the rewording of C40 in §9; a heading with the VW rows in §10, each "not run" until T101; RR11 to RR15 in §22; the gap in §24
- [X] T089 README.md and SECURITY.md: the PR 2 wording of [contracts/document-corrections.md](./contracts/document-corrections.md) §3.2, the third required statement word for word; `fixtures/policy/README.md` gains its paragraph (the JSON file there does not change)
- [X] T090 [US7] `docs/verification/owner-scope.md`: every section of [contracts/release-verification.md](./contracts/release-verification.md) §4 complete, including "Checks on a Mac" (OS01 to OS19, each "not observed") and "Other resources" (the table of research.md §8 under "nothing here is built")

### The checks can fail

- [X] T091 [P] [US4] **B14**: an approval's count is made before the preview. Must fail: SV05
- [X] T092 [P] [US5] **B15**: the Apple Mail provider's own refusal of a mark is removed. Must fail: SA02
- [X] T093 [P] [US5] **B16**: the Outlook provider's own refusal is removed. Must fail: SK02
- [X] T094 [P] [US5] **B17**: one byte of the Apple Mail script is changed. Must fail: SA03 and S11
- [X] T095 [P] [US2] **B18**: a diagnostic line is made to print the subject of the first message considered. Must fail: VW01

### Gate

- [X] T096 Search every document changed in PR 2 for the sentences of [contracts/document-corrections.md](./contracts/document-corrections.md) §3.3, and for any sentence that an owner scope works with Apple Mail. None may be present
- [X] T097 Run every gate of plan.md "Gates" and `cargo test --release --locked --test release_claims`. Record commands and results
- [ ] T098 Open PR 2 with a `feat:` title. The description lists the rows, B14 to B18, the claims with their labels, and in its first paragraph: "Nothing about the owner scope has been observed with Apple Mail. Checks OS01 to OS04 have not been run." **Not done by the implementing run if it was told not to push**

---

## Phase 10: The parent session

**Purpose**: what only the session that owns the branch, the pull requests and the issues can do.
An implementing run leaves these unchecked.

- [ ] T099 For PR 1 and again for PR 2: read the CI result of every job on every platform (Linux x86_64 and aarch64, macOS, Windows; the nested workspaces; the minimum Rust check). Write each into the pull request as seen, with its run. A job not seen is "not observed"
- [ ] T100 Review each pull request against the hard invariants of plan.md, and in particular: no function sets a mark; the two scripts are byte-equal; no audit member is new; `fixtures/mail/` is untouched
- [ ] T101 After PR 2 is ready: run the readiness run (`docs/verification/readiness.sh`) on a clean commit. It regenerates `docs/verification/readiness-transcript.txt`. Fill the results of the VW rows in `docs/verification/readiness.md` §10 and of every row in `docs/verification/owner-scope.md` from that run only
- [ ] T102 Set the label of C48 to C56 from what T099 and T101 saw. C56 stays "not observed" natively whatever the stand-ins show
- [ ] T103 Merge PR 1, then PR 2, each when its checks are green and the maintainer agrees
- [ ] T104 File the follow-on issues F1 to F10 with the titles of [contracts/follow-on.md](./contracts/follow-on.md), and write their numbers into that file and into plan.md "What is not in the first version" (FR-075)
- [ ] T105 Ask the maintainer the open questions of plan.md "Where the decisions and the code disagree", rows 1, 5 and 9, if they were not answered before the work began

---

## Follow-on (not part of PR 1 or PR 2)

Each is a later change with its own specification or pull request. Each refers to an issue **to
be filed by the parent session** (T104); the titles are in [contracts/follow-on.md](./contracts/follow-on.md).

- [ ] T106 [US5] **F7** Run OS01 to OS04 on a Mac with the synthetic test profile and record them in `docs/verification/macos.md` and `docs/verification/owner-scope.md`. Until then no document may say an owner scope works with Apple Mail
- [ ] T107 [US6] **F8** Run OS05 to OS19 on a Mac and record them
- [ ] T108 [US6] **F1** Owner scope, step 2: a flag colour as the marker in Apple Mail. Needs T107 (OS05 to OS12), a deliberate change of the fixed script and its allow-list, and #70 for reads
- [ ] T109 **F2** Owner scope per profile or per HTTP client (with #114)
- [ ] T110 **F3** Owner scope for classic Outlook: a category or a folder as the marker (after #48)
- [ ] T111 [US7] **F4** Owner scope for other Mac resources: files, calendars, reminders, contacts, notes, photos
- [ ] T112 **F5** Warn the owner when a mail rule files mail into the owner scope's marker (needs OS13)
- [ ] T113 **F6** Let the audit log tell which owner scope a revision had: a digest of the policy at start and at reload. A change of the record format
- [ ] T114 **F9** Show the owner scope and its count in a menu bar or tray application
- [ ] T115 **F10** Let a container scope span more than one mailbox name

---

## Dependencies & Execution Order

### Phase dependencies

- **Phase 1** first. T002 must precede every change to the tree.
- **Phase 2** blocks every later phase.
- **Phase 3** (US1) needs Phase 2. **Phase 4** (US2) needs Phase 3: it uses the fixtures, the harness and the store's scope step. **Phase 5** (US3) needs Phases 2 to 4.
- **Phase 6** needs Phases 3 to 5. PR 1 ends there.
- **Phase 7** (US4) and **Phase 8** (US5) need PR 1 and are independent of each other, except that T077 and T027 both edit `src/provider.rs`, and T075 implements `count`, which T066 declares. Do Phase 7 first.
- **Phase 9** needs Phases 7 and 8.
- **Phase 10** needs the pull requests to exist.

### Within a phase

- Tests before the code that makes them pass; each test seen to fail first.
- In Phase 2: T010 before T011 to T016; T011 before T014; T014 before T015 and T016.
- T005, T006 and T007 edit one file and are done in order. T022, T029 to T032 and T041 edit `tests/owner_scope.rs` and are done in order. T038 to T040 edit `tests/owner_scope_faults.rs` and are done in order. T082 to T086 edit `tests/release_claims.rs` and are done in order.
- T026 and T033 both edit `crates/sammy-mail-memory/src/lib.rs`, in that order; T042 and T067 after them.

## Parallel Opportunities

- T004 beside T003.
- T008 and T009 beside T005 to T007 (different files).
- T018, T019 and T020 together; T028 beside the implementation of Phase 3.
- T037 beside T034 to T036.
- The breakage tasks T044 to T056 together, each in its own scratch copy; the same for T091 to T095.
- T072 and T074 beside T073; T076 beside T075; T080 beside T078 and T079.
- T081 and T087 beside T082.

## Implementation Strategy

### MVP first

Phases 1 to 3: the clause, failing closed, and a search that returns only what the owner marked,
on the synthetic store. Stop and check SP and SS rows.

### Then, in order

1. Phase 4: hidden means absent; the fixed sentence.
2. Phase 5: every fail-closed case through the service.
3. Phase 6: break each check, write the documents, open PR 1.
4. Phases 7 and 8: the owner's view; the native providers behind stand-ins.
5. Phase 9: the compiled program's rows, the claims, the record; open PR 2.
6. Phase 10: the parent session reads CI, runs the readiness run, files the issues.

## Notes

- 115 tasks. PR 1: T001 to T062 (62). PR 2: T063 to T098 (36). The parent session: T099 to T105 (7). Follow-on: T106 to T115 (10).
- 18 breakage tasks: B1 to B13 in PR 1 (T044 to T056), B14 to B18 in PR 2 (T091 to T095).
- By story: US1 the clause and search; US2 read, preview and the description; US3 failing closed; US4 the owner's view; US5 Apple Mail's mailbox and Outlook; US6 (a flag colour) has follow-on tasks only; US7 (the next resource) has one document task (T090) and a follow-on.
- A task that names a row is not done until that row has been seen to pass in the run that checks the box.
- Every box here is unchecked. Nothing has been built or run.
