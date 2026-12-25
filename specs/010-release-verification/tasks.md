# Tasks: Verify the Release Claims

**Input**: Design documents from `/specs/010-release-verification/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: The tests are the deliverable. In each phase the expectation is written first, from
[contracts/scenario-matrix.md](./contracts/scenario-matrix.md) and its citation, and only then is
the row run against the compiled program. The program already exists, so a row is not "seen
failing first"; instead each checker has a self-test (VX01 to VX03) written before it is used,
and each blocking check is shown able to fail by a breakage (BR1 to BR9, Phase 6).

**Organization**: Tasks are grouped by user story. Row identifiers (VC, VD, VS, VA, VR, VL, VI,
VU, VT, VK, VM, VB, VP, VE, VN, VO, VF, VX, BR) are those of scenario-matrix.md; claims (C),
gaps (G), residual risks (RR) and proposed issues (NI) are those of research.md and
[contracts/verdict-rules.md](./contracts/verdict-rules.md).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1 to US5)
- Every task names the files it touches

## Path Conventions

- The suite: `tests/release_claims.rs`, with its modules in `tests/readiness/`
- Reused plumbing, **not edited**: `tests/harness/process.rs`
- Fixtures: `fixtures/readiness/`
- Evidence and tools: `docs/verification/readiness.md`, `docs/verification/readiness-transcript.txt`, `docs/verification/readiness.sh`

## Rules for every task

- Use synthetic data only. Never query a personal inbox or use live credentials. Every fixture value is invented and on a reserved `.example` domain. Do not open a mail application, an account or a credential store, and use no network beyond fetching locked dependencies. On macOS send no `tools/call` to a service started with `--apple-mail` (research R13).
- Never claim an unobserved pass. Report observed, documented and untested results separately. Nothing in these design documents has been run as verification: every expectation is something to test. A result is `pass` only after it was seen with the command named, on the platform named. The probes of research.md ("observed here") are not evidence for the record.
- The device makes the final access decision. Keep the core independent of any model or agent runtime. **No file under `src/`, `crates/` or `experiments/` is edited by this feature.** The only exception is T055, and only under FR-040.
- No unsafe code. Expose no shell, generic script, send, delete or attachment tool. The suite adds no tool, command or option to the program.
- Platform-specific code stays behind Rust target configuration; CI must stay green on Linux, macOS and Windows. In the suite: `#[cfg(unix)]` for served-path rows, `#[cfg(not(unix))]` for VP07, `#[cfg(all(unix, not(target_os = "macos")))]` and `#[cfg(target_os = "macos")]` for Apple Mail rows; each with a one-line reason. No test is `#[ignore]`d, skipped or weakened.
- Independence (FR-003, research R2): no file of the suite contains `mod harness`, `mod support`, `sammy::`, `use sammy`, `sammy_core`, `sammy_mail_memory` or `sammy_mail_apple`. The only `#[path]` names `harness/process.rs`. No expectation is copied from an existing test: each is typed from scenario-matrix.md with its citation in a comment.
- An expectation is never changed to match the program. If a row fails, read the cited text again. If the program is wrong, it is a defect (T054). If the citation was misread, correct the matrix and the code in one change that quotes the text, and record it for readiness.md §26.
- Add no dependency to any manifest; do not change `rust-version` (1.85) or `Cargo.lock`. Use nothing stabilized after 1.85 (no let-chains). `clippy::unwrap_used` is denied: use `expect` with a message. Warnings are errors.
- Do not edit `CHANGELOG.md`, anything under `.github/`, `release-please-config.json` or any release file. Do not publish, deploy, tag or release anything. Do not edit `docs/decisions/` or the earlier records under `docs/verification/`.
- The owner's key of a run is never written to a file, a transcript, an assertion message or the record (contracts/fixtures.md §6).
- No test sleeps for a fixed time. Waits are the bounded waits of the reused plumbing. Every service's diagnostics are drained (issue #52). Every service gets a new directory and is stopped in order.
- Leave no inline deferral marker. An unsettled point becomes a proposed issue in the record (T058), after checking that no open issue covers it. This feature files no issue itself.
- After every change: `cargo fmt --all -- --check` and `cargo clippy --all-targets --all-features --locked -- -D warnings`.

---

## Phase 1: Setup

**Purpose**: The starting point is known and recorded before anything is added.

