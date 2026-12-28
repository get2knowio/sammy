# Specification Quality Checklist: Independent Safety Checks

**Purpose**: Validate specification completeness and quality before proceeding to planning

**Created**: 2026-12-28

**Feature**: [spec.md](../spec.md)

## Content Quality

- [x] No implementation details (languages, frameworks, APIs)
- [x] Focused on user value and business needs
- [x] Written for non-technical stakeholders
- [x] All mandatory sections completed

## Requirement Completeness

- [x] No [NEEDS CLARIFICATION] markers remain
- [x] Requirements are testable and unambiguous
- [x] Success criteria are measurable
- [x] Success criteria are technology-agnostic (no implementation details)
- [x] All acceptance scenarios are defined
- [x] Edge cases are identified
- [x] Scope is clearly bounded
- [x] Dependencies and assumptions identified

## Feature Readiness

- [x] All functional requirements have clear acceptance criteria
- [x] User scenarios cover primary flows
- [x] Feature meets measurable outcomes defined in Success Criteria
- [x] No implementation details leak into specification

## Notes

- Validated 2026-12-28, first iteration; re-validated after the clarification session of the same
  date and after the analysis pass (16/16 each time).
- "No implementation details": the spec names `sammy serve`, `sammy bridge`, `sammy owner`, the
  owner's `revoke`, `approve` and `reload`, the audit words (`suppressed`, `served`, `revoked`,
  `approval_answered`), the diagnostic `sammy: audit write failed`, the status 73, the claim and
  row identifiers of spec 010 (C11, C16, C25, VR07, VL08, VC05, VC09, G5, G12) and issue numbers.
  These are the product's and the release verification's own vocabulary and the subject of the
  two decisions. It says "a limit on the size of a file", "the system-call tracer" and
  "Unix-domain socket" because those are the things a reader of the record must be able to
  judge; it names no language, library, tool flag or internal type. How each is built is in
  plan.md and the contracts.
- "Written for non-technical stakeholders": the reader is the maintainer and whoever reads the
  readiness record before a release, as in specs 006 to 011.
- The clarification session had no maintainer present. Five questions were answered with the most
  defensible option and the reason for each is in the spec, so that each can be overruled. The
  two with a visible cost are the first (no lever: the C11 check is a repeated race, not one
  deterministic step) and the second (a fault that cannot be caused turns the run red and is
  recorded `not observed`).
- Analysis pass (2026-12-28) over spec.md, plan.md, tasks.md and the contracts. Findings, and
  what was done about each (all applied; none left open):
  1. FR-005 lists `service_stopped` as a placement; the first draft of row VL12 stopped at the
     second search. `contracts/outside-faults.md` §2 has the placement with its expectation.
  2. The second clarification adds a row ending, `not observed`, to a file whose contract allows
     two: `contracts/record-updates.md` U06 and U07 amend spec 010's rules and evidence contract,
     and task T007 builds the ending before any row uses it (T012, T021).
  3. FR-030 (coverage of the five commands) depends on the tracer printing argument words:
     `contracts/network-trace.md` §1 and §2 fix the string length so that each needed word is
     printed whole, and case TC09 holds a truncated word to be "not that word".
  4. SC-009 (the traced run is at most twice as slow) had no task: T033 added.
  5. FR-046 asks that #100 and #101 be told; the tasks had only the readiness record: T064
     added, for the parent session, since the comment needs the per-platform results.
  6. "Tests first" cannot mean "seen to fail" for a row against an unchanged program. tasks.md
     says what it means here: expectations into the matrix first (T004), the checkers'
     self-tests first (T017, T025), and each row shown to fail by its breakage (T035 to T042).
  7. research R14 listed seven breakages and the matrix eight: BK8 (a build feature, for VC10)
     added to R14.
  8. `contracts/record-updates.md` U01 named sections of `readiness.md` by guessed titles; they
     were checked against the file's headings and corrected (§1, §3, §5, §6, §7, §19, §25, §27,
     §29). U04 assumed an index file that does not exist; it now says so.
  9. `contracts/outside-faults.md` cited "AUD §4" for the outcomes a decision may end in; the
     table is in §6 of `audit-log.md`. Corrected.
  10. plan.md said "about eleven new tests"; the matrix has nine rows and nine tests. Corrected.
      `contracts/scenario-matrix.md` §4's count sentence was unclear and was rewritten.
  11. Row VL13 "with `--control`" expects an empty directory. The design session observed the
      empty directory only without `--control` (research E1) and the status 73 with it (E2); the
      expectation comes from the start-up contract. research E2 now says what was not looked at.
  12. Constitution: no conflict. Principle VI's "a test MUST NOT be skipped" was weighed against
      the ignored-by-default trace row (plan.md, Constitution Check): the row has no input until
      a trace exists, is run by name in two places that fail if it does not run, and is reported
      as ignored, never as passed.
  13. Coverage: every FR has at least one task; every task maps to a requirement, a success
      criterion or a gate. FR-041 and FR-022's per-platform sentences are the parent session's
      (T061, T062) and are left unchecked by design.
