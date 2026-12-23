---

description: "Task list for the mail contract decision, fixtures and automated check"
---

# Tasks: Prove the Mail Contract Works Across Platforms

**Input**: Design documents from `/specs/002-mail-contract/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/mail-search.md, contracts/fixtures.md, contracts/conformance.md, contracts/native-probe.md, contracts/decision-document.md, quickstart.md

**Tests**: Requested by the spec (FR-027 to FR-031) and required by the constitution (VI). One integration test file, `tests/mail_contract.rs`, with thirteen checks. The expected outcomes are derived by hand and committed to the fixtures **before** the test is first run (T013, T014), so the test is checked against the hand derivation and not the other way round.

**Organization**: Tasks are grouped by user story. US1, US3 and US4 write sections of the same file, `docs/decisions/02-mail.md`; US2 writes the fixtures and the test and two sections. Stories are independently reviewable but land together.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (no dependency on an incomplete task, and no edit to the same file as a concurrent task)
- **[Story]**: Which user story this task belongs to (US1 to US4)
- Each description names the file it changes

## Path Conventions

- The decision document: `docs/decisions/02-mail.md` ("the document" below). Section numbers are those of `specs/002-mail-contract/contracts/decision-document.md` ("the document contract").
- "mail-search.md", "fixtures.md", "conformance.md" and "native-probe.md" are the files of those names in `specs/002-mail-contract/contracts/`.
- Allowed values such as `Claim.label` and `PlatformStatus` are defined in `specs/002-mail-contract/data-model.md`.
- Source IDs (A1 to A11, M1 to M25, J1, J2, P1, N1 to N8), finding IDs (AD, OD, ND, JD, PD, I) and decision IDs (R1 to R14) are those of `specs/002-mail-contract/research.md`.
- Check IDs C1 to C13 are those of conformance.md.

## Rules for every task

- Synthetic data only. Do not open a mail application, an account or a credential store. Do not run a probe: no prepared host exists in this work.
- Label every claim about a mail application, an operating system or a protocol with a value of `Claim.label`. Never describe an application's behaviour as observed.
- A source that cannot be opened is recorded with `Source.status` `not-retrieved`. Do not write what it says from memory. A search-result summary is not a read.
- No cloud route to mail is proposed anywhere. A case a platform cannot support is written as `unsupported`.
- No `unsafe`, no `unwrap`, no `#[ignore]`, no `#[cfg(target_os)]`, no network and no new crate other than `serde_json` as a development dependency. No check is weakened or removed to make it pass.
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (T032 to T036).
- Change no file other than `docs/decisions/02-mail.md`, `fixtures/mail/README.md`, `fixtures/mail/store.json`, `fixtures/mail/cases.json`, `tests/mail_contract.rs`, `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` and the checkboxes in this file. In particular, nothing under `src/` and nothing under `.github/`. If a correction to another file in `specs/002-mail-contract/` proves necessary, make it and record it under Notes below.
- A task that cannot be completed is reported in section 17 as a skipped check with its reason. It is never marked done on an assumption.

---

## Phase 1: Setup

**Purpose**: Read what exists and create the document skeleton.