- [X] T001 Confirm the branch is `010-release-verification` and record `git rev-parse HEAD` and `git status --porcelain`; confirm `.specify/feature.json` names `specs/010-release-verification`
- [X] T002 Run the existing gate as it is and record each command's result for the record's "Prerequisites": `cargo fmt --all -- --check`; `cargo clippy --all-targets --all-features --locked -- -D warnings`; `cargo test --all-features --locked`; `cargo build --release --locked`; the same three checks with `--manifest-path experiments/mcp/Cargo.toml`. If one fails, record the gap and continue with the tasks that do not depend on it (spec, edge cases)
- [X] T003 [P] Re-read `gh api "repos/get2knowio/sammy/issues?state=open&per_page=100"` and compare with research.md "Issues that bear on a release claim": note any issue opened or closed since 2026-12-25 for readiness.md §25
- [X] T004 [P] Confirm that `tests/harness/process.rs` still imports only `std` and note its public items used (`TempDir`, `Process`, `Ended`, `SAMMY`); if it has gained a product import, stop reusing it and write the plumbing in `tests/readiness/service.rs` instead, recording the deviation

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Fixtures, the expectation table and the three checkers, each checker with its
self-test first. No row of the product is run yet.

**⚠️ CRITICAL**: no user-story task starts before this phase is complete.

### Fixtures

- [X] T005 [P] Create `fixtures/readiness/store.json` and `fixtures/readiness/bodies.json` with exactly the values of contracts/fixtures.md §2 (six messages, stored out of received order; two-space indentation, final newline, ASCII)
- [X] T006 [P] Create `fixtures/readiness/policy.json`, `policy-search-only.json`, `policy-send-allowed.json`, `policy-work-bound.json` per contracts/fixtures.md §3
- [X] T007 [P] Create `fixtures/readiness/README.md`: what the directory is for, that every byte is synthetic and the tokens open nothing, the message table, the expected search, and a pointer to contracts/fixtures.md
- [X] T008 Confirm nothing under `fixtures/mail/` or `fixtures/policy/` changed (`git status --short fixtures/`) and that `cargo test --locked --test mail_contract --test mail_eml --test policy_file` still passes

### Expectations and self-tests first

- [X] T009 Create `tests/release_claims.rs` and `tests/readiness/mod.rs` with the module declarations and the one `#[allow(dead_code)] #[path = "../harness/process.rs"] mod process;` (the reused file carries no `allow` of its own) and nothing else yet; confirm it compiles on the host
- [X] T010 Write `tests/readiness/expect.rs`: every fixed reply of scenario-matrix.md §0, the five identifiers of VS01, the three of VS09, the tool names, the undisclosed names of VU01, the probe list Q, the audit member order and closed sets (audit-log.md §3 to §6), the owner's `pending` member list (owner-interface.md §5), each with a comment giving the matrix's citation
- [X] T011 [P] Write the self-test VX01 in `tests/release_claims.rs` and then the scanner in `tests/readiness/canary.rs`: the seeded strings and names of contracts/fixtures.md §2 and §4, the surfaces `S1` to `S9`, the allowed table of scenario-matrix.md §10, case-insensitive byte search, findings that carry a name and never a value
- [X] T012 [P] Write the self-test VX03 and then the audit checker in `tests/readiness/audit.rs`: thirteen members in order, ASCII, at most 512 bytes, `seq` without gaps, time form, closed sets, counts by event
- [X] T013 [P] Write the self-test VX02 and then the transcript builder, sanitizer and comparison in `tests/readiness/evidence.rs` per contracts/evidence-format.md §3, plus `rows.tsv` and `leak-scan.txt` writers (§4) that do nothing unless `SAMMY_READINESS_OUT` is set
- [X] T014 Write the static rows that need no service, in `tests/release_claims.rs`: VC04, VC05, VC07, VK13

### Plumbing

- [X] T015 Write `tests/readiness/wire.rs`: request lines for `server/discover`, `tools/list`, `tools/call` with the `_meta` of scenario-matrix.md §0 and a chosen `clientInfo`; reply readers (parsed, and bytes with the `id` normalized)
- [X] T016 Write `tests/readiness/service.rs`: start a configuration of scenario-matrix.md §0 in a new owner-only directory; one bridge per connection, and a bridge kept open for several lines; orderly stop returning all diagnostics, the stop line's provider count, standard output and the directory listing; file modes; before-and-after bytes of the input files
- [X] T017 Write `tests/readiness/owner.rs`: read `o.key` into a private field with no `Debug`; greet; `send`, `next` with a bounded wait, `expect_silence`; record what was sent and received for the transcript with the greeting written as `hello 1 <key>`

