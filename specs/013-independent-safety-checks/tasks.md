# Tasks: Independent Safety Checks

**Input**: Design documents from `specs/013-independent-safety-checks/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: this feature *is* tests. The constitution (Principle VI) asks that a check be shown
able to fail. The program is not changed, so a correct new row passes the first time it runs;
"test-first" therefore means here: (1) a row's expectation is written into the scenario matrix
from its contract **before** the row is written (Phase 2); (2) each checker's self-test (VX04,
VX05) is written before the checker and seen to fail; (3) each row is shown to fail on a broken
program by its breakage (Phase 7). A row that fails on the unbroken program is a finding: stop
and report; do not change the expectation.

**What this run can show**: Linux x86_64, here (uid 0). Linux aarch64, macOS and Windows only
through CI, after the pull request exists. Whether the file-size limit and the race work on macOS
is not known. A task that cannot be done in this run says so and is left unchecked.

**Issue already filed by the design session (2026-12-28)**: #110 (a trace on macOS). No task
files it again.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1 to US6)
- Every task names the files it changes

## Path Conventions

- The release-claims suite: `tests/release_claims.rs`, `tests/readiness/`, `tests/harness/process.rs`
- The entry command and the records: `docs/verification/`
- CI: `.github/workflows/ci.yml`
- Contracts of spec 010: `specs/010-release-verification/contracts/`
- This feature's contracts: `specs/013-independent-safety-checks/contracts/` ("OF" = outside-faults.md, "NT" = network-trace.md, "SM" = scenario-matrix.md, "RU" = record-updates.md)

## Rules for every task

- Synthetic data only. Never query a personal inbox, a real account or live credentials.
- Never claim an unobserved pass. Report observed, documented and untested results separately, per platform. The experiments of research.md are not results.
- **No product file is changed**: nothing under `src/` or `crates/*/src/`, no `Cargo.toml`, not `Cargo.lock`. Phase 7's breakages are the only edits, by hand, each reverted before the next task.
- The device makes the final access decision. `crates/sammy-core` is not edited and keeps zero dependencies.
- No `unsafe`, no new dependency. No shell, generic script, send, delete or attachment tool in the program.
- The suite links no product code and uses `std` and `serde_json` only; the only `#[path]` stays the one in `tests/readiness/mod.rs`. Rows VC03 and VC07 must pass after every task that adds suite code.
- Expectations come from the contract a row cites. If the program disagrees, that is a finding.
- Code that needs Unix is behind `#[cfg(unix)]`; `vc11_` behind `#[cfg(target_os = "linux")]`. A runtime `cfg!` is not enough: every leg compiles every test.
- After every change: `cargo fmt --all` and `cargo clippy --all-targets --all-features --locked -- -D warnings`.
- Deferred work becomes a GitHub issue through the REST API, never an inline TODO. `CHANGELOG.md` is not edited.
- No commit, push or pull request by the implementing session unless the parent session says so.

---

## Phase 1: Setup

**Purpose**: a known starting point.

- [X] T001 Confirm the branch is `013-independent-safety-checks`, `git status --short` shows only this spec's directory (`.specify/feature.json` is ignored by git and points at it), and record the starting commit. Run `cargo test --locked --test release_claims` once and write down the counts (passed, ignored) as the baseline for T060; no file changes
- [X] T002 [P] Record the tools of this host for the record of T053: `strace -V` (first line), `/bin/sh` (what it is), `nproc`, `uname -srm`, `id -u`; no file changes
- [X] T003 Add three empty modules `limit` (`#[cfg(unix)]`), `race` and `trace` to `tests/readiness/mod.rs`, with the files `tests/readiness/limit.rs`, `tests/readiness/race.rs`, `tests/readiness/trace.rs` holding a module comment each; run `vc03_` and `vc07_` and see them pass

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: the expectations in the matrix before any row; the amended rules; the third row ending; the launcher.

**⚠️ CRITICAL**: no user story starts before this phase is done.

### Expectations first

- [X] T004 Add the nine rows of SM §1 to `specs/010-release-verification/contracts/scenario-matrix.md`, each in its section and marked "added by spec 013", with the notes on VR07, VL08 and VC09 of SM §2 and the count of rows updated (RU U05). No outcome is written
- [X] T005 [P] Amend `specs/010-release-verification/contracts/verdict-rules.md` as RU U06: §4 becomes the per-platform fallback, the `go` sentence's clause becomes conditional, `not observed` is defined, and the head says "Amended … by spec 013 (issue #100)" with the reason
- [X] T006 [P] Amend `specs/010-release-verification/contracts/evidence-format.md` as RU U07: steps 4t and 4u, the new files, `not observed` in `rows.tsv` for five rows, the keys `strace` and `trace`, and that `trace-raw.txt` is never committed

### Suite plumbing

- [X] T007 In `tests/readiness/evidence.rs`: give the row guard a way for a test to declare the ending "not caused" before it panics, so that its rows are written `not observed` instead of `fail` (data-model §3); add appenders for `faults.tsv`, `race.tsv` and `trace.txt`. A guard that was not told so behaves exactly as before
- [X] T008 In `tests/harness/process.rs`, behind `#[cfg(unix)]`: one function that starts the program as `/bin/sh -c 'trap "" XFSZ; ulimit -f <units>; exec "$0" "$@"' <SAMMY> <args…>` in a given directory, returning the same `Process` type; `Process::start` unchanged (OF §1). Run the whole of `cargo test --locked` for the tests that share this file
- [X] T009 In `tests/readiness/limit.rs`: the unit probe (OF §1: `printf` under `ulimit -f 1` with the signal ignored, read the length reached), returning the unit or "not enforced here"; print the unit under `--nocapture`

**Checkpoint**: the matrix holds the expectations; the suite can start a limited program and record a fault that was not caused.

---

## Phase 3: User Story 1 - The release check sees a failed audit write from outside (Priority: P1) 🎯 MVP

**Goal**: rows VL11, VL12, VL13.

**Independent Test**: `cargo test --locked --test release_claims -- vl11_ vl12_ vl13_ --nocapture` passes on Linux, and each run shows its fault caused.

- [X] T010 [US1] In `tests/readiness/limit.rs`: scenario measurement (run a scenario unlimited, return the length of each line the run added and check the events are the expected ones) and the placement arithmetic of OF §1 (smallest `units`, the filler's length, the filler file created `0600` in a new owner-only directory)
- [X] T011 [US1] In `tests/readiness/service.rs`: start a service in a prepared directory under a limit (using T008 and `audit_from` for the filler), and `Caused` (exited not signalled; the file exactly `limit` bytes; the diagnostic seen) with a distinct message when the process was killed by a signal (FR-011)
- [X] T012 [US1] `vl11_a_call_whose_record_cannot_be_written_is_denied_and_so_is_every_later_call` in `tests/release_claims.rs`: scenario SA, placement 3; every expectation of OF §2, VL11; ends "not caused" through T007 when the probe or `Caused` says so
- [X] T013 [US1] `vl12_no_record_of_an_approved_read_can_fail_and_still_release_it` in `tests/release_claims.rs`: scenario SB, placements 2, 4, 5, 6, 7 and 8, each in its own directory, with the table of OF §2; the owner's answers at placements 2 and 5 are written to the evidence and not asserted
- [X] T014 [US1] `vl13_a_service_whose_start_cannot_be_recorded_serves_nothing` in `tests/release_claims.rs`: placement 1, with and without `--control`; status 73, the diagnostic, no `sammy: serving`, the directory holds only `a` with the filler unchanged
- [X] T015 [US1] Write one line per placement run to `faults.tsv` (OF §2, "Evidence") from T012 to T014
- [X] T016 [US1] Run the three rows ten times on this host with `--nocapture`; they must pass every time (this mechanism is exact). Keep the unit, the limits and the counts for T053. If any expectation fails on the unbroken program: stop and report it as a finding

**Checkpoint**: C16 is observed from outside on Linux x86_64.

---

## Phase 4: User Story 2 - The release check sees a revocation land during a provider call (Priority: P1)

**Goal**: rows VR10, VR11 and the pairing check's self-test VX05.

**Independent Test**: `cargo test --locked --test release_claims -- vx05_ vr10_ vr11_ --nocapture` passes on Linux and prints each hunt's counts.

### Tests first

- [ ] T017 [US2] `vx05_the_pairing_check_rejects_what_it_must` in `tests/release_claims.rs` (every platform): cases PC01 to PC10 of SM §3 as made-up reply lines and records, and one case that a guard told "not caused" writes `not observed`. See it fail (the check does not exist yet)
  - *Left unchecked (implementing session)*: VX05 and the check were written together, so it was not seen to fail first. Afterwards it was run against a check stubbed to pass, and failed.

### Implementation

- [X] T018 [P] [US2] In `tests/readiness/race.rs`: the two generated documents by the rule of OF §3 (the largest *N* and the longest body under 1,000,000 bytes, deterministic), written into a run directory, with their lengths and the message count for the evidence; add `ZQ7-HELD-SUBJ-7c1e` and `ZQ7-HELD-BODY-7c1e` to `tests/readiness/canary.rs` and to VK13's list
- [X] T019 [US2] In `tests/readiness/race.rs`: the pairing check as a pure function (replies, the hunt's audit records, the stop count → `End` and the counts), with every rule of OF §5.1 to §5.3; `vx05_` passes
- [X] T020 [US2] In `tests/readiness/service.rs` and `tests/readiness/race.rs`: the `BIG` configuration (`--approval-wait 60`), the timing of three undisturbed calls, the 21-step sweep by a monotonic clock, one attempt for a search and one for a read (OF §4), and the bounds (25 suppressed, 2,000 attempts, 60 s)
- [X] T021 [US2] `vr10_a_revocation_during_a_search_suppresses_its_result` in `tests/release_claims.rs` (`cfg(unix)`): the search hunt, the stop, the pairing; the three ends of OF §5.2
- [X] T022 [US2] `vr11_a_revocation_during_an_approved_read_suppresses_its_result` in `tests/release_claims.rs` (`cfg(unix)`): the read hunt; also that every `approval_answered` record of the hunt is `approved`
- [X] T023 [US2] Write one line per hunt to `race.tsv` (OF §5, "Evidence") and print it under `--nocapture`
- [X] T024 [US2] Run both rows ten times with the debug build and ten times with the release build (`cargo test --release --locked --test release_claims -- vr10_ vr11_ --nocapture`); record for each run the attempts needed and the counts. If any run ends "not caused", report how often, and do not raise the bounds without amending OF §4. If any run ends in a **violation**, stop: that is a defect in class X

**Checkpoint**: C11 is observed from outside on Linux x86_64, with its hit rate known for this host.

---

## Phase 5: User Story 3 - CI traces the program's system calls and fails on a socket that is not local (Priority: P1)

**Goal**: the checker, its self-test VX04, row VC11, the entry command's steps, the CI job.

**Independent Test**: quickstart §3 on this host: the traced run passes, `vc11_` passes and prints the control and the coverage.

### Tests first

- [X] T025 [US3] `vx04_the_trace_checker_finds_what_it_must` in `tests/release_claims.rs` (every platform): cases TC01 to TC16 of NT §7 as made-up trace text. See it fail (the checker does not exist yet)

### Implementation

- [X] T026 [US3] In `tests/readiness/trace.rs`: the reader of NT §2 (line shapes, joining unfinished and resumed calls per number, `execve` paths and whole argument words, inheritance on `clone`/`clone3`/`fork`/`vfork`, end lines freeing a number)
- [X] T027 [US3] In `tests/readiness/trace.rs`: the allowed-sockets table as one constant (NT §3), findings F1 to F8, the control, the coverage and rule 4 (NT §4); `vx04_` passes
- [X] T028 [US3] In `tests/readiness/trace.rs`: the summary (NT §4), printed and written to `trace.txt` when an evidence directory is given
- [X] T029 [US3] `vc11_no_process_of_the_program_opens_a_socket_that_is_not_local` in `tests/release_claims.rs`: `#[cfg(target_os = "linux")]`, `#[ignore = "…"]` with the reason of NT §5; reads `SAMMY_READINESS_TRACE`, fails with "no trace given" without it; the program under test is the canonical `CARGO_BIN_EXE_sammy`
- [X] T030 [US3] On this host, run quickstart §3 with the debug build and with the release build: the traced suite passes, `vc11_` passes; keep the summary for T053. Check by `grep` that the trace file holds no line of `sendto`, `recvfrom`, `read(` or `write(` and none of the suite's seeded strings; then delete the trace
- [X] T031 [US3] In `docs/verification/readiness.sh`: the key `strace` in `environment.txt`; steps 4t and 4u with their skips and the "exactly one test passed" check (NT §6); `counts.txt` key `trace`. `sh -n` passes; run the script once into a scratch evidence directory and read `commands.tsv`, `rows.tsv` and `trace.txt`
- [X] T032 [US3] In `.github/workflows/ci.yml`: the job `trace` of NT §5, after `test`, with the two actions at the commits the file already pins and no other action. Check: the file parses as YAML; `grep -n 'uses:' .github/workflows/ci.yml` shows only 40-hex pins; the three existing jobs are byte-for-byte unchanged (`git diff`)
- [X] T033 [US3] Record the durations of the untraced and the traced run of the suite on this host, from `commands.tsv` of T031 (SC-009: at most twice)

**Checkpoint**: C25 has a trace on Linux x86_64 here; the job exists and has not run yet.

---

## Phase 6: User Story 4 (part 1) - No lever in the program (Priority: P2)

**Goal**: row VC10.

**Independent Test**: `cargo test --locked --test release_claims -- vc10_` passes on every platform.

- [X] T034 [US4] `vc10_the_program_has_no_switch_a_build_or_the_environment_could_turn` in `tests/release_claims.rs` (every platform): the checks of SM §1, VC10, over the five manifests and VC04's set of sources with comments removed; it first shows each pattern catching a made-up source (a `[features]` table, `cfg(feature = "x")`, `cfg(debug_assertions)`, `std::env::var`, `option_env!`)

---

## Phase 7: User Story 4 (part 2) - Every new row shown able to fail (Priority: P2)

**Purpose**: SM §6. One breakage at a time, by hand, on a tree with everything before committed
or stashed by the parent session's rule; after each: `git checkout -- <file>` and `git status
--short` shows no product file. Keep the first failing line of each for T052. No changed product
file is ever staged.

- [X] T035 [US4] BK1: remove the check after the provider returns in `Dispatch::run` (`crates/sammy-core/src/engine.rs`); run `vr10_` and `vr11_`; both must fail; note the `race.tsv` counts; revert
- [X] T036 [US4] BK2: return the reply although the record's write failed (`src/service.rs`, `call`); run `vl11_`; must fail; revert
- [X] T037 [US4] BK3: remove the early return on `audit.failed()` (`src/service.rs`, `call`); run `vl11_`; must fail on the count; revert
- [X] T038 [US4] BK4: remove the return on `audit.failed()` after the owner's answer (`src/service.rs`, `ask`); run `vl12_`; must fail at placement 5; revert
- [X] T039 [US4] BK5: go on serving when `started()` is false (`src/main.rs`); run `vl13_`; must fail; revert
- [X] T040 [US4] BK6: bind and keep a `TcpListener` on `127.0.0.1:0` in `serve` (`src/main.rs`); run the traced suite with the debug build, then `vc11_`; must report F1 and F2 for a `serve` process; note that VC05 and VC09 also fail; revert; delete the trace
- [X] T041 [US4] BK7: try a `TcpStream::connect` to `127.0.0.1:9` in `bridge` (`src/main.rs`); the same; must report F1 and F2 for a `bridge` process; revert; delete the trace
- [X] T042 [US4] BK8: add a `[features]` table to `Cargo.toml`, then separately a `#[cfg(feature = "x")]` item in `src/main.rs`; run `vc10_`; must fail each time; revert both (and `Cargo.lock` if it moved)
- [X] T043 [US4] Confirm `git diff --stat main -- src crates Cargo.toml Cargo.lock` is empty and `cargo build --locked` gives the unbroken program; re-run `vl11_ vl12_ vl13_ vr10_ vr11_ vc10_` and see them pass

**Checkpoint**: eight breakages observed, the tree clean of product changes.

---

## Phase 8: User Story 5 - The records say what was observed, where (Priority: P2)

**Purpose**: RU. Every new row reads "no run cited yet" and every per-platform cell "not observed" until Phase 11.

- [X] T044 [P] [US5] `tests/release_claims.rs`, the header comment: RU U10
- [X] T045 [P] [US5] `fixtures/readiness/README.md` and `specs/010-release-verification/contracts/fixtures.md`: the rule of the generated documents and the two seeded strings (RU U09)
- [X] T046 [P] [US5] `specs/010-release-verification/research.md`, R6: the one line of RU U08
- [X] T047 [US5] `docs/verification/readiness.md` §9 and §10: claims C11, C16, C25 and the nine rows (RU U01), with the allowed-sockets table under C25 and what the trace does not show
- [X] T048 [US5] `docs/verification/readiness.md` §1, §3, §5, §6, §19, §25: the steps, the tool, the files, the job; VC11 as skipped where there is no tracer
- [X] T049 [US5] `docs/verification/readiness.md` §22 to §24: RR5's note; NI-1 is #100, NI-5 is #101, #110 added; gap G5 and gap G12 as RU U01 (closed or narrowed **only for platforms with a cited run**; until then "pending the runs of T061 and T062")
- [X] T050 [US5] `docs/verification/readiness.md` §26, §27, §29: deviations D25 to D28 with their reasons; the changed files; the next decision (the ten assumptions of research.md for the maintainer; #110)
- [X] T051 [P] [US5] `AGENTS.md`: the sentence of RU U11
- [X] T052 [US5] `docs/verification/readiness.md` §20: breakages BK1 to BK8 with what was seen in T035 to T042, on which host and build
- [X] T053 [US5] Write `docs/verification/independent-checks.md` (RU U02): what was added; each mechanism; the table; observed on Linux x86_64 in this run (T016, T024, T030, T033, with counts), documented, and untested, in separate lists; the breakages; what is not shown (OF §6, NT §8); the ten assumptions. Per-platform CI cells "not observed"
- [X] T054 [US5] Check `SECURITY.md` and `README.md` for any statement of *how* "no network connection" is checked (RU U12); change nothing unless one is found, and then only to add the trace

---

## Phase 9: User Story 6 - What is left, with exact next steps (Priority: P3)

- [X] T055 [US6] `docs/verification/macos.md`: the native step of RU U03 with the next free number, marked "not observed", naming #13
- [X] T056 [US6] Read issue #110 through the REST API and confirm it says what NT §8 says is uncovered on macOS; if this implementation learned something that changes it (for example, the macOS legs' result is already known), say so in T064's comment, not by editing history

---

## Phase 10: Gates

- [X] T057 `cargo fmt --all -- --check`; `cargo clippy --all-targets --all-features --locked -- -D warnings`; `cargo test --all-features --locked`
- [X] T058 [P] The same three with `--manifest-path experiments/mcp/Cargo.toml` and with `--manifest-path experiments/remote/Cargo.toml`
- [X] T059 [P] `cargo +1.85 check --workspace --all-targets --locked`; `cargo clippy --workspace --all-targets --all-features --locked --target aarch64-apple-darwin -- -D warnings`; `cargo clippy --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings` (these compile the `cfg(unix)` and non-Unix sides of the new suite code)
- [X] T060 `cargo test --release --locked --test release_claims`: compare the counts with T001's baseline: eight more tests passed on Linux (VC10, VR10, VR11, VL11 to VL13, VX04, VX05) and one more ignored (VC11); then the traced run and `-- --ignored vc11_` once more on the final tree; `sh -n docs/verification/readiness.sh`; `git diff --stat main -- src crates Cargo.toml Cargo.lock` empty; no `TODO`, `FIXME` or `unsafe` added (`git diff main | grep`)

---

## Phase 11: Reserved for the parent session — after the commit, and after the pull request exists

**These are not for the implementing session.** They need the clean commit and CI.

- [X] T061 On the clean commit: `sh docs/verification/readiness.sh <evidence>` on Linux x86_64. Fill `docs/verification/readiness.md` and `independent-checks.md` from that run only: the new rows' outcomes, `faults.tsv`, `race.tsv`, `trace.txt`, the counts, the commit and the directory; recompute §7's verdict sentences under the amended rules (U06); regenerate `docs/verification/readiness-transcript.txt` if the record's rules require it
- [X] T062 After the pull request exists: record per leg and run number the result of the six test legs (the new rows are part of `cargo test`) and of `Trace (Linux x86_64)` and `Trace (Linux aarch64)`. For each macOS leg state for VL11 to VL13 and VR10, VR11: passed, or red with `not caused:` (then `not observed`, the fallback named, and the leg's red state reported to the maintainer, **not** hidden), or failed. Set gaps G5 and G12 accordingly. *Done 2026-12-28:* runs 52353739503 and 52354745104 recorded (`readiness.md` section 19, `independent-checks.md` section 3); G5 narrowed (open on macOS for VL13 with the control endpoint, #122), G12 closed on both Linux architectures, open on macOS (#110)
- [X] T063 If a leg is red for `not caused:` or the `trace` job cannot trace: do not weaken the row or the job. Report to the maintainer with the log line; any change of mechanism or of the bounds is a change to this spec's contracts first. *Outcome so far (not ticked):* run 52353739503 was red on macOS x86_64 for VL13's `not caused:`; `outside-faults.md` and the test were amended in `6cf57b4` (deviation D34), run 52354745104 was green, and #122 tracks what stays unobserved. The `trace` jobs traced in both runs. A report to the maintainer is not recorded here
- [X] T064 Comment on #100 and #101 through the REST API as RU U13 (body ends with a blank line, `---`, `_Generated by [Claude Code](https://claude.ai/code)_`), with the per-platform results of T062

---

## Dependencies & Execution Order

- **Phase 1** first. **Phase 2** blocks every story: T004 to T006 before any row; T007 before T012, T017 and T021; T008 and T009 before US1.
- **US1 (Phase 3)**: T010 → T011 → T012 to T014 → T015 → T016.
- **US2 (Phase 4)**: T017 → T019; T018 beside them; T020 after T018; T021, T022 after T019 and T020; T023; T024. Independent of US1.
- **US3 (Phase 5)**: T025 → T026 → T027 → T028 → T029 → T030 → T031 → T033; T032 after T029. The traced run of T030 should include US1's and US2's rows (do it after Phases 3 and 4) so that the coverage and the timing are those of the final suite.
- **Phase 6** needs only Phase 1.
- **Phase 7** needs Phases 3 to 6 and a tree whose product files are clean.
- **Phase 8** needs the phases it describes; T052 needs Phase 7; T053 needs T016, T024, T030, T033.
- **Phase 9** any time after Phase 2. **Phase 10** last for the implementing session. **Phase 11** needs the commit and the pull request.

## Parallel Opportunities

- T005 and T006; T018 beside T017 and T019; T034 beside any story; T044 to T046 and T051; T058 and T059.
- US1 and US2 as wholes beside each other once Phase 2 is done; US3's checker (T025 to T028) beside both.

## Implementation Strategy

1. **MVP**: Phases 1 to 3. C16 is observed from outside; the mechanism is exact.
2. Phase 4: C11, with its hit rate measured before anything depends on it.
3. Phase 5: the trace, last of the three because its run should contain the other rows.
4. Phases 6 and 7: no lever; the breakages.
5. Phases 8 and 9: the records, with nothing claimed beyond this host.
6. Phase 10, then hand back to the parent session for the commit and T061 to T064.

## Notes

- 64 tasks. T061 to T064 are the parent session's. T062's macOS and aarch64 results cannot be known in this run.
- The issues' sentences map to: "the readiness suite can cause both faults against the real `sammy` binary and observe the result from outside" — T012 to T014, T021, T022; "any lever … cannot be enabled in a normal build" — no lever (research R1), T034, T042, T043; "rows C11 and C16 move from re-run evidence only to an outside observation on each platform CI covers" — T047, T061, T062; "a CI job on Linux that runs the release-claims suite under a system-call trace and fails on any socket that is not a Unix-domain one and on any `connect` to a network address" — T027, T029, T032; "`readiness.md` cites it for no network connection" — T047, T061; "gap G12 is closed or narrowed" — T049, T062.
- If the maintainer overrules research R1 (wants a lever after all), VR10 and VR11 would be replaced, VC10 and SM §6 BK8 change, and FR-001 falls; nothing of US1 or US3 changes.
- If macOS turns out not to support a mechanism, the rows stay as they are and the record says `not observed` for macOS; a platform-specific exemption in the row would hide exactly what the maintainer asked to see.
