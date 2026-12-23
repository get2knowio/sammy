---

description: "Task list for the MCP interoperability prototype, transcript and decision"
---

# Tasks: Test MCP Interoperability Before Choosing the Transport

**Input**: Design documents from `/specs/003-mcp-interoperability/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/mcp-mapping.md, contracts/prototype.md, contracts/transcript.md, contracts/decision-document.md, quickstart.md

**Tests**: Requested by the spec (FR-014, FR-023, FR-025, FR-029, FR-030, FR-033) and required by the constitution (VI). Five integration test files in `experiments/mcp/mock/tests/`, one in `experiments/mcp/probe/tests/`, and unit tests in two source files. The transcript is reviewed by hand against the mapping before it is committed (T023); the test then holds every later capture to it.

**Organization**: Tasks are grouped by user story. US1 and US2 build and check the prototype; US3, US4 and US5 write sections of `docs/decisions/03-mcp.md`. Stories are independently reviewable but land together.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (no dependency on an incomplete task, and no edit to the same file as a concurrent task)
- **[Story]**: Which user story this task belongs to (US1 to US5)
- Each description names the file it changes

## Path Conventions

- The decision document: `docs/decisions/03-mcp.md` ("the document" below). Section numbers are those of `specs/003-mcp-interoperability/contracts/decision-document.md` ("the document contract").
- "mcp-mapping.md", "prototype.md" and "transcript.md" are the files of those names in `specs/003-mcp-interoperability/contracts/`.
- Entities and allowed values written as `Entity.field` are defined in `specs/003-mcp-interoperability/data-model.md` ("data-model.md").
- Source IDs (P1 to P13, K1 to K8, G1, G2, N1 to N6), finding IDs (PD, KD, O, I, GD), decision IDs (R1 to R16) and issue keys (NI-1 to NI-8) are those of `specs/003-mcp-interoperability/research.md`.
- Exchange labels (A01 to A14, B01, B02, C01, D01) and check IDs T1 to T6 are those of transcript.md. Revision IDs CR-1 to CR-6 are those of mcp-mapping.md §8.
- All prototype paths are under `experiments/mcp/`.

## Rules for every task

- Synthetic data only, from `fixtures/mail/`. Do not open a mail application, an account or a credential store. Nothing remote is built or run: no HTTP server, gateway, broker, pairing or token.
- The observations O1 to O22 in research.md were made in planning with throwaway code. They are expectations to test, not results. A claim is labelled `observed` (data-model.md `Claim.label`) only after it has been seen with the committed prototype, and it names the command or CI run.
- If something does not behave as the contracts expect, record what was observed, keep the smallest reproducing exchange, and change the contract or file the issue. Never weaken or delete a check to make it pass, and never report a pass that was not seen.
- A source that cannot be opened is recorded with `Source.status` `not-retrieved`. Do not write what it says from memory. A search-result summary is not a read.
- No `unsafe`, no `unwrap` or `expect` outside tests, no `#[ignore]`, no `#[cfg(target_os)]` or `#[cfg(unix)]`, no environment variable read, no dependency other than those in prototype.md §1.
- No tool other than `mail.search`. The mock stays a mock and the grant stays a stand-in; both say so in their module documentation.
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (T046 to T054).
- Change no file other than: files under `experiments/mcp/`, `docs/decisions/03-mcp.md`, `.github/workflows/ci.yml`, `.github/dependabot.yml`, `CHANGELOG.md`, and the checkboxes in this file. In particular not the root `Cargo.toml`, `Cargo.lock`, `src/`, `tests/`, `fixtures/` or decisions 01 and 02. If one of those seems to need a change, stop and report it.
- A task that cannot be completed is reported in section 17 as a skipped check with its reason. It is never marked done on an assumption.

---

## Phase 1: Setup

**Purpose**: Read what exists, create the workspace and the document skeleton, and get CI to run the prototype.

