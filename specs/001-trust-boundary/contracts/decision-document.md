# Contract: Structure of `docs/decisions/01-trust.md`

**Feature**: `specs/001-trust-boundary` | **Date**: 2026-12-23

The decision document is the one interface this feature exposes: later specs (002 to 010) read
it. This contract fixes its sections, in order, and the minimum each must contain. Vocabulary
and allowed values are defined in [../data-model.md](../data-model.md). Section titles may be
reworded; the numbering, order and content may not be dropped.

## Required sections

| # | Section | Must contain | Spec |
| --- | --- | --- | --- |
| 1 | Decision | The headline: for each of owner, client, device and agent, whether Sammy can enforce that identity, in which deployment, and on what proof. The three verdicts and the overall result in one short table. | FR-002 |
| 2 | What was read | The repository files and existing work read before starting. | FR-020 |
| 3 | Evidence labels and sources | The label definitions. The source register: every source with URL, published URL, status, pin, and reason if not retrieved. All three required primary sources appear, whatever their status. | FR-012, FR-013, FR-014 |
| 4 | Parties and deployments | Definitions of owner, client, device, agent. The three deployments L1, L2, F1. | FR-002, FR-015 |
| 5 | Threat model and adversaries | The untrusted model and the hostile same-user process described separately. A table with one row per adversary and one column per deployment, each cell `in` or `out` with the consequence. The local threat model stated in a sentence that the overall result refers to. | FR-009, FR-017 |
| 6 | Local flow: client-launched server (L1) | A sequence diagram from request to result. The knowledge table: one row per component, columns for owner, client, device, agent (each `yes`, `no` or `asserted-only`, with the proof accepted or `none`), and policy-file control. Points where data leaves the device, or an explicit statement that none does. | FR-003, FR-005, FR-006 |
| 7 | Local flow: owner-managed service (L2) | The same three elements for L2. | FR-003, FR-005, FR-006 |
| 8 | Comparison of L1 and L2 | A table with at least these rows: who starts the process; who can change its arguments and environment; who can read the policy files; who can write them; how the caller is identified; how an approval reaches the owner; what survives a client restart. | FR-007 |
| 9 | Federated flow (F1) | A sequence diagram showing the device opening the connection. The knowledge table with the same columns as section 6. Every point where data leaves the device, what data, and who receives it. | FR-004, FR-005, FR-006 |
| 10 | Scenarios | A matrix: five rows (launch arguments, shared connector, offline device, revoked grant including a call in progress, subject containing instructions) by three deployments. Each applicable cell gives the outcome and the control responsible; a non-applicable cell says so and why. Below it, a second table with the six boundary conditions of FR-025, to the same standard. | FR-008, FR-025 |
| 11 | What Sammy does not prevent | What independent shell or desktop access bypasses. No wording that implies Sammy stops it. | FR-010 |
| 12 | Identity rules | One row for each of FR-011 (a) to (h), pointing to where the document satisfies it. | FR-011 |
| 13 | Decision tables | One table per deployment: verdict (exactly one of `proceed`, `revise`, `stop`), basis with claim labels, required change if `revise`, and the evidence that would change the verdict. The F1 table does not cite the local verdicts. | FR-015, FR-016, FR-018, FR-019 |
| 14 | Overall result | `pass` or `does-not-pass`, judged only against the local threat model in section 5, with what is missing if it does not pass. A sentence stating that no access-control behaviour was tested by this document. | FR-017 |
| 15 | Open questions | Each with a tracked issue reference. | FR-024 |
| 16 | Report | Changed files; commands run; actual results; skipped checks with reasons; the next decision. | FR-023 |

## Rules that apply to the whole document

1. Every factual claim about behaviour outside this repository carries one label from
   `Claim.label`. A `documented` claim cites a source ID that resolves, in section 3, to a URL
   whose status is not `not-retrieved`.
2. A table cell is never blank. "Does not know", "none" and "not applicable" are written out.
3. Examples use synthetic data: reserved example domains, invented names, placeholder
   identifiers. No real address, account, message content, token or key appears.
4. No inline deferral marker (to do, to be decided, fix later) appears. Unsettled points go in
   section 15 with an issue.
5. The document proposes no shell, generic script, send, delete or attachment tool.
6. A verdict of `proceed` is not supported only by `untested` claims or by a `not-retrieved`
   source.
7. Wording about a vendor product never says or implies that its behaviour was observed.

## Consumers

| Consumer | What it relies on |
| --- | --- |
| SP-003 MCP interoperability | Sections 6 to 8 and the L1/L2 verdicts, to know which local arrangement to test. |
| SP-004 Policy engine | Sections 5, 10 and 12, for the caller identity the policy keys on and the shared least-privilege rule. |
| SP-006 Approvals, revocation, audit | Sections 8 and 10 (approval channel, revoked grant). |
| SP-009 Paired remote device | Section 9 and the F1 decision table; it proceeds only if that verdict allows. |
| SP-010 Release verification | Sections 11, 14 and 16, to check release claims against stated limits. |