- [X] T001 Read `AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `.specify/memory/constitution.md`, `specs/prompts/SP-002-mail-contract.md`, `specs/prompts/README.md`, `docs/decisions/01-trust.md` in full, `Cargo.toml`, `.github/workflows/ci.yml` and every file in `specs/002-mail-contract/`; then create `docs/decisions/02-mail.md` (FR-001) with the seventeen section headings of the document contract in order, and fill section 2 "What was read": the files read, the status of the prerequisite `docs/decisions/01-trust.md` (including whether its acceptance by the maintainer is still pending and the state of its open issues, as far as they can be read), and the table of what this document takes from it and what would change if it changed (research.md, "Prerequisite"). If the prerequisite is missing or has failed, record the gap and continue only with the tasks that do not depend on it (FR-003, FR-004)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Confirm and pin the sources, and fix the vocabulary every later section uses.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete. A retrieval that fails is recorded as a gap; work that does not depend on it continues.

- [X] T002 [P] Open again the Apple sources A1 to A11 at the URLs in research.md; for each record the URL fetched and the retrieval date, and confirm or correct findings AD1 to AD12 against the text read. Keep notes for T006; do not edit the document yet (FR-041)
- [X] T003 [P] Open again the Microsoft sources M1 to M25 at the pinned commits in research.md; confirm or correct findings OD1 to OD27 and ND1 to ND4 against the text read, quoting only what the page says. Keep notes for T006 (FR-041)
- [X] T004 [P] Open again J1 and J2 (RFC 8621 and RFC 8620 as read from the authors' repository) and P1 (MCP "Tools", revision 2026-07-28); confirm or correct findings JD1 to JD9 and PD1 to PD4. Keep notes for T006 and T007 (FR-039, FR-041)
- [X] T005 [P] Attempt each source listed as not retrieved, N1 to N8, at its URL: Mail's scripting dictionary (any official web copy), Apple's Mail user guide pages, the `AEDeterminePermissionToAutomateTarget` page, the published `learn.microsoft.com` pages for M1 to M25, a Microsoft statement on automating new Outlook from another process, `www.rfc-editor.org` for RFC 8621, the Outlook version pages, and the MAPI entry ID reference. For each record "retrieved" with what it says, or "not retrieved in this run" with the URL and the reason; where a published page is opened, compare it with the mirror text and record "matches" or the difference. Attribute nothing to a source not opened. Keep notes for T006 (FR-041)
- [X] T006 Write section 3 "Evidence labels and sources" of `docs/decisions/02-mail.md`: the four label definitions using exactly the values of `Claim.label`; the source register with one row per source giving title, URL read, published URL, `Source.status`, pin or retrieval date and role; every source not retrieved with its URL and reason; and the statement that nothing is attributed to a source not retrieved and that no search summary was used as evidence. Depends on T002 to T005 (FR-040, FR-041)
- [X] T007 Write section 4 "Vocabulary" of `docs/decisions/02-mail.md`: each contract term (mailbox alias, account, mailbox, message ID, received time, subject substring, limit, unread, search, read, send) beside its nearest JMAP term with the differences, each JMAP statement labelled `documented` with J1 or J2 (findings JD1 to JD9); and the statement that the comparison is for vocabulary only and that Sammy does not implement JMAP and contacts no mail server. Depends on T004 (FR-039)

**Checkpoint**: Sources are pinned or recorded as gaps, and the vocabulary is fixed. Story work can begin.

---

## Phase 3: User Story 1 - An exact search contract (Priority: P1) 🎯 MVP

**Goal**: A reader can tell, for any request and any mailbox content, exactly what `mail.search` returns or which error it gives.

**Independent Test**: Take the edge cases listed in spec.md and the rules in sections 5 and 6 alone. Each edge case has exactly one outcome, found without asking anyone.

- [X] T008 [US1] Write the first part of section 5 "The `mail.search` contract" of `docs/decisions/02-mail.md` from mail-search.md sections 1 to 3: the three arguments and their value rules (alias syntax, substring 1 to 256 characters with no control characters, limit 1 to 5, required, never clamped), rejection of any other argument, the validation order; scope (one mailbox of one account through the owner's binding, not nested mailboxes, not another account, not a combined view; no binding or an ambiguous one gives `unknown_mailbox`); and matching (literal contiguous substring, ASCII letters compared without case, every other character exact, no normalization, no prefix handling, subject only), including the stated consequence for letters outside ASCII (FR-006, FR-007, FR-008, FR-009)
- [X] T009 [US1] Continue section 5 of `docs/decisions/02-mail.md` from mail-search.md sections 4 to 6: order (received time newest first, then ID ascending by bytes), limit applied after ordering, fewer and zero matches, no paging or count, the prefix property; read-only; the result with exactly four fields, the exact time format `YYYY-MM-DDTHH:MM:SSZ` and what time it is, the length bounds of 255, 255 and 320 characters and that matching is evaluated on the returned subject; and the rule that returned text is untrusted and changes nothing (FR-010, FR-011, FR-012, FR-013, FR-016, FR-017)
- [X] T010 [US1] Finish section 5 of `docs/decisions/02-mail.md` from mail-search.md sections 7 and 8: the message ID (syntax, opacity, minimum lifetime, binding to alias and profile and not to a protocol session, the single `unknown_message` outcome afterwards, no authority) and the closed error table with the condition for each code, what `invalid_request` carries, that no error carries content, the substring, an account identifier or native text, that an error never comes with messages, and that a policy denial is not one of these errors (FR-014, FR-015)
- [X] T011 [US1] Write section 6 "The `MailProvider` contract" of `docs/decisions/02-mail.md` from mail-search.md sections 9 to 11: the illustrative Rust block, marked as a shape that is not compiled in this feature with the reason (research.md R11); the five rules it carries; the consistency table with `docs/decisions/01-trust.md`; the note on the shape under MCP 2026-07-28 labelled `documented` with P1; and what is left to SP-003, SP-004 and SP-005 (FR-018, FR-019, FR-020)

**Checkpoint**: The contract can be read and applied by hand. Nothing has been checked by a machine yet.

---

## Phase 4: User Story 2 - Deterministic, scoped fixtures (Priority: P1)

**Goal**: The contract's rules, applied to committed synthetic fixtures, give committed answers, and an automated check shows the answers are deterministic and scoped.

**Independent Test**: `cargo test --all-features --locked --test mail_contract` passes with thirteen tests, and each of the three edits in quickstart.md section 2 makes it fail.

- [X] T012 [US2] Create `fixtures/mail/store.json` exactly as fixtures.md specifies: `schema` 1, the two accounts, the two aliases and the ten messages with their labels, mailboxes, senders, subjects, received times, `unread` and `role`, with `p-receipt-03` stored before `p-receipt-02` and the messages not in received order; UTF-8, two-space indentation, final newline; every address on a `.example` domain (FR-001, FR-005, FR-022, FR-023, FR-024)
- [X] T013 [US2] Derive by hand, from the committed `fixtures/mail/store.json` and section 5 of the document only, the outcome of the five-result search (alias `personal-inbox`, substring `receipt`, limit 5) and of each of the other twenty-two requests in fixtures.md, writing down for the five-result search each step: which messages are in scope, which match, their order, where the tie falls, and the cut at five. Do this before any test code exists. If a derived outcome differs from fixtures.md, stop and find which is wrong; do not adjust the rules to fit. Keep the derivation for T022 (FR-025, SC-001)
- [X] T014 [US2] Create `fixtures/mail/cases.json` with the twenty-three cases of fixtures.md, each with `label`, `exercises`, the raw `request` and `expect` as derived in T013; confirm every value of `exercises` allowed by data-model.md is used at least once. Depends on T013 (FR-025, FR-026, SC-005)
- [X] T015 [P] [US2] Create `fixtures/mail/README.md`: what the set is and who must reproduce it, the statement that everything is synthetic, the format of the two data files, the message inventory as a table, how the set meets each item required by the prompt, the five-result answer, the stability rule for labels, and how to run the check (FR-023, FR-024, FR-025)
- [X] T016 [US2] Add `serde_json` under `[dev-dependencies]` in `Cargo.toml` (default features, no other crate, `[dependencies]` left empty), regenerate `Cargo.lock`, and record the resolved version and the list of packages now locked for T043; confirm `cargo build --release --locked` still succeeds and that the release binary's dependency list is unchanged (`cargo tree -e normal` shows only `sammy`). If any advisory is reported for a locked package, fix the cause; do not waive it (research.md R10)
- [X] T017 [US2] Create `tests/mail_contract.rs` with a module comment stating that it holds a test oracle and not the mail provider; the loader for both fixture files (paths from `CARGO_MANIFEST_DIR` with `Path::join`; a missing key, an extra key or a wrong type fails with a message naming the file and the entry); the reference evaluator written from section 5 of the document (validation in the stated order, alias lookup, scope, matching, ordering, limit, the four result fields with their length bounds); and checks C1 `recorded_cases` and C2 `five_result_search` with the five labels as a literal. Depends on T014 and T016 (FR-027)
- [X] T018 [US2] Add to `tests/mail_contract.rs` checks C3 `order_independent` (reversed, sorted by ID, rotated by three), C4 `repeatable`, C5 `order_is_checkable`, C6 `scoped`, C7 `limit_and_prefix` and C8 `result_fields`, as conformance.md defines them (FR-028, FR-029, SC-003, SC-004)
- [X] T019 [US2] Add to `tests/mail_contract.rs` checks C9 `bounds` (on a store built in the test: the 255-character cut, the 256-character substring limit, a letter outside ASCII, the characters `*`, `"`, `'` and `\` as literals, an empty subject, a sender with no name and no address), C10 `wrong_rules_change_answers` (the seven wrong variants, each required to change at least one recorded outcome), C11 `fixture_composition`, C12 `fixture_hygiene` and C13 `store_unchanged`, as conformance.md defines them (FR-030, FR-031, SC-005, SC-008)
- [X] T020 [US2] Run `cargo test --all-features --locked --test mail_contract` and record the command, the platform and the actual output. If a check fails, find whether the fixtures, the expectations, the rules or the test is wrong and fix that cause; if the hand derivation of T013 was wrong, say so in section 7. Then make each of the three edits of quickstart.md section 2 in turn, record that the run fails and which checks fail, and restore the files each time (`git checkout -- fixtures/mail` or by hand before the files are committed). Depends on T017 to T019 (FR-027, FR-030, FR-032)
- [X] T021 [US2] Run `cargo fmt --all -- --check` and `cargo clippy --all-targets --all-features --locked -- -D warnings` with `RUSTFLAGS=-D warnings`, and fix every finding in `tests/mail_contract.rs` at its cause (no `#[allow]` added to silence one). Record commands and results for T043
- [X] T022 [US2] Write section 7 "Fixtures and expected results" of `docs/decisions/02-mail.md`: the message inventory as a table; how it meets each item of the prompt's list and the additional sibling-mailbox message; the five-result search with its expected ordered IDs and the step-by-step hand derivation from T013; the table of all recorded cases; the list mapping each contract rule to the case or check that exercises it, with the four errors only a native application can cause listed as having no recorded case; and how to run the check. Depends on T013, T014 and T020 (FR-022 to FR-026, SC-005)
- [X] T023 [US2] Write section 8 "The automated check" of `docs/decisions/02-mail.md`: the thirteen checks by ID with what each shows, the statement that the evaluator is a test oracle and not the provider and is not part of the binary, the one development dependency and why, and what a pass does and does not show, including that C13 is no evidence about a native application (FR-002, FR-027 to FR-031)