- [X] T001 Read `AGENTS.md`, `README.md`, `.specify/memory/constitution.md`, `specs/prompts/SP-003-mcp-interoperability.md`, `specs/prompts/README.md`, `docs/decisions/01-trust.md` and `docs/decisions/02-mail.md` in full, `fixtures/mail/README.md`, `store.json` and `cases.json`, `tests/mail_contract.rs`, `Cargo.toml`, `.github/workflows/ci.yml` and every file in `specs/003-mcp-interoperability/`. Note the status of both prerequisite decisions (merged or pending). If either is missing or contradicts what research.md took from it, record the gap for section 2 and continue only the tasks that do not depend on it (FR-003, FR-004)
- [X] T002 Create the workspace of prototype.md §1: `experiments/mcp/Cargo.toml`, `experiments/mcp/mock/Cargo.toml`, `experiments/mcp/probe/Cargo.toml`, with placeholder `mock/src/main.rs`, `probe/src/lib.rs` and `probe/src/main.rs` that compile; generate and keep `experiments/mcp/Cargo.lock`; confirm with `cargo tree --manifest-path experiments/mcp/Cargo.toml -p sammy-mcp-mock` that `rmcp` resolved to exactly 3.17.0 and keep the output for T034. If the SDK does not resolve or build on the repository's toolchain, keep the exact failing command and output as the failing example of FR-008, skip the tasks that need the SDK, and say so in sections 4, 9 and 17 (FR-007, FR-008, FR-033)
- [X] T003 [P] Create `experiments/mcp/README.md` with the content and order of prototype.md §7 (FR-002, FR-012)
- [X] T004 [P] Create `docs/decisions/03-mcp.md` with the title, date, status line and the seventeen section headings of the document contract, in order, each empty (FR-001)
- [X] T005 Add the prototype's steps to `.github/workflows/ci.yml` exactly as prototype.md §6 says (fmt and clippy in `lint`; clippy and test in the six-platform `test` job; both workspaces given to the cache step), adding no action and no permission; and add the `cargo` entry for `/experiments/mcp` to `.github/dependabot.yml`. Confirm at the repository root that `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features --locked -- -D warnings` and `cargo test --all-features --locked` still pass and that `git status --short` shows no change to the root `Cargo.toml` or `Cargo.lock` (FR-002, FR-033, SC-012)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Confirm the sources, and build the mock and the probe's core that every story uses.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete. A retrieval that fails is recorded as a gap; work that does not depend on it continues.

