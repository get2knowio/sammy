# Contract: outcomes, evidence classes and the verdict rules

**Feature**: `specs/010-release-verification` | **Spec**: [../spec.md](../spec.md) FR-030 to FR-042 | **Research**: R3, R6, R15, R16, "Issues that bear on a release claim"

**Written before any result exists.** The rules are applied to the outcomes; they are not
adjusted to them. A change to this file after the first run of the suite is a finding that the
readiness record must report, with the reason.

**Amended 2026-12-28 by spec 013 (issue #100).** The rows VR10, VR11 and VL11 to VL13 now cause
the two faults from outside, so class R alone is a fallback for a platform, not the rule; the
outcome `not observed` is defined for a fault that could not be caused; and the clause of the
`go` sentence is written only where the fallback applies. What §4 and §6 replaced is quoted where
they changed. The record lists this as deviation D25.

## 1. Outcomes

Every row of the scenario matrix has, per implementation and per platform, exactly one:

| Outcome | Meaning | Needs |
| --- | --- | --- |
| `pass` | observed, and equal to the expectation | a named observation: a test of this suite in a named run, or a named CI run |
| `fail` | observed, and different from the expectation | the same, and the difference |
| `unsupported` | the program says the feature is unsupported there, and that report was observed | the observation of the report |
| `skipped` | could have been run there and was not | the reason |
| `not built` | the implementation does not exist | the check that pins its absence (VO01, VF01) |
| `not observed` | needs a host, an application or a person this run did not have | the concrete next test and its issue |

*Amended by spec 013.* A row that must first cause a fault (VR10, VR11, VL11 to VL13) may also
end `not observed`: the test ran and failed with `not caused:`, because the host did not let the
suite cause the fault within its bounds. It counts as **no evidence** for the claim on that
platform: never as `pass`, never as `fail`. A hunt of VR10 or VR11 in which nothing was suppressed
and 25 or more results were served after the revocation is not this case: it is `fail` (spec 013
`contracts/outside-faults.md` §5.2). The record says of a `not caused:` in VR10 or VR11 that it may
be a regression.

`pass` is never inferred: not from a neighbouring platform, not from a re-run of existing tests
for a row that is a check of this suite, not from documentation.

## 2. Evidence classes

| Class | Meaning | May support |
| --- | --- | --- |
| `I` | a row of this suite, run against the compiled release build by the entry command, on the platform named | `pass`, `fail`, `unsupported` |
| `CI` | the same rows in a named CI run, on the leg named | `pass`, `fail`, `unsupported` for that leg |
| `R` | existing tests re-run from the same clean build | `pass` or `fail` **of those tests**; a claim only under §4 |
| `Doc` | a named file says so | nothing but "documented" |
| `None` | nothing | `not observed`, `not built`, `skipped` |

A table or sentence of the record never merges two classes.

## 3. Areas

| Area | Implementation | Platforms in question | Rows |
| --- | --- | --- | --- |
| **L** local synthetic use | the fake provider, synthetic fixtures | Linux x86_64, Linux aarch64, macOS aarch64, macOS x86_64; Windows separately | VC, VD, VS, VA, VR, VL, VI, VU, VT, VK, VM, VB, VE, VP |
| **AM** Apple Mail | `--apple-mail` | macOS | VN, and the rows marked `same`, `uns`, `list` |
| **OL** classic Outlook | `--outlook <profile>` (spec 008) | Windows | VO |
| **FED** federation | none in the product (a prototype outside it, spec 009, is not counted) | any | VF |

Rows listed under L that do **not** belong to it: VM05 (a native mailbox: it belongs to AM, and
to OL once built); VR08, VB07, VB08 and VB09 (disclaimed claims: residual risks and gaps, §5).
VR07 and VL08 belong to L under §4.

New Outlook is not an area: decision 02 section 11 gives it `unsupported`. The record has one
line for it (VO07, issue #15) and no verdict.

## 4. Claims that may rest on class R alone

Fixed here; no other claim may. *Amended by spec 013:* C11 and C16 may rest on class R **on a
platform only where every outside row of the claim is `not observed` on that platform** (VR10,
VR11; VL11 to VL13). Where an outside row passed, the claim's class there is `I` or `CI`. Where
one failed, it is a failure. (It replaces: C11 and C16 may rest on class R, on any platform.)

| Claim | Rows |
| --- | --- |
| C11: a result not yet released when revocation lands is suppressed | VR07 |
| C16: a failed audit write denies calls | VL08 |

A verdict that depends on either names it and the platform: "…with C<n> accepted on the existing
tests on <platform>". (Before spec 013: "…with C11 and C16 accepted on the existing tests".)
If either re-run fails, the claim's blocking class decides (§6).

## 5. Which rows count

- A row counts toward an area's verdict if its claim's stance in the ledger is **asserted**.
- A row whose claim is **disclaimed** never fails an area. It produces a residual risk (§9) or a
  gap (§8).
- A **status** claim (C29 to C32) is verified as a status: "built and unverified" passes when
  the unverified state is what is observed and reported; it can never produce `go` for its area.
- VT08 pins the program's own wording and counts for no blocking class.

## 6. The rules

Applied in order, per area, to the rows that count. The first that matches gives the verdict.

1. **`stop`** if any row of class D, M, A or X has outcome `fail`, in any evidence class
   (including a class-R failure of VR07 or of a test that covers a blocking class).
   The record states: "blocks any release that includes \<area\>", the row, the observation, and
   the proposed issue.
2. **`stop`** if a decision in `docs/decisions/` gives the area's route `stop` or `unsupported`.
   (Today this applies to no area; it is why new Outlook has no area.)
3. **`revise`** if the area has no implementation (`not built` for every non-pinning row).
   The record states: "no release may claim \<area\>" and the next test.
4. **`revise`** if any row of class D, M, A or X that counts is `not observed` or `skipped` on
   the platform the area is about, or is supported only by class `Doc`.
   (This is Apple Mail's case: every native row is `not observed`.)
5. **`revise`** if any row that counts has outcome `fail` (a non-blocking failure).
6. **`go`** otherwise: every row of class D, M, A or X that counts is `pass` in class `I` or
   `CI` on at least one platform of the area, or is on §4's list with a class-R `pass`; and no
   row that counts is `fail`.

### Scope of a `go`

A `go` is stated per platform and never wider than the observations:

- A platform is **in scope** only if the area's rows were observed there in class `I` or `CI`.
- A platform with no observation yet is listed as **pending**, with the task or run that will
  settle it. It is not in scope.
- Windows is **out of scope** for area L while the served path is unsupported there (issue #48):
  the line reads "Windows: unsupported (observed: \<run\>)", or "not observed" until VP06 is
  recorded.

Every `go` sentence has this form, with nothing left out:

> **Go** for local synthetic use at commit `<sha>`: the in-memory provider over synthetic
> fixtures, on `<platforms observed>` (pending: `<platforms>`), for an agent that reaches Sammy
> only through its MCP tools and cannot run code, write the owner's files or drive the desktop
> (decision 01, TM-L), driven by this repository's own client; with C<n> accepted on the existing
> tests on <platform>. Not covered: `<the residual risks by number>`; `<the gaps by number>`.

*Amended by spec 013:* the clause "with C<n> accepted on the existing tests on <platform>" is
written only for the claims and platforms to which the fallback of §4 applies, and is left out,
with its semicolon, where no claim rests on it. (It replaces the fixed clause "with C11 and C16
accepted on the existing tests".)

### What a verdict is not

- No verdict accepts the decisions in `docs/decisions/`; the README says they await the
  maintainer.
- A `go` for area L says nothing about real mail, a real MCP client, a second account or
  Windows.
- `revise` for a not-built area is not a judgement of its design; decisions 01 and 03 hold
  those (`revise` for L2, for F1 and for the remote path).

## 7. Known open issues: how each maps

| Issue | Effect |
| --- | --- |
| #48 Windows endpoint | Windows out of scope for L; one line in the verdict |
| #51 no real MCP client | gap G2; named in the scope ("this repository's own client"); cannot fail L |
| #4 second OS account | gap G1 and residual RR4; the suite observes modes only; cannot fail L because the README disclaims the check |
| #6, #7 same-user processes; what clients let an agent do | residual RR1, RR3 |
| #57 audit log rotation and tamper-evidence | residual RR3 |
| #60 `sammy owner` on a terminal; #58 independent owner's client | gap G3 |
| #63 a provider panic leaves no audit record | gap G4 (non-blocking; not reproducible from outside) |
| #41 recheck before release | covered by §4 (C11) |
| #52, #53 stalls and held connections | residual RR8; availability, not a blocking class |
| #49, #50, #56, #42, #43 owner decisions about the service, the MCP layer, the owner's interface, the policy format, the device identifier | listed under "what would change the verdict"; not rows |
| #40, #39 read contract and narrowing | residual RR7 (C40) |
| #17 identifiers and ties | a note on VS01 |
| #59 wait or "ask again" | a note on VA04 |
| #13, #19, #66, #67, #68, #69, #70, #72 | AM rows `not observed` → rule 4. *Added by spec 011 (2026-12-27).* #72 is settled in part: the script has a limit of its own (VN14); a single request Mail never answers, and every native observation, remain |
| #89 a waiting request is not closed when its caller goes | *Added by spec 011 (2026-12-27).* settled by spec 011: claim C41, rows VA17 to VA19 and VL10 |
| #105 the classic Outlook script has no limit of its own | *Added by spec 011 (2026-12-27).* OL rows unchanged; referenced only |
| #106 a `notifications/cancelled` message is not acted on | *Added by spec 011 (2026-12-27).* residual RR10 |
| #65 the transport to Mail | owner decision that precedes AM's native checklist |
| #14, #20 | OL rows `not observed` → rule 4 |
| #15 | new Outlook: excluded |
| #5, #8, #9, #35 | FED `not built` → rule 3 |

A defect found by this suite is added to this table in the record, with its proposed issue, and
is a `fail` row under rule 1 or rule 5.

## 8. Gaps

Each has a reason, a concrete next test and an issue. Fixed identifiers:

| Gap | What | Next test | Issue |
| --- | --- | --- | --- |
| G1 | a second account is refused at both endpoints | on each OS, as a second account, connect to `<dir>/s` and `<dir>/o` and read `<dir>/o.key`; expect refusal by the OS | #4 |
| G2 | a real MCP client through `sammy bridge` | configure one client to launch `sammy bridge --endpoint <path>`; repeat rows VD02, VS01, VA01, VA04, VR01; record its configuration and its patience for a waiting read | #51, #59 |
| G3 | `sammy owner` on a real terminal | spec 006 quickstart §5 by hand on Linux and macOS; record date, host, terminal | #60 |
| G4 | a provider panic leaves an audit record | needs a provider that can be made to panic; in-process only | #63 |
| G5 | C11 and C16 from outside the program | an outside lever, or the maintainer's acceptance of §4 | proposed NI-1 |
| G6 | macOS and aarch64 observations of area L | the CI run of the pull request | tasks.md T063 |
| G7 | every native Apple Mail row (VN06 to VN11) | the native checklist of `docs/verification/macos.md` on a prepared Mac with a synthetic profile, after #65 and #66 | #13, #19, #66 |
| G8 | Apple Mail `mail.read` | not built | #70 |
| G9 | classic Outlook | the native checklist of `docs/verification/windows.md` on a prepared Windows host; its served path needs #48 first | #14, #48 |
| G10 | federation | SP-009 on synthetic data and a private test network | #5, #8, #35 |
| G11 | a read rule cannot be scoped to a mailbox (C40) | the maintainer's decision | #40, #39, or proposed NI-2 |
| G12 | no network connection is made (C25) beyond static evidence | run the suite under a network-namespace or system-call trace on Linux and observe no socket other than the two local ones | proposed NI-5 |
| G16 | *Added by spec 011 (2026-12-27).* the Apple Mail script's own limit has not been observed against Mail | steps N23 to N25 of `docs/verification/macos.md` on a prepared Mac with a synthetic profile | #72 |

## 9. Residual risks

Stated in the record whatever the verdicts are. A `go` lists them by number.

| Risk | Statement | Source |
| --- | --- | --- |
| RR1 | **Independent OS access.** An agent with its own shell, file or desktop access under the owner's account can read mail directly, rewrite the policy, edit the audit file, read the key and answer approvals. Sammy governs only what passes through it. | README "Security boundary"; SECURITY; D01 §5, §11 |
| RR2 | **Data leaving through an authorized result.** A header returned by an allowed search and a body released by an approval are in the client's hands, and from there in the model's and its provider's. Sammy cannot recall them or limit what is done with them. A model can also be misled by returned text into calls the policy already allows. | prompt; SECURITY; D01 §10(e) |
| RR3 | A process of the owner's account can read the key file and edit or remove the audit file; the log is not rotated and not tamper-evident. | README; #6, #57 |
| RR4 | Other accounts of the machine, and the administrator: only file permissions stand in the way, and no refusal between accounts has been observed. | SECURITY; #4 |
| RR5 | A result already returned is not recalled by a later revocation. | README; D01 §10(d) |
| RR6 | The owner is shown a message's sender and subject before answering, and a caller learns whether an identifier resolves. | `docs/verification/approvals.md` "Limits" |
| RR7 | A `mail.read` rule covers every mailbox the policy binds: binding a second mailbox for any purpose puts its messages behind "ask". | 006 `mail-read.md` §2 |
| RR8 | Availability: a service whose diagnostics are not read stalls; idle connections hold places; a killed service leaves files that block the next start. | #52, #53, #49 |
| RR9 | The verification itself: it ran as the administrator account in a container, against synthetic data, with the repository's own client; the decisions it verifies against are not yet accepted. | research, assumptions |
| RR10 | *Added by spec 011 (2026-12-27).* A caller that leaves after the last check, which follows the owner's approval, still has the message read once, recorded `served`; a caller that sent more than 65,536 bytes behind a waiting request is not noticed, so an approval reads the message once; a `notifications/cancelled` message is not acted on. | spec 011 research R4; #106 |

## 10. Reading the rules against what is known today

Not a result. A forecast, so that the maintainer can object to the rules before they are
applied:

- **FED** will be `revise` by rule 3 whatever the suite observes.
- **AM** and **OL** will be `revise` by rule 4 unless a blocking row fails where it can be run
  (then `stop`).
- **L** will be `go` for the platforms observed if every row passes; `stop` if any blocking row
  fails; `revise` on a non-blocking failure.