**Checkpoint**: The synthetic contract is checkable and has been observed on one platform. US1 and US2 together are the MVP.

---

## Phase 5: User Story 3 - What each native application allows (Priority: P2)

**Goal**: For Apple Mail, classic Outlook and new Outlook, a reader knows what the documentation says, what is unknown, and exactly how to find out.

**Independent Test**: For each application, the four native questions have an answer and a label, the rule-by-rule table has no blank cell, and no sentence says or implies that the application was run.

- [X] T024 [US3] Write section 9 "Apple Mail on macOS" of `docs/decisions/02-mail.md`: the versions and interface the retrieved documentation covers; the consent macOS requires for sending Apple events (AD findings, `documented` with source IDs); the four native questions (`smallest-permission`, `beyond-the-grant`, `one-mailbox`, `unread-flags`), each with an answer and a label, written as `untested` wherever the answer depends on Mail's scripting dictionary (N1); a table with one row per contract rule (scope, matching, letter case, order, tie-break, limit, time format, each result field, ID, read-only) saying how Mail would satisfy it or that this is unknown, each cell labelled; and one stated conclusion with `PlatformStatus` values. If T005 retrieved the dictionary from an official source, use it and say so (FR-021, FR-033, FR-034)
- [X] T025 [US3] Write section 10 "Classic Outlook on Windows" of `docs/decisions/02-mail.md` with the same elements as T024, from the OD findings: the object model and the folder-scoped table, the subject filter and its documented prefix handling, default columns, the 255-character behaviour, local and UTC time columns, entry IDs, the Object Model Guard, its protected members including the sender fields, when prompts appear and what the Programmatic Access setting does; each documented gap between Outlook and the contract named; one stated conclusion with `PlatformStatus` values (FR-021, FR-033, FR-034)
- [X] T026 [US3] Write section 11 "New Outlook on Windows" of `docs/decisions/02-mail.md` as its own assessment: what the retrieved source documents (ND findings), what it is silent on (automation from another process; N5), the inference drawn and labelled as such, and its own conclusion with `PlatformStatus` values. Do not describe it by reference to section 10 (FR-035)
- [X] T027 [US3] Write section 12 "Unsupported cases" of `docs/decisions/02-mail.md`: a table of every case a platform cannot support within the contract (at least: new Outlook as the only mail client; a native query that cannot be confined to one mailbox; a read that cannot be shown to leave unread state alone; sender fields obtainable only through a consent prompt that was refused; an alias bound to a combined view; a mail application that is absent), each with its outcome code, and the statement that no cloud service and no other route to the mail is used instead (FR-019, FR-036)
- [X] T028 [US3] Write section 14 "Native probe procedure" of `docs/decisions/02-mail.md` from native-probe.md: preconditions, stop conditions, what a probe must never do, the fixture-loading step and its unknowns, the step tables for Apple Mail (A1 to A12), classic Outlook (W1 to W13) and new Outlook (O1 to O4) with what to record at each step, the form of the probe record, and the statement that nothing was run and why (FR-005, FR-037)
- [X] T029 [US3] Write the per-platform part of section 13 "Evidence by platform" of `docs/decisions/02-mail.md`: for each of Apple Mail, classic Outlook and new Outlook three separate lists, observed, documented and untested, with no list left blank ("none" is written out). With no probe run, the observed list of each native platform contains only what was observed about retrieval. Depends on T024 to T026 (FR-040, SC-006)