- [X] T006 [P] Open again the specification sources P1 to P13 at the pin in research.md; confirm or correct findings PD1 to PD17 against the text read, quoting only what the page says; read P8, P9 and P10 **in full** this time (research N2) and note every statement about authentication, timeouts, cancellation, stream loss and revocation for T039 and T040. Keep notes for T043; do not edit the document yet (FR-039, FR-040)
- [X] T007 [P] Open again the SDK sources K1 to K8 at tag `rmcp-v3.17.0`; confirm or correct findings KD1 to KD9. Keep notes for T034 and T043 (FR-007, FR-040)
- [X] T008 [P] Attempt each source listed as not retrieved, N1 to N6, at its URL. For each that opens, record URL, pin or retrieval date and what was read, and move it to retrieved; for each that does not, keep `Source.status` `not-retrieved` with the reason. Keep notes for T043 (FR-040)
- [X] T009 [P] Write `experiments/mcp/mock/src/grant.rs`: the three stand-in grants of data-model.md `Grant.name` (`none`, `personal`, `all`), a parser for the launch value, "is `mail.search` listed" and "is this alias allowed", with no SDK import and with module documentation saying it is a stand-in and not the policy engine of SP-004; unit tests for the table, including that `personal` allows exactly `personal-inbox` (FR-019)
- [X] T010 [P] Write `experiments/mcp/mock/src/mail.rs` as prototype.md §3 says: the store compiled in with `include_str!` from `fixtures/mail/store.json` and loaded strictly; validation of the three arguments in decision 02's order producing data-model.md `ToolError.error.field` values; the provider function (alias lookup, match, order, limit, four-field summary) behind a call counter visible to tests; an evaluation function that takes a `Grant` and returns a data-model.md `CallOutcome` with its payload in the order of mcp-mapping.md §4; no SDK import; module documentation saying it is a mock and not the provider of SP-005. Unit tests: the provider is entered zero times for `invalid_request` and `denied` and once for `unknown_mailbox` and `served`; `5.0` is accepted as 5 and `2.5` is not; under `personal`, `work-inbox` and `finance-inbox` both give `denied` (FR-012, FR-017, FR-021, FR-022, FR-023)
- [X] T011 [P] Write `experiments/mcp/mock/src/schema.rs`: data-model.md `ToolName.value`, the fixed description, and the input and output schemas of mcp-mapping.md §2 and §3 verbatim as `serde_json` values (data-model.md `ToolDefinition.inputSchema`, `ToolDefinition.outputSchema`); no SDK import (FR-013)
- [X] T012 [P] Write `experiments/mcp/mock/src/diag.rs`: one function per data-model.md `DiagnosticLine` form, writing to standard error, taking only a `Grant.name` or a `CallOutcome`; nothing else in the mock writes to standard error (FR-011)
- [X] T013 [P] Write `experiments/mcp/mock/src/scrub.rs`: the transport wrapper of research R3, giving every outbound error the fixed `message` of mcp-mapping.md §5 for its code unless it already is one of the fixed texts, and removing `data` except for `-32022` (data-model.md `ProtocolError.message`, `ProtocolError.data`, `ProtocolErrorCode`) (FR-016)
- [X] T014 Write `experiments/mcp/mock/src/server.rs`: the hand-written `ServerHandler` over `grant.rs`, `mail.rs` and `schema.rs` — server information and exactly data-model.md `ProtocolRevision.value` as the supported revision; `tools/list` per the grant; `tools/call` in the order of mcp-mapping.md §4, returning the `Unknown tool` protocol error for an unknown or unlisted tool, decided before the arguments are looked at, and a data-model.md `ToolResult` otherwise (`ToolResult.content` the serialized `ToolResult.structuredContent`, which is a `SearchSuccess` with `SearchSuccess.messages` or a `ToolError` with `ToolError.error.code`; `ToolResult.isError` and `ToolResult.resultType` as defined); every request served from its own `RequestMeta` with no state kept between requests; one `diag` line per call; no other capability (FR-006, FR-009, FR-010, FR-014, FR-015, FR-020, FR-021). Depends on T009 to T013
- [X] T015 Write `experiments/mcp/mock/src/main.rs`: the launch interface and exit statuses of prototype.md §2 (data-model.md `Launch.grant`, `Launch.exit`), serving over the SDK's stdio transport wrapped by the scrubber on a single-threaded runtime, with no log subscriber and without formatting any SDK error value (FR-006, FR-011, research R4, R5). Depends on T014
- [X] T016 [P] Write the core of `experiments/mcp/probe/src/lib.rs` using only the standard library and `serde_json`: start a server process with a grant argument; write one request line; read one reply line and check it is a single JSON object with no line break; the canonical form of transcript.md §1; close standard input, wait, and return the exit status and the standard-error lines; a builder for data-model.md `RequestMeta` with `ProtocolRevision.value`; a validator for the schema keywords listed in transcript.md §3; errors as fixed text plus an exchange label (FR-025, FR-026, FR-028)
- [X] T017 [P] Write `experiments/mcp/probe/tests/independence.rs` as prototype.md §4 says: the probe's manifest has exactly one dependency, `serde_json`, in any section, and no file under `probe/src/` contains the SDK's crate name (FR-025)
- [X] T018 Run `cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check`, the clippy command and the test command of prototype.md §5 with `RUSTFLAGS=-D warnings`; fix every failure at its cause; then start the mock by hand with `--grant personal`, send one `server/discover` line and confirm a reply on standard output and only `DiagnosticLine` forms on standard error (FR-033)

**Checkpoint**: The mock answers by hand, the probe's core exists, and the sources are confirmed or recorded as gaps. Story work can begin.

---

## Phase 3: User Story 1 - Reproduce the local interoperability transcript (Priority: P1) 🎯 MVP

**Goal**: One command reproduces the committed transcript of discovery, listing and the four named calls, byte for byte.

**Independent Test**: On a machine with no mail application and no account, run the test command of prototype.md §5. It passes; changing one transcript line, one fixture time or one rule makes it fail.

