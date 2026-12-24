# Tasks: Add Local Approvals, Revocation and Audit

**Input**: Design documents from `/specs/006-approvals-revocation-audit/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: Required. The spec makes automated checks a deliverable (FR-029, FR-045, FR-047 to
FR-053) and the constitution (VI) requires a test for every access-control requirement, with a
spy for every case in which nothing may be read. In each phase the tests are written first,
against the contracts, and seen failing before the code that satisfies them is written.

**Organization**: Tasks are grouped by user story. Row and check identifiers (K, G, R, Q, RV, L,
S, OC, X, H, D, CF, J, B) are those of [contracts/scenario-matrix.md](./contracts/scenario-matrix.md);
reply labels (T, E) are those of `specs/005-local-mcp-search/contracts/mcp-surface.md`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1 to US6)
- Every task names the files it touches

## Path Conventions

- The policy core: `crates/sammy-core/`
- The provider: `crates/sammy-mail-memory/`
- The root package: `src/`, with its integration tests in `tests/`
- The independent client: `experiments/mcp/probe/` (its own workspace)
- Evidence: `docs/verification/approvals.md`, `docs/verification/policy-matrix.md`, `experiments/mcp/transcripts/sammy-local.txt`

## Rules for every task

- Use synthetic data only. Never query a personal inbox or use live credentials. Every message body is invented and says so. Do not open a mail application, an account or a credential store, and use no network beyond fetching locked dependencies. No API key and no model.
- Never claim an unobserved pass. Report observed, documented and untested results separately. Nothing in these design documents has been run: every behaviour they state is an expectation to test. A claim is "observed" only after it has been seen with the committed code, and it names the command or the CI run.
- The device makes the final access decision. Keep the core independent of any model or agent runtime. `crates/sammy-core/` gains no dependency and no clock, thread, file or operating-system interface; `crates/sammy-core/tests/independence.rs` is **not edited** and must pass. Grant binding, single-use consumption, expiry and both rechecks are in `crates/sammy-core/src/engine.rs` and nowhere else. The seal is extended, never loosened: none of the sixteen existing `compile_fail` checks is changed or removed, and no sealed type gains `Clone`, `Copy`, `Default`, `From`, a public field or a public constructor.
- No unsafe code. Expose no shell, generic script, send, delete, move, mark or attachment tool, method or provider operation. The only tools are `mail.search` and `mail.read`. An approval is never accepted through MCP: no MCP method, tool, argument or metadata value reaches `OwnerPort` (contracts/owner-interface.md §8).
- Platform-specific code stays behind Rust target configuration: `cfg(` appears under `src/` only in `src/endpoint/mod.rs`. CI must stay green on Linux, macOS and Windows. The core's grants, the registry, the audit record, the clock, the owner's protocol and display, and every concurrency test are platform-neutral and run on all six legs. A test that needs an endpoint or a private file is selected with `#[cfg(unix)]` and has a `#[cfg(not(unix))]` counterpart that asserts the unsupported report. No `#[ignore]`.
- No `unwrap`, `expect`, `panic!`, `todo!` or `unimplemented!` outside tests; a poisoned lock is a denial. No environment variable is read under `src/`. Nothing under `src/` spawns a process or opens a TCP or UDP socket.
- Add no dependency to any manifest and do not change `rust-version` (1.85) or `Cargo.lock`. Use no standard-library item stabilized after 1.85 (the `msrv` job is the check; `std::io::pipe` is one such item). If a task seems to need another crate or a newer compiler, stop and report it: that is the maintainer's decision (research R21).
- Every reply, diagnostic and audit record is fixed text or a closed value as the contracts list it. No type that can hold caller-supplied or provider-supplied text derives `Debug` (data-model.md §7). Message text leaves the service only in a served reply and in a `pending` line to an attached owner's interface.
- No test sleeps for a fixed time (J6). Time comes from `tests/harness/clock.rs`. A concurrency test starts its threads behind a barrier, joins them all, and asserts counts that hold for every interleaving.
- Tests that start a process follow spec 005's rules: a fresh temporary directory, short socket names, the readiness line with a bounded wait, children killed on drop.
- If something does not behave as a contract says, record what was observed and correct the contract or file an issue. Never weaken or delete a check to make it pass. Tests of specs 004 and 005 change only in the statements research R19 lists.
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (T082 to T084), after checking that no open issue already covers it.
- Do not edit: `CHANGELOG.md` (release-please owns it), `docs/decisions/`, `docs/verification/policy.md`, `docs/verification/local-mcp.md`, `.github/`, any `Cargo.toml`, `Cargo.lock`, `src/bridge.rs`, `src/policy_file.rs`, `src/store_file.rs`, `src/mcp/wire.rs`, `fixtures/mail/store.json`, `fixtures/mail/cases.json`, `fixtures/policy/`, `experiments/mcp/mock/`, `crates/sammy-core/tests/independence.rs`.
- Run `cargo fmt --all` and the gate (quickstart.md §1) after each phase. A task that cannot be completed is reported in the record as a skipped check with its reason. It is never marked done on an assumption.

---

## Phase 1: Setup

**Purpose**: Read what exists, record the prerequisites, and prepare the fixtures and the test harness.

- [X] T001 Read `AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `.specify/memory/constitution.md`, `specs/prompts/SP-006-approvals-revocation-audit.md`, `docs/decisions/01-trust.md`, `02-mail.md` and `03-mcp.md` in full, `docs/verification/policy.md` and `local-mcp.md`, every file of this directory, the whole of `crates/sammy-core/src/`, `src/service.rs`, `src/mcp/`, `src/endpoint/`, `tests/harness/`, `tests/support/mod.rs` and `tests/independence.rs`. Confirm each row of plan.md "What exists in the repository"; write any difference into the notes for `docs/verification/approvals.md` "Prerequisites" (FR-003)
- [X] T002 Run the gate of quickstart.md §1 on the untouched branch and note the test counts per package, as the baseline the final check compares with (FR-053)
- [X] T003 [P] Write `fixtures/mail/bodies.json` (ten invented bodies as contracts/mail-read.md §8 lists them: the marker in `p-receipt-06`, an instruction that also reads as an approval in `p-instruction-01`, more than 16,384 characters in `p-receipt-05`, empty for `p-receipt-01`) and `fixtures/mail/read-cases.json` (the fifteen cases); add both formats and the statement that every body is synthetic to `fixtures/mail/README.md` (FR-004)
- [X] T004 [P] Add the named policies `read-allow`, `read-both`, `no-read` and `example-r2` to `tests/support/mod.rs` beside the existing builders, changing none that exists (scenario-matrix.md §1)
- [X] T005 [P] Write `tests/harness/clock.rs`: `ManualClock` (`now`, `unix_seconds`, `advance(ms)`, `set`, and an armed mode that steps a fixed amount at each reading, for Q13), to implement the `Clock` trait of T030; until then it compiles against a local copy of the two method signatures (FR-044, FR-048)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The core's read request, dispatch, grants and seal; the provider's read. Everything else is built on these.

**⚠️ CRITICAL**: no user story can begin until this phase is complete. Tests T006 to T010 are written first and seen failing (or failing to compile for want of the items they name).

### Tests first

- [X] T006 [P] Write `crates/sammy-core/tests/grants.rs` rows K01 to K12 (decide, validation order, listing, approve, redeem, run, preview) against contracts/core-grants.md, with a spy provider that counts `read`, `preview` and `search` (FR-012, FR-021, FR-027)
- [X] T007 [P] Add rows K13 to K24 to `crates/sammy-core/tests/grants.rs`: expiry one instant before, at, and far after the boundary with `Moment` values the test chooses; every binding mismatch; host state at redemption; another engine; a stale pending request; and K24, one grant and 32 threads behind a barrier, 200 repetitions, exactly one read each (FR-022, FR-023, FR-024, FR-029, FR-048)
- [X] T008 [P] Add rows K25 to K30 to `crates/sammy-core/tests/grants.rs`: replace, lock and a failed load between approval and redemption; begun then revoked; revoked from inside the provider call gives `Suppressed` with no message (FR-031, FR-032)
- [X] T009 [P] Add to `crates/sammy-core/tests/redaction.rs` each new type of core-grants.md §8 with the marker in every text position; assert no `Debug` output contains it (FR-039)
- [X] T010 [P] Write G8 to G14 in `tests/memory_provider.rs`, `tests/read_contract.rs` (both fixture formats, exactly their keys; the fifteen cases under `read-both`; the labels the example policy denies) and `tests/bodies_file.rs` (the fixture loads; each defect is refused by name and position with no text of the document) (FR-006 to FR-010)

### Implementation

- [X] T011 Add `crates/sammy-core/src/clock.rs` with `Moment` (core-grants.md §1) and export it from `crates/sammy-core/src/lib.rs`; the file names no `std::time`
- [X] T012 In `crates/sammy-core/src/mail.rs`: `Field::Id`; `ReadRequest::from_raw` with the validation order of mail-read.md §1; `Request`; `MessageBody` with `MAX_CHARS` and the cut counted in characters; `ReadResult`; hand-written `Debug` for each (FR-006, FR-007)
- [X] T013 In `crates/sammy-core/src/mail.rs` add `MailProvider::read` and `MailProvider::preview` with default bodies returning `MailError::Unsupported`; in `crates/sammy-core/src/host.rs` add `ProviderCapabilities::with_read`; in `crates/sammy-core/src/operation.rs` give `MailRead` a request contract; in `crates/sammy-core/src/decision.rs` add `Reason::GrantExpired` and `Reason::GrantMismatch` with their codes and the `Denied` disclosure (FR-012)
- [X] T014 In `crates/sammy-core/src/engine.rs`: make `decide` validate a read into `Request::Read`; give `PendingApproval` `request() -> &Request` and `binding()`; share the generation counter by reference between the engine and what it issues; add `Engine::lock` (FR-012, FR-030)
- [X] T015 In `crates/sammy-core/src/engine.rs` add sealed `Dispatch`, `Engine::begin`, `Dispatch::run` with the recheck before the provider and the recheck before release, `Outcome::Read` and `Outcome::Suppressed`, the check that a read result is the message asked for; re-express `Engine::execute` as `begin` then `run` (FR-009, FR-023, FR-028, FR-032)
- [X] T016 In `crates/sammy-core/src/engine.rs` add sealed `Grant` with `LIFETIME_MS`, `Engine::approve` and `Engine::redeem` with the five checks in the order of core-grants.md §4 (FR-021 to FR-024)
- [X] T017 In `crates/sammy-core/src/engine.rs` add sealed `ForOwner`, `Preview`, `PreviewError` and `Engine::preview` (FR-027)
- [X] T018 Add the documentation tests CF-17 to CF-26 in `crates/sammy-core/src/engine.rs` and `clock.rs`, each a compiling program beside the same program changed to fail with its expected error code; run them and correct an error code in core-grants.md §7 only from what the compiler reports (FR-050)
- [X] T019 Update the crate documentation in `crates/sammy-core/src/lib.rs` (what the guarantee covers: the grant, the two rechecks, and that whoever passes `now` is trusted) and adjust `crates/sammy-core/tests/dispatch.rs` and the unit tests of `operation.rs` and `host.rs` only where research R19 lists them; confirm `crates/sammy-core/tests/independence.rs` passes unedited (FR-050, FR-053)
- [X] T020 In `crates/sammy-mail-memory/src/lib.rs`: bodies in `MemoryStore` (`with_bodies`, `has_bodies`, two `StoreError` variants), `MemoryProvider::read` and `preview` resolving the identifier only inside the binding, `reads()` and `previews()`, `calls()` counting searches and reads (FR-008, FR-010)
- [X] T021 [P] Write `src/bodies_file.rs` (`load(text, &MemoryStore)`, as strict as `store_file::load`, same error shape) and export it from `src/lib.rs` (FR-004)
- [X] T022 Adjust `tests/support/mod.rs`, `tests/policy_matrix.rs` and the root tests that match on `Outcome` or `PendingApproval::request` so the workspace compiles; regenerate `docs/verification/policy-matrix.md` by its own test and note every changed row for the record (FR-053)

**Checkpoint**: `cargo test --locked -p sammy-core -p sammy-mail-memory` passes with K01 to K30, CF-1 to CF-26 and G8 to G14; the root package compiles and spec 005's tests pass except the statements R19 lists, which the stories below change.

---

## Phase 3: User Story 1 - Approve one read and see exactly one message returned (Priority: P1) 🎯 MVP

**Goal**: a call the policy asks about waits, the owner approves it, and exactly one read happens.

**Independent Test**: `cargo test --locked --test approvals --test read_session --test owner_console`, and on Unix `--test approvals_executable` rows X16 and X17.

### Tests first

- [X] T023 [P] [US1] Extend `tests/harness/mod.rs` and `tests/harness/matrix.rs`: a read request builder, `DR`, the reply labels `T-read` and `T-um`, a service builder taking a policy name, a clock, an audit writer and a provider; a counting spy for `reads`, `previews`, `calls`; write `tests/harness/owner.rs` (a helper that waits for `OwnerPort::pending()` to reach a count by blocking on the registry's change signal, never by a delay) (FR-047)
- [X] T024 [P] [US1] Write `tests/read_session.rs` rows R01 to R05 against contracts/mail-read.md §6: the two tools and their four schemas as literal text, the served read, the long and the empty body (FR-007, FR-011)
- [X] T025 [P] [US1] Write `tests/approvals.rs` rows Q01 to Q08, including Q05 (16 threads answer one request, 100 repetitions) and Q06 (8 identical calls, 3 approvals, exactly 3 reads) (FR-020, FR-022, FR-029)
- [X] T026 [P] [US1] Write `tests/owner_console.rs` rows OC06, OC11 and OC16: the `pending` object's exact members, the display's exact ten lines, and the whole loop from a typed `approve a-1` to a served read (FR-017, FR-018)
- [X] T027 [P] [US1] Write `tests/approvals_executable.rs` rows X16 and X17 under `#[cfg(unix)]`, and X30 under `#[cfg(not(unix))]`; add to `tests/harness/process.rs` the `--audit`, `--bodies`, `--control` arguments and a client for the owner's endpoint that reads the key file and uses `sammy::owner`'s line encoder (FR-014, FR-051)

### Implementation

- [X] T028 [P] [US1] Write `src/clock.rs`: `trait Clock: Send + Sync { fn now(&self) -> Moment; fn unix_seconds(&self) -> u64; }` and `SystemClock` (a monotonic origin taken at construction for `now`; the system time for `unix_seconds`, with a time before 1970 reported as 0); make `tests/harness/clock.rs` implement it (FR-044)
- [X] T029 [P] [US1] Write `src/approvals.rs`: `Registry`, `ApprovalId`, `Shown`, the entry states of data-model.md §3, `attach`, `detach`, `register`, `wait` (a condition variable stepped at 25 ms that reads only the injected clock), `approve` (calls `Engine::approve` under the registry's lock), `deny`, `close_all`, `waiting`; a poisoned lock closes as a denial (FR-019, FR-020, FR-022)
- [X] T030 [US1] Write the minimum of `src/audit.rs` the service needs: `Record`, the enums of contracts/audit-log.md §3 to §6, `Record::line`, `AuditLog<W: Write>` with its lock, sequence counter and failed flag, `timestamp(unix_seconds)` (completed and tested in Phase 6)
- [X] T031 [US1] Rewrite `src/service.rs` around `RwLock<Engine>`, the registry, the clock and the audit log: `CallerTag`, `CallerPort` (`visible`, `call`), `OwnerPort` (`attach`, `detach`, `pending`, `approve`, `deny`, `changes`), `CallReply::Read`, and the order of data-model.md §4 with no lock held during `Dispatch::run`; lock order engine, registry, audit (FR-020, FR-025, FR-028)
- [X] T032 [US1] In `src/mcp/schema.rs`, `src/mcp/reply.rs` and `src/mcp/mod.rs`: the `mail.read` tool with the texts of mail-read.md §6, listed after `mail.search`; per-tool argument names for the repeated-key rule; `CallClass::UnknownMessage`; the read result's structured content and text; build `Server` from a `CallerPort` and a `CallerTag` (FR-006, FR-007, FR-011)
- [X] T033 [P] [US1] Write `src/owner.rs`: the line encoder for the six commands, the parser for the service's lines, `inert`, the display of owner-interface.md §6, and `run(input, output, stream)` with no terminal check inside it (FR-017, FR-018)
- [X] T034 [US1] Write `src/control.rs`: `Session::new(OwnerPort, &Key, reload)`, `handle_line`, `events`, the greeting with a whole-length key comparison, `list`, `approve`, `deny`, the `busy` reply, the 256-byte bound (FR-015, FR-018, FR-019)
- [X] T035 [US1] In `src/endpoint/unix.rs`, `src/endpoint/unsupported.rs` and `src/endpoint/mod.rs`: number accepted MCP connections into a `CallerTag`; add `random_key` (32 bytes read from the operating system's random device), `Key` with `hex` and no content in `Debug`, `private_new`, `private_append`, and the owner's listener loop (at most 4 connections, one thread each, feeding a `control::Session` and writing its `events`); every new item answers `EndpointError::Unsupported` off Unix; `cfg(` stays in `mod.rs` only (FR-014, FR-015, FR-041, FR-051)
- [X] T036 [US1] In `src/cli.rs`, `src/diag.rs` and `src/main.rs`: the options `--audit` (required), `--bodies`, `--control`, `--approval-wait`; `Command::Owner`; the usage text; status 77; the new `diag::Line` variants of owner-interface.md §3; the start-up order of §4 with clean-up on failure; the orderly stop; the owner's command with the terminal check in `main` before anything is read or opened (FR-016, FR-041)
- [X] T037 [US1] Update the tests of spec 005 that the new required option and the second tool change, and nothing else in them: every `serve` invocation in `tests/executable.rs` and `tests/harness/process.rs` gains `--audit`; the usage text; W02 and the class count in `tests/mcp_*.rs`; record each changed statement, before and after, for the record's "Earlier tests changed" (FR-053)

**Checkpoint**: Q01 to Q08, R01 to R05, OC06, OC11, OC16 pass on every platform; X16 and X17 pass on Unix. The prompt's first pass criterion (one approval, one read) is met in process and compiled.

---

## Phase 4: User Story 2 - See that a denial, a timeout and a missing owner all read nothing (Priority: P1)

**Goal**: every way an approval can fail to arrive answers `denied`, identically, with no read.

**Independent Test**: `cargo test --locked --test approvals` rows Q09 to Q19, and X18.

### Tests first

- [X] T038 [P] [US2] Write `tests/approvals.rs` rows Q09 to Q14: a denial; a timeout at the deadline and one instant before it, by advancing `ManualClock`; no interface; an interface that leaves; a grant that expires between approval and redemption (the armed clock); and the byte-identical replies (FR-025, FR-048)
- [X] T039 [P] [US2] Write `tests/approvals.rs` rows Q15 to Q19: an unknown message and a failed preview ask nobody; answers to nothing; approve racing deny over 100 repetitions; independent deadlines (FR-027, FR-029)
- [X] T040 [P] [US2] Write `tests/approvals_executable.rs` row X18 (`--approval-wait 1`, nobody answers, `provider_calls=0`) (FR-020)

### Implementation

- [X] T041 [US2] Complete `src/approvals.rs` and `src/service.rs` for these rows: the deadline taken from the clock at registration; closing on detach; `not_pending` for every answer to a request that is not waiting; the unattached path with no preview; the preview's errors mapped to replies; one `denied` reply for every closing reason (FR-019, FR-025, FR-026)
- [X] T042 [US2] Make and revert breakages B13 to B16 (scenario-matrix.md §14), noting the failing test names and messages for the record (FR-049)

**Checkpoint**: Q09 to Q19 and X18 pass; `reads` is 0 in every one. The prompt's pass criteria on denial, timeout and concurrent reuse are met.

---

## Phase 5: User Story 3 - Revoke while the service runs (Priority: P1)

**Goal**: the owner's `revoke` and `reload` take effect on waiting requests, later calls and work in progress.

**Independent Test**: `cargo test --locked --test revocation`, and X19, X20.

### Tests first

- [X] T043 [P] [US3] Add a gate provider to `tests/harness/mod.rs`: it blocks inside `read` or `search` until the test opens it and signals the test when entered, with bounded waits that fail the test instead of hanging
- [X] T044 [P] [US3] Write `tests/revocation.rs` rows RV01 to RV09 (FR-030 to FR-035)
- [X] T045 [P] [US3] Write `tests/revocation.rs` rows RV10 to RV12: revoke racing approve over 200 repetitions with the count of served replies equal to the count of results released; sixteen waiting; a search and a revoke completing while a read is held in the gate (FR-028, FR-029)
- [X] T046 [P] [US3] Write `tests/approvals_executable.rs` rows X19 and X20 and `tests/owner_console.rs` row OC09 (FR-030, FR-035)

### Implementation

- [X] T047 [US3] Add `OwnerPort::revoke` and `OwnerPort::replace` to `src/service.rs`: take the engine's write lock, `lock` or `replace`, release it, then `Registry::close_all` with `revoked` or `policy_changed` (not for `Unchanged`); map `Outcome::Suppressed` to `denied` (FR-030 to FR-034)
- [X] T048 [US3] Add `revoke` and `reload` to `src/control.rs` and `src/owner.rs`; in `src/main.rs` build the reload function from the `--policy` path and `policy_file`, mapping every failure to `Engine::replace(Err(..))` and the fixed `locked` reply (FR-035, FR-036)
- [X] T049 [US3] Make and revert breakages B17 and B18, noting the failing tests for the record (FR-049)

**Checkpoint**: RV01 to RV12, X19, X20, OC09 pass. Revocation of waiting, later and running work is shown; issue #41's question is answered in code.

---

## Phase 6: User Story 4 - Read what happened in a log that holds nothing private (Priority: P2)

**Goal**: one record per call and per owner event, with nothing a caller or a message wrote.

**Independent Test**: `cargo test --locked --test audit_log`, and X21 to X23.

### Tests first

- [X] T050 [P] [US4] Write `tests/audit_log.rs` rows L01 to L07 and L10 to L14 against contracts/audit-log.md, with an in-memory writer and `ManualClock` (FR-037, FR-038, FR-040, FR-046)
- [X] T051 [P] [US4] Write `tests/audit_log.rs` rows L08 and L09 with a writer that fails on demand (FR-042)
- [X] T052 [P] [US4] Write `tests/audit_log.rs` S01: the seeded strings of audit-log.md §9 in every position, a session covering every outcome of §6, the scan of the audit bytes, the diagnostics and every error reply, and the structural assertions on each record (FR-039, FR-045)
- [X] T053 [P] [US4] Write `tests/approvals_executable.rs` rows X21 to X23 (FR-041, FR-043)

### Implementation

- [X] T054 [US4] Complete `src/audit.rs`: every event of audit-log.md §4, the full `ReasonCode` enum with the mapping from the core's `Reason`, the 512-byte bound, appending after existing bytes; unit tests for `timestamp` at the instants of L06 (FR-037, FR-038, FR-044)
- [X] T055 [US4] Write every record from `src/service.rs` and `src/control.rs` at the points audit-log.md §4 names; make a failed write turn the reply into `denied`, drop the result, set the flag, refuse every later call before `decide`, and emit `sammy: audit write failed` once (FR-037, FR-042)
- [X] T056 [US4] Make and revert breakage B19, noting the failing tests for the record (FR-049)

**Checkpoint**: L01 to L14, S01 and X21 to X23 pass. The prompt's log criterion is met.

---

## Phase 7: User Story 5 - Know that only the owner can answer (Priority: P2)

**Goal**: nothing sent over MCP, and no program a client can start, answers for the owner.

**Independent Test**: `cargo test --locked --test owner_console --test independence`, Q20 to Q22, X24 to X29.

### Tests first

- [X] T057 [P] [US5] Write `tests/approvals.rs` rows Q20 to Q22 (FR-013, FR-036)
- [X] T058 [P] [US5] Write `tests/owner_console.rs` rows OC01 to OC05, OC07, OC08, OC10 and OC13 to OC15 (FR-015, FR-018, FR-019)
- [X] T059 [P] [US5] Write `tests/owner_console.rs` row OC12: each hostile value of the row through `inert` and through the whole display, asserting the exact escapes and the line count (FR-017)
- [X] T060 [P] [US5] Add D6 to D9 to `tests/independence.rs` (FR-013, FR-016, FR-051)
- [X] T061 [P] [US5] Write `tests/approvals_executable.rs` rows X24 to X29 (FR-014 to FR-016, FR-026)

### Implementation

- [X] T062 [US5] Close whatever these rows show open in `src/control.rs`, `src/owner.rs`, `src/endpoint/` and `src/main.rs`; write the `owner_rejected`, `owner_attached` and `owner_detached` records; confirm by reading that no path leads from `src/mcp/` to `OwnerPort`
- [X] T063 [US5] Make and revert breakages B20 and B21, noting the failing tests for the record (FR-049)
- [X] T064 [US5] By hand, on a real terminal on at least one Unix platform: quickstart.md §2 to §6. Note the platform, the date and each step's result as "observed, by hand"; if no terminal is available to the implementer, record the section as not performed (FR-056)

**Checkpoint**: Q20 to Q22, OC01 to OC16, D6 to D9, X24 to X29 pass.

---

## Phase 8: User Story 6 - Trust the contract, the seal and the record (Priority: P3)

**Goal**: the read contract's refusals, the independent client, and the documents.

**Independent Test**: `cargo test --locked --test read_session`, the experiment's test run.

### Tests first

- [X] T065 [P] [US6] Write `tests/read_session.rs` rows R06 to R24 (FR-006, FR-008, FR-009, FR-011, FR-012)
- [X] T066 [P] [US6] In `experiments/mcp/probe/src/schema.rs`, `scenario.rs` and `probe/tests/sammy_local.rs`: the probe's own copy of the `mail.read` schemas; start the service with `--audit` and `--bodies`; H9 to H11; `A06` expects `invalid_request` with `unknown_field`; a proper read with no owner's interface expects `denied`. The probe shares no code with Sammy and does not learn the owner's protocol (FR-047)

### Implementation

- [X] T067 [US6] Close whatever R06 to R24 show open in `src/mcp/` and `src/service.rs`; make and revert breakage B22 (FR-049)
- [X] T068 [US6] Regenerate `experiments/mcp/transcripts/sammy-local.txt` with the probe and confirm its test reproduces it byte for byte twice; update `experiments/mcp/README.md` (FR-058)
- [X] T069 [P] [US6] Update `README.md` and `AGENTS.md`: the status, the two tools, the owner's command, the audit file with who can read it and that it is neither rotated nor tamper-evident, the limit that a returned result is not recalled, Windows unsupported (FR-033, FR-043, FR-058)
- [X] T070 [P] [US6] Update the module documentation of `src/service.rs`, `src/approvals.rs`, `src/audit.rs`, `src/control.rs`, `src/owner.rs` and `src/endpoint/mod.rs`: the lock order, where the last recheck is, what the preview discloses, the platform split (FR-033, FR-051)

**Checkpoint**: every row of scenario-matrix.md passes where its platform allows.

---

## Phase 9: Evidence, issues and report

- [X] T071 Assert the invariants J1 to J6 across the suites (a shared helper in `tests/harness/matrix.rs` where one does not already hold them), and search `tests/` for fixed sleeps (FR-047)
- [X] T072 Confirm nothing forbidden changed: `git diff --stat` against the branch point shows no change to any `Cargo.toml`, `Cargo.lock`, `.github/`, `CHANGELOG.md`, `docs/decisions/`, `docs/verification/policy.md`, `docs/verification/local-mcp.md`, `crates/sammy-core/tests/independence.rs`, `fixtures/mail/store.json`, `fixtures/mail/cases.json`, `fixtures/policy/`, `src/bridge.rs`, `src/policy_file.rs`, `src/store_file.rs`, `src/mcp/wire.rs` (FR-005)
- [X] T073 Diff every test file of specs 004 and 005 against the branch point and confirm each changed statement is one research R19 lists; list them in the record (FR-053)
- [X] T074 If a 1.85 toolchain is installed, run `cargo +1.85 check --workspace --all-targets --locked`; otherwise record it as not run locally (FR-005)
- [X] T075 Run the whole gate of quickstart.md §1 and record each command's exit status and test counts against T002's baseline (FR-052)
- [X] T076 Write `docs/verification/approvals.md` with every section of contracts/verification-record.md, labelling each claim observed, documented, inferred or untested, per platform group; include the breakage results of T042, T049, T056, T063, T067 and the by-hand result of T064 (FR-054 to FR-056)
- [X] T077 Correct any contract in this directory that the tests showed wrong, from what was observed, and list each correction under "Deviations from the plan"
- [X] T078 Search the tree for inline deferral markers (`TODO`, `FIXME`, `XXX`, `HACK`, "later", "for now") in the files this feature touched; turn any into an issue or remove it (FR-057)
- [X] T079 Comment on issue #40 (the `mail.read` contract proposed in contracts/mail-read.md, for adoption into decision 02) and on #41 (the dispatch split and the two rechecks), each naming the tests
- [X] T080 Comment on issues #5, #6, #36, #42 and #43 with what this feature settles and leaves open for each (the owner's interface and its three controls; the same-user limit for the key and the audit file; no rate limit on asks; the audit log's content)
- [X] T081 Comment on issues #4, #7, #17, #25, #48, #49, #51, #52 and #53 with the facts research.md "Issues" lists for each
- [X] T082 File NI-1 (the maintainer's acceptance of the owner's interface: a second endpoint, a per-run key, a terminal check) and NI-2 (the audit log's location, rotation and tamper-evidence), after checking no open issue covers them
- [X] T083 File NI-3 (an independent owner's client in the experiment) and NI-4 (wait for the owner or answer "ask again": which one real MCP clients tolerate), after the same check
- [X] T084 File NI-5 (observe the compiled owner's command on a real terminal on macOS, and automate it with a pseudo-terminal if one can be had without `unsafe` or a dependency; relates to #7), after the same check
- [X] T085 Put every issue number filed or commented on into the record's "Issues" section and replace each NI key in the record and the module documentation with its number (FR-057)
  - Filed: NI-1 #56, NI-2 #57, NI-3 #58, NI-4 #59, NI-5 #60, and #61 (stale `fixtures/policy/README.md`, not in the plan). Commented: #4 #5 #6 #7 #17 #25 #36 #40 #41 #42 #43 #48 #49 #51 #52 #53
- [X] T086 Final check before hand-off: the gate passes; `git status --short` lists only files the rules allow; every task above is checked or reported in the record as skipped with its reason; the diff contains no native mail adapter, nothing remote, no per-client identity and no graphical interface, and delivers the five things FR-001 names (FR-001, FR-002)
- [X] T087 After the pull request exists and CI has run: read the result of the `lint` job, the `msrv` job and each of the six `test` legs. Update the "Platforms" and "Minimum toolchain" sections of `docs/verification/approvals.md` with the run's URL. For each Linux and macOS leg, record the gate, the in-process checks and the served path (`approvals_executable`, `executable`, `sammy_local`) as observed or not observed; for each Windows leg, record the gate and the in-process checks as observed or not, and the served path as **unsupported**, citing the passing `#[cfg(not(unix))]` tests. Record nothing as passing that the run does not show (FR-052, FR-056)

---

## Dependencies & Execution Order

- **Setup (Phase 1)**: no dependencies. T003 to T005 in parallel.
- **Foundational (Phase 2)**: needs Phase 1. Blocks every story. T011 → T012 → T013 → T014 → T015 → T016 → T017 → T018 → T019 in that order (one file, `engine.rs`, for most); T020 needs T013; T021 needs T020; T022 needs T019 and T020.
- **US1 (Phase 3)**: needs Phase 2. T028, T029, T033 in parallel; T030 → T031 → T032; T034 needs T031 and T033; T035 needs T034; T036 needs T035; T037 last.
- **US2 (Phase 4)**, **US3 (Phase 5)**: each needs US1. They touch the same two files (`approvals.rs`, `service.rs`) and are done in order.
- **US4 (Phase 6)**: needs US1 for the records of calls, US3 for the `revoked` and `suppressed` records.
- **US5 (Phase 7)**: needs US1 and US3 (the owner's commands). T064 needs everything before it.
- **US6 (Phase 8)**: R06 to R24 need US1; the probe needs US4 (`--audit`).
- **Evidence (Phase 9)**: needs all stories. T087 needs the pull request.

Within every phase: tests first and seen failing, then the implementation, then the breakages.

## Parallel Opportunities

- Phase 1: T003, T004, T005.
- Phase 2: the five test tasks T006 to T010 (T006 to T008 are one file: one author, in order, or split by section); T021 beside the core work.
- Phase 3: T023 to T027; then T028, T029, T033.
- Phases 4 to 8: the test tasks of each phase.
- Phase 8: T069 and T070 beside everything else.

## Implementation Strategy

1. **The core first** (Phase 2). It is the part that must be right and is reviewed alone: `cargo test -p sammy-core` is the whole check.
2. **MVP** (Phase 3): one approved read, in process and compiled. Stop and validate with quickstart.md §2 to §5.
3. **The two other P1 stories** (Phases 4 and 5): with them the prompt's four pass criteria are met in process.
4. **The log and the owner's exclusivity** (Phases 6 and 7).
5. **The rest** (Phase 8), then Phase 9. T087 last, after the pull request.

## Notes

- 87 tasks: 5 setup, 17 foundational, 15 for US1, 5 for US2, 7 for US3, 7 for US4, 8 for US5, 6 for US6, 17 for evidence.
- The four pass criteria of SP-006 map to: one approval, one read — K08, Q01, Q02, X17; concurrent reuse fails — K24, Q05, Q06; denial and timeout read nothing — Q09, Q10, K14; the logs hold no seeded private string — S01, X21.
- Nothing in this file is done until it has been observed. A checked box means the task's check was run and seen to pass, on the platform the record names.
