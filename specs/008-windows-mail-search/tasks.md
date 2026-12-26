# Tasks: Implement Windows Mail Search

**Input**: Design documents from `/specs/008-windows-mail-search/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: Required. The spec makes automated checks a deliverable (FR-012, FR-016, FR-040 to
FR-043, FR-056, FR-059) and the constitution (VI) requires a test for every access-control
requirement, with a spy for every case in which nothing may be read. In each phase the tests are
written first, against the contracts, and seen failing before the code that satisfies them is
written.

**Organization**: Tasks are grouped by user story. Row identifiers (P, O, PS, TR, HW, CL, X, E,
D, J, BW, VO) are those of [contracts/scenario-matrix.md](./contracts/scenario-matrix.md) and
[contracts/service-selection.md](./contracts/service-selection.md) §7; native rows (NW) are those
of [contracts/native-checklist.md](./contracts/native-checklist.md).

**What this run can finish**: Phases 1 to 9, and Phase 11 once the pull request exists. **Phase
10 needs a Windows host with classic Outlook and a prepared synthetic profile. It cannot be done
in this run, and no task in it may be marked done by the implementer.** The feature ends this run
as "built, tested against a stand-in, native support unverified, unreachable through the service
on Windows (#48)".

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1 to US6)
- Every task names the files it touches

## Path Conventions

- The new provider: `crates/sammy-mail-outlook/`
- The root package: `src/`, its integration tests in `tests/`, its example in `examples/`
- Evidence: `docs/verification/windows.md`
- Not touched: `crates/sammy-core/`, `crates/sammy-mail-memory/`, `crates/sammy-mail-apple/`

## Rules for every task

- Use synthetic data only. Never query a personal inbox or use live credentials. No task in Phases 1 to 9 or 11 opens, starts, addresses or scripts a mail application, on any machine, including a developer's own computer and the CI runners.
- Never claim an unobserved pass. Report observed, documented and untested results separately. Nothing in these design documents has been run: every behaviour they state is an expectation to test. A claim is "observed" only after it has been seen with the committed code, and it names the command or the CI run. **Nothing about Outlook, the Object Model Guard, or PowerShell's access to COM may be recorded as observed in this run.** Code compiled only for Windows is first compiled on CI: until Phase 11, say so.
- The device makes the final access decision. Keep the core independent of any model or agent runtime. `crates/sammy-core/` is **not edited** and gains no dependency. The provider is reached only through `Authorized`; policy is checked before any query.
- No unsafe code. Expose no shell, generic script, send, delete or attachment tool, method or provider operation. Body retrieval, attachments, sending, cloud fallback and UI automation are disabled: the provider implements `search` only. The fixed script is exactly the text of contracts/outlook-provider.md §3 unless a correction is made within the rules of its §3.3, in the contract and the code together, and reported.
- Never dismiss, answer, hide or avoid a security prompt by code; never change or bypass a security setting of Outlook, PowerShell or Windows (no `-ExecutionPolicy`, no registry, no Trust Center change); never start Outlook or log on to a profile.
- No value supplied by a caller may reach the script's text, the helper's arguments or its environment. The only values passed are the profile and the binding's two values, as hexadecimal text, in the three named environment variables.
- Platform-specific code stays behind Rust target configuration: under `src/`, `cfg(` appears only in `src/endpoint/mod.rs`; in the new crate, only in `src/transport/mod.rs` and `src/lib.rs`. CI must stay green on Linux, macOS and Windows (six test legs, MSRV 1.85, clippy `-D warnings` on the latest stable, which is newer than the local toolchain). A test that can run on only some targets is compiled for those targets with `cfg`; it is never skipped at run time.
- The workspace contains exactly two `Command::new` outside tests' own helpers: one in each native provider's `transport/runner.rs`. Nothing under `src/` starts a process. No Windows endpoint is added (#48).
- No `unwrap`, `expect`, `panic!`, `todo!` or `unimplemented!` outside tests; a poisoned lock is `provider_failure`. No environment variable is read.
- Add no registry dependency to any manifest and do not change `rust-version` (1.85). The only manifest changes are those of T002. Use no standard-library item stabilized after 1.85. If a task seems to need another crate, `unsafe`, a per-user environment variable or a newer compiler, stop and report it: that is the maintainer's decision (research R1, R2).
- Every reply, diagnostic and audit record is fixed text or a closed value. No type that can hold text from Outlook, a profile, a binding or a caller derives `Debug` or formats that text (J10). The helper's standard error is discarded unread.
- No test sleeps for a fixed time (J9). A concurrency test starts its threads behind a barrier, joins them all, and asserts counts that hold for every interleaving. Tests that start a process follow spec 005's rules: a fresh temporary directory, a bounded wait, children killed on drop.
- If something does not behave as a contract says, record what was observed and correct the contract or file an issue. Never weaken or delete a check to make it pass. Tests and contracts of specs 002 to 007 and 010 change only in the statements scenario-matrix.md §12 lists.
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (T057 to T064), after checking that no open issue already covers it.
- Do not edit: `CHANGELOG.md` (release-please owns it), `docs/decisions/`, `.github/`, `crates/sammy-core/`, `crates/sammy-mail-memory/`, `crates/sammy-mail-apple/`, `fixtures/mail/store.json`, `fixtures/mail/cases.json`, `fixtures/mail/eml/`, `src/policy_file.rs`, `src/mcp/`, `src/audit.rs`, `src/endpoint/`.
- Do not commit, push or open a pull request unless the session that owns git says so. Run `cargo fmt --all` and the gate (quickstart.md §1) after each phase. A task that cannot be completed is reported in the record as a skipped check with its reason. It is never marked done on an assumption.

---

## Phase 1: Setup

**Purpose**: the crate exists, builds everywhere, and the structural tests know about it.

- [X] T001 Read `AGENTS.md`, `.specify/memory/constitution.md`, `docs/decisions/02-mail.md` (§5, §10 to §14) and every file under `specs/008-windows-mail-search/`; skim `crates/sammy-mail-apple/` as the model. Confirm that `specs/prompts/SP-008-windows-mail-search.md` is unchanged since the spec quoted it and that the branch is `008-windows-mail-search`. Record the starting commit and the local toolchain version for the record
- [X] T002 Create `crates/sammy-mail-outlook/Cargo.toml` (package `sammy-mail-outlook`, workspace package fields and lints, `sammy-core` by path, nothing else) and `crates/sammy-mail-outlook/src/lib.rs` with the crate documentation. Add the crate to `members` and `default-members` in `Cargo.toml` and as the root package's path dependency; let `Cargo.lock` gain the one path package; add the `Cargo.lock` extra-file entry for `sammy-mail-outlook` to `release-please-config.json`, shaped like the entry for `sammy-mail-apple`
- [X] T003 [P] Change `tests/independence.rs` to expect the six dependencies (D15), extend the "named only in `provider.rs` and `main.rs`" rule to `sammy_mail_outlook` (D18) and add D20; add D19 to `tests/workspace_layout.rs`. Only the statements scenario-matrix.md §12 lists change
- [X] T004 [P] Write `crates/sammy-mail-outlook/tests/independence.rs` for D16, D17 and D21, modelled on `crates/sammy-mail-apple/tests/independence.rs`. D17's file-specific assertions fail until Phase 2 and Phase 5 create the files; see them fail for that reason
- [X] T005 Run the gate (quickstart.md §1) and `cargo +1.85 check --workspace --all-targets --locked` if that toolchain is installed. Record the results

**Checkpoint**: an empty fifth member builds, lints and is covered by the structure tests.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: the seam, the script as text, the parser and the test stand-in. Every story needs them.

**⚠️ CRITICAL**: no user story work can begin until this phase is complete.

### Tests first

- [X] T006 [P] Write `crates/sammy-mail-outlook/tests/script.rs`: the lexer and rows PS01 to PS15 and PS17, each rule with its negative tests on a copy of the script with the forbidden additions scenario-matrix.md §4 lists
- [X] T007 [P] Write the unit tests of `crates/sammy-mail-outlook/src/answer.rs` for O21 and O22 and the parser's half of PS16 (header text, error kinds, the bound), including the no-panic checks over prefixes and single-byte changes
- [X] T008 [P] Write the unit tests of `crates/sammy-mail-outlook/src/normalize.rs` for O23 (time), O24 (the three-part sender rule) and O25 (decoding)
- [X] T009 [P] Write the unit tests of `crates/sammy-mail-outlook/src/profile.rs` and `src/transport/mod.rs` for O34 (`Profile::parse`, `Target::variables`), the variable names of PS16, TR13 and the redaction row J10
- [X] T010 [P] Write the unit tests of `crates/sammy-mail-outlook/src/ids.rs`: sixteen hexadecimal digits, stable for one key, different for two keys, different for the same native identifier in two folders

### Implementation

- [X] T011 Write `crates/sammy-mail-outlook/src/script.rs`: `FixedScript` with the entry and body of contracts/outlook-provider.md §3.1 and §3.2, character for character, no public constructor, and the `compile_fail` documentation test of PS15 beside its compiling twin. Make T006 pass
- [X] T012 Write `crates/sammy-mail-outlook/src/profile.rs` and `src/transport/mod.rs`: `Profile`, `Transport`, `TransportError`, `Target` (redacted `Debug`, `variables()`), and `SystemTransport` whose `run` returns `Unsupported` off Windows; declare `runner` behind `cfg(any(target_os = "windows", test))` and `system` behind `cfg(target_os = "windows")` (the modules themselves come in Phase 5). Make T009 pass
- [X] T013 [P] Write `crates/sammy-mail-outlook/src/answer.rs`: the strict, total parser of contracts/outlook-provider.md §4. Make T007 pass
- [X] T014 [P] Write `crates/sammy-mail-outlook/src/normalize.rs` (contracts/outlook-provider.md §5). Make T008 pass
- [X] T015 [P] Write `crates/sammy-mail-outlook/src/ids.rs`: `IdSource`, `ProcessKey`. Make T010 pass
- [X] T016 Complete `crates/sammy-mail-outlook/src/lib.rs`: the exports, `SUPPORTED`, `MAX_MESSAGES`, `MAX_ANSWER_BYTES`, `DEADLINE`; the script's half of PS16 (the number 5000, the header text and the kinds agree with the parser)
- [X] T017 Write `tests/support/outlook_stand_in.rs` as scenario-matrix.md §1 describes: its own encoder, the script's order of checks, fake fingerprints and folder identifiers, the recording of every call, the gated variant, the switches, and the `Ascending` and `Descending` identifier sources (reuse those of `tests/support/apple_stand_in.rs` only if they are not tied to that crate's trait; otherwise write them again)

**Checkpoint**: the script is text under test; an answer can be parsed and normalized; nothing can be searched yet.

---

## Phase 3: User Story 1 - Search one bound Outlook folder and get the contract's answers (Priority: P1) 🎯 MVP

**Goal**: the shared contract suite passes for the Outlook provider over the stand-in.

**Independent Test**: `cargo test --locked --test provider_contract`.

### Tests first

- [X] T018 [US1] Add the binding hook to `ProviderUnderTest` in `tests/support/provider_contract.rs` with its identity default, and build the suite's policies through it (a helper in `tests/support/mod.rs` that rebuilds a named policy with mapped bindings). Run the suite for `memory`, `apple_mail_ascending` and `apple_mail_descending` and see every row pass with no row, expectation or comparison edited (P00)
- [X] T019 [US1] Add `outlook_ascending` and `outlook_descending` to `tests/provider_contract.rs` over the stand-in. See them fail for want of a provider
- [X] T020 [P] [US1] Write in `tests/outlook_provider.rs` the rows O02 (as the baseline of a served search), O26, O27 and O28

### Implementation

- [X] T021 [US1] Write `crates/sammy-mail-outlook/src/provider.rs`: `OutlookProvider::new`, `calls`, and `search` as contracts/outlook-provider.md §7 (count; binding; lock; target; transport; parse; normalize; then read the request, filter, sort, limit), with the outcome mapping of §6 for the kinds the stand-in gives in this phase
- [X] T022 [US1] Make T019 and T020 pass. Make breakages BW8, BW9, BW10 and BW12, see the named rows fail, revert each, and note them for the record

**Checkpoint**: P00 to P14 pass for three providers on Linux.

---

## Phase 4: User Story 2 - See that the provider cannot go beyond the approved scope (Priority: P1)

**Goal**: zero calls where nothing may be read; identical, digits-only input for every served call; a binding of the wrong form refused before anything starts.

**Independent Test**: `cargo test --locked --test outlook_provider` (O01 to O07, O32) and `cargo test --locked -p sammy-mail-outlook --test script`.

### Tests first

- [X] T023 [US2] Write in `tests/outlook_provider.rs` the rows O01, O03, O04, O07 and O32 with the recording stand-in
- [X] T024 [P] [US2] Write O05 (through `Service` with a host state equal to `OutlookHost`'s) and the structural check O06

### Implementation

- [X] T025 [US2] Add the binding shape check to `OutlookProvider::search` (contracts/outlook-provider.md §7 step 3). Make T023 and T024 pass
- [X] T026 [US2] Make breakages BW1, BW2, BW3, BW13 and BW14, see the named rows fail, revert each, and note them for the record

**Checkpoint**: the search text provably stays in the process; the script's text provably stays on its list.

---

## Phase 5: User Story 3 - A clear error when the integration is unavailable, and nothing broader (Priority: P1)

**Goal**: every failure gives its one code; the four cases the prompt names are tested; the only code that starts a program exists and is bounded.

**Independent Test**: `cargo test --locked --test outlook_provider` (O08 to O20, O29 to O31, O33, O35) and `cargo test --locked -p sammy-mail-outlook`.

### Tests first

- [X] T027 [US3] Write in `tests/outlook_provider.rs` the rows O08 (missing Outlook), O09 (new Outlook only), O10, O11 (a profile switch), O12 (ambiguous stores), O13 to O20, O33 and O35
- [X] T028 [P] [US3] Write O29 (no seeded text in replies, diagnostics or audit records), O30 (revocation and rebinding with the gated stand-in) and O31 (eight threads behind a barrier) through `Service`
- [X] T029 [P] [US3] Write the unit tests of `crates/sammy-mail-outlook/src/transport/runner.rs`: TR01 to TR08 under `cfg(unix)`, TR04 everywhere, TR09 to TR12 under `cfg(windows)` with `cmd.exe` and `waitfor.exe` by absolute path

### Implementation

- [X] T030 [US3] Write `crates/sammy-mail-outlook/src/transport/runner.rs`: one `Command::new`; the program, arguments, environment and working directory as parameters; environment cleared then set; standard input null; standard error null; one reader thread up to the bound; the deadline; kill and reap on every path. Make the TR rows that run locally pass
- [X] T031 [US3] Write `crates/sammy-mail-outlook/src/transport/system.rs` (Windows only): the constant program path, the six arguments, the six environment variables and the working directory of contracts/outlook-provider.md §2, built by one private function, and `SystemTransport::run` for Windows calling the runner; TR14. This file is first compiled on CI or by the cross-target lint of T033: say so in the record
- [X] T032 [US3] Complete the outcome mapping of contracts/outlook-provider.md §6 in `provider.rs`. Make T027 and T028 pass. Make breakages BW4, BW5, BW6, BW7, BW11 and BW15, see the named rows fail, revert each, and note them
- [X] T033 [US3] If a Windows target can be installed in the container, run the cross-target clippy of quickstart.md §2 and fix what it finds; if it cannot, record that and why. Either way it is a type-check, not a run

**Checkpoint**: all three P1 stories hold on Linux; the Windows-only file exists and is at most type-checked.

---

## Phase 6: User Story 4 - Select Outlook without disturbing the other sources (Priority: P2)

**Goal**: `--outlook <profile>`; `serve` behaves as contracts/service-selection.md says on every platform; nothing else changes.

**Independent Test**: `cargo test --locked --test outlook_executable` and the unit tests of `src/cli.rs`.

### Tests first

- [X] T034 [P] [US4] Write the unit tests CL05 to CL08 in `src/cli.rs`, and extend `every_line_is_the_contract_text` in `src/diag.rs` with the new usage line and `Line::OutlookUnsupported`
- [X] T035 [P] [US4] Write `tests/outlook_executable.rs`: X41 to X44 under `cfg(unix)`, X45 under `cfg(not(unix))`, modelled on `tests/apple_mail_executable.rs`

### Implementation

- [X] T036 [US4] In `src/cli.rs` add `Source::Outlook { profile }`, the option with its value and the profile rule, and the new `USAGE`; in `src/diag.rs` add `Line::OutlookUnsupported` and the usage text. Change the usage line or fragment quoted in `tests/executable.rs`, `tests/apple_mail_executable.rs`, `tests/readiness/expect.rs` and `README.md` to the new text, and VO01/VF01's expectation in `tests/release_claims.rs` to the three sources (the release-claims suite pins the usage line and must not be left failing between phases); nothing else in those tests
- [X] T037 [US4] In `src/provider.rs` add `Provider::Outlook`, `ProviderHost::Outlook` and `OutlookHost` (contracts/outlook-provider.md §9), with no `cfg`; in `src/main.rs` add the arm that builds the provider (`SystemTransport::new()`, `ProcessKey::new()`, `Profile::parse`) and the arm that emits the unsupported line. The first statement of `serve` (unsupported where there is no endpoint) is not touched
- [X] T038 [US4] Make T034 and T035 pass. Run every test of specs 002 to 007 and see them pass with only the listed statements changed. Make breakages BW16 and BW17, see X41 and X44 fail, revert

**Checkpoint**: the option exists; off Windows it answers `unsupported`; the other two sources behave as before.

---

## Phase 7: User Story 5 - Finish the native verification mechanically (Priority: P2)

**Goal**: the three tools and the checklist a person needs.

**Independent Test**: `cargo clippy --all-targets` covers the example; `cargo test --locked --test outlook_tools`; the E04 run by hand on Linux.

- [X] T039 [US5] Write `examples/outlook_native_check.rs` as contracts/native-checklist.md §5: `cases`, `once` and `ids` through `Engine` and `OutlookProvider<SystemTransport>`; labels and verdicts only, never message text; `non-fixture message: stopping`; status 69 off Windows (E03). Run E04 on Linux and record its output
- [X] T040 [P] [US5] Write `docs/verification/outlook-identifiers.ps1` as contracts/native-checklist.md §6: read-only, attaching to a running Outlook, with the opening comment E05 requires. It has never been run: say so in its comment and in the record
- [X] T041 [P] [US5] Write `docs/verification/outlook-snapshot.ps1` under the same rules
- [X] T042 [US5] Write `tests/outlook_tools.rs` for E05 and make it pass
- [X] T043 [US5] Start `docs/verification/windows.md` with the native checklist of contracts/native-checklist.md in full, **every row "not observed"**, and the fixed script in full (PS14 compares it with the product's)

**Checkpoint**: a person on a prepared host has three commands and a numbered list.

---

## Phase 8: User Story 6 - Trust the records (Priority: P3)

**Goal**: the script's logic under the real PowerShell on the Windows legs; the release record true again; the verification record written.

**Independent Test**: `cargo test --locked --test release_claims`; the record has every section of contracts/verification-record.md.

### Tests first

- [X] T044 [US6] Write the harness unit tests HW01 to HW08 in `crates/sammy-mail-outlook/src/transport/system.rs` (Windows only): the PowerShell stand-in objects as harness text, run through the same private command builder and runner, parsed by the product's parser, with the diagnostic print of a failed row and the 120-second wait. They are first run on CI (Phase 11): say so
- [X] T045 [US6] In `tests/readiness/service.rs` and `tests/release_claims.rs` (the usage line and VO01 were changed in T036): `Config::Ol`; VO08 and VO09 by running in `OL`, on every Unix leg, the assertions the suite runs in `AM` off macOS; `serve --outlook` added to VP07's commands (VO10); VO11 to VO13 in `rows()`; VO02 to VO05 as "not observed". See VO08 fail with `Line::OutlookUnsupported` temporarily reworded, then restore it

### Implementation

- [X] T046 [US6] Amend `specs/010-release-verification/contracts/scenario-matrix.md` (§0, §16, §19) and `verdict-rules.md` exactly as contracts/service-selection.md §7 says, and nothing else in them
- [X] T047 [US6] Run `sh docs/verification/readiness.sh` on the finished tree and regenerate `docs/verification/readiness.md` and `readiness-transcript.txt` from that run: the classic Outlook area "revise" under rule 4, "Spec 008: present; native support unverified (`docs/verification/windows.md`)", the VO table, the cited run. Keep no count from an older run
- [X] T048 [US6] Write the rest of `docs/verification/windows.md` to contracts/verification-record.md §2: every section in order, every Outlook and Windows claim labelled documented (with its source), inferred or untested, the per-platform table with every cell "not yet run", and the outcome line
- [X] T049 [P] [US6] Update `README.md`, `AGENTS.md`, `SECURITY.md` and `fixtures/mail/README.md` as contracts/verification-record.md §4 says: built, **unverified**, and unreachable on Windows while the served path is unsupported there

**Checkpoint**: every document says the same true thing about classic Outlook.

---

## Phase 9: Evidence, issues and hand-off

- [X] T050 Put breakages BW1 to BW17 into the record: for each, the change, the row seen to fail, and that it was reverted. Make any not yet made
- [X] T051 Run the whole gate (quickstart.md §1 and §2) on the finished tree, the 1.85 check if the toolchain is installed, and `git diff --exit-code main -- crates/sammy-core crates/sammy-mail-memory crates/sammy-mail-apple .github CHANGELOG.md docs/decisions`. Put every command and its observed result into the record, with test counts per binary
- [X] T052 [P] Check FR by FR that each requirement of spec.md has a passing row or a native row marked "not observed" (scenario-matrix.md §14), and put the table into the record
- [X] T053 Comment on issue #14 with what exists and that nothing was observed against Outlook; it stays open
- [X] T054 [P] Comment on #15 (research R11: how new Outlook is detected; untested) and on #48 (research R12: the provider is unreachable through the service on Windows; the decision is the maintainer's); both stay open
- [X] T055 [P] Comment on #17 (identifiers, R7), #18 (R4), #19 (loading into data files; unsettled), #20 (R15) and #21 (rows without a delivery time; search folders)
- [X] T056 [P] Comment on #23 with the order of contracts/outlook-provider.md §6, and on #72 (R10)
- [X] T057 File NI-1 (owner decision: keep the PowerShell transport to classic Outlook, or authorize a native COM binding), after checking no open issue covers it
- [X] T058 [P] File NI-2 (the helper's fixed `C:\Windows` path and environment), after the same check
- [X] T059 [P] File NI-3 (large folders: the 5,000-row bound, PowerShell start-up and the deadline)
- [X] T060 [P] File NI-4 (an owner's way to list store fingerprints and folder identifiers)
- [X] T061 [P] File NI-5 (the host reports the OS permission as granted; the Object Model Guard is found at dispatch; a prompt against the deadline)
- [X] T062 [P] File NI-6 (`mail.read` for classic Outlook)
- [X] T063 [P] File NI-7 (under script restrictions the helper fails with `provider_failure`; decide the code)
- [X] T064 [P] File NI-8 (two bounded runners, one per native provider: share one)
- [X] T065 Put every issue number filed or commented on into the record's "Issues" section and replace each NI key in the record, the README and module documentation with its number (FR-058). Search the tree for inline deferral markers and record the command and its empty result
- [X] T066 Final check before hand-off: the gate passes; `git status --short` lists only files the rules allow; every task of Phases 1 to 9 is checked or reported in the record as skipped with its reason; **every task of Phase 10 is unchecked**; the record's outcome says native support is unverified and the served path is unsupported on Windows
- [X] T067 Write the hand-off report the prompt asks for: changed files, commands run, actual results, skipped checks (all of Phase 10; Windows-only code not yet run), and the next decisions (NI-1; #48; who runs Phase 10)

**Checkpoint**: everything this run can show locally is in the record.

---

## Phase 10: Native verification on a prepared Windows host — NOT doable in this run

**⚠️ These tasks need a Windows host with classic Outlook and a profile that holds only the
synthetic fixtures. No such host exists in this run. The implementer must leave every box below
unchecked and must not record any of these rows as observed. They are for a person, later.**

Each task is the row or rows named, in contracts/native-checklist.md §3; the command, what to
record and the expectation are there. Stop conditions of §2 apply throughout. No security setting
is changed and no prompt is answered by anything but the person.

- [ ] T068 [US5] **(Windows host only)** Prepare the profile as native-checklist.md §1: a test Windows user, the profile `sammy-test`, two synthetic stores, the ten fixture messages; record the loading method (issue #19), the kind of store, and any adjusted expectation
- [ ] T069 [US5] **(Windows host only)** NW01: versions, bitness, PowerShell's language mode and execution policy, the Programmatic Access setting, all read and none changed
- [ ] T070 [US5] **(Windows host only)** NW02: compare every object-model term of the script with the Object Browser; if one is absent or different, stop, correct `script.rs`, its allow-list and the contract in one reviewed change, and restart from here
- [ ] T071 [US5] **(Windows host only)** NW03: list the profile, store fingerprints and folder identifiers, and their lengths
- [ ] T072 [US5] **(Windows host only)** NW04, NW05, NW23: the first search and any security prompt, its wording and the program it names; Deny; an unanswered prompt against the deadline; or "not observable on this host"
- [ ] T073 [US5] **(Windows host only)** NW06, NW07: Outlook not running (and that it was not started); new Outlook only
- [ ] T074 [US5] **(Windows host only)** NW08, NW09, NW12: a missing store; stores that share a name; a folder of the other store
- [ ] T075 [US5] **(Windows host only)** NW10: a profile switch, and back
- [ ] T076 [US5] **(Windows host only)** NW11, NW14, NW13: snapshot, all 23 cases, snapshot, comparison: unread flags, counts and folder membership unchanged
- [ ] T077 [US5] **(Windows host only)** NW15, NW16, NW17: returned headers against the fixtures; time precision and zone; sender fields per store kind; long and non-ASCII subjects
- [ ] T078 [US5] **(Windows host only)** NW18, NW19, NW20: time taken, identifier stability across runs and restarts, and the list of what else the object model would allow
- [ ] T079 [US5] **(Windows host only)** NW21, NW22, NW24, NW25: bitness and privileges; Outlook exits normally; security software and windows; a search folder
- [ ] T080 [US5] **(Windows host only)** NW26, NW27: `serve --outlook` reports unsupported (#48); clean-up
- [ ] T081 [US6] **(Windows host only)** Record every row in `docs/verification/windows.md` with date, host, versions and result; change the outcome line only as native-checklist.md §7 allows; update the VO rows of `docs/verification/readiness.md` that became observed; comment on #14 with the result, and close it only if every expected result was observed

---

## Phase 11: After the pull request exists — per-platform CI results

**These are the last tasks of the feature that this run can do. They need the pull request and a
finished CI run; the session that owns git opens the pull request.**

- [X] T082 After the pull request exists and CI has run: read the result of the `lint` job, the `msrv` job, each of the six `test` legs and the experiments job. If a job failed on something this feature caused (a lint of the newer clippy; the Windows-only code not compiling; an HW or TR row), fix it within the rules above and the pre-authorized corrections of plan.md ("The first CI run is a measurement"), and record what failed and what changed; if an HW row cannot run on a hosted Windows leg, record the leg and the cause and report the row as not observed, never remove it
- [X] T083 From the final green run, fill the per-platform table of `docs/verification/windows.md` with the run's URL: clippy, test counts and the release build per leg; which of TR01 to TR14, HW01 to HW08 and X41 to X45 ran on each leg; that the Windows legs did not start or address Outlook. Update the CI-sourced cells of `docs/verification/readiness.md` (VO10 and the VP rows for Windows) from the same run, and state in both records that the result is CI's, with the run named, and says nothing about Outlook

**Checkpoint**: everything this run can show is in the record, with the CI run named. Native support remains unverified.

---

## Dependencies & Execution Order

- **Setup (Phase 1)**: first.
- **Foundational (Phase 2)**: needs Phase 1; blocks every story. T011 before T016; T012 before T017.
- **US1 (Phase 3)**: needs Phase 2. T018 → T019 → T021 → T022.
- **US2 (Phase 4)**: needs US1 (the provider exists).
- **US3 (Phase 5)**: needs US1. T029 → T030 → T031; T027 and T028 → T032.
- **US4 (Phase 6)**: needs US1 and T012 (`SystemTransport`). T036 before T037.
- **US5 (Phase 7)**: T039 needs US3 and T037; T040 and T041 need nothing but Phase 1.
- **US6 (Phase 8)**: T044 needs T031; T045 needs T036 and T037; T047 needs everything before it; T048 last of the phase.
- **Evidence (Phase 9)**: needs all of the above.
- **Phase 10**: needs Phases 1 to 9 checked out on a Windows host, and a person. Outside this run.
- **Phase 11**: needs the pull request. T082 → T083.

Within every phase: tests first and seen failing, then the implementation, then the breakages.

## Parallel Opportunities

- Phase 1: T003, T004.
- Phase 2: T006 to T010; then T013, T014, T015.
- Phases 3 to 5: the test tasks of each phase. `tests/outlook_provider.rs` is one file: one author in order, or split by section.
- Phase 6: T034, T035.
- Phase 7: T040, T041.
- Phase 9: the comments and the new issues.

## Implementation Strategy

1. **The pure parts first** (Phase 2): script text, parser, normalization. All of it is tested on Linux.
2. **MVP** (Phase 3): the shared contract suite green for three providers. Stop and validate with `cargo test --locked --test provider_contract`.
3. **The two other P1 stories** (Phases 4 and 5): scope, errors, and the only code that starts a program.
4. **Selection and the tools** (Phases 6 and 7).
5. **The harness, the release record and the verification record** (Phase 8), then Phase 9.
6. **Phase 11** after the pull request: the first time the Windows-only code compiles and the PowerShell harness runs.
7. **Stop.** Phase 10 belongs to a person with a prepared Windows host. Report it as skipped, with the checklist.

## Notes

- 83 tasks: 5 setup, 12 foundational, 5 for US1, 4 for US2, 7 for US3, 5 for US4, 5 for US5, 6 for US6, 18 for evidence and issues, 14 native tasks (T068 to T081) that are **Windows host only**, and 2 after the pull request.
- The prompt's checks map to: policy before querying — O01; one account and folder by stable identifiers — O11 to O15, HW05, NW03; no app-wide enumeration, no arbitrary script, no unescaped query construction — PS01 to PS17, O02 to O04, O07; fixture suite and expected order — P00 to P14, NW14; normalized headers only — P11, O23 to O26; body, attachments, sending, cloud fallback and UI automation disabled — O05, O06, PS11; COM apartment lifetime — research R10, O31, TR rows, NW22; security prompts — PS11, O16, O18, NW04, NW05, NW23; profile selection — O11, CL05, NW10; missing Outlook, new Outlook only, ambiguous stores, a profile switch — O08, O09, O12, O11; unavailable integrations give a clear error without broadening access — O08 to O20, J6, J7; unread flags, counts and folder membership — NW11 to NW13 (not observed); OS and app versions — NW01 (not observed).
- Every requirement of spec.md is mapped to its rows in contracts/scenario-matrix.md §14; T052 turns that table into observed results.
- Nothing in this file is done until it has been observed. A checked box means the task's check was run and seen to pass, on the platform the record names. A box in Phase 10 can be checked only by someone who did the step on a Windows host.
- An analysis pass over spec, plan and tasks (2026-12-26) found and fixed: the release-claims suite would have failed between Phases 6 and 8 because it pins the usage line (the pin now moves in T036); the `OL` configuration named a policy file the suite does not have; native step NW09 ran the cases before the first snapshot; the script passed indexed values as bare command arguments. Left as stated, not fixable in this run: the constitution's "no mutation by reads MUST be verified on each native platform" is not met until Phase 10.
