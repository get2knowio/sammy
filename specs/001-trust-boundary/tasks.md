---

description: "Task list for the trust boundary decision document"
---

# Tasks: Validate the Trust Boundary

**Input**: Design documents from `/specs/001-trust-boundary/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/decision-document.md, quickstart.md

**Tests**: No automated tests. The spec requests none and nothing executable is built. Verification is the reviewer checklist in `specs/001-trust-boundary/quickstart.md`, run in the final phase.

**Organization**: Tasks are grouped by user story. Every story writes sections of the same file, `docs/decisions/01-trust.md`, so stories are independently reviewable but not independently mergeable, and few tasks can run in parallel.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (no dependency on an incomplete task, and no edit to the same file as a concurrent task)
- **[Story]**: Which user story this task belongs to (US1 to US4)
- Each description names the file it changes

## Path Conventions

- The deliverable: `docs/decisions/01-trust.md` ("the document" below). Section numbers are those of `specs/001-trust-boundary/contracts/decision-document.md` ("the contract").
- Allowed values such as `Claim.label` are defined in `specs/001-trust-boundary/data-model.md`.
- Source IDs (S1 to S7, N1 to N5) and finding IDs (M1 to M10, O1 to O13, I1 to I9) are those of `specs/001-trust-boundary/research.md`.

## Rules for every task

- Synthetic data only. Do not open a mail application, an account or a credential store. Do not install or sign in to any vendor product.
- Label every claim about behaviour outside this repository with a value of `Claim.label` (data-model.md). Never describe a vendor product's behaviour as observed.
- A source that cannot be opened is recorded with `Source.status` `not-retrieved`. Do not write what it says from memory.
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (T034, T035).
- Change no file other than `docs/decisions/01-trust.md`, `CHANGELOG.md` and the checkboxes in this file.

---

## Phase 1: Setup

**Purpose**: Read what exists and create the document skeleton.

- [X] T001 Read `AGENTS.md`, `README.md`, `SECURITY.md`, `CONTRIBUTING.md`, `.specify/memory/constitution.md`, `specs/prompts/SP-001-trust-boundary.md`, `specs/prompts/README.md` and every file in `specs/001-trust-boundary/`; then create `docs/decisions/01-trust.md` with the sixteen section headings of the contract in order, and fill section 2 "What was read" with the list of files read (FR-020)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Gather and pin the sources, and fix the vocabulary every later section uses.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete. A retrieval that fails is recorded as a gap; work that does not depend on it continues (FR-022).

- [X] T002 [P] Retrieve the MCP specification pages "Authorization" and "Transports" at revision `2025-11-25`, the previous revision's "Authorization" for comparison, and the "Security Best Practices" page that the authorization page links (research.md N4); record for each the URL fetched, the commit or retrieval date, and confirm or correct findings M1 to M10 against the text read. Keep notes for T006; do not edit the document yet
- [X] T003 [P] Attempt to open the published pages for S1 to S7 at `modelcontextprotocol.io` and `docs.openclaw.ai` and compare each with the repository text read; record per page "matches", "differs" with the difference, or "not retrieved in this run" with the reason (research.md N3). Keep notes for T006
- [X] T004 [P] Attempt to open the Grok Bot local-execution documentation at `https://docs.grok.com/grok-bot/security/approvals-and-auto-review#local-execution` and the mobile capabilities page at `https://docs.grok.com/grok-bot/mobile`; if opened, extract what they document about delegating work to a desktop, who approves, what identity is used and what is left unspecified about the wire protocol; if not, record "not retrieved in this run" with the URL and reason and attribute nothing to them (FR-014, research.md N1, N2). Keep notes for T006
- [X] T005 [P] Retrieve the OpenClaw pages "Gateway protocol handshake", "Gateway protocol auth", "Run a node host" and "Node pairing", and the exec approvals page they link (research.md N5); record URL and commit for each and confirm or correct findings O1 to O13 and silences I6 to I9 against the text read. Keep notes for T006
- [X] T006 Record every retrieval that failed in T002 to T005 as a gap, and list which later tasks depend on it and which do not (FR-022); then write section 3 "Evidence labels and sources" of `docs/decisions/01-trust.md`: the label definitions using exactly the values of `Claim.label` (data-model.md), and the source register with one row per source giving title, URL fetched, published URL, `Source.status` (data-model.md), pin, role, and reason when `not-retrieved`. All three required primary sources appear whatever their status (FR-012, FR-013, FR-014). Depends on T002 to T005
- [X] T007 Write section 4 "Parties and deployments" of `docs/decisions/01-trust.md`: definitions of owner, client, device and agent, and of the three deployments L1, L2 and F1 (FR-002, FR-015; data-model.md Party, Deployment)
- [X] T008 Write the adversary definitions in section 5 "Threat model and adversaries" of `docs/decisions/01-trust.md`: `untrusted-model`, `same-user-process` and `independent-access`, each with what it can do, the first two defined so that they cannot be confused (FR-009; data-model.md Adversary). The per-deployment scope table is filled in T016 and T021