- [X] T019 [US1] Add the scenarios to `experiments/mcp/probe/src/lib.rs`: the four launches and eighteen exchanges of transcript.md §2 with the fixed request lines and IDs given there (data-model.md `Launch.label`, `Exchange.label`, `Exchange.request`, `Exchange.reply`), `RequestMeta` on every request except the four that omit or alter it on purpose, the per-exchange checks of §2 and the general checks of §3, the "no reply" rule established by ordering, and the rendering of a data-model.md `Transcript` in the format of §1. The expected IDs for A03 and A12 are parameters, not constants (FR-010, FR-014, FR-026, FR-027)
- [X] T020 [US1] Write `experiments/mcp/probe/src/main.rs`: arguments `--server <path>` and `--cases <path>`, reading the `expect.ids` of `five-personal-receipts` and `limit-one` from the cases file, running the capture and writing the transcript to standard output; neither path appears in the output (FR-030)
- [X] T021 [US1] Run the regeneration command of prototype.md §5 and read the captured text exchange by exchange against transcript.md §2 and mcp-mapping.md. For each exchange note whether the reply is what the contract requires. Where it is not (for example what the server does after A14, or a reply the SDK shapes differently from planning observation O7 to O13), record the observation, decide with the rules above whether the contract or the mock changes, and update `specs/003-mcp-interoperability/contracts/` only if a contract statement was wrong, noting the change for section 9. Do not commit a transcript that fails a required row (FR-027, FR-031)
- [X] T022 [US1] Write `experiments/mcp/mock/tests/conformance.rs` as prototype.md §4 says: under grant `all`, all 23 requests of `fixtures/mail/cases.json` (read with `include_str!`) through `tools/call`, each compared with its `expect`, and the count asserted (FR-014, FR-017, SC-003)
- [X] T023 [US1] Commit the reviewed capture as `experiments/mcp/transcripts/local-stdio.txt` (data-model.md `Transcript.path`) and write `experiments/mcp/mock/tests/transcript.rs` with checks T1 to T6 of transcript.md §4, including the data-model.md `ForbiddenValue` search with the work-account values read from `store.json` (FR-027 to FR-031, SC-001, SC-002, SC-006, SC-007)
- [X] T024 [US1] Show that the check can fail: make changes 1, 3 and 6 of quickstart.md §3 in turn (the last is a temporary edit of one `received_at` in `fixtures/mail/store.json`, reverted with `git checkout`), run the test command each time, keep the failing output, and revert; confirm `git status --short` is clean. Record the three failures for section 8 (FR-030)
- [X] T025 [US1] Write sections 5 "The prototype" and 7 "The transcript" of `docs/decisions/03-mcp.md` per the document contract: what the prototype is and is not, citing decision 01's verdict for L1 and the launch-time grant as that weakness; that the probe is independent and how `independence.rs` checks it; the one command; the table of the eighteen exchanges with the outcome actually captured; how the transcript is built, canonicalized, regenerated and compared, and that nothing is masked (FR-002, FR-005, FR-012, FR-019, FR-025, FR-027 to FR-030)

**Checkpoint**: The prompt's pass condition for local interoperability can be evaluated on this host.

---

## Phase 4: User Story 2 - Listing and calling are enforced separately, and nothing private leaks (Priority: P1)

**Goal**: Tests show that an unlisted tool is still refused, a listed tool is refused outside the grant, the provider is not reached on refusal, and no error or diagnostic repeats a caller's value or contains work data.

**Independent Test**: From the transcript and the two test files alone, point to the hidden-tool refusal, the forbidden-mailbox refusal, and the search that finds no marker and no work value in any reply or diagnostic.

- [X] T026 [P] [US2] Write `experiments/mcp/mock/tests/enforcement.rs` as prototype.md §4 says: B02 and A04 replies equal; A06 and A07 replies equal; the tool list equal across two requests and two launches of one grant and empty under `none`; replies to Search S equal with `clientInfo` absent, claiming to be the owner, and naming another client; an added argument claiming ownership gives `invalid_request` with `unknown_field`; and the protocol edge cases listed there (null `id`, batch, notification, `limit: 5.0`) (FR-015, FR-020 to FR-022, FR-024, SC-004)
- [X] T027 [P] [US2] Write `experiments/mcp/mock/tests/privacy.rs` as prototype.md §4 says: the marker placed in turn in the tool name, each argument, the method, `arguments` as a string, an unparseable line and the `clientInfo` name never appears in a reply or a diagnostic line, apart from the listed exception (`data.requested`, tested separately with the marker as the revision); under grant `personal` no reply or diagnostic contains a work-account value; every standard-output line is one JSON object (FR-011, FR-016, FR-029, SC-005, SC-006)
- [X] T028 [US2] Show that these checks can fail: make changes 2, 4 and 5 of quickstart.md §3 in turn, run the test command, keep the failing output, and revert; confirm `git status --short` is clean afterwards (FR-030)
- [X] T029 [US2] Write section 8 "What the checks show" of `docs/decisions/03-mcp.md`: one row for each property named in the document contract with the test that shows it and the result observed on this host; the conformance count; the six demonstrated failures from T024 and T028; that the fixture subject which reads as an instruction is returned in A03 as data and acted on by nothing; and the statement of what a pass does not show (transcript.md §5) (FR-011, FR-014, FR-016, FR-020 to FR-024, FR-029, FR-030)