**Checkpoint**: Each native platform has a conclusion, an explicit unverified status and a procedure.

---

## Phase 6: User Story 4 - Claims a reader can check (Priority: P2)

**Goal**: Every claim can be traced to a source or is marked as not established, and every open point is a tracked issue.

**Independent Test**: Five claims picked at random are each labelled, and each documented one leads to a retrieved URL. Every open question in section 16 has an issue reference.

- [X] T030 [US4] Audit `docs/decisions/02-mail.md` sections 4 to 14: every factual claim about a mail application, an operating system or a protocol carries one `Claim.label`; every `documented` claim cites a source ID that section 3 lists with a status other than `not-retrieved`; no quotation differs from the text read in T002 to T004; and no wording says or implies that an application's behaviour was observed. Fix every finding in the document (FR-040, FR-041, SC-007)
- [X] T031 [US4] Audit `docs/decisions/02-mail.md` and `fixtures/mail/` with the commands of quickstart.md section 6: no empty table cell, no inline deferral marker, every address on a `.example` or `.test` domain, no real person, company, account or message content, and no proposal of a cloud route, a shell, a script, or a send, delete, move or attachment tool. Fix every finding (FR-002, FR-005, FR-036, SC-008, SC-012)
- [X] T032 [P] [US4] File a GitHub issue "Verify the mail contract against Apple Mail on a prepared macOS host" naming the platform, the preconditions, probe steps A1 to A12 and that reading Mail's scripting dictionary (N1) is the first step; record its number for T037 (FR-038, SC-009)
- [X] T033 [P] [US4] File a GitHub issue "Verify the mail contract against classic Outlook on a prepared Windows host" naming the platform, the preconditions, probe steps W1 to W13 and the documented gaps they settle (research.md I5 to I9); record its number for T037 (FR-038, SC-009)
- [X] T034 [P] [US4] File a GitHub issue "Establish whether new Outlook for Windows can be automated from another process" naming the platform, probe steps O1 to O4 and the source not retrieved (N5); record its number for T037 (FR-038, SC-009)
- [X] T035 [P] [US4] File a GitHub issue listing each source still not retrieved after T005, with its URL and reason, and the comparison of each mirror-read page with its published page; record its number for T037. If T005 retrieved and compared everything, record that instead and file nothing (FR-041, FR-043)
- [X] T036 [P] [US4] File one GitHub issue for each question this work leaves open, and record the numbers for T037: how production message IDs are minted and whether they outlive a provider restart (research.md R6; for SP-005); whether the 255-character bound on returned text holds on both applications (R3, I9); how the fixtures are loaded into a native test profile with chosen received times (R12; for SP-007 and SP-008); and any further question raised while writing sections 5 to 14 (FR-043)
- [X] T037 [US4] Write section 16 "Open questions" of `docs/decisions/02-mail.md`: one row per open question with its issue reference, including the three platform issues and the sources issue. An issue that could not be filed is listed with the reason and the full text to file, and is reported in section 17 as a skipped step. Depends on T032 to T036 (FR-038, FR-043, SC-012)

