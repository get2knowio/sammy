# Contract: document corrections and the verification record

**Feature**: `specs/011-no-orphaned-work` | **Spec**: [../spec.md](../spec.md) FR-036 to FR-042 | **Research**: R4, R5, R12, R13

## 1. How a correction is made

- **History is not rewritten.** A statement of what was observed on a date stays as it is. A
  statement of what the product does, or was expected to do, is corrected.
- **Every correction is marked** where it is made: "Corrected by spec 011 (2026-12-27): …" or
  "Amended by spec 011 (2026-12-27): …", with a link to `specs/011-no-orphaned-work/`.
- **A wrong sentence is kept, struck or quoted, beside its correction** when it is in a research
  or verification document, so that a reader can see what was believed. In a contract that code
  is tested against, the text is replaced and the mark says what it replaced.
- **Decisions 01 to 03 (`docs/decisions/`) are not edited.**
- **`CHANGELOG.md` is not edited.**

## 2. The corrections

| # | Document | What is there | What it becomes |
| --- | --- | --- | --- |
| D01 | `specs/006-approvals-revocation-audit/research.md` R7 (`:249-250`) | "An entry whose asker has gone … a grant left in it is dropped unused." | Kept, marked wrong: until spec 011 the asking thread did not notice the close, took the grant and read (#89, observed 2026-12-26). From spec 011: the request closes with `caller_gone`; the table of closing reasons gains the sixth |
| D02 | `specs/006-approvals-revocation-audit/spec.md` FR-026 (`:310`) | "MUST NOT be served to anyone else, and an approval given for it MUST read nothing that is released" | Unchanged text, with a note: it held to the letter and allowed a read for nobody; spec 011 FR-005 to FR-010 are the stronger rule |
| D03 | `specs/006-approvals-revocation-audit/contracts/audit-log.md` §3, §6 | `outcome`: four values; the `ask` rows | `abandoned` added; a row `ask` / `caller_gone` / `abandoned`; the note on the approved-then-abandoned order; what `served` means; growth within a version. **Compiled into `tests/audit_log.rs`** |
| D04 | `specs/006-approvals-revocation-audit/contracts/owner-interface.md` §5 (`:121`, `:124`), §7 (the asked call's steps), §9 | five reasons for `closed`; the steps of a call that asks | the sixth reason; the three checks; and in §9 ("Limits, stated"): the window after the last check, the look-ahead bound of 65,536 bytes, and #106 |
| D05 | `specs/006-approvals-revocation-audit/contracts/scenario-matrix.md` X29 (`:251`) | "the test approves; the service keeps serving" | the amended row, marked, pointing to this feature's matrix |
| D06 | `specs/006-approvals-revocation-audit/contracts/mail-read.md` | the read's flow, if it states what happens when a caller disconnects | checked; amended only if it says anything about it |
| D07 | `specs/006-approvals-revocation-audit/quickstart.md` §4 (`:80-88`) | `printf … \| sammy bridge`, "The command waits" | a command that keeps the input open until the reply (for example `{ printf '%s\n' '…'; cat; } \| …`, ended with Ctrl-D after the reply), with one sentence saying why |
| D08 | `specs/006-approvals-revocation-audit/data-model.md` §3 | the states and closing reasons of a waiting request | the sixth reason, marked |
| D09 | `specs/005-local-mcp-search/contracts/cli-and-endpoint.md` §6, §7 step 4 | the bridge shuts down its writing half and "go[es] on copying replies" | unchanged behaviour of the bridge; a note that a request still waiting for the owner at that moment is closed by the service |
| D10 | `docs/verification/approvals.md` | X29 as run on 2026-12-24; "what is not covered" | the dated results stay; a section "Amended by spec 011" says what X29 asserted then, that it was wrong to expect a dropped grant, and points to the new record |
| D11 | `README.md` (the paragraph on `mail.read`, `:59-61`; the paragraph on the audit log, `:95-101`; the sentence on results not recalled, `:74-75`) | "is denied when nobody can answer" | adds: a request whose caller has gone is closed and cannot be approved; a caller that leaves after the last check still gets the message read once; the log says `abandoned`, and `served` does not mean delivered |
| D12 | `SECURITY.md` (`:66-70`, `:84-87`) | approvals and revocation bullets | one bullet for abandoned requests and the residual window; one clause on the Apple Mail script's own limit and what it does not bound |
| D13 | `AGENTS.md` "What Sammy is" | the list of what is built | one clause: a waiting request closes when its caller leaves; the Apple Mail script has a limit of its own, unverified |
| D14 | `specs/007-macos-mail-search/contracts/apple-mail-provider.md` §3.1, §3.2, §3.3, §4, §6, §8 | the script, its rules, the kinds, the outcomes, the bounds | the new text (S11), S12, S13, `timed-out`, its mapping, the limit. Marked |
| D15 | `specs/007-macos-mail-search/contracts/scenario-matrix.md` | S and H rows | S12, S13, SL01 to SL06 referenced, marked |
| D16 | `docs/verification/macos.md` | the script block (`:81`); "N01 to N22" (`:340`, `:540`); the steps (§3); row results; issues | the new text (S11); N23 to N25, "not observed"; the new rows with what was observed where; #72, #105 |
| D17 | `crates/sammy-mail-apple/src/script.rs`, `lib.rs`, `transport/runner.rs` module comments | "the only values that accompany them"; the deadline | the limit named where the deadline is; what it cannot do |
| D18 | `experiments/remote/README.md` (`:43-46`) | "a read that waits for the owner stays waiting after its caller has gone" | removed for #89; the #27 half stays |
| D19 | `experiments/remote/e2e/tests/{cancel,hostile_gateway}.rs` module comments | "Observed difference" | removed or reworded to what is asserted now |
| D20 | `docs/verification/remote.md` (`:324`, `:349`, `:352`, `:362`, `:364`, `:531`, `:588`, `:609`, `:611`) | "differs (#89)"; FR-024 "partly" | the 2026-12-26 column stays; a dated section gives the new run's results for the legs observed; FR-024's row says what is met now |
| D21 | `specs/009-paired-remote-device/plan.md` risk row (`:235`) | the risk that came true | a note that #89 was filed and is settled by spec 011. The matrix is unchanged |
| D22 | `specs/010-release-verification/contracts/scenario-matrix.md`, `verdict-rules.md` | claims C01 to C40; the rows | C41; VA17 to VA19, VL10, VN14; in `verdict-rules.md`: §7 maps #89 (settled), #72 (in part), #105 and #106; §8 gains G16; §9 gains RR10. The claim is also entered in that feature's `research.md` ledger |
| D23 | `docs/verification/readiness.md` §9, §10, §22, §23, §24 | claims, rows, risks, issues, gaps | C41; the rows; RR10; #89, #72, #105, #106; G16. **Cites a fresh run** (§4) |
| D24 | `docs/verification/readiness-transcript.txt` | the committed transcript | replaced by the fresh run's, only if the reference scenario's lines change; otherwise untouched |

A search for `dropped unused` and for `differs (#89)` after the change finds only marked text.

## 3. The new record: `docs/verification/orphaned-work.md`

| Section | Content |
| --- | --- |
| Outcome | In three lines: what was observed on Linux; what CI showed on macOS and Windows; that nothing was observed against Apple Mail |
| Labels | observed here; observed in CI; documented; untested; unverified, from familiarity |
| Hosts | the container (kernel, architecture, Rust version); the CI run's number once it exists |
| Commands run and their results | each gate command with its exit status and counts; nothing summarized as "passed" without its line |
| Row results | every row of [scenario-matrix.md](./scenario-matrix.md), with: Linux here; macOS CI; Windows CI; or "not selected" where a row is gated to other targets |
| The race | CG05, CG40 and VA18: repetitions, how many `ok` and how many `not_pending`, reads counted (required: 0) |
| Breakages | BK1 to BK4: what was changed, which test failed, with its message; reverted |
| The residual window | research R4, in the record's words; nothing claimed as observed about its length |
| The script's limit | what the text rules show; what the Rust stand-in shows; what the macOS legs show (stand-in only); **what is not shown: anything about Mail**; R9's table |
| Native steps | N23 to N25, "not observed" |
| Tests of earlier specs that changed | X29; the seven prototype rows; S01; any test that had to keep its input open, with the reason |
| Documents corrected | D01 to D24, each done or not needed |
| Deviations from the design | every place the code differs from this feature's contracts, with the reason |
| Skipped checks | every check that could not be run, and why |
| Issues | #89, #72, #78, #105, #106, and any filed during the work |
| Requirements | FR-001 to FR-042, each with its rows and "met", "partly" or "not met" |

## 4. The readiness run

- `sh docs/verification/readiness.sh` is run **on the clean commit that holds the change**, by the
  parent session, after committing. The implementer does not cite a run made on a dirty tree.
- Until that run exists, `readiness.md` says for the new rows: "added by spec 011; no readiness
  run cited yet".
- After it: the record cites the run (its commit, date, host) and gives the new rows' results.
- Per-platform CI results are recorded only after the pull request's checks have run, by leg,
  with the run's number.