**Checkpoint**: Sources are pinned or recorded as gaps, and the vocabulary is fixed. Story work can begin.

---

## Phase 3: User Story 1 - Decide whether the local design can be relied on (Priority: P1) 🎯 MVP

**Goal**: The local flows, the L1/L2 comparison, the local scenarios, the local verdicts and the overall result.

**Independent Test**: A reader new to the project can state, from sections 5 to 8, 10, 13 and 14 alone, whose identity local Sammy enforces, what a client that edits its launch arguments can change, and whether the local design passes.

### Implementation for User Story 1

- [X] T009 [US1] Draw the L1 message flow in section 6 of `docs/decisions/01-trust.md` as a Mermaid `sequenceDiagram`: MCP client launches the server over stdio, request, policy decision, adapter call, filtered result; cite M2 and M3 for the transport facts (FR-003)
- [X] T010 [US1] Write the L1 knowledge table in section 6 of `docs/decisions/01-trust.md`: one row per component, a cell for each of owner, client, device and agent holding a value of `ComponentKnowledge.knows` (data-model.md) and the proof accepted or `none`, plus who can read and write the policy files; no blank cell (FR-005, SC-002)
- [X] T011 [US1] Draw the L2 message flow and write its knowledge table in section 7 of `docs/decisions/01-trust.md`, to the same standard as T009 and T010: the client's stdio process as a relay, the owner-managed service behind restricted local IPC, the policy store and the owner approval interface outside the client's reach (FR-003, FR-005)
- [X] T012 [US1] For L1 and L2, add to sections 6 and 7 of `docs/decisions/01-trust.md` every point at which data leaves the device, what data and who receives it, or the explicit statement that none leaves Sammy's side of the flow and what the client then does with the result (FR-006; data-model.md DataEgress)
- [X] T013 [US1] Write section 8 "Comparison of L1 and L2" of `docs/decisions/01-trust.md` as a table with at least the seven rows the contract lists: who starts the process, who can change its arguments and environment, who can read the policy files, who can write them, how the caller is identified, how an approval reaches the owner, what survives a client restart (FR-007); state for each arrangement whether the approval channel is owner-only and separate from the MCP connection (FR-011g)
- [X] T014 [US1] Write the `launch-args` row for L1 and L2 in section 10 "Scenarios" of `docs/decisions/01-trust.md`: what a client that edits its own launch arguments can alter in each, whether the owner's policy survives, and the control responsible (FR-008a; data-model.md ScenarioOutcome)
- [X] T015 [US1] Write the `shared-connector` row for L1 and L2 in section 10 of `docs/decisions/01-trust.md`: whether two bots behind one connector can be told apart, and where they cannot, that they share one least-privilege profile or are denied; a model-supplied name selects nothing (FR-008b, FR-011b, FR-011c)
- [X] T016 [US1] State the local threat model in one sentence in section 5 of `docs/decisions/01-trust.md`, and fill the L1 and L2 columns of the scope table for `untrusted-model` with `ThreatScope.scope` `in` (data-model.md) and its consequence (FR-017)
- [X] T017 [US1] Write section 12 "Identity rules" of `docs/decisions/01-trust.md`: one row for each of FR-011 (a), (b), (c), (e), (f), (g) and (h), pointing to the section where the local design satisfies it, and for (e) and (h) writing the analysis there if no earlier section holds it: listing and calling a tool are decided separately, and an unknown caller, unknown operation or invalid policy is denied with explicit deny taking precedence; row (d) is added in T030
- [X] T018 [US1] Write the L1 decision table in section 13 of `docs/decisions/01-trust.md`: one value of `Verdict.value` (data-model.md), the basis with claim labels, the required change if `revise`, and at least one piece of evidence that would change the verdict; test hypothesis R6-L1 from research.md rather than assuming it (FR-015, FR-016, FR-019)
- [X] T019 [US1] Write the L2 decision table in section 13 of `docs/decisions/01-trust.md` to the same standard, testing hypothesis R6-L2; operating-system claims about restricted local IPC and peer identity are labelled `inferred` or `untested` and named as evidence to obtain (FR-015, FR-016, FR-019)
- [X] T020 [US1] Write section 14 "Overall result" of `docs/decisions/01-trust.md`: `OverallResult.value` (data-model.md) judged only against the local threat model stated in T016, what is missing if it does not pass, and the sentence that no access-control behaviour was tested by this document (FR-017)