**Checkpoint**: The document is auditable and nothing is deferred inline.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: The headline, the result, the report and the final verification.

- [X] T038 Complete section 13 of `docs/decisions/02-mail.md` with the `CheckObservation` table for the synthetic contract, one row per CI platform (`linux-x86_64`, `linux-aarch64`, `macos-aarch64`, `macos-x86_64`, `windows-x86_64`, `windows-aarch64`): `observed-pass` or `observed-fail` only for a platform on which the run was actually seen, with where it was seen; `not-observed` for every other. Then write section 15 "Result": `pass` or `does-not-pass` against "deterministic and scoped", citing the checks that show each, and the sentence that the result concerns the synthetic contract and that no native behaviour was tested. Depends on T020 (FR-032, SC-002, SC-009)
- [X] T039 Write section 1 "Decision" of `docs/decisions/02-mail.md` last of the content sections: the headline result, the platforms on which the check was observed, the table with one row per native platform giving `verification`, `coverage` and one line of reason, and the answer to whether one contract can cover Apple Mail and classic Outlook, one sentence per application. It must agree with sections 9 to 11, 13 and 15 (FR-021, FR-032, FR-035)
- [X] T040 [P] Add an entry under "Unreleased" in `CHANGELOG.md` for the mail contract decision, the synthetic fixtures and the contract test, saying that no mail functionality is shipped
- [X] T041 Run every step of `specs/002-mail-contract/quickstart.md` and record each as passed, failed or not run with its output; fix every failure at its cause in the deliverables and run the step again
- [X] T042 Run the whole gate, `cargo fmt --all -- --check && cargo clippy --all-targets --all-features --locked -- -D warnings && cargo test --all-features --locked`, and `cargo build --release --locked`; confirm with `git status --short` that nothing under `src/` or `.github/` changed; record commands and actual output (SC-010)
- [X] T043 Write section 17 "Report" of `docs/decisions/02-mail.md`: changed files; commands run with their actual results, including the platform of each test run and the locked packages from T016; skipped checks with reasons (the native probes; any source not retrieved; any issue not filed; CI platforms not observed); the table answering each pass criterion of the prompt with the section that shows it; and the next decision for the maintainer. Claim no pass that was not observed (FR-042, SC-011)
- [X] T044 After the pull request's CI run has finished, read the result of the test job on each of the six platforms and update the `CheckObservation` table in section 13 and the platform list in sections 1, 15 and 17 of `docs/decisions/02-mail.md` to what was actually seen, citing the run. If the run cannot be read, leave those platforms `not-observed` and say so in section 17. A failure on any platform is fixed at its cause, and the result is not `pass` while one stands (FR-032, SC-002)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies.
- **Foundational (Phase 2)**: after Setup. Blocks all stories.
- **US1 (Phase 3)**: after Foundational.
- **US2 (Phase 4)**: T012 and T016 can start after Foundational; T013 needs section 5 (T008 to T010), because the derivation is made from the written rules.
- **US3 (Phase 5)**: after Foundational; T024 to T027 also read section 5 for the rule list, so after T008 to T010.
- **US4 (Phase 6)**: the audits after Phases 3 to 5; the issue tasks T032 to T036 any time after Phase 5.
- **Polish (Phase 7)**: after all stories. T044 after the pull request exists.

