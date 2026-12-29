# Specification Quality Checklist: Owner Scope

**Purpose**: Validate specification completeness and quality before proceeding to planning

**Created**: 2026-12-29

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

- First iteration, 2026-12-29. 15 of 16 items pass, three of them with an exception written
  down below. One failed on purpose.
- Second iteration, 2026-12-29, after the maintainer's answers: 16 of 16 pass. The specification is ready for `/speckit-plan`.
  Nothing was built or run for it.
- "No [NEEDS CLARIFICATION] markers remain": passes since 2026-12-29, when the maintainer answered all fourteen decisions. One smaller question (a policy that binds a mailbox outside its owner scope) is left to the plan.
  Each names one of the fourteen decisions of [options.md](../options.md) (decisions 1 to 14),
  and every decision is named by at least one marker. They are the maintainer's choices and were
  not guessed. The Spec Kit skill's limit of three markers is exceeded deliberately, as spec 012
  did in its first iteration, because the task was to lay the choices out, not to make them. One
  edge case (a policy that binds a mailbox outside the scope) is marked as following from
  decision 1 and the plan.
- "No implementation details" (both items): **passes with one deliberate exception.** User
  Stories 5 and 6 and FR-051 to FR-055 name Apple Mail, a mailbox, a flag colour and "the fixed
  script", and FR-053 names the script's allow-list. They are there because the script is a
  reviewed security artefact of this product (spec 007) and "does the script change" is the
  owner-visible cost that separates the options. No type, function, module or file of the code
  is named in the spec; those are in options.md, in the table of what changes.
- "Success criteria are technology-agnostic": **passes with the same exception.** SC-009 and
  SC-010 name the policy core's dependency count and the fixed script, because "the core stays
  independent" and "the unverified script is not touched in the first step" are outcomes the
  maintainer set as rules and cannot be measured without naming them.
- "Requirements are testable and unambiguous": passes for what is not awaiting a decision. The
  non-leak properties each have a requirement and a measurable criterion: content (FR-024,
  SC-003), read by identifier (FR-021, SC-004), approval (FR-022, SC-005), counts (FR-024),
  errors (FR-025), a marker removed (FR-023, User Story 2 scenarios 3 and 4), fail closed
  (FR-031, FR-032, FR-035, SC-006, SC-007), no widening (FR-003, SC-008). Timing is **not**
  claimed as a non-leak: FR-052 requires the documentation to say what it reveals.
- "Written for non-technical stakeholders": the reader is the maintainer and an owner, as in
  specs 006 to 012. Terms (owner scope, marker, container, mark, in scope, fail closed) are
  defined in the Overview; IMAP, flag, Smart Mailbox and `whose` clause are defined in
  research.md §1.
- "Dependencies and assumptions identified": passes. Every assumption about Apple Mail is
  flagged as unobserved. Two carry the most risk: that a server-side mailbox is addressable by
  today's script (the script has never run against Mail), and that flag colours have stable,
  readable numbers that survive the owner's mail server.
- "Scope is clearly bounded": passes. "Out of Scope" lists each deferred item, and FR-075
  requires each to be a tracked issue. **No issue was filed in this run, on instruction.**
- Consistency with the constitution, checked by reading:
  - Principle I (the owner decides, on the device): the scope is the owner's, in the policy, and
    no caller can widen it (FR-003, FR-011). One tension is stated in research.md §7.1: a read
    of an out-of-scope identifier reaches the provider, because only the provider can know. The
    request is allowed and the item is absent for the caller; the "never reaches a provider"
    rule and its spy tests still hold for refused calls (FR-031).
  - Principle III (narrow capabilities): no tool, no argument, nothing that sets a marker
    (FR-001, FR-002).
  - Principle IV (independent core): FR-004, FR-060, SC-009. "A platform that cannot enforce the
    approved scope reports unsupported rather than approximating it" is the basis of FR-031.
  - Principle V (untrusted data, private data out of logs): FR-024, FR-027, FR-043.
  - Principle VI (evidence over claims): FR-072 to FR-074, SC-013.
  - "No mutation by reads": FR-002, FR-055.
- Consistency with earlier specs, checked by reading:
  - Spec 007's allow-list forbids the word `whose` and fixes the sequence of requests. The first
    step does not touch the script (SC-010). A flag colour changes rules 2, 10, 11 and 12 and
    the contract, deliberately (FR-053).
  - Spec 011 (FR-018) required that the audit record's members and format version not change.
    Decision 8 exists because of that.
  - Spec 006's read contract already makes a read in another mailbox indistinguishable from a
    missing message; FR-021 extends the same answer to an unmarked message.
  - Spec 012's remote profile is unaffected unless decision 6 chooses a scope per profile.
- No extension hooks are registered (`.specify/extensions.yml` does not exist).
  `.specify/feature.json` was not written or changed. Nothing was committed.