**Checkpoint**: The local decision is complete and reviewable on its own.

---

## Phase 4: User Story 2 - Know the limits honestly (Priority: P1)

**Goal**: The adversaries kept apart, the bypass stated, and the two scenarios about untrusted text and revocation for the local deployments.

**Independent Test**: A reader can list, from sections 5, 10 and 11 alone, the actions that bypass Sammy and the adversaries each deployment does and does not defend against.

### Implementation for User Story 2

- [X] T021 [US2] Complete the scope table in section 5 of `docs/decisions/01-trust.md` for `same-user-process` and `independent-access` across L1, L2 and F1: each cell a value of `ThreatScope.scope` (data-model.md) with the consequence, and a paragraph separating what an untrusted model can do from what a hostile process running as the same OS user can do (FR-009)
- [X] T022 [US2] Write section 11 "What Sammy does not prevent" of `docs/decisions/01-trust.md`: what an agent with independent shell or desktop access bypasses (the mail application, its data files, the policy files, the approval interface, as applicable per deployment), in wording that never implies Sammy stops it (FR-010)
- [X] T023 [US2] Write the `subject-instructions` row for L1, L2 and F1 in section 10 of `docs/decisions/01-trust.md`: text returned by a provider is untrusted data that cannot authorize an action; name the control that holds (authorization depends only on verified identity and policy) and what it does not stop (the model being misled into making a call the policy already allows) (FR-008e)
- [X] T024 [US2] Write the `revoked-grant` row for L1 and L2 in section 10 of `docs/decisions/01-trust.md`: where and when revocation takes effect, including a call already in progress, who can revoke, and that an approval is bound to the exact request and rechecked for revocation immediately before execution (FR-008d, FR-011g)
- [X] T025 [US2] Write the boundary-conditions table for L1 and L2 below the matrix in section 10 of `docs/decisions/01-trust.md`: a call to a tool never advertised to the caller; policy files the requesting process can write; the owner-managed service not running, or its local IPC endpoint not restrictable on a given operating system (denied or unsupported, never an assumed restriction); two OS users sharing one device (FR-025)

**Checkpoint**: The limits are stated for the local design; with Phase 3 this is everything the overall result depends on.

---

## Phase 5: User Story 3 - Decide whether federation is worth prototyping (Priority: P2)

**Goal**: The federated flow and an independent verdict for F1.

**Independent Test**: A reader can say, from section 9, the F1 cells of sections 5 and 10, and the F1 decision table alone, whether federation is proceed, revise or stop and what evidence would move it, without reading the local verdicts.

### Implementation for User Story 3