### Within Each User Story

- US2: T012, then T013, then T014; T016 independently; T017, T018, T019 in order (same file); T020, T021; then T022 and T023.
- Expected outcomes (T013, T014) are committed to the fixtures before the test is first run (T020).

### Parallel Opportunities

- T002, T003, T004 and T005 retrieve different sources and write only notes.
- T015 writes its own file and can run alongside T016 to T019.
- T032 to T036 file separate issues.
- T040 edits `CHANGELOG.md` only.
- Every other task edits `docs/decisions/02-mail.md` or `tests/mail_contract.rs`; those are sequential per file.

---

## Parallel Example: Foundational

```bash
# The four retrievals, together:
Task: "T002 Open again the Apple sources A1 to A11 and confirm AD1 to AD12"
Task: "T003 Open again the Microsoft sources M1 to M25 and confirm OD1 to OD27 and ND1 to ND4"
Task: "T004 Open again RFC 8621, RFC 8620 and the MCP Tools page and confirm JD and PD findings"
Task: "T005 Attempt each source listed as not retrieved, N1 to N8"
```

---

## Implementation Strategy

### MVP First (User Stories 1 and 2)

1. Phase 1 and Phase 2.
2. Phase 3 (US1): the contract in words.
3. Phase 4 (US2): fixtures, hand derivation, test.
4. **Stop and validate**: the prompt's pass criterion ("deterministic and scoped") concerns these two stories alone.

