# Specification Quality Checklist: Hosted Agents over a Public Address

**Purpose**: Validate specification completeness and quality before proceeding to planning

**Created**: 2026-12-28

**Feature**: [spec.md](../spec.md)

## Content Quality

- [x] No implementation details (languages, frameworks, APIs)
- [x] Focused on user value and business needs
- [x] Written for non-technical stakeholders
- [x] All mandatory sections completed

## Requirement Completeness

- [ ] No [NEEDS CLARIFICATION] markers remain
- [ ] Requirements are testable and unambiguous
- [x] Success criteria are measurable
- [x] Success criteria are technology-agnostic (no implementation details)
- [x] All acceptance scenarios are defined
- [x] Edge cases are identified
- [ ] Scope is clearly bounded
- [x] Dependencies and assumptions identified

## Feature Readiness

- [ ] All functional requirements have clear acceptance criteria
- [x] User scenarios cover primary flows
- [ ] Feature meets measurable outcomes defined in Success Criteria
- [x] No implementation details leak into specification

## Notes

- First iteration, 2026-12-28. **11 of 16 items pass; 5 fail, all for one reason: ten decisions
  are the maintainer's and are open.** The specification is **not ready** for `/speckit-plan`.
  It is ready for the maintainer to answer
  [decisions-for-maintainer.md](../decisions-for-maintainer.md) (step zero, then D1 to D10).
  Nothing was built or run for it.
- "No [NEEDS CLARIFICATION] markers remain": **fails, on purpose.** spec.md holds 18 markers
  naming D1 to D10 (searched for the marker text). The skill's limit of three markers, with
  informed guesses for the rest, was not applied. Each marker is a choice of scope or security
  with no safe default: where the public address comes from and who reads the traffic (D1), who
  issues sign-in (D2), whether Sammy may connect outward (D3), whether a public caller may read
  without asking (D4), approval when away (D5), lockouts (D6), a review by a person (D7), the
  constitution (D8), the first slice (D9), and whether to build now (D10). Guessing any of them
  would be deciding architecture for the maintainer, which the task forbids. The same was done
  in the first iteration of spec 012.
- "Requirements are testable and unambiguous": **fails for the marked requirements only.**
  FR-003, FR-010, FR-012, FR-014, FR-020, FR-027, FR-031, FR-032 (its last sentence), FR-033,
  FR-037, FR-041 to FR-043, FR-052 to FR-054 cannot be tested until their decision is made. The
  unmarked requirements were checked one by one and each names an observable result: the
  refusals of FR-021 to FR-026 map to User Story 2 and SC-001; default deny for public callers
  (FR-032, first sentences) to User Story 3 and SC-002; device-side revocation (FR-029) to
  SC-004; separation of limits (FR-040) to SC-005.
- "Scope is clearly bounded": **fails.** What is permanently out is stated (a tunnel or relay
  provided by Sammy, the parked relay of spec 009, approval through MCP, new tools, storing
  requests for a sleeping device). What is *in* depends on D2, D9 and D10. One requirement
  (FR-031, an authorization server inside Sammy) is deliberately left unspecified and says it
  would need a specification of its own.
- "All functional requirements have clear acceptance criteria" and "Feature meets measurable
  outcomes": **fail for the same marked requirements.** SC-006 and SC-007 state that a number or
  a set of sockets is "stated" and "held by a test"; the values come from D6 and D3.
- "No implementation details" (both items): **passes with stated exceptions.** The spec names
  OAuth, TLS, the MCP revision and "the SDK" because they are the subject of the issue and of
  decisions the maintainer already made in spec 012 (D12, D15). It names no type, function,
  module, package or file of an implementation. The token format, the key format and the choice
  of any package are left to the plan. The research names packages and files as evidence.
- "Success criteria are technology-agnostic": passes. Each is stated as what an owner or a test
  observes. SC-001 says "at least eleven" kinds of bad sign-in; the list is in User Story 2.
- "Written for non-technical stakeholders": the readers are the maintainer and an owner deciding
  whether to publish the access point, as in spec 012. The decisions document defines its terms
  in a table and is the document meant for a busy reader.
- "Dependencies and assumptions identified": passes. Three carry risk and are flagged as such:
  spec 012 is not built and this feature cannot start before it; what the maintainer's hosted
  agent product requires is unknown ("step zero"); and the SDK gives no server-side checking of
  sign-ins (research R-K, read in source, not run).
- Consistency with the constitution, checked by reading: the device makes the final decision
  (FR-005); identity only from a sign-in the device checked, never from a tunnel's or
  forwarder's header (FR-009); approval only at the owner's interface (FR-007, FR-036, FR-037);
  the core stays without dependencies and without knowledge of any agent or model runtime
  (FR-006); no `unsafe` in Sammy's code (FR-006); no shell, script, send, delete or attachment
  tool (FR-001); synthetic data only, including in the manual steps (FR-061, FR-065); nothing
  unobserved claimed (FR-064). "The device MUST NOT need a public listening port" holds in the
  letter under every route but the owner's router, and the maintainer is asked whether to reword
  it (FR-053, D8; research R-N6). The draft does not amend the constitution.
- Differences from spec 012's answers, each put to the maintainer and none assumed: separate
  rules for public callers against D7's single `remote` profile (FR-032, D4 part 1); "ask or
  deny" for a public read against D8 (FR-033, D4 part 2, recommended, not decided); a possible
  outward connection against FR-007 and D13 (FR-027, FR-052, D3); an answer to strangers that
  points to the sign-in service, against FR-014's "all refusals alike" (FR-021).
- What was retrieved for this draft and what was not is in research.md under "How to read the
  labels". In short: the four MCP authorization pages at the pinned commit were retrieved,
  including the two that spec 012's research could not; no RFC and no OAuth draft could be
  retrieved (hosts refused by the network policy, not worked around); the SDK's source was read
  locally and not run; one private network product's source was read for where TLS ends; nothing
  is known about any hosted agent product.
- No extension hooks are registered (`.specify/extensions.yml` does not exist).
  `.specify/feature.json` was not written or changed. No branch was created by this run; the
  work was done in an existing worktree on branch `014-hosted-agents`. Nothing was committed,
  pushed or filed, on instruction.