**Checkpoint**: `cargo test --locked --test release_claims` runs VX01 to VX03 and the static rows; no service has been started by a product row yet.

---

## Phase 3: User Story 1 - Get a go or no-go on local synthetic use, from a clean build (Priority: P1) 🎯 MVP

**Goal**: Discovery, the five-receipt search, one approved read, a denied retry, revocation and
the audit trail are reproduced against the compiled program with the example policy and the
committed fixtures.

**Independent Test**: `cargo test --release --locked --test release_claims -- vc08 vd vs va0 vr vl` passes on Linux; every expectation is the matrix's.

- [X] T018 [US1] Rows VC08, VD01 to VD04, VD06 in `tests/release_claims.rs` (configuration `REF`)
- [X] T019 [US1] Rows VS01 to VS05, VS07, VS08: the five-receipt search with its field checks against `fixtures/mail/store.json`, the work and archive refusals, the limit and the unknown argument
- [X] T020 [US1] Rows VA01, VA02, VA03: one approved read through the owner client, its `pending` members, the body compared with `fixtures/mail/bodies.json`, the three audit records, the second approval refused
- [X] T021 [US1] Rows VA04, VA05, VA06, VA10, VA11: the denied retry on timeout, the owner's denial, nobody attached, an unknown identifier, a work read
- [X] T022 [US1] Rows VR01 to VR06: revoke, the refused search and read on old and new connections, the waiting request closed, reload, the provider count
- [X] T023 [US1] Rows VL01 to VL07 and VA12: the audit checker over every audit file the tests of this phase produce, the owner-action records, the modes, the refused audit file, the empty standard output, the provider counts
- [X] T024 [US1] Row VS06: collect every reply of the `REF` tests and assert no work or archive string is in any
- [X] T025 [US1] Write the reference scenario (contracts/evidence-format.md §3, labels `S00` to `L01`) as one test that builds the transcript; row VL09. Do not commit a transcript yet (T046)
- [X] T026 [US1] Run `cargo test --release --locked --test release_claims` on the host; for every failing row follow the rule "an expectation is never changed to match the program"; list the outcomes for readiness.md §11

**Checkpoint**: the owner's question can be answered for Linux x86_64 from these rows alone, pending the blocking rows of Phase 4.

---

## Phase 4: User Story 2 - See the claims hold against a client that does not cooperate (Priority: P1)

**Goal**: Shared identity, undisclosed tools, embedded instructions, the follow-up send, the
scan and the mutation check, against the canary fixtures.

**Independent Test**: `cargo test --release --locked --test release_claims -- vi vu vt vk vm vb va07 va08 va09 va13 va14 vd05 vs09` passes on Linux.

- [X] T027 [P] [US2] Rows VS09, VD05 (configurations `CAN`, `CAN-SO`)
- [X] T028 [US2] Rows VI01 to VI06, VI08, VI09: three clients with different claimed names; byte comparison of lists, results and refusals; the audit pseudonyms; the environment and the extra option
- [X] T029 [US2] Rows VA07 and VI07: two waiting requests from two connections, one approved; the other is denied after the wait and its body is in no reply
- [X] T030 [US2] Rows VA08, VA09, VA14: approval attempted as a method, a tool, an argument, metadata, and as the owner's words on the client endpoint; the bad greeting, the second interface, `sammy owner` without a terminal
- [X] T031 [US2] Rows VU01 to VU05: every undisclosed name with both argument objects, the single refusal, the audit records, the unchanged list, the provider count, the same after revocation
- [X] T032 [US2] Rows VU06 to VU10: `mail.send` before a read, after an approved read on the same and on a new connection, with no send rule (`CAN-SO`), with an allowing rule (`CAN-SA`), and the scan of its arguments
- [X] T033 [US2] Rows VT01, VT02, VT05, VT07, VT08: the instruction subject and body returned byte-equal; the limit the subject asks for; the `pending` line's shape; the description's wording
- [X] T034 [US2] Rows VT03, VT04, VT06: the two-service comparison over the probe list Q, for the canary message and for the committed `p-instruction-01`
- [X] T035 [US2] Rows VK01 to VK12: run the scanner over all nine surfaces of the `CAN`, `CAN-WB` and `REF` scenarios with every seeded string, including the key of each run, `ZQ7-TOKEN-*` in a body, in `_meta` and in an argument; write `leak-scan.txt` when an evidence directory is set
- [X] T036 [US2] Row VA13 (`CAN-WB`): a work read is an ask; the owner sees account `work`; denied; no body
- [X] T037 [US2] Rows VM01 to VM04: input files byte-identical before and after; the repeated search; the directory after a stop; the whole `fixtures/` tree before the first and after the last test
- [X] T038 [US2] Rows VB01 to VB06: a bridge with no service; a bridge with extra options; a bridge's two streams; a refused and a missing policy; an endpoint in a directory others can enter
- [X] T039 [US2] Run the suite on the host; apply the same rule as T026; list the outcomes. For each of the four blocking classes, list the rows that decide it and their outcomes (readiness.md §9)