### Incremental Delivery

1. Add Phase 5 (US3) for the native assessment and the probe procedure.
2. Add Phase 6 (US4) to audit labels and file issues.
3. Phase 7 to write the result, the headline and the report, and to verify.

All phases land in one pull request, because a decision document with missing sections would be read as complete.

---

## Notes

- All checkboxes start unchecked.
- The per-platform hypotheses in research.md are starting points. A task that finds one wrong records the finding; it does not bend the evidence to fit.
- The expected outcomes in fixtures.md were derived at planning time with a throwaway script and by hand. T013 derives them again from the committed file; a disagreement is a finding to resolve, not something to paper over.
- Issue tasks T032 to T036 need an authenticated `gh`. In the planning environment it was not authenticated. If that is still so, the issue text is written out in full in section 16 and the step is reported as skipped, for the maintainer or the coordinating session to file.
- T044 happens after the pull request is opened and may fall to whoever owns the pull request. Until it is done, five of six platforms are `not-observed`, and the document says so.
- T044 is done for the five platforms whose jobs ran; `macos-aarch64` got no runner and stays `not-observed`.

### Implementation record (2026-12-23)

- `research.md` corrected: PD2 (the `additionalProperties: false` recommendation is for tools with no parameters) and I5 (the DASL examples show case being ignored). N3 and N8 were retrieved after all and are A12 and M26 in the decision.
- The contract gained two clarifications, with checks in C9: a limit is judged by value (`5.0` is 5), and a 256-character substring is accepted and cannot match a 255-character subject.
- T032 to T036 filed issues #13 to #21 in get2knowio/sammy.
- T030, T031 and the read-through of T041 were done by the author only.

### Review record (2026-12-23)

- Classic Outlook's coverage changed from `documented-fit` to `open`: no source documents the read-only rule.
- C9 and C12 were extended after 11 of 27 deliberate rule changes went unnoticed. All 27 are now caught.
- Contract text added to `contracts/mail-search.md`, `data-model.md` and `contracts/conformance.md` so that they say what the decision says.
- Files outside the list above were changed on request: `README.md`, `specs/prompts/SP-003-mcp-interoperability.md` and `specs/prompts/README.md`, to agree with decision 01.
