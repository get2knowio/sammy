# Contract: the readiness record

**Feature**: `specs/010-release-verification` | **Spec**: [../spec.md](../spec.md) FR-031 to FR-048 | **Research**: R3, R8, R15, R16

The implementation commits `docs/verification/readiness.md`. It is written **only from what the
entry command and the suite observed** in a run whose tree was clean, and from named CI runs. It
edits no other record under `docs/verification/` and no decision.

## `docs/verification/readiness.md`

| # | Section | Content |
| --- | --- | --- |
| 1 | Header | Feature, prompt, date (UTC), branch and commit verified, who ran it (an AI coding agent, in a Linux container; no person ran anything on a Mac or a Windows host), "all data is synthetic" |
| 2 | Outcome | **First sentence: the verdict for local synthetic use**, in the fixed form of [verdict-rules.md](./verdict-rules.md) §6, with the commit. Then one line per other area. Then, in three short lists: what blocks a release (or "nothing observed"), what was not checked, the next decision |
| 3 | Labels | The six outcomes and five evidence classes of verdict-rules.md §1 and §2, verbatim |
| 4 | Hosts and versions | `environment.txt` of the cited run, in full; one row per CI leg once recorded; "none" for a Mac with Apple Mail, a Windows host with Outlook, a real MCP client, a second account |
| 5 | Prerequisites | Specs 006, 007, 008, 009: the state found; the gaps (008, 009 not built) |
| 6 | How it was verified | The entry command; that the build directory was empty; the three independence rules and the one reused file (research R2); how the owner was driven (R4); what "independent" does not cover |
| 7 | Commands run | `commands.tsv` in full: each command, exit status, duration; test counts from `independent.txt` and `rerun.txt` |
| 8 | Verdicts | One subsection per area L, AM, OL, FED: the verdict; the rule of verdict-rules.md §6 that produced it; the rows that decided it; its scope; what would change it. One line for new Outlook |
| 9 | Blocking conditions | A table of the four (disclosure, mutation, approval reuse, execution after revocation) × the four areas: the rows, their outcomes, their evidence class |
| 10 | The claims | The ledger of research.md, one row per claim: stance, rows, evidence class, outcome for the fake provider, for Apple Mail, per platform; the command that reproduces it |
| 11 | Results by row | Every row of the scenario matrix with its outcome and class; grouped as the matrix is. Class `I`, class `R` and class `CI` in separate columns |
| 12 | The five-receipt search | What the name refers to; the request; the five identifiers observed; the two notes (the first is the instruction message; the fifth depends on labels as identifiers, #17) |
| 13 | The approved read, the denied retry, revocation | The reference scenario in words, each step with its transcript label |
| 14 | The audit trail | The audit section of the transcript; VL01 to VL04; what was counted |
| 15 | Shared identity; undisclosed tools; send | VI, VU: the names tried, the single refusal observed, the audit records |
| 16 | Instructions in mail | VT: the two texts, the probe list, the comparison's result; what it cannot show (a model misled into an allowed call) |
| 17 | The scan | `leak-scan.txt` summarized: each seeded string, the surfaces scanned, where it was allowed, the counts; the `personal-inbox` note for the example policy; that the key's value is nowhere in the record |
| 18 | Mutation | VM: what was compared; that nothing native was observed |
| 19 | Across implementations | The matrix of fake / Apple Mail / classic Outlook / paired device against the prompt's cases, each cell one outcome. Unsupported, skipped, not built and not observed in separate lists, each with reason and next test |
| 20 | Per platform | Seven rows: this container and the six CI legs; for each, the run, what ran, the result. `not observed` until the CI task records it |
| 21 | Checks shown able to fail | VX01 to VX03; BR1 to BR9 with the observed failing rows for each, and that each was reverted |
| 22 | Defects found | Each with its row, the observation, the affected areas, the proposed issue text, and whether FR-040 was used. "None" only if none |
| 23 | Residual risks | RR1 to RR9 of verdict-rules.md §9, verbatim, plus any found |
| 24 | Gaps and next tests | G1 to G12, plus any found: reason, next test, issue |
| 25 | Issues | Referenced; proposed for the maintainer to file (title and text for each NI key); none filed by this feature unless a task says so |
| 26 | Deviations from the design | Any expectation changed after the first run, with the citation; any rule of verdict-rules.md changed, with the reason |
| 27 | Skipped checks | Each with its reason |
| 28 | Changed files | Every file added or changed |
| 29 | Prompt checklist | One row per requirement and pass criterion of SP-010, with the section or row that meets it and its label |
| 30 | The next decision | The items of research.md "Assumptions the maintainer should review", in its order |

## Rules

- **No claim of a pass without a named observation.** A row is `pass` only with a test of this
  suite in the cited run, or a named CI run. A platform is "observed" only with a run on it.
- **Observed, documented and untested are never mixed.** Classes `I`, `R`, `CI`, `Doc` and
  `None` each have their own column or their own list.
- **The verdicts follow from section 11 by the written rules.** If the author believes a rule
  gives the wrong verdict, the record applies the rule and says so in section 26; it does not
  choose another verdict.
- **A run with a dirty tree is not cited.**
- **Synthetic values only**: no path of a real home directory, no real address, no key, no
  host name. Build and evidence directories are written `<build>` and `<evidence>`.
- **The record is not a release note.** It does not say Sammy is safe; it says what was observed
  and what was not.
- Decisions 01 to 03 and the records of specs 004 to 007 are not edited. A difference between
  what they say and what was observed is a finding in section 22 or 26.
- The README and `AGENTS.md` gain a pointer to the record and the entry command, and nothing
  else. No status wording in the README or `SECURITY.md` is changed, with one exception: if a
  statement in them was observed to be false, the record says so in section 22 and one task
  corrects that one statement.

## Proposed issues

The record carries, in section 25, the title and text of each of these for the maintainer to
file, after checking that no open issue covers it. This feature files none.

| Key | Title |
| --- | --- |
| NI-1 | Give the readiness suite an outside lever for in-flight revocation and audit-write failure, or accept both on in-process tests |
| NI-2 | Let the owner scope `mail.read` to named mailboxes, or state in the README that a read rule covers every bound mailbox (check #39 and #40 first) |
| NI-3 | Extend the release-claims matrix when a provider or a command is added (VO01 and VF01 fail by design) |
| NI-5 | Observe on Linux that the service opens no network socket |
| NI-D*n* | one per defect found, if any |

(NI-4 is not used: research found #13 and #66 already cover it.)