- [X] T026 [US3] Draw the F1 message flow in section 9 of `docs/decisions/01-trust.md` as a Mermaid `sequenceDiagram`: the device opens the connection to the gateway and proves its identity, the remote client calls the gateway, the gateway relays, the device decides, the result returns; cite O1, O2 and O12 for what the OpenClaw handshake documents and mark the rest `inferred` (FR-004)
- [X] T027 [US3] Write the F1 knowledge table in section 9 of `docs/decisions/01-trust.md` with the same columns as T010, using `asserted-only` wherever the device is told an identity by the gateway that it cannot verify itself; then list every point where data leaves the device, what data and who receives it (FR-005, FR-006; data-model.md ComponentKnowledge.knows, DataEgress)
- [X] T028 [US3] Write the `revoked-grant` cell for F1 in section 10 of `docs/decisions/01-trust.md`: how revocation reaches a device with an open connection, a device that was away, and a call in progress; cite O10 and O11 and state the silence I8 as a gap (FR-008d)
- [X] T029 [US3] Write the `offline-device` row in section 10 of `docs/decisions/01-trust.md`: what the gateway may and may not do on the device's behalf while it is away, whether anything may be queued, replayed or answered for it and with what freshness check on reconnection, and that local work continues with the gateway down; mark the row not applicable to L1 and L2 with the reason (FR-008c)
- [X] T030 [US3] Write the F1 cells of the `launch-args` and `shared-connector` rows in section 10, and add row (d) to section 12, of `docs/decisions/01-trust.md`: a gateway may narrow access but cannot override a device denial, citing O6 and O7 as documented precedent and I7 as the gap; then add the F1 boundary conditions to the table T025 starts: a device that loses its gateway connection during a remote call, one owner with two devices, and a call to a tool never advertised to the remote caller (FR-008a, FR-008b, FR-011d, FR-025)
- [X] T031 [US3] Write the F1 decision table in section 13 of `docs/decisions/01-trust.md`: one value of `Verdict.value` (data-model.md), basis, required change if `revise`, and evidence that would change it, reached without citing the L1 or L2 verdict; test hypothesis R6-F1; do not give `proceed` if the only support is `untested` or a `not-retrieved` source (FR-015, FR-016, FR-018, FR-019)

**Checkpoint**: Federation has its own verdict.

---

## Phase 6: User Story 4 - Check every claim against its source (Priority: P2)

**Goal**: Every claim is labelled and traceable, and every open point is a tracked issue.

**Independent Test**: Pick any five factual claims; each has a label, and each documented one leads to a URL in section 3.

### Implementation for User Story 4

- [X] T032 [US4] Audit every factual claim about external behaviour in `docs/decisions/01-trust.md`: each carries one value of `Claim.label` (data-model.md), each `documented` claim cites a source ID that resolves to a URL in section 3, and no vendor behaviour is labelled `observed`; fix what fails (FR-013, SC-004)
- [X] T033 [US4] Audit section 3 of `docs/decisions/01-trust.md` against the final state of retrieval: every `Source.status` (data-model.md) is current, each `not-retrieved` source has a reason, no claim anywhere cites a `not-retrieved` source as documented, and any search summary or copy of unknown provenance is labelled secondary (FR-014)
- [X] T034 [US4] For each required primary source still `not-retrieved` after T003 and T004, file a GitHub issue in `get2knowio/sammy` titled for that source, stating the URL, the reason, and which verdict it could change; if the tooling to file it is unavailable, report that as a skipped check with the issue text ready, and do not invent an issue number (FR-024)
- [X] T035 [US4] File a GitHub issue in `get2knowio/sammy` for each open question the document cannot settle, at least: whether restricted local IPC can identify a peer unforgeably on Linux, macOS and Windows; how revocation reaches a call in progress over a device link; then write section 15 "Open questions" of `docs/decisions/01-trust.md` with each question and its issue reference (FR-024, SC-010)

**Checkpoint**: The document can be checked claim by claim.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: The headline, the report, and the final verification.

