# No orphaned work: verification record

**Feature**: `specs/011-no-orphaned-work` | **Date**: 2026-12-27 | **Issues**: #89, #72

Every result here was obtained on the **uncommitted tree** of the branch
`011-no-orphaned-work`, off `cce040a`. No readiness run is cited from it.

## Outcome

- **Linux x86_64, observed here**: a waiting request closes when its caller's input ends, no read
  follows, and the audit log says `abandoned`; the script's text rules, parser and provider rows
  for its time limit pass.
- **macOS and Windows: observed in CI only**, [run 52186037300](https://github.com/get2knowio/sammy/actions/runs/52186037300) on `9ab706b`, every job passing on its
  first attempt. The stand-in rows of the script (SL03 to SL06) passed under `osascript` on both
  macOS legs, which shows that the script runner accepts the script and its clock call, and
  nothing about Mail.
- **Apple Mail: nothing was observed.** Nothing was run against Mail.

## Labels

| Label | Meaning |
| --- | --- |
| observed here | the named test or command ran in this container and passed |
| observed in CI | none yet |
| documented | stated by a document, not run |
| untested | written and not run |
| unverified, from familiarity | recalled about another system; no source retrieved |

## Hosts

| Host | Detail |
| --- | --- |
| this container | Linux 6.18.44-fc-v5796, x86_64, `rustc 1.101.0 (4fe83d837 2026-12-22)` |
| CI | no run yet |

## Commands run and their results

All on the tree as described above, in the foreground.

| Command | Exit | Counts |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | |
| `cargo clippy --all-targets --all-features --locked -- -D warnings` | 0 | |
| `cargo test --all-features --locked` | 0 | 56 suites, 746 passed, 0 failed, 1 ignored (before the change: 55 suites, 708 passed, 1 ignored) |
| the same three for `experiments/mcp/Cargo.toml` | 0, 0, 0 | tests: 12 suites, 29 passed |
| `cargo fmt` and `cargo clippy` for `experiments/remote/Cargo.toml` | 0, 0 | |
| `cargo test --manifest-path experiments/remote/Cargo.toml --all-features --locked`, three times | 0, 0, 0 | each: 21 suites, 98 passed |
| `cargo +1.85 check --workspace --all-targets --locked` | 0 | |
| `cargo clippy --workspace --all-targets --all-features --locked --target aarch64-apple-darwin -- -D warnings` | 0 | compiles only |
| the same for `--target x86_64-pc-windows-msvc` | 0 | compiles only |
| the Windows-target clippy for `experiments/remote` | 0 | compiles only |
| `cargo test --release --locked --test release_claims` | 0 | 95 passed |

## Row results

The CI columns are from [run 52186037300](https://github.com/get2knowio/sammy/actions/runs/52186037300) on `9ab706b`: root tests 746 passed with 1 ignored on each Linux
and macOS leg and 613 with 1 ignored on each Windows leg; `experiments/mcp` 29 on every leg;
`experiments/remote` 98 on the Linux and macOS legs and 16 on the Windows legs. The Rust 1.85
check and the lint job passed. The Linux legs (x86_64 and aarch64) passed every row of the
"Linux, here" column except SL03 to SL06, which are not compiled there. A later commit changes
records only.

| Rows | Where | Linux, here | macOS CI | Windows CI |
| --- | --- | --- | --- | --- |
| CG01 to CG14 | `tests/abandoned.rs` | pass | pass, both legs | pass, both legs |
| CG20 to CG22 | `tests/audit_log.rs` | pass | pass, both legs | pass, both legs |
| CG25 | `tests/owner_console.rs` | pass | pass, both legs | pass, both legs |
| CG30 to CG36 | `src/endpoint/mod.rs` | pass | pass, both legs | not selected (`cfg(unix)`) |
| X29, CG40 to CG44 | `tests/approvals_executable.rs` | pass | pass, both legs | not selected (`cfg(unix)`) |
| S01 to S07, S09 to S13 | `crates/sammy-mail-apple/tests/script.rs` | pass | pass, both legs | pass, both legs |
| SL01 | `crates/sammy-mail-apple/src/answer.rs` | pass | pass, both legs | pass, both legs |
| SL02 | `tests/apple_mail_provider.rs` | pass | pass, both legs | pass, both legs |
| SL03 to SL06 | `crates/sammy-mail-apple/src/transport/system.rs` | not compiled | pass, both legs (under `osascript`, against the stand-in; never Mail) | not selected |
| RP09, RG09, RG13, RC02, RC03, RD05, RD07 | `experiments/remote/e2e/tests/` | pass | pass, both legs | not selected |
| VA17, VA18, VA19, VL10, VN14 | `tests/release_claims.rs` | pass | pass, both legs | not selected (`cfg(unix)`) |
| N23 to N25 | `docs/verification/macos.md` §3 | not observed | not observed | |

The SL stand-in's JavaScript was also run once under Node 22 on Linux, to catch mistakes in the
test code: SL03, SL04, SL05 and SL06 gave the answers their rows expect, and SL06 without a limit
gave the stand-in's `event -9999`. That is **not** an `osascript` result.

## The race

| Row | Runs | Each run | Answers | Reads counted |
| --- | --- | --- | --- | --- |
| CG05 | 10 | 300 rounds | `approve` true 270, false 30, in every run | 0 |
| CG13 | 10 | 300 rounds | read and `served` 210 to 232, approved then dropped 68 to 90, `not_pending` 0 | one for each `served`, none otherwise |
| CG40 | 10 | 50 rounds | `ok` 50, `not_pending` 0, in every run | 0 |
| VA18 | 10 | 20 rounds | `ok` 20, `not_pending` 0, in every run | 0 |

CG40 and VA18 only ever saw the approval arrive first: they exercise the last check, not the
closing. The `not_pending` side is covered by CG05 (its 30 rounds, where the approval is delayed
40 ms), X29 and VA17. In CG13 the caller is still there when the owner starts to answer, so a read
is allowed; what is asserted is that the record, the reply, the answer and the provider's count
agree. CG01 to CG14, CG30 to CG36, X29 and CG40 to CG44 also passed four times with 24 busy
processes on the four processors.

## Tests seen to fail first

CG21, CG25, CG01 to CG06, CG09 to CG12, X29, CG40 (50 reads counted), CG41 to CG43, S01, S09,
S12, S13 and SL02 failed before their code; CG30 to CG35 and SL01 did not compile. CG07 and CG08
passed before the implementation, since nothing could then give `caller_gone`. CG20 and CG22
were written after the code and were never seen to fail. The release rows were written after the
code (by design); BK1 and BK2 show that VA17 and VA18 can fail. SL03 to SL06 have never run.

## Breakages

Made in place with a saved copy of each file, run, and restored; the three files' SHA-256 sums
matched their earlier values afterwards.

| Breakage | What was changed | What failed |
| --- | --- | --- |
| BK1 | the wait did not ask the presence | CG01 (`tests/abandoned.rs:32`, no result arrived), X29 (no `closed` line), VA17 |
| BK2 | the check after the approval removed | CG04 and CG05 (round 1): the reply held the message body; CG40: `provider_calls=50`, expected 0; VA18: the record said `approved` / `served` |
| BK3 | the check before asking removed | CG03: the owner was told of a request |
| BK4 | the check before `messages.sender()` removed | S12 (`no check before request 7`); S06, S11 and the forbidden additions failed too |

## The residual window

The service asks three times whether the caller's input has ended: before the owner is asked,
while the request waits, and after an approval, before the grant is redeemed. **After that it
asks no more.** A caller that leaves while the message is read, the record written or the reply
written gets the message read once, and the record says `served`. `served` means that the core
released the answer towards the caller's connection, not that anyone received it. Sammy records
no delivery, because a written reply does not show one. Nothing was measured about how long this
window is.

Also not covered: a caller that sent more than 65,536 bytes behind its waiting request before
leaving is not noticed, by the last check either, so an approval reads the message once and the
record says `served`; a caller that cancels, or stops waiting, and keeps
its connection is not noticed (#106). Nothing limits how fast a caller can ask and leave (#107).

A caller that ends its input while its request waits counts as gone even if it is still reading.
So `printf … | sammy bridge` for a read that needs approval is now answered `denied`.

**Considered and rejected**: a `sammy bridge` that delays closing its writing half until its
requests are answered (research R1). A client that exits without killing its bridge gives no
signal but the end of the bridge's input, so the delay would let the message be read for nobody;
and the bridge would have to parse the protocol, which its contract forbids.

## The script's limit

| Shown by | What it shows |
| --- | --- |
| S12, S13 (Linux, here) | a check stands before each of the ten requests; the number is the runner's 30 s deadline |
| SL01, SL02 (Linux, here) | `error timed-out` is parsed, and told as `unavailable`; one call |
| SL03 to SL06 (macOS CI legs, run 52186037300) | under `osascript` and against the stand-in, the script ends by itself after its limit and asks nothing more |
| Anything about Mail | **not shown** |

| Situation | Bound by this feature |
| --- | --- |
| The service is alive | 30 s, by the runner, as before |
| The service has gone; Mail answers each request, slowly | no request is started after 30 s of the script's own time (design) |
| The service has gone; Mail never answers one request | **none** |

The clock is a wall clock. A step back to before the script's start ends it; a smaller step back is
not seen and lengthens the limit by its size. The body was run under Node 22 on Linux against a
stand-in with a clock the test sets (not an `osascript` result): a jump past the limit, or to before
the start, at each of the first nine requests ended it with no further request, and at the tenth the
messages were returned.

The script runs one step at a time and cannot check anything while inside a request. From
familiarity, **unverified**: such a request times out by itself after about two minutes with
error `-1712`.

## Native steps

N23 (Mail suspended), N24 (Mail suspended and the starter killed) and N25 (an orderly stop during
a search): **not observed**. No Mac is available to this project.

## Tests of earlier specs that changed

| Test | Change |
| --- | --- |
| X29 | asserts `closed` `caller_gone`, `not_pending` and no read; it used to approve and expect nothing but that the service kept serving |
| RP09, RG09, RG13, RC02, RC03, RD05, RD07 | assert the closing and the lower read counts |
| S01 | the entry line carries the limit; the allow-lists gained `now`, `error timed-out`, `Date`, `late`, `limit`, `spent`, `started` |
| `tests/approvals.rs` | passes `Present` to `Registry::wait`, whose signature changed |
| `tests/audit_log.rs` L10 | five outcomes |
| `tests/readiness/audit.rs` | the two new words in its closed sets |
| `tests/harness/mod.rs` | every in-process rig now also asserts that `abandoned` goes with `caller_gone` |

No test had to be changed to keep its input open. No test was skipped, removed or weakened.

## Documents corrected

D01 to D05 and D07 to D23 of `contracts/document-corrections.md`: done. D06 (`mail-read.md`):
not needed, it says nothing about a caller that disconnects. D24 (the readiness transcript): not
needed, VL09 still matches it. Also amended: the note at the head of spec 009's
`protocol-diagram.md` and `scenario-matrix.md`, and the claim ledger of spec 010's `research.md`.

The search for `dropped unused`, `differs (#89)`, `stays waiting` and `#89` outside spec 011
finds: `docs/verification/remote.md` (the dated 2026-12-26 observations, with section 21 and
amended FR rows); the two amended notes of spec 009 and its `plan.md`; spec 009's `research.md`
and `tasks.md` (dated history); spec 006's `research.md` R7 (the sentence, kept and marked
wrong); `experiments/remote/README.md` and two test comments (saying "until then"); and one
comment in `src/service.rs` that does not contain the old claim.

## Deviations from the design

| Deviation | Reason |
| --- | --- |
| CG05 starts the approval after the departure has happened, not from a common barrier | as designed it failed (observed at round 61): the approval and the last check finished before the caller had left, and the read was rightly made |
| CG42: the search sent behind the abandoned read is **not** run | the read's reply cannot be written, which ends the connection (FR-014); the design's row said otherwise |
| `src/endpoint/unix.rs` is unchanged; `unsupported.rs` gained a `set_nonblocking` stub | the shared reader calls the standard library's `set_nonblocking` |
| `Service::ask` takes the caller's tag and presence as one private `Asker` | argument count |
| The gap is G16, not G14 | `readiness.md` already had G14 and G15 |
| VN14 reads the script's source file | VC07 forbids the release suite to link product code |
| N23 to N25 stand before N22 in the checklist | the matrix says so; research R10 said "after" |
| A request closed before the interface was told of it is not told of at all (contract §5) | review finding 1 below |
| Breakages were made in place, not in a scratch copy | disk space |

## Skipped checks

- Everything on macOS and Windows outside the hosted CI runners: no host.
- SL03 to SL06: macOS only.
- N23 to N25, and every earlier native row: no Mac.
- The macOS-target clippy of `experiments/remote`: its TLS library builds C code.
- The by-hand steps of spec 011's `quickstart.md` §3 and §4 on a real terminal.
- No real MCP client (#51).

## Issues

| Issue | State |
| --- | --- |
| #89 | commented; to be closed by the pull request |
| #72 | commented: settled in part |
| #78 | commented: pointer to the audit contract's sentence on `served` |
| #105 | the classic Outlook script has no limit of its own; unchanged |
| #106 | cancellation without a closed connection; unchanged |

| #107 | nothing limits how fast one caller can put requests in front of the owner; filed by the review |

No new issue was filed during the implementation.

## Review (2026-12-27)

An adversarial review of the uncommitted tree. Each finding was fixed in it.

| # | Finding | Shown by | Fix |
| --- | --- | --- | --- |
| 1 | Lines for the owner's interface piled up without bound when it took none (a console whose terminal is held) while callers asked and left; before spec 011 at most sixteen requests could be added per approval wait | CG14 failed (40 left after 20 callers). Through the debug executable, 14 threads for 4 s with 500,000-byte client names: 899,320 kB resident, 7,564 kB after the fix | a request closed as `caller_gone` before the interface was told of it is dropped from the queue |
| 2 | A connection that could not be set to look without waiting counted as a caller still there, so an approval would read | reading the code; no test can make that call fail | it counts as gone |
| 3 | The contract, spec, research and this record said that a caller with more than 65,536 bytes behind its request is noticed "when the wait ends". It is not: the last check does not see it either | reading `Incoming::gone`; CG34, CG36 | the documents |
| 4 | The script's contract said that a clock gone backwards always ends the script, and that the limit was "shown" on the macOS legs, which have not run | reading `late` | the documents |

Added: CG13, CG14, CG36 and CG44. CG14 was seen to fail before its fix; CG36 with the bound made
exclusive; CG44, with CG33 to CG36, with the bytes read ahead dropped. CG13 was not seen to fail.

## Requirements

"Met" means shown on Linux here; other platforms await CI.

| Requirement | Shown by | State |
| --- | --- | --- |
| FR-001 | the diff: no tool, option, wire method or dependency added | met |
| FR-002 | `crates/sammy-core` unchanged; no `unsafe` | met |
| FR-003 | cross-target clippy; `cargo +1.85 check` | partly: macOS and Windows tests not run |
| FR-004 | CG30 to CG32, CG09 | met |
| FR-005, FR-006 | CG01, CG25, X29, VA17 | met |
| FR-007 | CG02, X29, VA17 | met |
| FR-008 | CG05, CG07, CG13, CG40, VA18 | met |
| FR-009 | CG04, CG05, CG40 | met |
| FR-010 | CG03, CG41, VA19 | met |
| FR-011 | CG01 (within 1 s), X29 | met |
| FR-012, FR-013 | CG34, CG36; audit and owner-interface contracts, README, SECURITY | met |
| FR-014 | CG10, CG41 | met |
| FR-015 | CG09, CG42, CG43 | met |
| FR-016 | CG06 | met |
| FR-017 to FR-020 | CG20 to CG22, VL10 | met |
| FR-021 to FR-023 | S12, S13; SL03, SL05, SL06 | partly: the rows that run the script have not run |
| FR-024 | SL01, SL02 (SL04 not run) | met |
| FR-025, FR-026 | S01, S02, S05, S06, S09 to S13, the forbidden additions | met |
| FR-027, FR-028 | the script's contract, the macOS record | met |
| FR-029 | no change under `crates/sammy-mail-outlook/`; #105 | met |
| FR-030 to FR-032 | the CG and X rows | met on Linux |
| FR-033 | S rows, SL01, SL02; SL03 to SL06 | partly: the macOS legs have not run |
| FR-034 | BK1 to BK4 | met, with the breakages made in place |
| FR-035 | X29, the seven prototype rows | met |
| FR-036 | this record | met |
| FR-037 | "Documents corrected" | met |
| FR-038 | the prototype rows, its README, `remote.md` section 21 | met on Linux |
| FR-039 | VA17 to VA19, VL10, VN14, `readiness.md` | pass in the readiness run on commit `83a3c51` (2026-12-27T23:05:57Z, Linux x86_64, clean tree): 95 suite tests, 186 row records, all `pass` |
| FR-040 | N23 to N25 | met |
| FR-041 | synthetic fixtures only | met |
| FR-042 | #105, #106; comments on #89 and #72 | met |
