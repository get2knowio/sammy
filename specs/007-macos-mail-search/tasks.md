# Tasks: Implement macOS Mail Search

**Input**: Design documents from `/specs/007-macos-mail-search/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: Required. The spec makes automated checks a deliverable (FR-012, FR-015, FR-037 to
FR-039, FR-046) and the constitution (VI) requires a test for every access-control requirement,
with a spy for every case in which nothing may be read. In each phase the tests are written
first, against the contracts, and seen failing before the code that satisfies them is written.

**Organization**: Tasks are grouped by user story. Row identifiers (P, A, S, T, H, CL, X, F, E,
D, J, B) are those of [contracts/scenario-matrix.md](./contracts/scenario-matrix.md); native rows
(N) are those of [contracts/native-checklist.md](./contracts/native-checklist.md).

**What this run can finish**: Phases 1 to 9. **Phase 10 needs a Mac with Apple Mail and a
prepared synthetic profile. It cannot be done in this run, and no task in it may be marked done
by the implementer.** The feature ends this run as "built, tested against a stand-in, native
support unverified".

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1 to US6)
- Every task names the files it touches

## Path Conventions

- The new provider: `crates/sammy-mail-apple/`
- The root package: `src/`, its integration tests in `tests/`, its example in `examples/`
- Evidence: `docs/verification/macos.md`
- Not touched: `crates/sammy-core/`, `crates/sammy-mail-memory/`

## Rules for every task

- Use synthetic data only. Never query a personal inbox or use live credentials. No task in Phases 1 to 9 opens, starts, addresses or scripts a mail application, on any machine, including a developer's own Mac and the CI runners.
- Never claim an unobserved pass. Report observed, documented and untested results separately. Nothing in these design documents has been run: every behaviour they state is an expectation to test. A claim is "observed" only after it has been seen with the committed code, and it names the command or the CI run. **Nothing about Apple Mail may be labelled observed by Phases 1 to 9.** Every native row stays "not observed".
- The device makes the final access decision. Keep the core independent of any model or agent runtime. `crates/sammy-core/` is **not edited** and gains no dependency; `crates/sammy-core/tests/independence.rs` must pass unchanged. The provider is reached only through `Authorized`; policy is checked before any query.
- No unsafe code. Expose no shell, generic script, send, delete or attachment tool, method or provider operation. Body retrieval, attachments, sending, cloud fallback and UI automation are disabled: the provider implements `search` only. The fixed script is exactly the text of contracts/apple-mail-provider.md §3 unless a structural rule there forces a correction, which is then made in the contract and the code together and reported.
- No value supplied by a caller may reach the script's text or the runner's arguments. The only arguments are the binding's account and mailbox.
- Platform-specific code stays behind Rust target configuration: under `src/`, `cfg(` appears only in `src/endpoint/mod.rs`; in the new crate, only in `src/transport/mod.rs` and `src/lib.rs`. CI must stay green on Linux, macOS and Windows. A test that can run on only some targets is compiled for those targets with `cfg`; it is never skipped at run time, ignored or made to pass vacuously.
- The workspace contains exactly one `Command::new` outside tests' own helpers: in `crates/sammy-mail-apple/src/transport/runner.rs`. Nothing under `src/` starts a process.
- No `unwrap`, `expect`, `panic!`, `todo!` or `unimplemented!` outside tests; a poisoned lock is `provider_failure`. No environment variable is read.
- Add no registry dependency to any manifest and do not change `rust-version` (1.85). The only manifest changes are those of T002. Use no standard-library item stabilized after 1.85. If a task seems to need another crate, `unsafe`, or a newer compiler, stop and report it: that is the maintainer's decision (research R1).
- Every reply, diagnostic and audit record is fixed text or a closed value. No type that can hold text from Mail, a binding or a caller derives `Debug` or formats that text (J5). The runner's standard error is discarded unread.
- No test sleeps for a fixed time (J4). A concurrency test starts its threads behind a barrier, joins them all, and asserts counts that hold for every interleaving. Tests that start a process follow spec 005's rules: a fresh temporary directory, short socket names, a bounded wait, children killed on drop.
- If something does not behave as a contract says, record what was observed and correct the contract or file an issue. Never weaken or delete a check to make it pass. Tests of specs 002 to 006 change only in the statements scenario-matrix.md §12 lists.
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (T056 to T061), after checking that no open issue already covers it.
- Do not edit: `CHANGELOG.md` (release-please owns it), `docs/decisions/`, `.github/`, `crates/sammy-core/`, `crates/sammy-mail-memory/`, `fixtures/mail/store.json`, `fixtures/mail/cases.json`, `src/policy_file.rs`, `src/mcp/`, `src/audit.rs`, `tests/memory_provider.rs`, `tests/mail_contract.rs`.
- Run `cargo fmt --all` and the gate (quickstart.md §1) after each phase. A task that cannot be completed is reported in the record as a skipped check with its reason. It is never marked done on an assumption.

---

## Phase 1: Setup

**Purpose**: the crate exists, builds everywhere, and the structural tests know about it.

- [X] T001 Read `AGENTS.md`, `.specify/memory/constitution.md`, `docs/decisions/02-mail.md` (§5 to §9, §12, §14) and every file under `specs/007-macos-mail-search/`. Confirm that `specs/prompts/SP-007-macos-mail-search.md` is unchanged since the spec quoted it and that the branch is `007-macos-mail-search`. Record the starting commit for the record
- [X] T002 Create `crates/sammy-mail-apple/Cargo.toml` (package `sammy-mail-apple`, workspace package fields and lints, `sammy-core` by path, nothing else) and an empty `crates/sammy-mail-apple/src/lib.rs` with the crate documentation. Add the crate to `members` and `default-members` in `Cargo.toml` and as the root package's path dependency; let `Cargo.lock` gain the one path package. Check `git diff Cargo.lock` shows no registry package
- [X] T003 [P] Change `tests/independence.rs` to expect the five dependencies (D10) and add D13; add D14 to `tests/workspace_layout.rs`. Only the statements scenario-matrix.md §12 lists change
- [X] T004 [P] Write `crates/sammy-mail-apple/tests/independence.rs` for D11 and D12, modelled on `crates/sammy-mail-memory/tests/independence.rs`. D12's file-specific assertions fail until Phase 2 creates the files; see them fail for that reason
- [ ] T005 Run the gate (quickstart.md §1) and `cargo +1.85 check --workspace --all-targets --locked` if that toolchain is installed. Record the results — *not run as a separate step at the end of Phase 1; the full gate and the 1.85 check ran on the finished tree (record, "Skipped checks")*

**Checkpoint**: an empty fourth member builds, lints and is covered by the structure tests.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: the seam, the script as text, the parser and the test stand-ins. Every story needs them.

**⚠️ CRITICAL**: no user story work can begin until this phase is complete.

### Tests first

- [X] T006 [P] Write `crates/sammy-mail-apple/tests/script.rs` for S01 to S07: a small tokenizer for the script text (identifier tokens, member access, string literals) and the allow-list and deny-list of contracts/apple-mail-provider.md §3.3. See it fail to compile for want of `FixedScript`
- [X] T007 [P] Write the parser's unit tests for A22 and the well-formed cases (an empty mailbox, one message, the field forms `-`, `=`, hex) in `crates/sammy-mail-apple/src/answer.rs`
- [X] T008 [P] Write the unit tests for A24 (time), A25 (sender), A26 (decoding) in `crates/sammy-mail-apple/src/normalize.rs`, and for A35 (`Target::arguments`) and J5 (redacted `Debug`) in `crates/sammy-mail-apple/src/transport/mod.rs`
- [X] T009 [P] Write `tests/support/apple_stand_in.rs`: the stand-in transport with its own answer encoder written from contracts/apple-mail-provider.md §4 (it must not call the crate's parser or share its code), the call recorder, scripted answers and transport errors, the gated variant, and the `Ascending` and `Descending` identifier sources (scenario-matrix.md §1)
- [X] T010 [P] Write `tests/support/provider_contract.rs`: `ContractStore` (built from `fixtures/mail/store.json` through the existing `tests/support` loader, or by hand), `ProviderUnderTest`, the subject-to-label mapping, and the tied-pair rule of decision 02 §7. No rows yet

### Implementation

- [X] T011 Write `crates/sammy-mail-apple/src/script.rs`: `FixedScript`, with the entry and the body exactly as contracts/apple-mail-provider.md §3.1 and §3.2, `search()`, `entry()`, `body()`, `text()`, and the S08 documentation tests (one `compile_fail`, one compiling twin). S01 to S08 pass
- [X] T012 Write `crates/sammy-mail-apple/src/transport/mod.rs`: `Transport`, `TransportError`, `Target` and its `arguments()`, `SystemTransport` (whose `run` returns `Unsupported` unless compiled for macOS, where it calls `system`), the `cfg` gates for `runner` and `system`; and `SUPPORTED` in `src/lib.rs`
- [X] T013 Write `crates/sammy-mail-apple/src/answer.rs`: the strict parser of contracts/apple-mail-provider.md §4 into `Answer`, total and panic-free. T007 passes
- [X] T014 Write `crates/sammy-mail-apple/src/normalize.rs`: UTF-16 decoding, the sender rule, milliseconds to `ReceivedAt` by civil-date arithmetic with no clock or time zone. T008 passes
- [X] T015 [P] Write `crates/sammy-mail-apple/src/ids.rs`: `IdSource`, `ProcessKey` (length-prefixed fields, `std::hash::RandomState`), and the conversion of a digest to a `MessageId` of sixteen lowercase hexadecimal digits, with unit tests for the syntax
- [X] T016 Add S07's cross-checks (the script's `5000` equals `MAX_MESSAGES`; the header text and the error kinds agree between `script.rs` and `answer.rs`) and run the gate. D11 and D12 pass except for the runner, which Phase 5 adds

**Checkpoint**: the crate has a script, a seam, a parser and normalization, all tested on every platform; no provider yet.

---

## Phase 3: User Story 1 - Search one bound Apple Mail mailbox and get the contract's answers (Priority: P1) 🎯 MVP

**Goal**: over a stand-in, the Apple Mail provider gives decision 02's recorded answers, and the same suite passes for the in-memory provider.

**Independent Test**: `cargo test --locked --test provider_contract`.

### Tests first

- [X] T017 [US1] Write rows P01 to P14 in `tests/support/provider_contract.rs` and `tests/provider_contract.rs`, instantiated for `MemoryProvider` only. They must pass at once (the in-memory provider already meets decision 02); if one fails, the row is wrong or a defect has been found: resolve it before going on and record which
- [X] T018 [US1] Instantiate the same rows for `AppleMailProvider` over the stand-in, with `Ascending` and with `Descending`. See them fail to compile for want of the provider
- [X] T019 [P] [US1] Write A23, A27, A28 and A29 in `tests/apple_mail_provider.rs` (and A23's constant `IdSource`)

### Implementation

- [X] T020 [US1] Write `crates/sammy-mail-apple/src/provider.rs`: `AppleMailProvider::new`, `calls()`, and `search` as contracts/apple-mail-provider.md §7 for the success path: build the `Target` from `Authorized::binding()`, run the transport, parse, normalize, reject duplicates, filter on the cut subject with ASCII case folding, sort by received time descending then identifier ascending, keep `limit`. Map every failure to `ProviderFailure` for now. Read nothing of `Authorized::request()` before the transport returns
- [X] T021 [US1] Export the public items from `crates/sammy-mail-apple/src/lib.rs` as contracts/apple-mail-provider.md §1 lists them. T018 and T019 pass on every row
- [X] T022 [US1] Make breakages B5, B6 and B7 one at a time; see the named rows fail; revert each. Note the results for the record

**Checkpoint**: the shared contract suite passes for both providers.

---

## Phase 4: User Story 2 - See that the provider cannot go beyond the approved scope or do anything but read headers (Priority: P1)

**Goal**: zero calls when not authorized; only the fixed script and the binding's two values otherwise; nothing but header reads in the script.

**Independent Test**: `cargo test --locked --test apple_mail_provider` (A01 to A06, A33) and `cargo test --locked -p sammy-mail-apple --test script`.

### Tests first

- [X] T023 [P] [US2] Write A01 to A04 and A33 in `tests/apple_mail_provider.rs`, through `Engine` with the stand-in's recorder
- [X] T024 [P] [US2] Write A05 and A06 (through `Service` with a host state of search supported and read unsupported, using `tests/harness/`'s `HostWith`; and the structural check that the crate's sources define no `fn read` or `fn preview`)
- [X] T025 [P] [US2] Add to `tests/apple_mail_provider.rs` the last scenario of the story: an `ok` answer with more than `MAX_MESSAGES` lines, and one with a repeated native identifier, each return nothing (A14 second half, A23 through the provider)

### Implementation

- [X] T026 [US2] Make T023 to T025 pass. No change should be needed beyond Phase 3 if the provider was written to the contract; where one is, make it in `crates/sammy-mail-apple/src/provider.rs`
- [X] T027 [US2] Make breakages B1, B2, B9 and B10 one at a time; see the named rows fail; revert each

**Checkpoint**: scope and the read-only script are held by tests that have been seen to fail.

---

## Phase 5: User Story 3 - Get a clear error when the integration is unavailable, and nothing broader (Priority: P1)

**Goal**: every failure gives its one code, no message, no retry elsewhere, and leaves nothing running.

**Independent Test**: `cargo test --locked --test apple_mail_provider` (A07 to A21, A30 to A32, A34) and `cargo test --locked -p sammy-mail-apple` (T-rows).

### Tests first

- [X] T028 [P] [US3] Write A07 to A21 and A34 in `tests/apple_mail_provider.rs`: one scripted answer or transport error per row, asserting the code, the absence of any message and exactly one transport call
- [X] T029 [P] [US3] Write A30 (seeded account, mailbox, subject, sender and search text absent from the reply, the diagnostics and the audit record, through `Service`), A31 (revocation and rebinding with the gated stand-in) and A32 (eight threads, never two transport calls in progress)
- [X] T030 [P] [US3] Write the runner's unit tests T01 to T07 in `crates/sammy-mail-apple/src/transport/runner.rs` (compiled for Unix under test), and T08 and T09 in `crates/sammy-mail-apple/src/transport/mod.rs`

### Implementation

- [X] T031 [US3] Complete the outcome mapping of contracts/apple-mail-provider.md §6 in `crates/sammy-mail-apple/src/provider.rs`, and the lock of §7 with a poisoned lock mapped to `ProviderFailure`. T028 and T029 pass
- [X] T032 [US3] Write `crates/sammy-mail-apple/src/transport/runner.rs`: start one program by path with an argument list, an empty environment, `/` as the working directory, null standard input and error, piped output read by one thread up to a bound, a deadline by channel timeout, kill and reap on every path. It holds the workspace's only `Command::new` and knows nothing of Mail. T01 to T07 pass on Linux
- [X] T033 [US3] Write `crates/sammy-mail-apple/src/transport/system.rs` (macOS only): the constant path `/usr/bin/osascript`, one private function that builds the six arguments from a script text and a `Target`, and the call to the runner with `DEADLINE` and `MAX_ANSWER_BYTES`. On Linux, check it with `cargo clippy --locked --target aarch64-apple-darwin -p sammy-mail-apple --all-targets -- -D warnings` if the target is installed, and say in the record that this is a type-check only. D12 passes in full
- [X] T034 [US3] Make breakages B3, B4, B8 and B11 one at a time; see the named rows fail; revert each

**Checkpoint**: all three P1 stories hold on Linux; the macOS-only file type-checks.

---

## Phase 6: User Story 4 - Start the service with Apple Mail without disturbing the synthetic path (Priority: P2)

**Goal**: `--apple-mail` selects the provider; the store path is unchanged.

**Independent Test**: `cargo test --locked --test apple_mail_executable` and the existing executable tests.

### Tests first

- [X] T035 [P] [US4] Write CL01 to CL04 in `src/cli.rs`'s unit tests and change the existing `Serve` literals there as scenario-matrix.md §12 lists
- [X] T036 [P] [US4] Write `tests/apple_mail_executable.rs`: X31 and X32 (`cfg(target_os = "linux")`), X33 (`cfg(unix)`), X34 (`cfg(target_os = "macos")`; it sends `tools/list` only and **no `tools/call`**), X35 (`cfg(not(unix))`). Change the `USAGE` constant in `tests/executable.rs` to the new line

### Implementation

- [X] T037 [US4] In `src/cli.rs`: `Source`, the `--apple-mail` option, the exclusivity rules and the new `USAGE` (contracts/service-selection.md §1). T035 passes
- [X] T038 [US4] Write `src/provider.rs` (`Provider`, `ProviderHost`, `AppleMailHost`; no `cfg`), add `Line::AppleMailUnsupported` to `src/diag.rs`, declare the module in `src/lib.rs`, and change `src/main.rs` to build `Service<Provider, ProviderHost>` from `Source`, writing the unsupported line before `serving` when `sammy_mail_apple::SUPPORTED` is false. Mail is not contacted at start
- [X] T039 [US4] Run every existing test of the served path (`executable`, `approvals_executable`, `mcp_session`, `read_session`, `revocation`, `audit_log`, `owner_console`) and the probe in `experiments/mcp`; they pass with no change beyond §12's. T036 passes on Linux. Make breakage B12; see X31 fail; revert

**Checkpoint**: the compiled service starts with either source; on Linux the Apple Mail source answers `unsupported` end to end.

---

## Phase 7: User Story 5 - Finish the native verification on a prepared Mac, mechanically (Priority: P2)

**Goal**: the tools and the checklist a person needs exist and are kept honest by the build. **Nothing here contacts Mail.**

**Independent Test**: `cargo test --locked --test mail_eml`; `cargo run --locked --example apple_mail_native_check -- cases personal work` on Linux exits 69.

- [X] T040 [P] [US5] Write `tests/mail_eml.rs` (F01, F02) with the generator from `fixtures/mail/store.json`; then generate the ten files under `fixtures/mail/eml/` with it and commit them; add the paragraph to `fixtures/mail/README.md`
- [X] T041 [P] [US5] Write `examples/apple_mail_native_check.rs` as contracts/native-checklist.md §5: modes `cases`, `once`, `ids`; it builds the `all-bound` policy from its two arguments, goes through `Engine` and `AppleMailProvider<SystemTransport>` with `AppleMailHost`'s state, maps returned subjects to fixture labels, prints labels and verdicts only, and stops with status 2 on a subject that is not a fixture subject without printing it. Exit 69 where unsupported. It passes clippy under `--all-targets` (E01)
- [X] T042 [US5] Run the example on Linux (E02) and record its output
- [X] T043 [P] [US5] Write `docs/verification/apple-mail-snapshot.js`: a read-only JavaScript for Automation script that prints, per mailbox of every account, its message count and unread count, and per message its mailbox, a short hash of its subject and its read state. Mark it at its head as verification-only, never compiled into Sammy, untested, and for a prepared synthetic profile only. It assigns to nothing and calls nothing but property reads
- [X] T044 [US5] Re-read contracts/native-checklist.md against the tools as built (mode names, arguments, output lines, file paths) and correct whichever is wrong, in the contract and in the copy that goes into the record

**Checkpoint**: a person with a Mac has two commands and a table.

---

## Phase 8: User Story 6 - Trust the record (Priority: P3)

**Goal**: the script's mechanics are observed on the macOS CI legs without Mail, and the record separates what was seen from what was not.

- [X] T045 [US6] Write the harness unit tests H01 to H06 in `crates/sammy-mail-apple/src/transport/system.rs` (macOS only): the JavaScript stand-in for the allow-listed Mail terms, the replacement entry line, the data cases, each run through the same private command builder and runner as the system transport and parsed by the product's parser. Assert the harness text contains no `Application`. **These tests cannot be run in this run**; type-check them with the cross-target clippy of T033 and say so. Their first real run is CI (T065)
- [X] T046 [US6] Write `docs/verification/macos.md` with every section of contracts/verification-record.md §2: the outcome ("native support for Apple Mail is unverified"), hosts, prerequisites, what was built, how Mail is reached (the script in full; documented, inferred and unverified per claim, with research's source identifiers), commands run with their observed results on Linux, row results, the per-platform table with every cell "not yet run", what the macOS legs show and do not, which executable receives the grant, the native checklist in full with every row "not observed", limits, changed earlier tests, skipped checks, the next decision
- [X] T047 [P] [US6] Update the status lines of `README.md` and `AGENTS.md` (contracts/verification-record.md §4): an Apple Mail adapter is built and unverified; the workspace has four members; where the one process start is. Do not edit `docs/decisions/02-mail.md` or `CHANGELOG.md`
- [X] T048 [US6] Fill the record's "Breakages" section from T022, T027, T034 and T039: for each of B1 to B12 the row seen to fail and the confirmation of the revert (`git diff` empty for the touched file afterwards)

**Checkpoint**: the record exists and claims nothing unobserved.

---

## Phase 9: Evidence, issues and report

- [X] T049 Run the whole of quickstart.md §1, §2 and §4 on the Linux host and put each command's observed result into the record (test counts per binary; the two `git diff` checks)
- [X] T050 [P] Search for deferral markers and forbidden constructs and record the commands and their empty output: `TODO`, `FIXME`, `XXX`, `unimplemented!`, `todo!` in the diff; `unsafe` in the workspace; `Command::new` outside `runner.rs` and tests' process helpers; `osascript` outside `system.rs`, the example's comments, the snapshot script and the documents
- [X] T051 [P] Check FR by FR that each requirement of spec.md has a passing row or a native row marked "not observed", and put the table into the record
- [X] T052 Comment on issue #13 with what exists and that nothing was observed; it stays open
- [X] T053 [P] Comment on #6 and #49 (research R2: the consent is probably attributed to the launching program; unverified)
- [X] T054 [P] Comment on #17 (R9), #19 (`fixtures/mail/eml/`; method unsettled), #20 and #24 (R15), #21 (R4)
- [X] T055 [P] Comment on #23 with the order of contracts/apple-mail-provider.md §6, and on #53 and #63 (R14)
- [X] T056 File NI-1 (owner decision: keep the `osascript` transport, or authorize a native binding and a signed application), after checking no open issue covers it
- [X] T057 [P] File NI-2 (observe which program holds the Automation consent for each way of starting the service), after the same check
- [X] T058 [P] File NI-3 (large mailboxes: the 5,000-message bound, whole-mailbox fetch, a Mail-side prefilter once observed)
- [X] T059 [P] File NI-4 (an owner's way to list account identifiers and mailbox names; "On My Mac" mailboxes)
- [X] T060 [P] File NI-5 (the host reports the OS permission as granted; consent is found at dispatch; the first prompt against the deadline)
- [X] T061 [P] File NI-6 (`mail.read` for Apple Mail)
- [X] T062 Put every issue number filed or commented on into the record's "Issues" section and replace each NI key in the record and in module documentation with its number (FR-048)
- [X] T063 Final check before hand-off: the gate passes; `git status --short` lists only files the rules allow; every task of Phases 1 to 9 is checked or reported in the record as skipped with its reason; **every task of Phase 10 is unchecked**; the record's outcome says native support is unverified; the diff contains no body, attachment, send, delete or UI operation, no `unsafe`, and no registry dependency
- [X] T064 Write the hand-off report the prompt asks for: changed files, commands run, actual results, skipped checks (all of Phase 10), and the next decision (NI-1; who runs Phase 10)
- [ ] T065 After the pull request exists and CI has run: read the result of the `lint` job, the `msrv` job, each of the six `test` legs and the experiments job. Fill the record's per-platform table with the run's URL: clippy, test counts and the release build per leg; which of T01 to T15, H01 to H07 and X31 to X35 ran on each. For the two macOS legs record H01 to H07 as observed or failed **as they were**, and state again that CI did not start or address Mail. If a macOS leg fails in the harness, do not disable the rows: record the output, correct the script or the assumption (research R17), and re-run. Change no native row

**Checkpoint**: everything this run can show is in the record, with the CI run named.

---

## Phase 10: Native verification on a prepared Mac — NOT doable in this run

**⚠️ These tasks need a Mac with Apple Mail and a profile that holds only the synthetic
fixtures. No such host exists in this run. The implementer must leave every box below
unchecked and must not record any of these rows as observed. They are for a person, later.**

Each task is the row of the same number in contracts/native-checklist.md §3; the command, what
to record and the expectation are there. Stop conditions of §2 apply throughout.

- [ ] T066 [US5] **(Mac only)** Prepare the profile as native-checklist.md §1: a test macOS user, two synthetic accounts, the ten fixture messages in `INBOX`, `Archive` and `INBOX`; record the loading method (issue #19) and any adjusted expectation
- [ ] T067 [US5] **(Mac only)** N01: record the macOS and Mail versions, the runner's presence, the commit
- [ ] T068 [US5] **(Mac only)** N02: read Mail's scripting dictionary and compare every term of the script; if one is absent or different, stop, correct `script.rs`, its allow-list and the contract in one reviewed change, and restart from here
- [ ] T069 [US5] **(Mac only)** N03: list the account identifiers and mailbox names; write the policy
- [ ] T070 [US5] **(Mac only)** N04, N05, N17: the first consent prompt, which program it names, where the grant is listed, and the same for each other launcher
- [ ] T071 [US5] **(Mac only)** N06, N07: consent refused and withdrawn; correct the event-number table if the code differs
- [ ] T072 [US5] **(Mac only)** N08, N09: Mail not running (and that it was not started); a missing account
- [ ] T073 [US5] **(Mac only)** N10, N11, N12: snapshot, all 23 cases, snapshot, `diff`: unread flags, counts and folder membership unchanged
- [ ] T074 [US5] **(Mac only)** N13, N14: returned headers against the fixtures; received-time precision and zone
- [ ] T075 [US5] **(Mac only)** N15, N16: duplicate mailbox names across accounts and within one
- [ ] T076 [US5] **(Mac only)** N18, N19, N20: time taken, identifier stability, and the list of what else the consent would allow
- [ ] T077 [US5] **(Mac only)** N21, N22: the served path through the bridge; clean-up
- [ ] T078 [US6] **(Mac only)** Record every row in `docs/verification/macos.md` with date, host, versions and result; change the outcome line only as native-checklist.md §6 allows; comment on #13 with the result, and close it only if every expected result was observed

---

## Dependencies & Execution Order

- **Setup (Phase 1)**: first.
- **Foundational (Phase 2)**: needs Phase 1; blocks every story.
- **US1 (Phase 3)**: needs Phase 2. T017 → T018; T020 → T021 → T022.
- **US2 (Phase 4)**: needs US1 (the provider exists).
- **US3 (Phase 5)**: needs US1. T031 is independent of T032 → T033.
- **US4 (Phase 6)**: needs US1 and T012 (`SystemTransport`); X31 does not need T033.
- **US5 (Phase 7)**: T041 needs US3 and T038 (`AppleMailHost`); T040 and T043 need nothing but Phase 1.
- **US6 (Phase 8)**: T045 needs T033; T046 needs everything before it.
- **Evidence (Phase 9)**: needs all of the above. T065 needs the pull request.
- **Phase 10**: needs Phases 1 to 9 merged or checked out on a Mac, and a person. Outside this run.

Within every phase: tests first and seen failing, then the implementation, then the breakages.

## Parallel Opportunities

- Phase 1: T003, T004.
- Phase 2: T006 to T010; then T015 beside T013 and T014.
- Phases 3 to 5: the test tasks of each phase. `tests/apple_mail_provider.rs` is one file: one author in order, or split by section.
- Phase 6: T035, T036.
- Phase 7: T040, T041, T043.
- Phase 9: the comments and the new issues.

## Implementation Strategy

1. **The pure parts first** (Phase 2): script text, parser, normalization. All of it is tested on Linux.
2. **MVP** (Phase 3): the shared contract suite green for both providers over a stand-in. Stop and validate with `cargo test --locked --test provider_contract`.
3. **The two other P1 stories** (Phases 4 and 5): scope, read-only, errors, and the only code that starts a program.
4. **Selection and the tools** (Phases 6 and 7).
5. **The harness and the record** (Phase 8), then Phase 9. T065 after the pull request.
6. **Stop.** Phase 10 belongs to a person with a prepared Mac. Report it as skipped, with the checklist.

## Notes

- 78 tasks: 5 setup, 11 foundational, 6 for US1, 5 for US2, 7 for US3, 5 for US4, 5 for US5, 4 for US6, 17 for evidence, and 13 native tasks (T066 to T078) that are **Mac only**.
- The prompt's checks map to: policy before querying — A01; one account and folder by stable identifiers — A15 to A19, H03, N03; no app-wide enumeration, no arbitrary script, no query construction — S01 to S08, A02 to A04; fixture suite and expected order — P01 to P14, N11; normalized headers only — P11, A05, A06; consent denied — A07, N06; app unavailable — A09 to A12, N08; duplicate mailbox names — A18, A19, N15, N16; missing account — A15, N09; which executable receives the grant — N04, N05, N17; versions — N01; unchanged flags, counts and membership — N10 to N12; unavailable without broadening — A30, A34, X31.
- Every requirement of spec.md is mapped to its rows in contracts/scenario-matrix.md §14; T051 turns that table into observed results.
- An adversarial review after Phase 9 added rows S09 to S11, T10 to T15 and H07, extended S03 and H03, and changed the script (contracts/apple-mail-provider.md §3.2); docs/verification/macos.md, "Breakages", says what it found. H07 and the new H03 case, like the other H rows, have not run on macOS.
- Nothing in this file is done until it has been observed. A checked box means the task's check was run and seen to pass, on the platform the record names. A box in Phase 10 can be checked only by someone who did the step on a Mac.
