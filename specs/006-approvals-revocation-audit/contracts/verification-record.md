# Contract: the verification record

**Feature**: `specs/006-approvals-revocation-audit` | **Spec**: [../spec.md](../spec.md) FR-053 to FR-058 | **Research**: R19, R22, R23

The implementation commits `docs/verification/approvals.md`, regenerates
`docs/verification/policy-matrix.md` and `experiments/mcp/transcripts/sammy-local.txt` by their
own tests, and edits neither `docs/verification/policy.md` nor `local-mcp.md`.

## `docs/verification/approvals.md`

| Section | Content |
| --- | --- |
| Outcome | One paragraph against the prompt's four pass criteria, **per platform group**: where each was observed in process; where it was observed against the compiled service; where the served path is unsupported; where nothing was observed. Each claim carries its label |
| Labels | observed (command and platform, or CI run), documented, inferred, untested |
| Prerequisites | The table of research.md with the status found at implementation, and gaps |
| Changed files | Every file added or changed, grouped by package |
| Commands run | Each command, where it ran, its actual result (exit status, test counts) |
| Platforms | Six rows. For each: the gate; the in-process checks (core, approvals, revocation, audit, owner); the served path (`observed` with the run named, `unsupported` with the observed report named, or `not observed`); the independent client's run |
| Minimum toolchain | Whether 1.85 was run locally, what the `msrv` job ran, that the declared minimum did not change |
| `mail.read` | The contract in brief; the fifteen recorded cases and their outcomes; the cases the example policy denies |
| One approval, one read | Q01, Q02, K08; the counts observed; X17 |
| Concurrent reuse | K24, Q05, Q06, Q18, RV10: threads, repetitions, the counts observed, and how long each took |
| Denial and timeout | Q09 to Q14, K13 to K15: replies and counts; that the clock was the test's |
| Revocation | The effects table of research R12 with the row that shows each; the limit (a result already returned is not recalled) |
| The audit log | The record format; one example session; L01 to L14; the scan S01: what was seeded, where it was searched, the result; file access and retention as the contract states them |
| The owner's interface | What `owner` takes and does; the three controls and the row that shows each; what was done by hand on a terminal, on which platform, and what was not |
| The preview | That one lookup precedes an answer, what it returns, the counts that keep it apart from a read |
| The seal | The ten new compile-failure checks and the sixteen old ones, each seen; the core's independence check unchanged |
| Earlier tests changed | Every statement of research R19: file, before, after, reason. A diff summary showing nothing else in those files changed |
| Checks shown able to fail | B13 to B22 with the observed failing test for each |
| Dependencies | That no manifest and no lock file changed, with the command that shows it |
| Open questions touched | One row per issue of FR-054: settled here, settled in part, or left open |
| Deviations from the plan | Anything built differently from the contracts, and why |
| Skipped checks | Each with its reason |
| Limits | What this does not show: no real MCP client; the compiled `sammy owner` on a terminal is by hand; no second account; a same-user process; no rate limit on asks; a killed service's left-over files; a result already returned; the preview's disclosure; Windows |
| Issues | Referenced, commented on, and filed (NI-1 to NI-5 replaced by their numbers) |
| Prompt checklist | One row per requirement and pass criterion of SP-006, with the file or test that meets it and its label |
| Next decision | The items of research.md "Assumptions the maintainer should review", in its order |

Rules:

- No claim of a pass without a named observation. A platform is "observed" only with a CI run or a command run on it; "unsupported" only where that report was observed.
- In-process evidence and compiled-service evidence are stated as two kinds, as spec 005 did for provider counts.
- What was done by hand is labelled "observed, by hand" with the platform and date, and never stands in for an automated check.
- The record contains synthetic values only: no path of a real home directory, no real address, no key.
- Decisions 01 to 03 are not edited. A difference from them is a finding in this record.