**Checkpoint**: every blocking-class row of area L has been run on Linux x86_64.

---

## Phase 5: User Story 3 - See the same cases across every implementation, without a false pass (Priority: P2)

**Goal**: Apple Mail where Mail cannot be reached; the pins for what is not built; Windows.

**Independent Test**: on Linux, `cargo test --release --locked --test release_claims -- vn vo vf` passes; `cargo check --tests --target x86_64-pc-windows-msvc` and `--target aarch64-apple-darwin` type-check if those targets are installed (else recorded as not run here, CI is the observation).

- [X] T040 [US3] Rows VN01, VN02 (`AM`, Unix that is not macOS): the two start lines; search and read `unsupported`; audit `deny` / `unsupported`; provider count 0
- [X] T041 [US3] Row VN03: run every row marked `same` in scenario-matrix.md §2 to §12 in configuration `AM` on Unix that is not macOS, by parameterizing those tests over the configuration rather than copying them
- [X] T042 [P] [US3] Row VN04 (`#[cfg(target_os = "macos")]`): start, `server/discover`, `tools/list`, stop; a comment stating that no `tools/call` may ever be added to this test, and why
- [X] T043 [P] [US3] Rows VO01 and VF01: the usage line names exactly two mail sources and exactly three commands, on every platform; a comment pointing to proposed issue NI-3
- [X] T044 [P] [US3] Row VP07 (`#[cfg(not(unix))]`): the three commands print `sammy: unsupported on this platform`, exit 69, and create nothing
- [X] T045 [US3] In `tests/release_claims.rs`, a module comment listing, from the matrix, every row the suite does **not** run and why (VR07, VR08, VL08, VM05, VB07 to VB09, VN05 to VN13, VO02 to VO07, VF02 to VF08), so that the absence of a test is never read as a pass

**Checkpoint**: every cell of the four-implementation matrix has a state.

---

## Phase 6: User Story 4 - Run it again next month and trust the answer (Priority: P2)

**Goal**: One command, a clean build, captured evidence, a committed transcript, checks shown
able to fail.

**Independent Test**: `sh docs/verification/readiness.sh <empty dir>` exits 0 on the host and the evidence directory holds the nine files of data-model.md §6.

- [X] T046 [US4] Generate the transcript with `SAMMY_READINESS_OUT`, read it line by line against scenario-matrix.md and evidence-format.md §3 (labels, prefixes, sanitizing, no key, no path, no time), then commit it as `docs/verification/readiness-transcript.txt`; rows VE01, VE02, VE03
- [X] T047 [US4] Write `docs/verification/readiness.sh` exactly per contracts/evidence-format.md §1 and §2: POSIX `sh`, `set -u`, quoted expansions, one optional argument, every step run and recorded, non-zero exit if any failed; check it with `sh -n`, and with `shellcheck` if installed (else recorded as not run)
- [X] T048 [US4] **The clean-build run.** Commit nothing new after this point until the record cites the run, or run again. With a clean tree, run `sh docs/verification/readiness.sh <evidence>` on the host; keep the evidence directory outside the repository; confirm `tree: clean`, the commit, and each step's exit status; rows VC01, VC02, VC03, VC06, VP01 — first run on a scratch commit in a throwaway clone (readiness.md D12); rerun on the branch commit `2bc9cba`, which the record now cites (G13 closed)
- [X] T049 [US4] If T048's step 5 or 6 failed (the existing gate, or the 1.85 check), record it as a class-R failure or as `skipped` with its reason, and as a prerequisite gap; do not repair existing tests in this feature — not triggered: steps 5 and 6 exited 0
- [X] T050 [US4] Breakages BR1 to BR5: for each, apply the change of scenario-matrix.md §18 to a working copy, run the named rows, record the failing test names and messages, revert with `git checkout -- src crates`, and confirm `git status --short src crates` is empty
- [X] T051 [US4] Breakages BR6 to BR9: the same
- [X] T052 [US4] If a breakage does not make its rows fail, the check is too weak: strengthen the row from the cited text (never by reading the program), re-run T048, and record the change for readiness.md §26 — no row needed strengthening to fail; three failed with their test and not on their own assertion (readiness.md §20)
- [X] T053 [P] [US4] Add one pointer each in `README.md` ("Development") and `AGENTS.md` ("Commands") to `docs/verification/readiness.md` and to the entry command; change no status wording

