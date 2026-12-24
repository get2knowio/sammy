# Contract: Structure of `docs/decisions/03-mcp.md`

**Feature**: `specs/003-mcp-interoperability` | **Date**: 2026-12-23

The decision document is what the maintainer and later specs (004, 005, 009) read. This contract
fixes its sections, in order, and the minimum each must contain. Vocabulary and allowed values
are in [../data-model.md](../data-model.md), part C. Section titles may be reworded; the
numbering, order and content may not be dropped. The layout follows `docs/decisions/01-trust.md`
and `02-mail.md`.

## Required sections

| # | Section | Must contain | Spec |
| --- | --- | --- | --- |
| 1 | Decision | The headline: `InteropResult` for local interoperability and the platforms on which it was observed; the SDK and revision; the local `Recommendation` and the remote `Recommendation`, each with its verdict, in separate paragraphs; the sentence that the prototype is a protocol test with a fake provider and not the enforcement architecture. | FR-031, FR-037 |
| 2 | What was read | Repository files and existing work read. The status of decisions 01 and 02 (including pending acceptance), and a table of what this document takes from each and what would change if it changed. Any prerequisite gap and what was not continued because of it. | FR-003, FR-004 |
| 3 | Evidence labels and sources | The four label definitions, and the rule that a planning observation is not `observed`. The source register: every source with URL, pin, the part read and status; every source not retrieved with URL and reason; the statement that nothing is attributed to those. | FR-039, FR-040 |
| 4 | SDK and protocol versions | The `SdkRecord`, every field labelled: exact version, registry URL and repository commit, licence, required toolchain, features enabled, revisions implemented, number of packages added, where the SDK contains `unsafe`. The revision exercised, with the specification pin. The dependency versions as locked. | FR-007, FR-009 |
| 5 | The prototype | What it consists of; what it is not (enforcement architecture, policy engine, mail provider), citing decision 01's verdict for L1; that the grant is a stand-in chosen at launch and why that is the L1 weakness; that it is outside the shipped package and what that leaves unchanged; that the probe shares no code, types or SDK with the server and how that is checked; that all data is the synthetic fixture set; the one command. | FR-001, FR-002, FR-005, FR-006, FR-012, FR-019, FR-025 |
| 6 | The mapping | Everything in [mcp-mapping.md](./mcp-mapping.md) §1 to §7: methods answered, both schemas, the order of checks, the tool-level results, the protocol-level error table, the repeated-key rule, what nothing may contain and the listed exception. Each line citing the specification text (source ID) or the exchange that shows it. | FR-010, FR-013 to FR-018, FR-021, FR-022 |
| 7 | The transcript | The table of exchanges with label, request in words, and the outcome actually captured; how it is sanitized (built from fixed inputs, canonical form, nothing masked); how it is regenerated and compared; that it contains no work data, and how that is checked. | FR-026 to FR-030 |
| 8 | What the checks show | For each of: structured result schemas; predictable errors; no work data; protocol output separate from diagnostics; discovery and invocation separately enforced; self-reported identity ignored; the provider not reached on refusal — the test that shows it and the observed result. The conformance run's count against `cases.json`. That each check was seen to fail when broken. | FR-011, FR-014, FR-016, FR-020 to FR-024, FR-029, FR-030 |
| 9 | Where the SDK could not express the contract | The failing example (`sdk-echo.txt`), reproducible by a named command; the measure taken; then the table of `ContractRevision`s (CR-1 to CR-6 or as observed), each with its exchange and the later specs it affects; what is left to SP-004 and SP-005. | FR-008, FR-018, FR-041 |
| 10 | Cross-check with a second client | The `CrossCheck` record, or that it was not run and why. The statement that it is not part of the pass. | FR-032 |
| 11 | Evidence by platform | The `CheckObservation` table, six rows. Then three separate lists: observed, documented, untested. | FR-031, FR-033, FR-039 |
| 12 | Federation: the path | One Mermaid diagram from the remote MCP client over Streamable HTTP to the mail operation on a device behind NAT, with the device's connection drawn outward and each hop labelled MCP or not MCP. The statement that nothing in it was built or run. A short walk through one call, including where the device decides. | FR-034 |
| 13 | Federation: responsibilities | One table with a row for each `Responsibility.name` (authentication split into its three hops): what MCP supplies, with source ID, or that nothing was found in the pages read; what remains Sammy's; label. Then the failure cases: remote connection lost during a call, device link lost, device offline, grant revoked during a call. | FR-035 |
| 14 | Extending a gateway or owning a broker | The two `BuildOption`s side by side for named candidates read from their own sources: cost (to build, to operate, dependencies, revision support) and security (who reads results, who can widen access, whether the device's denial stays final, how revocation takes effect, what a compromise of the middle yields). Unestablished cells marked untested. | FR-036 |
| 15 | Recommendations | Local: verdict; the SDK, revision and connection shape to build on; the adapter boundary that keeps protocol types out of the core; the evidence that would change it. Remote: verdict; whether SP-009 proceeds and on what conditions; the evidence that would change it. A table showing each is consistent with decision 01's verdicts and rules. What the revision says about per-caller tool lists (issue #9). | FR-037, FR-038 |
| 16 | Open questions | Each with a tracked issue reference; existing issues referenced, not duplicated. | FR-043 |
| 17 | Report | Changed files; commands run; actual results; skipped checks with reasons; the next decision for the maintainer. A table answering each pass criterion and instruction of the prompt with the section that shows it. | FR-042 |

## Rules for the whole document

- Every factual claim about the protocol, the SDK, a client or a gateway carries a `Claim.label`. `observed` names the command or CI run.
- Nothing is cited from a source whose status is `not-retrieved`. The federation sections cite P8, P9 and P10 only after they have been read in full at the pin.
- No real mailbox, account, address or credential appears. Quoted exchanges are copied from the committed transcript.
- No inline deferral marker. An unsettled point is an issue in section 16.
- A platform appears as passing only with an observed run.
- The words "enforces", "secure" and "verified" are not used of the prototype.
