# Contract: the verification record and the documents

**Feature**: `specs/009-paired-remote-device` | **Spec**: [../spec.md](../spec.md) FR-032, FR-038 to FR-041 | **Research**: R1, R11, R12, R15

## 1. The record: `docs/verification/remote.md`

Written at the end of the implementation, from what was run. It follows the labels of the other
records: **observed** (with the test's name, the command and the platform, or the CI run),
**documented**, **inferred**, **untested**, **not observed** (with the reason and the next step).
A table or sentence never merges two labels.

## 2. Its sections, in order

1. **What this is.** A prototype outside the product. Federation is not built in the product and
   is not supported. The first paragraph says so.
2. **The prerequisite.** The table of spec.md "The prerequisite, stated plainly", with the
   finding "partly met" and what was therefore not done (#35).
3. **Outcome.** One of: "the prompt's two pass conditions were observed for the prototype on
   \<platforms\>" (only if RQ01 to RQ06 and RG01 to RG04, RN02 passed there), or what failed.
   Then, always: what that does not establish (spec.md "What the prototype establishes").
4. **Hosts and versions.** The container, the toolchain, the resolved versions of the direct
   dependencies, the starting commit.
5. **The parts and the protocol.** The diagrams of protocol-diagram.md, with any correction the
   implementation forced, each marked.
6. **Who can see what.** The tables of visibility-and-trust.md §2 and §3, each cell marked
   observed (with the row) or design.
7. **Remaining trust in the gateway.** visibility-and-trust.md §4 and §5.
8. **Results by row.** Every row of scenario-matrix.md §2 to §10: the test's name, the result on
   this container, and a column per CI leg filled from the named run.
9. **Parity in detail.** For RQ01 to RQ04: the number of cases compared, and every difference
   found, including any member the SDK's types dropped or changed.
10. **Checks shown able to fail.** BR01 to BR14: the change, the row seen failing, reverted.
11. **Commands run.** Every command with its observed result and test counts per binary.
12. **Per platform.** One row per CI leg: clippy, tests run and passed, which rows were not
    selected there and why.
13. **The product is unchanged.** RL05's commands and results; the root lock file's digest
    before and after; the release-claims suite's count.
14. **Skipped checks.** RV04; the ContextForge recheck (#35); anything a leg could not run;
    anything with a real client or a second machine.
15. **Blockers to production.** research R15, each with its issue.
16. **Deviations from the design.** Every place the code differs from these contracts, and why.
17. **Issues.** Filed and commented, by number.
18. **Changed files.**
19. **Prompt checklist (SP-009).** Each sentence of the prompt's Work and pass conditions, with
    the rows that answer it.
20. **The next decision.** The questions of research "Open questions for the owner".

## 3. Wording rules for the record

- "The gateway cannot …" is written only for rows that passed, and names the row.
- The word "secure" is not used. "Not observed to occur in these tests" is the strongest
  statement about a negative.
- Every number comes from a run named in section 11 or 12.
- Windows: "the served path is unsupported (#48); both programs report unsupported (RS07)". No
  sentence implies remote use works there.
- Nothing is said about Apple Mail or Outlook.

## 4. Other documents

| File | Change |
| --- | --- |
| `README.md` | Roadmap row 09: its deliverable cell gains "prototype: `experiments/remote/`, `docs/verification/remote.md`". In "Two ways to reach the same tools", after the "Proposed connections" paragraph, one sentence: a prototype of the federated path exists outside the program, on synthetic data and loopback only, and is not a supported path. The status text near the top that lists what is built gains the same sentence if it lists experiments |
| `AGENTS.md` | "What Sammy is": one sentence, "Federation is not built: a prototype gateway and device connector live in `experiments/remote/` and are not part of the program." Layout, `experiments/`: names `experiments/remote/` and says it starts `sammy bridge` and binds loopback only. Commands: the three commands of ci-and-layout.md §6 |
| `SECURITY.md` | In "Where secrets and credentials live", after "makes no network connection": "The prototype under `experiments/remote/` is not part of Sammy; it opens loopback connections and keeps keys in files, and nothing here covers it." Nothing else |
| `experiments/remote/README.md` | new: what it is, what it is not (the list of spec.md), the commands, where the record is |
| `docs/decisions/` | **not edited** |
| `CHANGELOG.md` | **not edited** |

## 5. The readiness record and spec 010's contracts: wording only

No outcome, class, count, verdict or cited run changes. Exactly these edits:

| File and place | Edit |
| --- | --- |
| `docs/verification/readiness.md` header | "updated by `specs/008-windows-mail-search`" gains "; wording about the prototype added by `specs/009-paired-remote-device` without a new run (section 26, D24)" |
| §4, row "Spec 009" | "**not built**" becomes "**not built** in the product; a prototype outside it, `experiments/remote/` (`docs/verification/remote.md`)" |
| §7, "Federation: **revise** (rule 3)" | after its two sentences: "A prototype outside the product exists (spec 009). Its tests are evidence about the prototype, not about the program this record verifies." |
| §10, VF02 to VF07, Note | "next test: SP-009" becomes "**not built** in the product. Prototype only: `remote.md`, rows \<the rows of the table below\>" |
| §10, VF08, Note | gains "the prototype keeps one shared profile" |
| §24, G10 | "federation: not built in the product; a prototype was observed (spec 009) \| the maintainer's ruling on F1 and the remote path \| #5, #8, #35" |
| §26 | a new row D24: "wording about spec 009's prototype was added to sections 4, 7, 10 and 24 without a new run \| spec 009 \| the product's tree is unchanged (`remote.md` section 13), so the cited run still describes it; no outcome changed" |
| `specs/010-…/contracts/scenario-matrix.md` §17, VF02 to VF07, State | "**not built**; … SP-009" becomes "**not built** in the product; observed for a prototype outside it (spec 009)" |
| `specs/010-…/contracts/verdict-rules.md` §3, FED | Implementation "none" becomes "none in the product (a prototype outside it, spec 009, is not counted)" |

| VF row | Prototype rows |
| --- | --- |
| VF02 | RQ01 to RQ06 |
| VF03 | RG01 to RG04, RN02 |
| VF04 | RG06 to RG09, RD10 |
| VF05 | RV01, RV02 (RV04 not observed) |
| VF06 | RD01 to RD05 |
| VF07 | RL01 to RL04 |
| VF08 | none: the shared profile is kept (#8) |

`verdict-rules.md` says a change to it after the first run "is a finding that the readiness
record must report, with the reason": D24 is that report.

If `tests/release_claims.rs` reads any of the edited cells (it reads the committed transcript,
not these tables, as of `ef43d21`), the edit is made so that the check still passes without
changing the check; if that is impossible, the edit is not made and the record says why.