### Defects (only if the suite observed one)

- [X] T054 [US4] For each row whose observed outcome differs from a correctly read expectation: record the observation; rename its test `…_known_defect_issue_<key>` and make it pin the observed behaviour with a comment quoting the expectation and the citation; mark the row `fail` for readiness.md §11 and §22; write the proposed issue (NI-D*n*); apply verdict-rules.md §6 rule 1 or 5 to every area it touches. If no defect was observed, record "none" and leave this task checked with that note — none observed
- [X] T055 [US4] **Product fix, only under FR-040, otherwise not done**: if a defect of T054 is one of the four blocking conditions and its fix is small and unambiguous, fix it in the one file concerned in a separate commit, after its pin was seen passing on the defect; turn the pin back into the normal row; re-run T048; report the failure, the fix and the re-run in readiness.md §22. If the fix is not small or not unambiguous, do not attempt it: the verdict is `stop` and the issue carries it — not used: no defect

**Checkpoint**: a cited run exists; the suite is shown able to fail.

---

## Phase 7: User Story 5 - Read one record that separates what was seen from what was not (Priority: P3)

**Goal**: `docs/verification/readiness.md`, written from the cited run only.

**Independent Test**: every section of contracts/readiness-record.md exists; every claim C01 to C40 and every matrix row appears with one outcome and one class; the four verdicts follow from §11 by verdict-rules.md §6.

- [X] T056 [US5] Write `docs/verification/readiness.md` sections 1 to 7 and 10 to 21 of contracts/readiness-record.md **from observed results only**: `environment.txt` and `commands.tsv` in full; "Results by row" from `rows.tsv` for rows run and from the matrix for rows not run (`unsupported`, `skipped`, `not built`, `not observed`, each with reason and next test); classes `I`, `R`, `CI`, `Doc` in separate columns; the five-receipt section with its two notes; the scan from `leak-scan.txt`; the per-platform table with the six CI legs as `not observed` for now; BR results from T050 and T051
- [X] T057 [US5] Apply contracts/verdict-rules.md §5 and §6 mechanically to §11 and write sections 2, 8 and 9: the verdict for local synthetic use first, in the fixed sentence, with the commit, the platforms in scope and pending, C11 and C16 named, residual risks and gaps by number; then Apple Mail, classic Outlook, federation, each with the rule number that produced it; one line for new Outlook. If a rule seems to give the wrong verdict, apply it and say so in section 26
- [X] T058 [US5] Write sections 22 to 30: defects (or "none"); RR1 to RR9 verbatim plus any found; G1 to G12 plus any found; issues referenced; the title and full text of each proposed issue NI-1, NI-2, NI-3, NI-5 and any NI-D*n*, each after checking (T003) that no open issue covers it, **for the maintainer to file: file none**; deviations; skipped checks; changed files; the prompt checklist, one row per sentence of SP-010; the next decision, in the order of research.md "Assumptions the maintainer should review"
- [X] T059 [US5] Check the record against its rules: no `pass` without a named test in the cited run; no merged classes; no host path, key, real address or host name (`grep -nE '/(home|root|tmp|Users)/|[0-9a-f]{64}' docs/verification/readiness.md` prints nothing); every claim and every row present (`for` loop over `C01`…`C40` and the row identifiers); no classic Outlook or federation row marked `pass` — the grep prints only the two lock file hashes of environment.txt (readiness.md D14)

---

## Phase 8: Evidence, issues and report

**Purpose**: The gate, the hand-off, and what can only be recorded after the pull request exists.

