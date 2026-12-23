# Contract: Structure of `docs/decisions/02-mail.md`

**Feature**: `specs/002-mail-contract` | **Date**: 2026-12-23

The decision document is what later specs (003 to 010) read. This contract fixes its sections,
in order, and the minimum each must contain. Vocabulary and allowed values are in
[../data-model.md](../data-model.md), part C. Section titles may be reworded; the numbering,
order and content may not be dropped. The layout follows `docs/decisions/01-trust.md`.

## Required sections

| # | Section | Must contain | Spec |
| --- | --- | --- | --- |
| 1 | Decision | The headline: whether the mail contract passes (`ContractResult`), and on which platforms the check was observed. One table with a row for each of Apple Mail, classic Outlook and new Outlook giving `verification`, `coverage` and one line of reason. The answer to "can one contract cover Apple Mail and classic Outlook?" in one sentence per application. | FR-021, FR-032, FR-035 |
| 2 | What was read | Repository files and existing work read. The status of the prerequisite `docs/decisions/01-trust.md`, including that its acceptance is pending if so, and a table of what this document takes from it and what would change if it changed. | FR-003, FR-004, FR-020 |
| 3 | Evidence labels and sources | The four label definitions. The source register: every source with title, URL read, published URL, status, pin or retrieval date, and role; every source not retrieved with URL and reason. The statement that nothing is attributed to a source not retrieved and that no search summary was used as evidence. | FR-040, FR-041 |
| 4 | Vocabulary | Each contract term (mailbox alias, account, mailbox, message ID, received time, subject substring, limit, unread, search, read, send) beside its nearest JMAP term, with the differences. The statement that the comparison is for vocabulary only, and that Sammy does not implement JMAP and contacts no mail server. | FR-039 |
| 5 | The `mail.search` contract | Everything in [mail-search.md](./mail-search.md), sections 1 to 8: request, scope, matching, order and limit, read-only, result fields with the time format and length bounds, message ID and its lifetime, errors. | FR-006 to FR-017 |
| 6 | The `MailProvider` contract | The illustrative Rust shape, marked as not compiled; the five rules it carries; the consistency table with the trust decision; what is left to SP-003, SP-004 and SP-005. | FR-018, FR-019, FR-020 |
| 7 | Fixtures and expected results | The message inventory as a table; how it meets each item of the prompt's list; the five-result search with its expected ordered IDs and the derivation by hand, step by step; the table of all recorded cases; how to run the check. | FR-022 to FR-026 |
| 8 | The automated check | What it checks (the IDs C1 to C13), that the evaluator is a test oracle and not the provider, and what a pass does and does not show. | FR-027 to FR-031 |
| 9 | Apple Mail on macOS | Versions and interface the documentation covers; consent requirements; the four native questions, each with an answer and a label; a table with one row per contract rule saying how Mail would satisfy it or why that is unknown, each labelled; the conclusion for this application. | FR-021, FR-033, FR-034 |
| 10 | Classic Outlook on Windows | The same elements as section 9. | FR-021, FR-033, FR-034 |
| 11 | New Outlook on Windows | Its own assessment and conclusion. Not written as a variant of section 10. | FR-035 |
| 12 | Unsupported cases | A table of every case a platform cannot support within the contract, each with the outcome `unsupported` (or the other error that applies), and the statement that no cloud service or other route is used instead. | FR-019, FR-036 |
| 13 | Evidence by platform | For each of the three platforms, three separate lists: observed, documented, untested. Then the `CheckObservation` table for the synthetic contract, one row per CI platform. | FR-032, FR-040, SC-006 |
| 14 | Native probe procedure | Everything in [native-probe.md](./native-probe.md): preconditions, stop conditions, what a probe must never do, and the step tables for the three platforms. The statement that nothing was run, or the probe record if something was. | FR-005, FR-037 |
| 15 | Result | `pass` or `does-not-pass` against the criterion "deterministic and scoped", citing the checks that show each. A sentence saying the result concerns the synthetic contract and that no native behaviour was tested, unless a probe was run. | FR-032 |
| 16 | Open questions | Each with a tracked issue reference, including one per unverified platform and one for the sources not retrieved. | FR-038, FR-041, FR-043 |
| 17 | Report | Changed files; commands run; actual results; skipped checks with reasons; the next decision for the maintainer. A table answering each pass criterion of the prompt with the section that shows it. | FR-042 |

## Rules that apply to the whole document

1. Every factual claim about a mail application, an operating system or a protocol carries one
   label from `Claim.label`. A `documented` claim cites a source ID that resolves, in section 3,
   to a URL whose status is not `not-retrieved`.
2. A table cell is never blank. "Unknown", "none" and "not applicable" are written out.
3. All examples are synthetic: reserved example domains, sender names that say they are
   fixtures, placeholder identifiers. No real address, account, message content, token or key
   appears.
4. No inline deferral marker (to do, to be decided, fix later) appears. Unsettled points go in
   section 16 with an issue.
5. The document proposes no shell, generic script, send, delete, move or attachment tool, and no
   cloud route to mail.
6. No platform is given `verification: verified` without a probe record in section 14. No
   `CheckObservation` is `observed-pass` without the command and its output being recorded in
   section 17.
7. Wording about a mail application never says or implies that its behaviour was observed unless
   a probe record shows it.
8. The contract text in section 5 and the fixtures agree: every rule in section 5 is exercised by
   a recorded case or a check, and section 7 lists which.

## Consumers

| Consumer | What it relies on |
| --- | --- |
| SP-003 MCP interoperability | Sections 5 and 6, for the tool's schema in interoperability tests. |
| SP-004 Policy engine | Sections 5 and 6: what a rule about `mail.search` refers to; that policy denial precedes and is separate from provider errors. |
| SP-005 First local MCP search | Sections 5 to 8 and `fixtures/mail/`: the fake provider reproduces every recorded case. |
| SP-007 macOS mail search | Sections 9, 12, 13 and 14. |
| SP-008 Windows mail search | Sections 10, 11, 12, 13 and 14. |
| SP-010 Release verification | Sections 1, 13, 15 and 17, to check release claims against what was observed. |
