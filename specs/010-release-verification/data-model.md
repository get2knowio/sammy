# Data Model: Verify the Release Claims

**Feature**: `specs/010-release-verification` | **Spec**: [spec.md](./spec.md) | **Plan**: [plan.md](./plan.md)

The feature adds no type to the program. These are the things the suite, the evidence and the
record are made of. Each is defined once, in the file named.

## 1. Claim

| Field | Values | Defined in |
| --- | --- | --- |
| identifier | `C01` to `C40` | research.md, "The claims ledger" |
| statement | one sentence | same |
| source | README, SECURITY, a decision section, the prompt, an earlier record | same |
| rests on | a decision section or a published contract | same |
| stance | `asserted`, `disclaimed`, `status`, `documented behaviour` | same |
| class | none, or any of `D` disclosure, `M` mutation, `A` approval reuse, `X` execution after revocation | same |
| rows | identifiers of scenario rows | same |

Rules: an identifier is never reused. A claim found later is appended. A claim's stance decides
whether its rows can fail an area (verdict-rules.md §5).

## 2. Scenario row

| Field | Values | Defined in |
| --- | --- | --- |
| identifier | two letters and two digits: `VC`, `VD`, `VS`, `VA`, `VR`, `VL`, `VI`, `VU`, `VT`, `VK`, `VM`, `VB`, `VP`, `VE`, `VN`, `VO`, `VF`, `VX`; `BR1` to `BR9` for breakages | contracts/scenario-matrix.md |
| configuration | `REF`, `CAN`, `CAN-SO`, `CAN-SA`, `CAN-WB`, `AM`, or none | §0 there |
| action | what is sent or done | the row |
| expectation | what must be observed | the row |
| citation | the decision section, contract section or fixture the expectation comes from | the row |
| claim | one or more claim identifiers | the row |
| class | as for a claim | the row |
| Apple Mail state | `same`, `uns`, `list`, `skip-mac`, `native`, `—` | §0 there |

Rules: every expectation has a citation. An identifier is never reused or renumbered; a row that
is withdrawn keeps its identifier with the word "withdrawn" and the reason.

## 3. Implementation, platform, area

| Entity | Values |
| --- | --- |
| implementation | fake provider; Apple Mail; classic Outlook; paired device |
| platform | Linux x86_64, Linux aarch64, macOS aarch64, macOS x86_64, Windows x86_64, Windows aarch64; "this container" is Linux x86_64 |
| area | `L` local synthetic use; `AM` Apple Mail; `OL` classic Outlook; `FED` federation (verdict-rules.md §3) |

## 4. Outcome and evidence class

| Entity | Values | Defined in |
| --- | --- | --- |
| outcome | `pass`, `fail`, `unsupported`, `skipped`, `not built`, `not observed` | verdict-rules.md §1 |
| evidence class | `I`, `CI`, `R`, `Doc`, `None` | verdict-rules.md §2 |

A **result** is (row, implementation, platform, outcome, class, observation). The observation is
a test function in a cited run, a CI run and leg, a file and section, or the reason for having
none. `pass`, `fail` and `unsupported` require an observation of class `I` or `CI` (or `R` for
the two rows of verdict-rules.md §4).

State transitions of a result:

```text
not observed ──(a run on that platform)──▶ pass | fail | unsupported
skipped      ──(the reason is removed)───▶ pass | fail
not built    ──(the implementation lands; VO01/VF01 fail; rows are written)──▶ not observed ──▶ …
fail         ──(a fix, in another change; the pin test fails; the row is rewritten)──▶ pass
```

No transition goes to `pass` without a run.

## 5. Seeded string and surface

| Field | Values | Defined in |
| --- | --- | --- |
| name | e.g. `body rc-p-01`, `work subject`, `search text`, `owner key` | contracts/fixtures.md |
| value | `ZQ7-<KIND>-<hex4>`, `zq7-…`, or the run's key | same §2, §4, §6 |
| position | the one place the suite puts it | same |
| allowed surfaces | a subset of `S1` to `S9` | scenario-matrix.md §10 |

Surfaces: `S1` audit file; `S2` service diagnostics; `S3` service standard output; `S4` bridge
diagnostics; `S5` error replies; `S6` served replies; `S7` owner's endpoint, received; `S8` other
files of the run's directory; `S9` the suite's evidence files.

A **finding** of the scan is (name, surface, count). The value of the key is never part of a
finding.

## 6. Run and evidence

| Entity | Fields | Defined in |
| --- | --- | --- |
| run | date; platform; uid; toolchain; commit; tree `clean` or `dirty`; lock hashes; packages | evidence-format.md §2 |
| step | number; command; exit status; seconds | evidence-format.md §1 |
| evidence directory | `environment.txt`, `build.txt`, `independent.txt`, `rerun.txt`, `msrv.txt`, `commands.tsv`, `transcript.txt`, `leak-scan.txt`, `rows.tsv` | evidence-format.md §1, §4 |
| transcript | labelled exchanges of the reference scenario, sanitized | evidence-format.md §3 |

Rule: the record cites exactly one local run, whose tree is `clean`, plus named CI runs.

## 7. Verdict, gap, residual risk

| Entity | Fields | Defined in |
| --- | --- | --- |
| verdict | area; `go`, `revise` or `stop`; the rule number that produced it; the deciding rows; scope (platforms in scope, pending, out of scope); what would change it | verdict-rules.md §6 |
| gap | `G1` to `G12` (more are appended); what; reason; next test; issue or proposed issue key | verdict-rules.md §8 |
| residual risk | `RR1` to `RR9` (more are appended); statement; source | verdict-rules.md §9 |
| proposed issue | `NI-1`, `NI-2`, `NI-3`, `NI-5`, `NI-D<n>`; title; text | readiness-record.md |
| defect | row; observation; areas affected; class; proposed issue; whether FR-040 was used | readiness-record.md §22 |

Rule: a verdict is a function of the results and verdict-rules.md. The record applies it; it
does not choose.

## 8. What is deliberately absent

- No score, percentage or weighted total. A release decision is not an average.
- No "partial pass". A row is one outcome.
- No field for a person's opinion of a result. Opinions go to "The next decision".
