# Tasks: Deliver the First Local MCP Search

**Input**: Design documents from `/specs/005-local-mcp-search/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: Required. The spec makes automated checks a deliverable (FR-034 to FR-039) and the
constitution (VI) requires a test for every access-control requirement, with a spy for every
denial. In each story the tests are written first, against the contracts, and seen failing
before the code that satisfies them is written.

**Organization**: Tasks are grouped by user story. Row and check identifiers (W, P, G, X, H, D,
I, `A`, `C`, B) are those of [contracts/scenario-matrix.md](./contracts/scenario-matrix.md) and
[quickstart.md](./quickstart.md) §6; reply labels (T, E, N) are those of
[contracts/mcp-surface.md](./contracts/mcp-surface.md).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1 to US5)
- Every task names the files it touches

## Path Conventions

- The provider: `crates/sammy-mail-memory/`
- The root package: `src/`, with its integration tests in `tests/`
- The independent client: `experiments/mcp/probe/` (its own workspace)
- Evidence: `docs/verification/local-mcp.md`, `experiments/mcp/transcripts/sammy-local.txt`

## Rules for every task

- Synthetic data only, from `fixtures/` or invented for the test. Never query a personal inbox or use live credentials. Do not open a mail application, an account or a credential store, and use no network beyond fetching locked dependencies. No API key and no model.
- Never claim an unobserved pass. Report observed, documented and untested results separately. The observations O1 to O8 in research.md were made in planning with throwaway code; they are expectations to test, not results. A claim is "observed" only after it has been seen with the committed code, and it names the command or the CI run.
- The device makes the final access decision. Every call is decided by `Engine::decide` inside `sammy serve`. `crates/sammy-core/` is **not changed**, gains no dependency, and no MCP, JSON or operating-system code goes into it.
- No `unsafe`. No shell, generic script, send, delete, move, mark or attachment tool, method or provider operation. The only tool is `mail.search`.
- Platform-specific code stays behind Rust target configuration: `cfg(` appears under `src/` only in `src/endpoint/mod.rs`. CI must stay green on Linux, macOS and Windows; a test that needs the served path is selected with `#[cfg(unix)]` and has a `#[cfg(not(unix))]` counterpart that asserts the unsupported report. No `#[ignore]`.
- No `unwrap`, `expect`, `panic!`, `todo!` or `unimplemented!` outside tests. No environment variable is read under `src/`. Nothing under `src/` spawns a process or opens a TCP or UDP socket.
- Add no dependency from a registry to any manifest, and do not change `rust-version`. The root package's dependencies end as exactly `sammy-core`, `sammy-mail-memory`, `serde`, `serde_json`; the provider crate's as exactly `sammy-core`; the probe's as exactly `serde_json`. If a task seems to need another crate or a newer compiler, stop and report it: that is the maintainer's decision (research R4, R5).
- Every reply and every diagnostic is fixed text as the contracts list it. No type that can hold caller-supplied or provider-supplied text derives `Debug` (data-model.md §7).
- Tests that start a process use a fresh temporary directory, a short socket name, the readiness line `sammy: serving` with a bounded wait, and no fixed delay, path or port; children are killed on drop (FR-039).
- If something does not behave as a contract says, record what was observed and correct the contract or file an issue. Never weaken or delete a check to make it pass.
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (T076 to T079), after checking that no open issue already covers it.
- Change no file other than: root `Cargo.toml`, `Cargo.lock`, files under `src/` except `src/policy_file.rs`, files under `crates/sammy-mail-memory/`, `tests/workspace_layout.rs`, new files under `tests/` (including a new `tests/harness/`), `experiments/mcp/README.md`, `experiments/mcp/probe/src/`, `experiments/mcp/probe/tests/sammy_local.rs`, `experiments/mcp/transcripts/sammy-local.txt`, `docs/verification/local-mcp.md`, `README.md`, `AGENTS.md`, and the checkboxes in this file. In particular not `crates/sammy-core/`, `src/policy_file.rs`, `tests/support/`, the existing tests, `fixtures/`, `experiments/mcp/mock/`, the two existing transcripts, `.github/`, `docs/decisions/`, `docs/verification/policy*.md` or `CHANGELOG.md` (release-please writes it). If one of those seems to need a change, stop and report it.
- Run `cargo fmt --all` and the gate (quickstart.md §1) after each phase. A task that cannot be completed is reported in the record as a skipped check with its reason. It is never marked done on an assumption.

---

## Phase 1: Setup

**Purpose**: Read what exists, record the prerequisites, and add the third workspace member without changing what CI runs.

- [X] T001 Read `AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `.specify/memory/constitution.md`, `specs/prompts/SP-005-local-mcp-search.md`, `docs/decisions/01-trust.md`, `02-mail.md` and `03-mcp.md` in full, `docs/verification/policy.md`, `fixtures/mail/README.md`, `store.json` and `cases.json`, `fixtures/policy/example-owner-policy.json`, the public items of `crates/sammy-core/src/`, `src/policy_file.rs`, `tests/support/mod.rs`, `experiments/mcp/README.md`, `experiments/mcp/probe/src/` and `experiments/mcp/transcripts/local-stdio.txt`, `Cargo.toml`, `.github/workflows/ci.yml`, and every file in `specs/005-local-mcp-search/`. Run the gate once on the untouched branch and keep the result. Note the status of each prerequisite in research.md's table; if one is missing or contradicts what research.md took from it, record the gap for the record's "Prerequisites" section and continue only the tasks that do not depend on it (FR-003)
- [X] T002 Create `crates/sammy-mail-memory/Cargo.toml` (name `sammy-mail-memory`, package fields and lints inherited from the workspace as `crates/sammy-core/Cargo.toml` does, a description, `[dependencies]` with exactly `sammy-core = { path = "../sammy-core" }`) and `crates/sammy-mail-memory/src/lib.rs` with crate documentation only. In the root `Cargo.toml` add `"crates/sammy-mail-memory"` to `members` and to `default-members` and `sammy-mail-memory = { path = "crates/sammy-mail-memory" }` to `[dependencies]`. Refresh `Cargo.lock` and confirm with `git diff Cargo.lock` that the only new package is `sammy-mail-memory` and no existing package changed version (FR-005, FR-032, research R6, R21)
- [X] T003 [P] Extend `tests/workspace_layout.rs`: `members` and `default-members` also contain `"crates/sammy-mail-memory"`; the existing assertions (equal lists, `exclude`, the `msrv` command naming the declared version) stay (D4, FR-005)
- [X] T004 [P] Write `crates/sammy-mail-memory/tests/independence.rs` with the standard library only (D2, contracts/memory-provider.md §1): the manifest's `[dependencies]` is exactly `sammy-core`; there is no `[dev-dependencies]`, `[build-dependencies]` or `[target` table; no file under the crate's `src/` contains `serde`, `rmcp`, `tokio`, `mcp`, `std::fs`, `std::net`, `std::process`, `std::env`, `unsafe`, `cfg(target_os`, `cfg(unix` or `cfg(windows` (FR-032, SC-010)
- [X] T005 Run the gate, `cargo +1.85 check --workspace --all-targets --locked` if that toolchain is installed, and `cargo metadata --no-deps --format-version 1`; confirm the test run lists three packages and `workspace_default_members` names all three. Keep the commands and results. If `.github/workflows/ci.yml` would need a change for the new crate to be covered, stop and report it (FR-005, FR-038, research R21)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The values every story uses, the store loader, the JSON reader, and skeletons that compile and answer nothing, so that each story's tests can be written first and seen failing.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T006 Write the types of contracts/memory-provider.md §2 in `crates/sammy-mail-memory/src/lib.rs`: `StoredMessage`, `MemoryStore` with `new` enforcing its three rules, `StoreError`, and `MemoryProvider` with `new`, `calls`, `store` and an atomic counter. `MailProvider::search` counts the call and returns `Err(MailError::Unavailable)` for now. Hand-written `Debug` printing counts only; a documentation test asserting `MemoryProvider: Send + Sync`; unit tests for each `StoreError` (FR-027, FR-030, data-model.md §7)
- [X] T007 [P] Write `tests/store_file.rs` first (scenario-matrix.md §3, last paragraph): the fixture store loads to 3 mailbox pairs and 10 messages; one case per defect of contracts/memory-provider.md §4, each built by editing the fixture text, asserting the defect and its position; the marker `synthetic-marker-7f3a` placed in the offending text is absent from the error's `Display` and `Debug`; `aliases`, `unread`, `role` and `address` are checked for shape (a wrong type is refused) (FR-030, FR-024)
- [X] T008 Write `src/store_file.rs` and declare it in `src/lib.rs`: `MAX_BYTES`, `load`, `StoreFileError`, `StoreDefect`, `Position`, with its own private duplicate-keeping reader, checks in the contract's order, and `Display`/`Debug` that print the defect name and position only. Make T007 pass. Do not change `src/policy_file.rs` (FR-030, research R7)
- [X] T009 [P] Write `src/diag.rs`: `Line`, one variant per line of contracts/cli-and-endpoint.md §3, none holding a `String`, `&str` or path; `Display` producing the exact text; `emit(line)` writing to standard error and dropping a failed write. Unit tests compare every variant with the contract's text (FR-025, data-model.md §7)
- [X] T010 [P] Write `src/cli.rs`: `Command::{Serve, Bridge}`, `parse` over `OsString` arguments implementing contracts/cli-and-endpoint.md §1 (each option at most once, required options, `--device` through `DeviceId::parse`), and the exit status constants of §2. Unit tests cover every usage error of X01 and both valid forms (FR-008, FR-010, research R15)
- [X] T011 [P] Write `src/mcp/wire.rs` and `src/mcp/mod.rs` (constants `PROTOCOL_VERSION`, `MAX_LINE_BYTES` only): a private JSON tree that keeps every member of every object in order and numbers as `f64`, read with a hand-written `serde` visitor through `serde_json`; a function reporting whether any object in a tree repeats a key and where; and the classification of a line into request, notification, response or the shape errors of contracts/mcp-surface.md §6 (E4, E5, N1 to N4), with the `id` rule. No derived `Debug` on the tree. Unit tests for each shape, for nested repeated keys, and for `id` values 0, a string, 1.5, null and 18446744073709551615 (FR-015, FR-026, research R12, R13)
- [X] T012 Write `src/service.rs` and declare it: `Host`, `MemoryHost` (granted, supported), `Service<P, H>` with `new`, `visible`, `provider` and `call`, and `CallReply`. For now `visible` returns an empty list and `call` returns `CallReply::NoSuchOperation` without consulting the engine (data-model.md §2, research R8)
- [X] T013 Extend `src/mcp/mod.rs` with `Server`, `Reply` and `CallClass` as contracts/mcp-surface.md §2 gives them; `handle_line` returns `Reply { line: None, outcome: None }` for every input for now. Add empty `src/mcp/schema.rs` and `src/mcp/reply.rs` (FR-015)
- [X] T014 Write `tests/harness/mod.rs`, shared by the new integration tests: builders for request lines (`discover`, `list`, `call` taking the arguments as raw JSON text so that a repeated key can be written, with and without metadata and `clientInfo`); `Spy<P>`, a provider wrapper that counts calls independently of the product's counter; `Scripted`, a provider double that returns a fixed result or `MailError`; `HostWith`, a host with a chosen state; `server(policy_name)` building a `Service` over `support::named`, the fixture store and a `Spy`; readers for `structuredContent`, error code and message identifiers; the forbidden-text and marker sets of scenario-matrix.md §1 read from the store at run time; and for processes: a fresh temporary directory with a short socket path, `spawn_serve` that waits for `sammy: serving` with a bounded wait and a fixed failure message, a child guard that kills on drop, and a helper that sends lines through `sammy bridge` and returns the reply lines (FR-034, FR-039)
- [X] T015 [P] Write `tests/independence.rs` (D3): the root manifest's `[dependencies]` are exactly `sammy-core`, `sammy-mail-memory`, `serde`, `serde_json` and there is no `[dev-dependencies]` table; no file under `src/` contains `rmcp`, `tokio`, `std::env::var`, `env::vars`, `std::process::Command`, `std::net::Tcp`, `std::net::Udp` or `unsafe`; `cfg(` occurs under `src/` only in `src/endpoint/mod.rs`; `local_endpoint` occurs under `src/` only in `src/endpoint/`; `src/bridge.rs`, once it exists, contains none of `serde`, `sammy_core`, `sammy_mail_memory`, `crate::mcp`, `crate::service`, `crate::policy_file`, `crate::store_file`. Rows for files that do not exist yet assert nothing until they do (FR-007, FR-013, FR-032, SC-010)
- [X] T016 Run the gate. The skeleton compiles, every existing test still passes, and `cargo run --locked` still prints the placeholder (`src/main.rs` is not yet changed)

**Checkpoint**: three packages build; the store loads; nothing is served and no request is answered.

---

## Phase 3: User Story 1 - Reproduce the allowed search from a fresh checkout (Priority: P1) 🎯 MVP

**Goal**: A service the owner starts, a bridge a client launches, and the independent client receiving the five recorded messages in order.

**Independent Test**: quickstart.md §2 to §4: the probe exits 0 and its transcript's `A01` to `A03` and `C01` are as scenario-matrix.md §4 lists them; `tests/mcp_session.rs` rows W03 and W31 pass.

### Tests for User Story 1 (write first, see them fail)

- [X] T017 [P] [US1] Write `tests/mcp_schema.rs`: W01 (the discovery result, with `env!("CARGO_PKG_VERSION")` as the version) and W02 (under policy `example` exactly one tool, `mail.search`; its description, input schema and output schema equal the text of contracts/mcp-surface.md §4, written out in the test as JSON). See both fail against the skeleton (FR-016, FR-017, FR-018, FR-019, SC-001)
- [X] T018 [P] [US1] Write `tests/mcp_session.rs` with rows W03 and W31 and invariant I3 for them: the five identifiers read from `fixtures/mail/cases.json` (`five-personal-receipts`), in order; exactly four members per message; `content` is one text block that parses to `structuredContent`; the spy's count is 1; W31's reply is byte-identical to W03's. See them fail (FR-016, FR-020, FR-022, FR-036, SC-001)
- [X] T019 [P] [US1] Write `tests/executable.rs` with rows X04, X08 and X09 under `#[cfg(unix)]`, using `env!("CARGO_BIN_EXE_sammy")` and the process helpers of T014: the created parent has mode `0700` and the socket `0600`; standard output of the service is empty; the bridge's reply to `D` equals `handle_line`'s for the same bytes; a line that is not JSON gets no reply and the next request is served; closing the service's standard input gives `sammy: stopped provider_calls=1`, status 0 and no socket file. See them fail (FR-006, FR-007, FR-012, FR-025, FR-035)

### Implementation for User Story 1

- [X] T020 [US1] Implement `MemoryProvider::search` in `crates/sammy-mail-memory/src/lib.rs` exactly as contracts/memory-provider.md §3 orders it: count; resolve the binding's (account, mailbox) pair or `UnknownMailbox`; filter by pair and by the ASCII-case-insensitive literal substring; sort by `received_at` descending then `id` ascending by bytes; cut to the limit; return clones (FR-027, FR-028, FR-029, FR-031)
- [X] T021 [US1] Implement `Service::visible` (through `Engine::visible_operations`) and `Service::call` in `src/service.rs`: build the `Call` with the host's state, `Engine::decide`; map `Deny` through `Denial::disclosure`, `Ask` to `Denied` (dropping the pending value), `Allow` through `Engine::execute` to `Served`, a refused outcome's disclosure, or `Failed` (data-model.md §4, FR-006, FR-020, FR-021, research R10)
- [X] T022 [P] [US1] Write `src/mcp/schema.rs`: the tool name, the fixed description and both schemas of contracts/mcp-surface.md §4 as `serde_json::Value` built by hand, and the function that lists tools for a set of visible operations (FR-017, FR-018, FR-019, FR-023)
- [X] T023 [P] [US1] Write `src/mcp/reply.rs`: the result line for `server/discover` and `tools/list`, the tool result line for each `CallReply` (T1 to T8) with the four-member message object, the protocol error lines E1 to E6, and `CallClass` with its `name()`. Every message text is a constant; the only values taken from a request are the `id` and, for E6, the requested revision (FR-021, FR-022, FR-024)
- [X] T024 [US1] Implement `Server::handle_line` in `src/mcp/mod.rs` in the order of contracts/mcp-surface.md §6: line bound, shape, `initialize`, method, metadata, revision, then the three methods; `clientInfo` name and version into `ClaimedMetadata`; arguments into `RawArguments` by JSON type; the repeated-key rule of §5 before the core is asked. Make T017 and T018 pass (FR-015 to FR-020, FR-026)
- [X] T025 [US1] Write `src/endpoint/mod.rs`, `src/endpoint/unix.rs` and `src/endpoint/unsupported.rs`: one interface (`open(path) -> Result<Listener, EndpointError>`, `Listener::accept`, `Listener::close` removing the socket, `connect(path)`), selected with `#[cfg(unix)]` / `#[cfg(not(unix))]` in `mod.rs` only. `unix.rs` implements the six steps of contracts/cli-and-endpoint.md §5 with `symlink_metadata`, in order, removing the socket on a failed check; `unsupported.rs` returns `Unsupported` from every operation. The accepted connection yields `Caller::Verified(VerifiedCaller::local_endpoint())` (FR-012, FR-013, FR-014, research R2, R3, R9)
- [X] T026 [US1] Write the serving loop (in `src/endpoint/mod.rs` or a `serve` function beside it, platform-neutral over the interface): an `Arc<Service>`, one thread per connection, lines read with the bound and answered in order through `Server::handle_line`, the `call outcome` diagnostic after each call's reply, a failed write ending that connection only, at most 16 connections at once (contracts/cli-and-endpoint.md §6, FR-015, FR-025, research R8, R14)
- [X] T027 [P] [US1] Write `src/bridge.rs`: `copy(reader, writer)` flushing after each read, and `run(endpoint)` that connects, copies both ways on two threads, half-closes the socket when standard input ends, drains replies and returns the status of contracts/cli-and-endpoint.md §7. It names no JSON, policy, store or core item. Unit test X15 over in-memory streams (FR-007, FR-008, FR-009)
- [X] T028 [US1] Replace `src/main.rs`: parse with `cli::parse`; `serve` follows the start-up order of contracts/cli-and-endpoint.md §4 (documents accepted before anything is opened; `sammy: serving` only after the endpoint check; with `--exit-when-stdin-closes`, on end of input remove the socket, print `sammy: stopped provider_calls=<n>`, exit 0); `bridge` calls `bridge::run`; every failure maps to its diagnostic and status. No `unwrap`; a `main` returning `ExitCode`. Make T019 pass (FR-001, FR-010, FR-011, FR-035, research R15)
- [X] T029 [US1] In `experiments/mcp/probe/src/`: add the scenario `sammy-local` (`scenario.rs`, `lib.rs`) with launch A exchanges `A01` to `A03` and launch C `C01` for now, launching `<server> bridge --endpoint <path>`; add the probe's **own** copy of the two schemas of contracts/mcp-surface.md §4 (`schema.rs`), written from the contract and not imported; add the flags `--endpoint` and `--server-version` and the scenario name to `main.rs`; check the discovered version against the flag and write `<version>` in its place; extend the header as contracts/verification-record.md §1 says. The probe still depends on `serde_json` alone and `probe/tests/independence.rs` still passes (FR-035, research R16)
- [X] T030 [US1] Write `experiments/mcp/probe/tests/sammy_local.rs`: build the root executable with `env!("CARGO")`, `build --locked --bin sammy --manifest-path <root>/Cargo.toml --target-dir <CARGO_TARGET_TMPDIR>/sammy-root`; under `#[cfg(unix)]` start `sammy serve` with the example policy, the fixture store, `--device demo-device` and `--exit-when-stdin-closes` on a fresh short endpoint path, wait for `sammy: serving`, capture the scenario twice and assert both captures are identical (H1's first half), then stop the service and assert H2 and H7. Under `#[cfg(not(unix))]` assert H8. No fixed delay (FR-035, FR-038, FR-039)
- [X] T031 [US1] Follow quickstart.md §2 to §4 by hand on the local platform, once, exactly as written; correct the quickstart where a command or an expected output differs from what is observed; keep the commands and outputs for the record (FR-001, FR-004, SC-001)

**Checkpoint**: the allowed search works in process and through the compiled executable.

---

## Phase 4: User Story 2 - See every disallowed call refused before it reaches the provider (Priority: P1)

**Goal**: Every refusal of the matrix gives its listed reply with a provider count of zero, in process and through the executable, and nothing sent comes back.

**Independent Test**: `cargo test --test mcp_session --test mcp_privacy`; the committed transcript is reproduced and the service's `provider_calls` equals its served calls.

### Tests for User Story 2 (write first, see which fail)

- [X] T032 [P] [US2] Add rows W04 to W18 to `tests/mcp_session.rs`, each asserting its reply and the spy's count: the five cases the prompt names (W04 limit six, W05 out-of-scope mailbox, W07 unknown tool, W08 direct `mail.send`, W11 injected subject with the count staying 1) and the hidden-tool rows W12 to W15, plus W06, W09, W10, W16, W17 and W18. Byte-identity where the row says so (FR-020, FR-021, FR-023, FR-034, SC-003)
- [X] T033 [P] [US2] Add rows W19 to W33 to `tests/mcp_session.rs`, using `HostWith` and `Scripted` where the row names a host state or a provider answer: W19, W20, W21 to W26, W27, W28, W29, W30, W32 (claims select nothing), W33 (order of errors) (FR-014, FR-018, FR-021, FR-034)
- [X] T034 [US2] Add invariants I1, I3 and I6 to `tests/mcp_session.rs`: the spy's count is 0 on every row whose reply is not T1 and that names no provider answer, with the number of such rows asserted; every reply is one line and one JSON object, and every tool result has exactly the four members and fits the output schema; each provider's store equals the clone taken before the first row (FR-031, FR-034, SC-002, SC-006)
- [X] T035 [P] [US2] Write `tests/mcp_privacy.rs`: I2 (the marker placed in turn in the mailbox, the substring, an unknown key, an unknown value, the tool name, the method, the client name and the client version appears in no reply; as the `id` it appears only as the `id`) and I5 (no reply to any row of the matrix but W16 contains forbidden text, read from the store at run time) (FR-024, FR-036, SC-005)
- [X] T036 [US2] Run the four test files. Most rows should pass already, because the refusals are the core's. For each row that fails, decide from the contract whether the code or the row is wrong; fix the code in `src/service.rs` or `src/mcp/`, or correct the contract from what was observed and note it for the record. Never loosen an assertion to pass (FR-034)

### Implementation for User Story 2

- [X] T037 [US2] Extend the probe's `sammy-local` scenario in `experiments/mcp/probe/src/scenario.rs` with `A04` to `A20` exactly as scenario-matrix.md §4 lists them (same-`id` pairs compared byte for byte; `A17` established by order; Marker absent from `A15` and `A16`; launch A ending with an empty standard error and exit 0 from the bridge) (FR-034, FR-035)
- [X] T038 [US2] Extend `experiments/mcp/probe/tests/sammy_local.rs` with H3 to H6: the service's standard error is exactly the expected sequence of lines; `provider_calls` equals the number of `served` lines (6 for two captures); no reply line, bridge diagnostic or service diagnostic contains forbidden text or the marker; the three fixture files' bytes are equal before and after (FR-035, FR-036, SC-002, SC-005, SC-006)
- [X] T039 [US2] Capture `experiments/mcp/transcripts/sammy-local.txt` with the probe (the command of quickstart.md §3), read it through once against scenario-matrix.md §4, commit it, and complete H1 in `sammy_local.rs`: both fresh captures equal the committed file byte for byte (FR-035, SC-004)
- [X] T040 [US2] Re-run quickstart.md §3 and §4 by hand: `diff` prints nothing, the by-hand denied call gives `denied`, and the stop line reads `provider_calls=3`. Keep the outputs for the record (FR-001, SC-001, SC-002)

**Checkpoint**: the allowed and the denied calls are reproducible with the documented commands on the local platform. Both P1 stories are done.

---

## Phase 5: User Story 3 - The owner's process decides and the client's process only carries (Priority: P2)

**Goal**: The boundary of decision 01 is tested: what each command takes, what the endpoint check refuses, what happens without a service, and the unsupported report.

**Independent Test**: `cargo test --test executable --test independence`.

### Tests for User Story 3 (write first, see which fail)

- [X] T041 [P] [US3] Add to `tests/executable.rs`: for all targets X01 (every usage error: the usage line, status 64, empty standard output); under `#[cfg(unix)]` X02 (unreadable policy or store: 66) and X03 (a policy and a store each holding an unknown key named with the marker: `refused`, 65, marker absent) (FR-008, FR-010, FR-011, FR-024)
- [X] T042 [P] [US3] Add to `tests/executable.rs` under `#[cfg(unix)]`: X05 (parent with mode `0755`: `endpoint not restricted`, 73, no socket left, the parent's mode unchanged), X06 (an existing file, and a second service on a running one's endpoint: `endpoint path exists`, 73; the file untouched; the first service still answers), X07 (bridge without a service: `service not reachable`, 74, empty standard output, no directory created), X10 (service stopped under an open bridge: `service connection closed`, 74) (FR-009, FR-012, SC-007)
- [X] T043 [P] [US3] Add to `tests/executable.rs` under `#[cfg(unix)]`: X11 (two bridges, interleaved calls, every reply correct, `provider_calls` 10), X12 (seventeen connections: sixteen answer, the seventeenth is closed without a reply) and X13 (four `SAMMY_*` environment variables set to the marker change no reply). Under `#[cfg(not(unix))]`: X14 (both commands, and `serve` with a policy path that does not exist: `sammy: unsupported on this platform`, 69, empty standard output) (FR-010, FR-013, FR-014, FR-039)

### Implementation for User Story 3

- [X] T044 [US3] Make T041 to T043 pass by completing the failure paths in `src/main.rs`, `src/endpoint/unix.rs`, `src/bridge.rs` and the serving loop. On a target without `cfg(unix)`, `serve` reports unsupported after parsing its arguments and before reading any file (contracts/cli-and-endpoint.md §4 step 2) (FR-009, FR-011, FR-012, FR-013)
- [X] T045 [US3] Confirm `tests/independence.rs` (T015) now asserts its rows for `src/bridge.rs` and `src/endpoint/`, and passes: the bridge names nothing that could decide; `local_endpoint` is constructed only under `src/endpoint/`; `cfg(` only in `src/endpoint/mod.rs` (FR-007, FR-013, FR-014)
- [X] T046 [US3] Add a test to `tests/mcp_protocol.rs` (created here if T057 has not run) that every method name other than the three, including `policy/set`, `approvals/approve`, `grants/add`, `shutdown` and `resources/list`, is answered E3 with a provider count of zero: the endpoint offers no policy, approval or stop method (FR-014, SC-007)
- [X] T047 [US3] If the local host is Linux or macOS and has a second account the implementer may use without credentials (for example by running one command as another user from a root shell), try once by hand to connect to a running service's endpoint as that account and record what was observed, with the command. If not, record it as a skipped check with the reason. Either way it is **not** an automated check and the record says so (FR-012, FR-042, research R2, O7)
- [X] T048 [US3] Write module documentation in `src/endpoint/mod.rs`, `src/bridge.rs` and `src/main.rs` stating the boundary in plain terms: what the service takes and from whom, what the bridge is and is not, what the endpoint check verifies and what it does not, and that Windows is unsupported with the issue to be filed in T076 referenced by its number once filed (FR-041, FR-043)
- [X] T049 [US3] Run the gate; on the local platform run `tests/executable.rs` ten times in a row (`for i in $(seq 10)`) and confirm no run fails or leaves a process or a socket behind; keep the result (FR-039)

**Checkpoint**: the two processes behave as decision 01's L2 requires, as far as an automated check can show.

---

## Phase 6: User Story 4 - A fake provider that is deterministic, scoped and knows nothing of MCP (Priority: P2)

**Goal**: The provider is held to decision 02 through the engine, and to its independence by the build.

**Independent Test**: `cargo test --test memory_provider --test store_file -p sammy -p sammy-mail-memory`.

### Tests for User Story 4 (write first, see which fail)

- [X] T050 [P] [US4] Write `tests/memory_provider.rs` row G0: every one of the 23 requests of `fixtures/mail/cases.json` under policy `all-bound`, through `Engine::decide` and `Engine::execute` with a `MemoryProvider` over the loaded fixture store; assert 12 served with the recorded identifiers in order, 9 `invalid_request` on the recorded field, and 2 (`alias-not-bound`, `alias-for-unbound-mailbox`) denied with no provider call; assert the three counts and the two labels (FR-033, SC-008)
- [X] T051 [P] [US4] Add rows G1, G2 and G3 to `tests/memory_provider.rs` with stores built in the test from typed values (all text invented, `.example` addresses): filter before limit, scope before limit, and the tie order at the cut (FR-028, FR-037)
- [X] T052 [P] [US4] Add rows G4 to G7 to `tests/memory_provider.rs`: `ghost` gives `Outcome::Failed(MailError::UnknownMailbox)` with one call counted; three repetitions give equal results, an unchanged store and `calls() == 3`; the ASCII case rule on non-ASCII letters; each returned summary equals the store document's four values for that message (FR-022, FR-029, FR-031, SC-006)

### Implementation for User Story 4

- [X] T053 [US4] Make T050 to T052 pass; fix `MemoryProvider::search` or `MemoryStore::new` where a row shows a defect. `tests/policy_fixture_conformance.rs` (spec 004's fixture provider) must still give the same three counts: two implementations, one cases file (FR-033)
- [X] T054 [P] [US4] Write crate and item documentation in `crates/sammy-mail-memory/src/lib.rs`: what the provider is for, that it decides nothing and can be reached only through `Engine::execute`, the order of the four steps and why filtering comes first, that identifiers are the fixture labels (issue #17), and a documentation example that builds a store, an engine and runs one search (FR-027, FR-041)
- [X] T055 [US4] Confirm `crates/sammy-mail-memory/tests/independence.rs` (T004) and `crates/sammy-core/tests/independence.rs` pass unchanged, and that `git diff --stat` against the branch point shows no file under `crates/sammy-core/` (FR-032, SC-010)
- [X] T056 [US4] Run the gate

**Checkpoint**: the provider gives decision 02's recorded outcome for every recorded case.

---

## Phase 7: User Story 5 - Trust the published schema, the quiet outputs and the record (Priority: P3)

**Goal**: The protocol edge cases, the schema's completeness, the absence of any other tool, and the repository's description of itself.

**Independent Test**: `cargo test --test mcp_protocol --test mcp_schema`; the documentation names what is served and what is not.

### Tests for User Story 5 (write first, see which fail)

- [X] T057 [P] [US5] Write `tests/mcp_protocol.rs` rows P01 to P20, each followed by the default request on the same `Server`, which must be answered as W03: metadata errors, `arguments` that is not an object, an unknown method, `ping`, another revision, `initialize`, a line that is not JSON, bytes that are not UTF-8, an empty line, a notification, a response, a batch, bad `id` values, a missing or wrong `jsonrpc`, a missing `method`, repeated keys at each level, a line one byte over the bound, and the three valid `id` forms. Assert the provider count stays 0 until the default request (FR-016, FR-026, SC-005)
- [X] T058 [P] [US5] Add to `tests/mcp_schema.rs`: I4 (run the rows that produce each of the seven codes and assert the set of codes seen equals the set in the published output schema) and D5 (for every policy of scenario-matrix.md §1, the tool list is empty or exactly `mail.search`; no listed name contains `shell`, `exec`, `script`, `run`, `send`, `delete`, `move`, `mark` or `attachment`) (FR-002, FR-019, SC-009)

### Implementation for User Story 5

- [X] T059 [US5] Make T057 and T058 pass; fix `src/mcp/wire.rs`, `src/mcp/mod.rs` or `src/mcp/reply.rs` where a row shows a defect, or correct the contract from what was observed and note it for the record (FR-016, FR-026)
- [X] T060 [P] [US5] Update `README.md`: the status line, a short "Try it" section pointing at `specs/005-local-mcp-search/quickstart.md` with the two commands, what is served (one tool, synthetic mail, Linux and macOS), and what is not yet (approvals, audit, native mail, Windows for the served path, any real client). Do not edit `CHANGELOG.md` (FR-044)
- [X] T061 [P] [US5] Update `AGENTS.md`: the layout (the new crate, `src/mcp/`, `src/endpoint/`, the transcript, the record), the commands if any changed, and the sentence on how much is built (FR-044)
- [X] T062 [P] [US5] Update `experiments/mcp/README.md`: the `sammy-local` scenario, its flags, that the probe never starts the service, how to capture the transcript, and that the mock and its transcript are unchanged and remain the record of the SDK's behaviour (FR-044)
- [X] T063 [US5] Run the gate including the experiment's commands, and `cargo +1.85 check --workspace --all-targets --locked` if the toolchain is installed; record the result as observed once locally (FR-005, FR-038, SC-010)
- [X] T064 [US5] Read `git diff Cargo.lock experiments/mcp/Cargo.lock` against the branch point: the root lock gained exactly one path package; the experiment's lock is unchanged. Record both (FR-005, SC-010)
- [X] T065 [US5] Search the changed and added files for inline deferral markers (`TODO`, `FIXME`, `XXX`, `HACK`, "for now", "later") and for anything that is not synthetic (an address outside the fixtures' `.example` domains, a real account name, a credential, a path of this machine in a committed file). Remove or replace each; record the search commands and their results. The skeleton comments of Phase 2 must be gone (FR-004, FR-043, SC-011)

**Checkpoint**: all five stories are done and the repository describes itself correctly.

---

## Phase 8: Evidence, issues and report

**Purpose**: Show the checks can fail, write the record, and put every open question where it is tracked.

- [X] T066 Carry out breakages B1 to B16 of quickstart.md §6 one at a time: make the change in the working tree, run the named tests, record the failing test names and the first line of each failure, and revert. After the last one confirm `git diff --exit-code -- crates src tests experiments` is clean and the gate passes. A breakage that does not make its test fail is a defect in the test: fix the test and repeat (FR-037, SC-003)
- [X] T067 Run every command of quickstart.md §1 to §5 on the local platform from a clean clone of the branch in a temporary directory (`git clone` of the working repository, then the commands), and keep each command with its actual result. This is the "fresh checkout" observation for the local platform only (FR-001, FR-042, SC-001)
- [X] T068 Write `docs/verification/local-mcp.md` with the sections of contracts/verification-record.md §2 from "Outcome" to "Unchanged state", from the kept outputs of T005, T031, T040, T049, T063, T064 and T067. State the outcome per platform group; at this point only the local platform is observed and every other row says "not observed" (FR-042, SC-011)
- [X] T069 Add to the record the sections "The identity boundary", "Checks shown able to fail" (from T066), "Dependencies" (from T064), "Skipped checks" (including T047 if skipped) and "Limits", each as contracts/verification-record.md §2 describes (FR-041, FR-042)
- [X] T070 Add to the record the section "Decision 03": its local recommendation and CR-1 to CR-6, each as confirmed, extended or differs with the reason (research.md, "How this relates to decision 03"), and findings F1 to F6. Do not edit `docs/decisions/` (FR-040)
- [X] T071 Add to the record the section "Open questions touched": one row for each of issues #4, #26, #27, #28, #30, #32, #33, #34, #36, #41, #42, #43 and #44, saying settled here, settled differently or left open, with the reason and the research decision (FR-040)
- [X] T072 Add to the record the prompt checklist (one row per requirement and pass criterion of `specs/prompts/SP-005-local-mcp-search.md`, with the file or test that meets it and its label) and the "Next decision" section listing the twelve items of research.md, "Assumptions the maintainer should review", with Windows being unsupported and the departure from decision 03's SDK recommendation first (FR-041, FR-042)
- [X] T073 [P] List the open issues (`gh api 'repos/get2knowio/sammy/issues?state=open&per_page=100'`; the REST API only) and, for each of NI-1 to NI-5 of research.md, decide whether an open issue already covers it. Record the mapping. File nothing in this task (FR-043)
- [X] T074 [P] Comment on issues #4, #26, #27, #28 and #30 with the text research.md's "To comment on" table gives for each, a link to the record and the research decision. Do not close any (FR-040, FR-043)
- [X] T075 [P] Comment on issues #32, #33, #34, #36, #41, #42, #43 and #44 in the same way; for #44 say that the seven codes are listed and each is produced by `tests/mcp_schema.rs`, and that closing is the maintainer's decision (FR-040, FR-043)
- [X] T076 [P] File NI-1 unless T073 found it covered: a local endpoint on Windows that can be restricted to the owner and checked under the workspace's `unsafe` rule; the three candidates of research R3; that the served path is unsupported there until it is settled; reference #4 and SP-008 (FR-013, FR-043)
- [X] T077 [P] File NI-2 unless covered: how the service is run (default endpoint location per platform, start at login, orderly stop, a socket left by a killed service); reference research R2, R14, R15 and SP-006 (FR-043)
- [X] T078 [P] File NI-3 unless covered by #30: accept the hand-written protocol layer or direct a move to the SDK with the minimum Rust that goes with it, and how conformance is rechecked when the revision changes; reference research R4, R5 (FR-041, FR-043)
- [X] T079 [P] File NI-4 and NI-5 unless covered: run a real MCP client through `sammy bridge` and record what its configuration needs (relates to #34, #7); and observe on Linux and macOS, in a form CI can run, that a second account is refused at the endpoint (relates to #4) (FR-043)
- [X] T080 Put every issue number filed or commented on into the record's "Issues" section, replace each NI key in the record and in the module documentation of T048 with its number, and re-run T065's search (FR-043, SC-011)
- [X] T081 Final check before hand-off: the gate passes, including the experiment's commands; `git status --short` lists only files the rules allow; `git diff --stat` against the branch point shows no change under `crates/sammy-core/`, `src/policy_file.rs`, `tests/support/`, `fixtures/`, `experiments/mcp/mock/`, `.github/`, `docs/decisions/` or to `CHANGELOG.md`; every task above is checked or reported as skipped in the record with its reason (FR-002, FR-042)
- [ ] T082 After the pull request exists and CI has run: read the result of the `lint` job, the `msrv` job and each of the six `test` legs. Update the "Platforms" and "Minimum toolchain" sections of `docs/verification/local-mcp.md` with the run's URL. For each Linux and macOS leg, record the gate and the served path (`sammy_local`, `executable`) as observed or not observed; for each Windows leg, record the gate as observed or not and the served path as **unsupported**, citing the passing `#[cfg(not(unix))]` tests (X14, H8) in that run; see #38 for `macos-aarch64`. Correct the outcome paragraph if any leg failed. Do not mark a leg observed from a local run (FR-038, FR-042, SC-011)

**Issues** (T073 to T080): filed #48 (NI-1), #49 (NI-2), #50 (NI-3), #51 (NI-4); NI-5 is covered
by #4; commented on #4, #26, #27, #28, #30, #32, #33, #34, #36, #41, #42, #43 and #44; none closed.

**Open**: T082 needs the pull request's CI run. Until then every platform but the local one is
"not observed" in the record.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies.
- **Foundational (Phase 2)**: needs Setup. Blocks every story.
- **US1 (Phase 3)**: needs Foundational. Delivers the served path; US2 and US3 build on it.
- **US2 (Phase 4)**: needs US1 (the same `handle_line`, the probe scenario, the harness test).
- **US3 (Phase 5)**: needs US1 (the endpoint, the bridge and `main` exist). Independent of US2.
- **US4 (Phase 6)**: needs Foundational and T020. Independent of US2 and US3.
- **US5 (Phase 7)**: T057 to T059 need US1; T060 to T065 need US1 to US4.
- **Evidence (Phase 8)**: needs all stories. T082 needs the pull request.

### User Story Dependencies

- **US1 (P1)**: the MVP. Nothing can be demonstrated without it.
- **US2 (P1)**: adds rows and transcript exchanges to US1's files; little product code, because the refusals are the core's.
- **US3 (P2)**: tests and failure paths of what US1 built.
- **US4 (P2)**: the provider's conformance; its search is implemented in US1 (T020) because the allowed call needs it.
- **US5 (P3)**: protocol edges, schema completeness, documentation.

### Within a story

Tests before implementation; the provider before the service; the service before the MCP layer;
the MCP layer before the endpoint; the endpoint and the bridge before `main`; `main` before the
probe scenario; the probe scenario before the transcript.

### Parallel Opportunities

- Phase 1: T003 and T004.
- Phase 2: T007, T009, T010, T011 and T015 touch different files.
- US1: T017, T018 and T019; then T022, T023 and T027.
- US2: T032, T033 (the same file: one after the other if one person), T035.
- US3: T041 to T043 add to one file: sequential for one person; parallel with US4's T050 to T052.
- Phase 8: T073 to T079.

---

## Implementation Strategy

1. **MVP**: Phases 1 to 3. Stop and validate: quickstart.md §2 to §4 with the allowed exchanges.
2. **The claim**: Phase 4. The allowed and denied calls are reproducible; the transcript is committed.
3. **The boundary and the provider**: Phases 5 and 6, in either order.
4. **The rest**: Phase 7, then Phase 8. T082 last, after the pull request.

The pull request title follows Conventional Commits, for example
`feat(mcp): serve mail.search to a local MCP client (spec 005)`; release-please writes the
changelog from it.

---

## Notes

- 82 tasks: Setup 5, Foundational 11, US1 15, US2 9, US3 9, US4 7, US5 9, Evidence 17.
- The four choices the maintainer must review first are in research.md R1, R3, R4 and R12. If the maintainer has rejected one before implementation starts, stop before Phase 2 and report: the plan changes.
- Tasks T074 to T079 write to GitHub. They are the implementer's, at the end, after the record exists. Planning filed and commented on nothing.