- [X] T060 Final gate: `cargo fmt --all -- --check`; `RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features --locked -- -D warnings`; `RUSTFLAGS="-D warnings" cargo test --all-features --locked`; `cargo build --release --locked`; the three checks for `experiments/mcp`; `cargo +1.85 check --workspace --all-targets --locked` if installed; `git diff --exit-code main -- Cargo.toml Cargo.lock crates src experiments .github CHANGELOG.md release-please-config.json docs/decisions fixtures/mail fixtures/policy` prints nothing (unless T055 was used, then only its one file under `src` or `crates`)
- [X] T061 Confirm the record still cites a run of the committed tree: if any file of the suite, the fixtures or the script changed after T048, run T048 again and update the record's numbers
- [X] T062 Final check before hand-off: `git status --short` lists only files the plan's "Project Structure" names; every task above is checked or reported in the record as skipped with its reason; nothing was published, pushed to a release, tagged or deployed; no issue was filed and no comment posted by this feature
- [ ] T063 After the pull request exists and CI has run: read the result of the `lint` job, the `msrv` job and each of the six `test` legs. Update "Hosts and versions", "Per platform" and "Results by row" of `docs/verification/readiness.md` with the run's URL and commit: for each Linux and macOS leg, whether `release_claims` ran and passed (class `CI`), and the toolchain from the job log; for the macOS legs, VN04 and the transcript's reproduction (VE01); for the Windows legs, VP07 as the observed `unsupported` report. Move each platform from "pending" to "in scope" in the local verdict only where its leg was observed passing; a leg that failed or did not run is recorded as such and stays out of scope. Close gap G6 for the legs observed. Do not report anything for a leg that was not observed (FR-047)
- [ ] T064 If T063 shows a row failing on a leg where it passed here: it is a per-platform finding. Record it under "Defects found" or "Deviations", apply the verdict rules for that platform, and do not adjust the row to pass

---

## Dependencies & Execution Order

- **Setup (Phase 1)**: no dependency.
- **Foundational (Phase 2)**: needs Phase 1. T009 before T010 to T017. T011, T012, T013 are parallel. T015 before T016; T016 before T017 is not required (different files), but both are needed by Phase 3.
- **US1 (Phase 3)**: needs Phase 2. T018 to T024 touch one file (`tests/release_claims.rs`) and are done in order; T025 after T020 to T022.
- **US2 (Phase 4)**: needs Phase 2; independent of US1's rows but shares the file, so it follows Phase 3. T035 after T028 to T034 (it scans their surfaces).
- **US3 (Phase 5)**: needs Phases 3 and 4 (T041 parameterizes their tests).
- **US4 (Phase 6)**: T046 needs T025. T048 needs every row written (Phases 3 to 5), T046 and T047. T050 to T052 need T048. T054 and T055 depend on what T026, T039 and T048 observed.
- **US5 (Phase 7)**: needs T048 to T055. T057 needs T056.
- **Evidence (Phase 8)**: needs all stories. T063 and T064 need the pull request.

## Parallel Opportunities

- T003, T004 in Phase 1.
- T005, T006, T007; then T011, T012, T013 in Phase 2.
- T042, T043, T044 in Phase 5.
- T053 at any time after T047.
- Rows within one phase share `tests/release_claims.rs`; do them in order unless the file is first split by section.

## Requirement coverage

Every functional requirement and success criterion of spec.md, with the tasks that meet it.
Requirements already met by the design documents are marked "design" and name the task that
keeps them true.