- [X] T036 Write section 1 "Decision" of `docs/decisions/01-trust.md`: for each of owner, client, device and agent, whether Sammy can enforce that identity, in which deployment and on what proof; then the three verdicts and the overall result in one short table, consistent with sections 13 and 14 (FR-002, SC-001)
- [X] T037 [P] Add one entry under "Unreleased" in `CHANGELOG.md` noting the trust boundary decision document
- [X] T038 Run steps 1 to 4 and 6 of `specs/001-trust-boundary/quickstart.md` and keep each command's actual output; fix any failure in `docs/decisions/01-trust.md` and re-run; step 6 is the repository gate `cargo fmt --all -- --check && cargo clippy --all-targets --all-features --locked -- -D warnings && cargo test --all-features --locked`
- [X] T039 Do the read-through in step 5 of `specs/001-trust-boundary/quickstart.md` against SC-001 to SC-010 and the seven whole-document rules of the contract, including the synthetic-data check (FR-021, SC-007) and the check that no tool, adapter, dependency or product code was added (FR-001, SC-009)
- [X] T040 Final verification against the pass criteria of `specs/prompts/SP-001-trust-boundary.md`, each answered yes or no with the section that shows it: (1) the local design has an enforceable owner-controlled policy for its stated threat model, or the document says it does not pass; (2) where identity cannot be verified, a shared least-privilege profile or deny is specified; (3) a model-supplied name cannot select privileges; (4) federation is evaluated independently; (5) the local flow (for L1 and for L2) and the federated flow are drawn and mark owner, client, device, agent, proof, data egress and policy-file control; (6) the client-launched and owner-managed arrangements are compared; (7) all five scenarios, the two separated adversaries, the independent-access bypass and the six boundary conditions are covered; (8) the three named primary sources are cited by URL or recorded as not retrieved, with documented separated from inferred; (9) each deployment has a decision table with a verdict and the evidence to change it; (10) no unobserved pass is claimed
- [X] T041 Write section 16 "Report" of `docs/decisions/01-trust.md`: changed files, commands run, actual results from T038 to T040, skipped checks each with its reason (including any source not retrieved and any issue not filed), and the next decision for the maintainer (FR-023, SC-008). Run last, and re-run the blank-cell and deferral checks of quickstart step 4 afterwards

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Setup. Blocks all stories. T006 depends on T002 to T005.
- **User Story 1 (Phase 3)**: Depends on Foundational.
- **User Story 2 (Phase 4)**: Depends on Foundational. T021 extends the table T016 starts; T024 extends the matrix T014 starts. T025 adds the boundary-conditions table.
- **User Story 3 (Phase 5)**: Depends on Foundational. T030 adds a row to the table T017 creates. Its verdict (T031) must not depend on T018 to T020.
- **User Story 4 (Phase 6)**: Depends on Phases 3 to 5, because it audits what they wrote.
- **Polish (Phase 7)**: Depends on all stories. T041 is last.

### User Story Dependencies

- **US1 (P1)**: Independent of other stories in content.
- **US2 (P1)**: Independent in content; shares sections 5 and 10 with US1.
- **US3 (P2)**: Independent in content and, by FR-018, in its verdict; shares sections 5, 10 and 12.
- **US4 (P2)**: Audits US1 to US3.

### Within Each User Story

- Flow diagram before its knowledge table; both before the scenarios that refer to them.
- Scenarios and threat scope before the decision table that rests on them.
- Local decision tables before the overall result.

### Parallel Opportunities

- T002, T003, T004 and T005 retrieve different sources and write only notes, so they can run in parallel.
- T037 edits `CHANGELOG.md` only and can run alongside any Phase 7 task.
- Every other task edits `docs/decisions/01-trust.md`. They are sequential unless the editors coordinate by section.

---

## Parallel Example: Foundational

```bash
# The four retrievals, together:
Task: "T002 Retrieve the MCP authorization, transports and security best practices pages"
Task: "T003 Attempt the published pages and compare with the repository text"
Task: "T004 Attempt the Grok Bot local-execution and mobile pages"
Task: "T005 Retrieve the OpenClaw handshake, auth, node-host, pairing and exec approvals pages"
```

---

## Implementation Strategy

### MVP First (User Stories 1 and 2)

1. Phase 1 and Phase 2.
2. Phase 3 (US1): the local decision.
3. Phase 4 (US2): its limits. US1 and US2 are both P1; the overall result is only honest with both.
4. **Stop and validate**: the prompt's pass condition concerns the local design alone, so the document could be reviewed here.

### Incremental Delivery

1. Add Phase 5 (US3) for the independent federation verdict.
2. Add Phase 6 (US4) to audit labels and file issues.
3. Phase 7 to write the headline and the report and to verify.

All phases land in one pull request, because a decision document with missing sections would be read as complete.

---

## Notes

- All checkboxes start unchecked.
- **Correction (2026-12-23)**: T002 names MCP revision `2025-11-25` because planning took it for the newest. The newest is `2026-07-28`, which was also retrieved and is the authority used. T030 calls O6 and O7 a precedent for a device denial that stands; the exec approvals and trust-model pages show they are not (research.md, R2 and I7). The decision document follows the corrected findings and adds source IDs S8 to S19.
- **Correction (2026-12-23)**: Review edited `research.md`, `quickstart.md` and this file beyond the checkboxes, which the "Change no file other than" rule above did not foresee.
- A task that cannot be completed (a source that will not open, an issue that cannot be filed) is reported in section 16 as a skipped check with its reason. It is never marked done on the strength of an assumption.
- Hypotheses R6 in research.md are starting points. A task that finds one wrong records the finding; it does not bend the evidence to fit.