**Checkpoint**: The access-control and privacy properties are shown by tests that have been seen to fail.

---

## Phase 5: User Story 3 - Which SDK and revision to build on, and the mapping (Priority: P2)

**Goal**: The document records the SDK and revision exercised, the mapping of every outcome, and every revision to the mail contract with its example.

**Independent Test**: From sections 4, 6 and 9 alone, list the versions with their sources, the reply for each outcome, and each contract revision with the exchange that shows it.

- [X] T030 [P] [US3] Write `experiments/mcp/mock/src/bin/sdk_echo.rs` (the smallest server on the SDK with no tool, no scrubber and no fixture), capture its one exchange with the probe into `experiments/mcp/transcripts/sdk-echo.txt`, and write `experiments/mcp/mock/tests/sdk_echo.rs` asserting that the marker sent as `arguments` comes back in the error and that the capture equals the committed file. If the SDK no longer echoes, record that as the observation, keep the test asserting what is seen, and revisit CR-1 (FR-008)
- [X] T031 [US3] Add the `--scenario sdk-echo` option of prototype.md §5 to `experiments/mcp/probe/src/main.rs` so that `transcripts/sdk-echo.txt` is regenerated by the documented command, and add that command to `experiments/mcp/README.md` (FR-008, FR-030)
- [X] T032 [US3] Run the cross-check of quickstart.md §6 once with a separately developed client: list tools and call `mail.search` under grant `personal`, and try an out-of-range limit to see whether the client accepts the error result against the output schema. Record the data-model.md `CrossCheck` fields. If the client cannot be installed or does not speak the revision, record that and the reason (FR-032)
- [X] T033 [US3] Write section 6 "The mapping" of `docs/decisions/03-mcp.md` from mcp-mapping.md §1 to §7: methods answered; both schemas verbatim; the order of checks with data-model.md `CallOutcome`; the tool-level results with `ToolErrorCode` and `ToolError.error.field`; the protocol-level error table with `ProtocolError.code`, `ProtocolError.message` and `ProtocolError.data`; the repeated-key rule; what nothing may contain and the one listed exception. Every line cites a `PD` finding labelled `documented` or an exchange label labelled `observed`, and every outcome a fixture store or a stand-in grant can produce has a row (FR-013 to FR-018, FR-021, FR-022, SC-008)
- [X] T034 [US3] Write section 4 "SDK and protocol versions" of `docs/decisions/03-mcp.md`: every field of data-model.md `SdkRecord`, from `experiments/mcp/Cargo.lock`, `cargo metadata` and `cargo tree` run on the committed workspace (labelled `observed` with the command) and from K1 to K8 (labelled `documented`); the revision exercised with the specification pin; the locked versions of `rmcp`, `tokio` and `serde_json` (FR-007, FR-009)
- [X] T035 [US3] Write section 9 "Where the SDK could not express the contract" of `docs/decisions/03-mcp.md`: the failing example with the command that reproduces it; the scrubber as the measure; the data-model.md `ContractRevision` table (CR-1 to CR-6, or as T021 found), each with its exchange and the later specs it affects; the answer to decision 02's repeated-key question; and what is left to SP-004 (the final report of a denial) and SP-005 (the production server and provider) (FR-008, FR-018, FR-041, SC-008)
- [X] T036 [US3] Write section 10 "Cross-check with a second client" of `docs/decisions/03-mcp.md` from T032, with the statement that it is observed once and is not part of the pass (FR-032)