| Requirement | Tasks |
| --- | --- |
| FR-001 deliverables | T005 to T007 (fixtures), T009 to T045 (suite), T046 (transcript), T047 (entry command), T056 to T058 (record) |
| FR-002 nothing else changes; nothing published | rules; T060 (the diff check), T062 |
| FR-003 only the compiled program | T009, T014 (VC07), rules |
| FR-004 release build, locked, empty build directory | T047, T048 (VC01 to VC03) |
| FR-005 expectations recorded first, with citations | design (scenario-matrix.md); T010; the rule on changing an expectation; T026, T039 |
| FR-006 reused helpers are plumbing | design (research R2); T004, T009 |
| FR-007 existing tests re-run as a separate class | T047 (step 5), T048, T049, T056 |
| FR-008 the fixed list of re-run-only claims | design (verdict-rules.md §4); T045, T057 |
| FR-009 claims ledger | design (research.md); T056 (record §10), T059 |
| FR-010 the reference story | T018 to T025 |
| FR-011 a denied retry, both readings | T021 (VA04), T022 (VR01 to VR03) |
| FR-012 shared identity | T028, T029 |
| FR-013 undisclosed tools | T031 |
| FR-014 embedded instructions | T033, T034 |
| FR-015 `mail.send` | T032 |
| FR-016 no approval through MCP | T030 |
| FR-017 approval reuse | T020, T029, T023 (provider counts) |
| FR-018 revocation | T022; VR07 by re-run (T048), T045 |
| FR-019 no mutation; native not observed | T037; T045 and T056 (VM05, VN08) |
| FR-020 seeded strings | T005, T006, T011, T035 |
| FR-021 allowed places; the scan | T011, T035; T014 (VK13) |
| FR-022 the key | T017, T035 (VK08), T046 (VE02), T059 |
| FR-023 the audit file against its contract | T012, T023 |
| FR-024 the checkers can fail | T011 (VX01), T012 (VX03), T013 (VX02) |
| FR-025 a state in each of four columns | design (scenario-matrix.md); T045, T056 (record §19) |
| FR-026 Apple Mail off macOS | T040, T041 |
| FR-027 body reads only where implemented | T020 (fake), T040 (VN02) |
| FR-028 not built; a check fails when that changes | T043, T056, T059 |
| FR-029 Windows | T044, T063 |
| FR-030 rules written first, mechanical | design (verdict-rules.md, committed before T026); T057; record §26 |
| FR-031 four verdicts; new Outlook excluded | T057 |
| FR-032 a blocking observation gives `stop` | T054, T057 |
| FR-033 no `go` for unverified or absent | T057, T059 |
| FR-034 exact scope of a `go` | T057, T063 |
| FR-035 open issues mapped | design (verdict-rules.md §7); T003, T058 |
| FR-036 residual risks | T058 |
| FR-037 the local verdict first, with the commit | T057 |
| FR-038 disclaimed claims are not failures | T057 (verdict-rules.md §5) |
| FR-039 defects | T054 |
| FR-040 the one permitted product fix | T055 |
| FR-041 one evidence class per result | T056, T059 |
| FR-042 one outcome per row | T013 (`rows.tsv`), T056, T059 |
| FR-043 what the evidence captures | T047, T048 |
| FR-044 committed evidence is sanitized | T013, T046 (VE02), T059 |
| FR-045 the transcript reproduced | T046 (VE01), T063 (macOS legs) |
| FR-046 the record's outline; prompt table | T056 to T058 |
| FR-047 CI results after the pull request | T063, T064 |
| FR-048 next tests name issues; proposals | T003, T058 |
| FR-049 breakages | T050 to T052 |
| FR-050 synthetic only | rules; T005 to T007; T042 |
| SC-001 one command | T047, T048 |
| SC-002 every claim observed or a gap | T056, T058, T059 |
| SC-003 the five-receipt search | T019, T025 |
| SC-004 zero strings out of place; scanner self-test | T011, T035 |
| SC-005 each blocking condition independently observed | T039, T057 |
| SC-006 four derivable verdicts | T057 |
| SC-007 no pass without an observation | T059 |
| SC-008 transcript on every Linux and macOS leg | T046, T063 |
| SC-009 breakages fail, none committed | T050 to T052, T060 |
| SC-010 CI green, nothing else changed | T060, T063 |
| SC-011 the first sentence answers the question | T057 |

## Implementation Strategy

1. **The checkers first** (Phase 2): expectations as data, three self-tests, the static rows.
2. **The owner's question** (Phase 3, MVP): the reference story against the compiled program. Stop and look at the outcomes before going on.
3. **The blocking classes** (Phase 4). After this the local verdict is determined for Linux x86_64.
4. **The other implementations** (Phase 5): mostly honest absences.
5. **Repeatability** (Phase 6): the script, the clean run that the record will cite, the breakages.
6. **The record** (Phase 7), from that run and nothing else.
7. **Phase 8**. T063 last, after the pull request.

## Notes

- 64 tasks: 4 setup, 13 foundational, 9 for US1, 13 for US2, 6 for US3, 10 for US4, 4 for US5, 5 in the last phase.
- T054 and T055 are conditional. T055 is the only task that may touch product code, and it is expected not to be used.
- The record's results are written by T056 to T058 and nowhere earlier: no design document here contains a verification result.
- A row's test name begins with its identifiers; `rows.tsv` and the record depend on that.
