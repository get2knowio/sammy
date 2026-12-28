# Contract: what each record says after this feature

**Feature**: `specs/013-independent-safety-checks` | **Spec**: [../spec.md](../spec.md) FR-038 to FR-046 | **Research**: R7, R12, R13

Every document changed, and what changes. Rules for all of them:

- Nothing observed earlier is rewritten. An amendment is marked "amended 2026-12-28, spec 013"
  (or the date it is made) and says what it replaces.
- Before a readiness run on the clean commit and the CI run of the pull request exist, every new
  row reads **"no run cited yet"**, and per-platform cells read **"not observed"**. They are
  filled by the final tasks, from named runs only.
- The experiments of research.md are never cited as results.
- `CHANGELOG.md` is not edited.

## U01. `docs/verification/readiness.md`

| Part | Change |
| --- | --- |
| §1 (outcome), §3 (hosts and versions), §5 (how it was verified), §6 (commands run) | steps 4t and 4u; `strace` among the versions; the files `faults.tsv`, `race.tsv`, `trace.txt`; the CI job `trace` |
| §7 (verdicts) | **not recomputed by this feature's implementation**: the parent session's readiness run recomputes the sentences under the amended rules (U06) |
| §19 (per platform), §25 (skipped checks) | the new rows per leg, "not observed" until a run is cited; VC11 as skipped where there is no tracer |
| §9, claim C11 | names VR10 and VR11 (class I, per platform: Linux x86_64 from the readiness run; the other three serving legs CI) and VR07 as additional re-run evidence; says the race samples the window and that `suppressed` and the count are the program's own reports |
| §9, claim C16 | names VL11 to VL13 likewise, and VL08 as additional; says the fault is a file-size limit and other causes of a failed write are not caused |
| §9, claim C25 | names VC11 and the `trace` job beside VC05 and VC09; holds the allowed-sockets table (network-trace.md §3); says what the trace does not show (§8 there) |
| §10 (rows) | the nine rows of scenario-matrix.md §1, each "no run cited yet"; VR07, VL08, VC05, VC09 unchanged |
| §20 (breakages) | BK1 to BK8, each with what was seen, when made |
| §22 (residual risks) | RR5: the race rows report how often a `served` record followed `revoked`; no change to the risk |
| §23 (issues) | NI-1 is #100, NI-5 is #101, each with what this feature settles; #110 added |
| §24, gap G5 | closed for each platform where VR10, VR11 and VL11 to VL13 passed, named; otherwise open for that platform, with the fallback |
| §24, gap G12 | narrowed to "macOS: no trace" with #110; Linux closed by VC11 once a run is cited |
| §26 (deviations) | D25: verdict-rules §4 and §6 amended (U06), with the reason; D26: `rows.tsv` gains `not observed` (U07); D27: VC11 is ignored by default and run by name; D28: the suite's `process.rs` gained a launcher, if it did |
| §27 (changed files), §29 (the next decision) | the files of this feature; item 4 (the outside lever) replaced by what is left: the maintainer's review of research.md's ten assumptions, and #110 |

## U02. `docs/verification/independent-checks.md` (new)

This feature's own record, in the form of the other records there: what was added; the mechanism
of each fault in one paragraph with a pointer to the contracts; the allowed-sockets table; for
each platform and row an outcome with its run (or "not observed"); the breakages; what is not
shown; the assumptions for the maintainer. Observed, documented and untested results are in
separate lists.

## U03. `docs/verification/macos.md`

One step added to the native checklist, with the next free number: with a synthetic profile and
a policy that allows search, start a search of a large synthetic mailbox and send `revoke` from
the owner's interface while Mail is answering; record the reply, the call's audit record and
whether Mail showed anything. Marked **not observed**, with #13. Nothing else in that file
changes.

## U04. An index of the records

`docs/verification/` has no index file at `2aa2c09`; none is added. Where `README.md` or
`AGENTS.md` lists the records by name, `independent-checks.md` is added to that list.

## U05. `specs/010-release-verification/contracts/scenario-matrix.md`

The nine rows, in their sections, marked "added by spec 013"; VR07's and VL08's notes say
"additional evidence since spec 013; see VR10, VR11 / VL11 to VL13"; the count of rows updated.
VK13's list of seeded strings gains the two new ones.

## U06. `specs/010-release-verification/contracts/verdict-rules.md`

| Part | Before | After |
| --- | --- | --- |
| §4 | C11 and C16 are the only claims that may rest on class R | C11 and C16 may rest on class R **on a platform only where every outside row of the claim is `not observed` on that platform** (VR10, VR11; VL11 to VL13). Where an outside row passed, the claim's class there is I or CI. Where one failed, it is a failure |
| §6, the `go` sentence | "… with C11 and C16 accepted on the existing tests" | that clause is written only for the claims and platforms to which the fallback applies, as "with C<n> accepted on the existing tests on <platform>"; otherwise omitted |
| §1 or §3 (outcomes) | — | `not observed` for a fault-causing row: counts as no evidence for the claim on that platform; never as `pass`; never as `fail` |
| head | — | "Amended 2026-12-28 by spec 013 (issue #100): …", and the record's deviation D25 |

## U07. `specs/010-release-verification/contracts/evidence-format.md`

Steps 4t and 4u (network-trace.md §6); the files `faults.tsv`, `race.tsv`, `traced.txt`,
`trace-raw.txt`, `trace-check.txt`, `trace.txt`, `traced/`; `rows.tsv` may hold `not observed`
for the five fault-causing rows; `environment.txt` key `strace`; `counts.txt` key `trace`. A note
that `trace-raw.txt` is never committed or attached to an issue.

## U08. `specs/010-release-verification/research.md`

R6 (no outside lever exists): one line, "superseded for C11 and C16 by spec 013, research R1 to
R5". Nothing else.

## U09. `fixtures/readiness/README.md` and `specs/010-release-verification/contracts/fixtures.md`

The rule of the two generated documents (outside-faults.md §3), the two seeded strings, and that
they are made at run time and never committed. No file is added under `fixtures/`.

## U10. `tests/release_claims.rs`, the header comment

The list of rows not run loses "VR07, VL08: no outside lever exists" and says instead that those
two are re-run beside the outside rows; VC11 is named as ignored by default with how it is run.

## U11. `AGENTS.md`

One sentence where CI is described: the `trace` job runs the release-claims suite under `strace`
on both Linux architectures and fails on a socket of the program that is not Unix-domain;
changing what the program may open means changing the table in
`specs/013-independent-safety-checks/contracts/network-trace.md` §3 with it.

## U12. `SECURITY.md`, `README.md`

**Not changed.** The sentence "makes no network connection" stands as it is; its evidence is in
the readiness record. (If either file states *how* the claim is checked, that statement gains the
trace; none was found at `2aa2c09`.)

## U13. Issues

| Issue | Comment |
| --- | --- |
| #100 | what is observed from outside and where; that no lever was added and why; what stays re-run only; left open or closed by the maintainer |
| #101 | the job, the rows, what the trace does not show; macOS is #110 |

Each comment ends with a blank line, `---`, and `_Generated by [Claude Code](https://claude.ai/code)_`.
Made through the REST API, after the pull request exists.