**Checkpoint**: A later spec can start from the mapping and the revised contract.

---

## Phase 6: User Story 4 - How a remote client would reach the device (Priority: P2)

**Goal**: A diagram, a responsibilities table, a comparison of the two build options, and separate local and remote recommendations. Nothing remote is built or run.

**Independent Test**: From sections 12 to 15 alone, say which hop is MCP, who owns each of the five responsibilities, which option is recommended and what would change it.

- [X] T037 [P] [US4] Read the gateway sources for the comparison at pinned commits: G1 and G2 as far as the comparison needs (transports, authentication, any device-initiated or reverse connection, revisions supported, licence, what must be operated), and optionally N4. Record for each the pages read and add findings to the notes for T043; anything not read stays unattributed (FR-036, FR-040)
- [X] T038 [US4] Write section 12 "Federation: the path" of `docs/decisions/03-mcp.md`: one Mermaid diagram from the remote MCP client over Streamable HTTP, through the gateway or broker and the device-initiated link, to the device service, the policy decision and the mail operation; the device behind NAT drawn opening its connection outward and listening on no public port; each hop labelled MCP or not MCP; the statement that nothing in it was built or run; a walk through one call saying where the device decides (FR-034)
- [X] T039 [US4] Write section 13 "Federation: responsibilities" of `docs/decisions/03-mcp.md`: one table with a row for each data-model.md `Responsibility.name` (`pairing`, `routing`, `authentication` once per `Responsibility.hop` `caller-gateway`, `gateway-device`, `caller-device`, `timeout`, `revocation`), each row giving what MCP supplies with its source ID from T006, or that nothing was found in the pages read, what remains Sammy's, and a `Claim.label`; then the four failure cases of the document contract. No empty cell (FR-035, SC-009)
- [X] T040 [US4] Write section 14 "Extending a gateway or owning a broker" of `docs/decisions/03-mcp.md`: the two data-model.md `BuildOption`s side by side for the candidates read in T037, on the cost and security rows of the document contract; cells not established marked `untested` (FR-036)
- [X] T041 [US4] Write section 15 "Recommendations" of `docs/decisions/03-mcp.md`: the data-model.md `Recommendation` for `Recommendation.path` `local` and for `remote`, separately, each with exactly one `Recommendation.verdict` and the evidence that would change it; for local, the SDK, revision, connection shape and adapter boundary, and that the client-launched stdio prototype is not the enforcement architecture; for remote, whether SP-009 proceeds and on what conditions; the table of consistency with decision 01; and what the revision says about per-caller tool lists (PD9, issue #9). Research R15 and R16 are hypotheses to confirm or overturn with the evidence gathered, not text to copy (FR-037, FR-038, SC-010)

**Checkpoint**: The maintainer can decide the transport and whether to plan the paired-device prototype.

---

## Phase 7: User Story 5 - Claims a reader can check (Priority: P3)

**Goal**: Every claim labelled, every source pinned or recorded as a gap, every open question a tracked issue.

**Independent Test**: Pick five factual claims; each has a label, each documented one a pinned URL of a retrieved source, each observed one a command or run.

- [X] T042 [US5] Write section 2 "What was read" of `docs/decisions/03-mcp.md` from T001: files read; the status of decisions 01 and 02; the table of what is taken from each and what would change (research.md, "Prerequisites"); any gap and what was not continued (FR-003, FR-004)
- [X] T043 [US5] Write section 3 "Evidence labels and sources" of `docs/decisions/03-mcp.md` from T006, T007, T008 and T037: the four data-model.md `Claim.label` definitions and the rule about planning observations; the source register with URL, pin, part read and `Source.status`; the list of sources not retrieved with reasons; the statement that nothing is attributed to them (FR-039, FR-040)
- [X] T044 [US5] Audit sections 4 to 15 of `docs/decisions/03-mcp.md`: every factual claim about the protocol, the SDK, a client or a gateway has a `Claim.label`; every `documented` claim cites a retrieved source ID; every `observed` claim names a command, a test or an exchange; no planning observation is presented as a result; nothing cites a `not-retrieved` source. Fix each miss in place (FR-039, FR-040, SC-011)
- [X] T045 [US5] Audit the deliverables for scope and data: no tool other than `mail.search`; no real mailbox, account, address or credential; the words "enforces", "secure" and "verified" not used of the prototype; `grep -rn -i -e TODO -e TBD -e FIXME docs/decisions/03-mcp.md experiments/mcp` finds nothing (FR-002, FR-005, FR-043, SC-013)
- [X] T046 [P] [US5] File the issue NI-1 (the SDK repeats caller input in protocol errors; whether the scrubber is permanent) with the failing example and the SDK version, and note its number for T055 (FR-043)
- [X] T047 [P] [US5] File the issue NI-2 (whether Sammy's server must reject a repeated argument key) with exchanges A12 and A13, and note its number for T055 (FR-043)
- [X] T048 [P] [US5] File the issue NI-3 (whether unparseable input must be answered with a parse error) with exchange A11, and note its number for T055 (FR-043)
- [X] T049 [P] [US5] File the issue NI-4 (confirm or replace the provisional `denied` result in SP-004) with exchanges A06 and A07, and note its number for T055 (FR-043)
- [X] T050 [P] [US5] File the issue NI-5 (adopting the SDK raises the minimum toolchain and adds an async runtime; decide before SP-005) with the figures of section 4, and note its number for T055 (FR-043)
- [X] T051 [P] [US5] File the issue NI-7 (sources not read, and a repeat of the cross-check with a second independent client) listing what T008 could not retrieve; skip the part that no longer applies; note its number for T055 (FR-040, FR-043)
- [X] T052 [P] [US5] File the issue NI-8 (audit what the SDK logs and its `unsafe` before it is linked into the product), and note its number for T055 (FR-043)
- [X] T053 [P] [US5] Add a comment to the existing issue #9 with what the revision says about tool lists (PD9) and where section 15 records it; do not close the issue. Reference #5, #8, #10 and #23 from section 16 without filing duplicates (FR-038, FR-043)
- [X] T054 [US5] File any further issue for a question T021, T032 or T037 to T041 left unsettled, one per question, and note the numbers for T055 (FR-043)
- [X] T055 [US5] Write section 16 "Open questions" of `docs/decisions/03-mcp.md`: each question with its issue number, new or existing (FR-043, SC-013)

**Checkpoint**: The document can be audited claim by claim.

---

## Phase 8: Polish & Cross-Cutting Concerns

**Purpose**: The headline, the platform evidence, the report and the final verification.

- [X] T056 [P] Add an entry under "Unreleased" in `CHANGELOG.md` for the MCP interoperability decision and the prototype under `experiments/mcp/`, saying that the shipped program is unchanged and that no MCP server is shipped (constitution, Development Workflow; SC-012)
- [X] T057 Run every step of `specs/003-mcp-interoperability/quickstart.md` §1 to §5 and §7 and record each as passed, failed or not run with its output; fix every failure at its cause in the deliverables and run the step again (SC-001, SC-002, SC-013)
- [X] T058 Run the whole gate at the root (`cargo fmt --all -- --check && cargo clippy --all-targets --all-features --locked -- -D warnings && cargo test --all-features --locked && cargo build --release --locked`) and for the prototype (the three commands of prototype.md §5) with `RUSTFLAGS=-D warnings`; confirm with `git status --short` that only the allowed files changed; record commands and results for section 17 (FR-033, SC-012)
- [X] T059 Write section 11 "Evidence by platform" of `docs/decisions/03-mcp.md`: the data-model.md `CheckObservation` table with one row per `Platform.id`, `CheckObservation.status` `observed-pass` or `observed-fail` only for a platform where a run was seen (this host, by the local command), with `CheckObservation.evidence` naming that command or run, `not-observed` for the rest; then the three separate lists of observed, documented and untested results (FR-031, FR-033, FR-039)
- [X] T060 Write section 1 "Decision" of `docs/decisions/03-mcp.md` last of the content sections: the data-model.md `InteropResult` with the platforms on which it was observed; the SDK and revision; the local and the remote recommendation in separate paragraphs with their verdicts; the sentence that the prototype is not the enforcement architecture (FR-031, FR-037)
- [X] T061 Write section 17 "Report" of `docs/decisions/03-mcp.md`: changed files; commands run with actual results; skipped checks with reasons (platforms not observed, sources not retrieved, issues not filed, the cross-check if not run); the next decision for the maintainer; and the table answering each instruction and pass criterion of the prompt with the section that shows it (FR-042, SC-013)
- [ ] T062 After the pull request's CI run has finished, read the result of the prototype's steps in the test job on each of the six platforms and update the `CheckObservation` table in section 11 and the platform statements in sections 1 and 17 of `docs/decisions/03-mcp.md` to what was actually seen, citing the run. If a platform failed, fix the cause or record the failure as observed; if a platform was not run, file the issue NI-6 and reference it in section 16 (FR-031, FR-033)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies. T002 before T005 (CI needs the workspace).
- **Foundational (Phase 2)**: after Setup. Blocks all stories. T014 after T009 to T013; T015 after T014; T018 after T015, T016 and T017.
- **US1 (Phase 3)**: after Foundational. T019 → T020 → T021 → T023; T022 any time after T015 and T016; T024 after T022 and T023; T025 after T023.
- **US2 (Phase 4)**: after T019 (the scenarios supply the request builders). T028 after T026 and T027; T029 after T024 and T028.
- **US3 (Phase 5)**: T030 after T016; T032 after T015; T033 and T035 after T023; T034 after T002 and T007.
- **US4 (Phase 6)**: T037 any time; T038 to T040 after T006 and T037; T041 after T029, T035 and T040.
- **US5 (Phase 7)**: T042 and T043 after Phase 2; the audits T044 and T045 after Phases 3 to 6; the issue tasks after the exchange or section each cites exists; T055 after T046 to T054.
- **Polish (Phase 8)**: after all stories. T062 after the pull request exists.

### Within Each User Story

- US1: the capture is read by hand (T021) before it is committed (T023).
- US2: tests are seen to fail (T028) before section 8 is written.
- US4: sources are read (T006, T037) before any federation sentence is written.

### Parallel Opportunities

- T003 and T004 create separate files.
- T006, T007 and T008 retrieve different sources and write only notes.
- T009 to T013, T016 and T017 write separate files.
- T026 and T027 write separate test files; T030 its own files.
- T046 to T053 file separate issues or comments.
- T056 edits `CHANGELOG.md` only.
- Every task that writes `docs/decisions/03-mcp.md` is sequential with the others that do.

---

## Parallel Example: Foundational

```bash
# The mock's SDK-free modules and the probe's core, together:
Task: "T009 Write experiments/mcp/mock/src/grant.rs"
Task: "T010 Write experiments/mcp/mock/src/mail.rs"
Task: "T011 Write experiments/mcp/mock/src/schema.rs"
Task: "T012 Write experiments/mcp/mock/src/diag.rs"
Task: "T013 Write experiments/mcp/mock/src/scrub.rs"
Task: "T016 Write the core of experiments/mcp/probe/src/lib.rs"
```

---

## Implementation Strategy

### MVP First (User Stories 1 and 2)

1. Phase 1 and Phase 2.
2. Phase 3 (US1): the transcript and its check.
3. Phase 4 (US2): enforcement and privacy checks.
4. **Stop and validate**: the prompt's pass condition ("pass local interoperability only with a repeatable client transcript") concerns these two stories alone.

### Incremental Delivery

1. Add Phase 5 (US3) for the SDK record, the mapping and the contract revisions.
2. Add Phase 6 (US4) for federation and the recommendations.
3. Add Phase 7 (US5) to audit labels and file issues.
4. Phase 8 to write the platform evidence, the headline and the report, and to verify.

All phases land in one pull request, because a decision document with missing sections would be read as complete.

---

## Notes

- All checkboxes start unchecked.
- The planning observations and the hypotheses R15 and R16 in research.md are starting points. A task that finds one wrong records the finding; it does not bend the evidence to fit.
- The issue tasks T046 to T054 and the comment T053 need an authenticated `gh`. If it is not available, the issue text is written out in full in section 16 and the step is reported as skipped, for the maintainer or the coordinating session to file.
- T062 happens after the pull request is opened and may fall to whoever owns the pull request. Until it is done, five of six platforms are `not-observed`, and the document says so.
- T024 and T028 make temporary edits (one of them to a fixture file) only to see a check fail. Each is reverted before the next task; none is committed.
