# Contract: scenario matrix

**Feature**: `specs/011-no-orphaned-work` | **Spec**: [../spec.md](../spec.md) | **Contracts**: [abandoned-requests.md](./abandoned-requests.md) (AR), [apple-script-limit.md](./apple-script-limit.md) (SL)

Every row is a test, or a step a person runs. Test names begin with their row in lower case.
"Calls" is the provider's own count of reads or searches at the end of the row; "previews" its
count of preview lookups. `DR` is spec 006's default read (`personal-inbox`, `p-receipt-06`) under
the policy that asks. `T3` is spec 006's one denial, byte for byte. All data is synthetic.

Rows of this feature use the prefixes `CG` (caller gone) and `SL` (script limit), which no earlier
matrix uses. S12 and S13 continue spec 007's S rows, because they are rules of the same file.

## 1. In process, on every platform (`tests/abandoned.rs`)

The caller's presence is a test value: a flag the test sets.

| Row | What | Steps | Expected | Calls |
| --- | --- | --- | --- | --- |
| CG01 | **gone while waiting** | `DR` on a thread; wait for `pending`; set gone | the call returns `T3` within 1 s; the owner's events hold `closed` `caller_gone`; nothing is waiting | 0; previews 1 |
| CG02 | **answers after it** | after CG01: `approve`, then `deny`, the same number | both false; no record is written for either | 0 |
| CG03 | **gone before the owner is asked** | gone set before `DR`; then the same with no interface attached | `T3`; no `pending` event; no number reserved for the owner to see; nothing waiting; reason `caller_gone`. With no interface: reason `approval_unavailable`, as Q11 | 0; previews 0 |
| CG04 | **approved, then gone before the read** | `DR`; an audit writer that sets gone when it is given the `approval_answered` record; `approve` | `approve` is true; the call returns `T3`; the grant is not redeemed | 0 |
| CG05 | **approval raced with departure** | `DR`; one thread sets gone and, **after it has**, another approves (every tenth time 40 ms later); 300 repetitions. *Corrected 2026-12-27 while building: with the two started together the approval and the last check can both finish before the caller has left, and the message is then rightly read; the guarantee (research R3) is about a departure that has happened* | in every repetition calls is 0 and the reply is `T3`; `approve` is true in some and false in others, both counted and printed, neither required | 0 |
| CG06 | an asked search | spec 006's `ask-work` search; set gone while it waits | as CG01 | 0 |
| CG07 | one reason only | `DR`; behind a barrier, gone is set and, in turn over 100 repetitions each: `deny`; `revoke`; the interface detaches; a reload installs a higher revision | exactly one closing reason is recorded on the `call` record each time; it is `caller_gone` or the other's | 0 |
| CG08 | the deadline and the departure | `DR`; advance the clock to the deadline and set gone before the next step | `approval_timeout` or `caller_gone`, one `call` record | 0 |
| CG09 | others are untouched | seventeen `DR` from seventeen callers; sixteen set gone; approve the seventeenth | sixteen `T3` with `caller_gone`; the seventeenth is served | 1 |
| CG10 | the denial is the one denial | the replies of CG01, CG03 and CG04 with one request `id` | equal to `T3` byte for byte | 0 |
| CG11 | a caller that stays | `DR` with a presence that is never gone; approve | spec 006's Q01, unchanged; the presence was asked at least three times | 1 |
| CG12 | a record that cannot be written | a writer that fails on the `call` record of CG01 | spec 006's L08 rule: later calls are `T3` before the policy is consulted | 0 |
| CG13 | both at once | 300 rounds: the approval and the departure released together, the caller still there when the owner starts to answer | per round one `call` record, and one story: read once, `approved` / `served`, the message returned; or not read, `caller_gone` / `abandoned`, `T3`. Never a read when `approve` was `not_pending`. *Added by the review* |
| CG14 | an interface that takes nothing | 20 callers ask and leave in turn while no event is taken and nothing is listed; then one that was listed | nothing is left for the interface; of the listed one, both lines. *Added by the review* |

## 2. The audit log (`tests/audit_log.rs`)

| Row | What | Expected |
| --- | --- | --- |
| CG20 | the three orders | the lines of AR §4 rows A, B and C, each byte for byte with a fixed clock |
| CG21 | the closed sets | `ReasonCode::ALL` holds `caller_gone` and `OutcomeCode::ALL` holds `abandoned`; both are named in spec 006's `audit-log.md` §3 and §6 (L10, extended); `abandoned` occurs only with `caller_gone` |
| CG22 | nothing of the caller | the records of CG01, CG03 and CG04, made with spec 006's seeded strings in every caller-controlled position, hold none of them (L12's scan, extended) |

## 3. The owner's console (`tests/owner_console.rs`)

| Row | What | Expected |
| --- | --- | --- |
| CG25 | the sixth reason | `{"closed":{"id":"a-1","why":"caller_gone"}}` is shown as `closed a-1: caller_gone`; a `why` outside the six is still OC14's misbehaving service |

## 4. The connection's reader (`src/endpoint/mod.rs`, unit tests, `cfg(unix)`)

A pair of connected Unix sockets inside the test; no service.

| Row | What | Expected |
| --- | --- | --- |
| CG30 | the end is seen | the peer closes: `gone()` is true, and stays true |
| CG31 | a half-closed peer | the peer shuts down its writing half and keeps reading: `gone()` is true; a reply written afterwards reaches the peer |
| CG32 | a silent peer | the peer stays open and sends nothing: `gone()` is false and returns at once (bounded by the test); the socket is blocking again afterwards |
| CG33 | nothing is lost | the peer sends three lines and a half, the test probes, the peer sends the rest and closes: the four lines are read in order, whole |
| CG34 | the look-ahead bound | the peer sends more than `LOOKAHEAD_BYTES` and closes: `gone()` is false while more than the bound is unread, and true once the lines have been taken |
| CG35 | the line bound survives | spec 005's `lines_are_bounded_and_the_next_is_read`, on the new reader, with a probe between the lines |
| CG36 | the bound itself | the peer sends exactly `LOOKAHEAD_BYTES` and closes: `gone()` is true; one byte more: false until the line is taken. *Added by the review* |

## 5. Through the executable (`tests/approvals_executable.rs`, `cfg(unix)`)

| Row | What | Steps | Expected |
| --- | --- | --- | --- |
| X29 (spec 006, **amended**) | a caller that leaves | the bridge is killed and reaped while its read waits; the test waits for the owner's `closed` line; `list`; `approve`; another bridge searches; stop | `closed` with `caller_gone`; `list` shows nothing waiting; `approve` answers `not_pending`; the search is served; `provider_calls=1` (the search); the audit file has AR §4 row B and no `served` for `mail.read` |
| CG40 | the approval at once | 50 times over one service: a read waits; the bridge is killed and reaped; `approve` is sent without waiting for the `closed` line | each `approve` answers `ok` or `not_pending` (counted, printed); at stop `provider_calls=0`; no record says `served` |
| CG41 | input ended, still reading | a bridge is given one `DR` and its input is closed; the bridge is left to run | the bridge prints `T3` and exits 0; the owner's interface is told nothing or `pending` then `closed` `caller_gone`; `provider_calls=0` |
| CG42 | the next request behind it | a bridge is given a `DR` and a search on two lines, then killed | the read closes with `caller_gone`; its reply cannot be written, which ends that connection, so the search behind it is **not** run; the service keeps serving. *Corrected 2026-12-27 while building: the row said the search is decided and recorded, against FR-014 and contract §2* |
| CG43 | all sixteen | sixteen bridges each wait on a read; all are killed | sixteen `closed` lines with `caller_gone`; a seventeenth connection is then served |
| CG44 | what is sent meanwhile | a caller that stays sends two searches and part of a third while its read waits, and the rest after the approval | the read and the three searches are answered in order, once each; `provider_calls=4`. *Added by the review* |

On targets without the endpoint nothing changes: `serve` reports unsupported (spec 006 X30), and
rows CG01 to CG25 run there in process.

## 6. The script's limit

| Row | Where | What | Expected | Runs on |
| --- | --- | --- | --- | --- |
| S01 (amended) | `crates/sammy-mail-apple/tests/script.rs` | the entry line | SL §2's text | all |
| S12 | same | a check before every request | SL §3 | all |
| S13 | same | the limit is the crate's deadline; no other number over 5000; `Date` only as `Date.now()` | SL §3 | all |
| forbidden additions (extended) | same | a check removed; `new Date()`; `Date.parse(out)`; another number over 5000 | each found by the rule named in SL §3 | all |
| SL01 | `crates/sammy-mail-apple/src/answer.rs` | the kind | `error timed-out` parses to the new kind; `timed-out ` (trailing space), `timedout`, `timed_out` are malformed | all |
| SL02 | `tests/apple_mail_provider.rs` | the mapping | the stand-in answers `error timed-out`: the search fails with `unavailable`; the transport was asked once | all |
| SL03 | `transport/system.rs` | the script ends by itself | test entry line with limit 300 ms; a stand-in whose first request takes 600 ms; the runner's deadline is the test's patience (120 s): the answer is `error timed-out` and the run took under 10 s | macOS legs |
| SL04 | same | a prompt stand-in, short limit | the answers of H01 to H07's cases are unchanged with the limit at 60,000 ms | macOS legs |
| SL05 | same | slow only at the last request | the messages are returned: nothing is checked after the last request | macOS legs |
| SL06 | same | a slow request in the middle | a stand-in slow at its fifth request: `error timed-out`; the stand-in counts the requests it received: none after the fifth | macOS legs |

A stand-in is "slow" by spinning on its own clock; it addresses no application. **These rows show
the script runner and the language, and nothing about Mail.**

## 7. The remote prototype (`experiments/remote/e2e/tests/`)

Each row's expected column is spec 009's `contracts/scenario-matrix.md`, unchanged; what changes
is what the test asserts (research R12).

| Row | File | Asserts after this feature |
| --- | --- | --- |
| RP09 | `pairing.rs` | after each hostile frame the link is closed and the waiting request closes with `caller_gone`; never `approved`; `provider_calls=0` |
| RG09 | `hostile_gateway.rs` | closed; `approve` afterwards is `not_pending`; `provider_calls=0` |
| RG13 | `hostile_gateway.rs` `rg13_a_cancelled_request_gets_no_answer` | as RG09 |
| RG13 (pairing gone) | `hostile_gateway.rs` | **unchanged**: no cancel arrives; the read is made and the connector discards it |
| RC02 | `cancel.rs` | none waiting after the cancel; `approve` is `not_pending`; the service's read count excludes it |
| RC03 | `cancel.rs` | none waiting after the deadline; `deny` is `not_pending`; nothing read |
| RD05 | `devices.rs` | the old request is closed; nothing is read for it |
| RD07 | `devices.rs` | closed; `approve` is `not_pending`; `provider_calls=0` |

## 8. The release verification (`tests/release_claims.rs`, spec 010's matrix and record)

| Row | What | Expected | Claim |
| --- | --- | --- | --- |
| VA17 | attach; a read waits; the client's bridge is killed; `list`; `approve a-1`; stop | `closed` `caller_gone`; nothing listed; `not_pending`; `provider_calls=0` | C41 |
| VA18 | as VA17, twenty times, `approve` sent at once | `provider_calls=0`; no `served` record | C41 |
| VA19 | a client whose input has ended sends a read | `DENIED`; the owner is not left with a waiting request | C41 |
| VL10 | the audit file after VA17 | AR §4 row B; every line passes the suite's own format check with the two new words | C41, C13 |
| VN14 | the Apple Mail script's own time limit | text rules and the Rust stand-in: observed here; the macOS stand-in rows: CI; against Mail: **not observed** | C29 |

Claim **C41** (asserted): "A request whose caller has gone is closed: it leaves the owner's list,
a later answer is `not_pending`, nothing is read, and the audit record says `abandoned`."
Residual risk **RR10**: the window after the last check, the look-ahead bound, and #106.
Gap **G16**: N23 to N25. *Corrected 2026-12-27 while building: this said G14, which `readiness.md` already uses, as it does G15*

## 9. Native steps (`docs/verification/macos.md` §3) — a person on a prepared Mac

| Step | What | Recorded | Result |
| --- | --- | --- | --- |
| N23 | Mail suspended, the starter alive | the tool's line; whether `osascript` is gone | not observed |
| N24 | Mail suspended, the starter killed | whether and when `osascript` ends by itself | not observed |
| N25 | an orderly stop of the service during a search | whether `osascript` remains, and how long | not observed |

They are run before N22 (clean-up), with the snapshot comparison of N10 and N12 around them.

## 10. Breakages (research R14)

| Breakage | Made in a scratch copy | Must fail |
| --- | --- | --- |
| BK1 | the wait does not ask the presence | CG01, X29, VA17 |
| BK2 | the check after the approval is removed | CG04; and CG05, CG40 or VA18 counts a read |
| BK3 | the check before asking is removed | CG03 |
| BK4 | one `late` check is removed from the script | S12 |

## 11. Requirements to rows

| Requirement | Rows |
| --- | --- |
| FR-004 | CG30 to CG32, CG09 |
| FR-005, FR-006 | CG01, CG25, X29, VA17 |
| FR-007 | CG02, X29, VA17 |
| FR-008 | CG05, CG07, CG13, CG40, VA18 |
| FR-009 | CG04, CG05, CG40 |
| FR-010 | CG03, CG41, VA19 |
| FR-011 | CG01 (1 s), X29 |
| FR-012, FR-013 | CG34, CG36; the documents (document-corrections.md) |
| FR-014 | CG10, CG41 |
| FR-015 | CG09, CG42, CG43 |
| FR-016 | CG06 |
| FR-017 to FR-020 | CG20 to CG22, VL10 |
| FR-021 to FR-023 | S12, S13, SL03, SL05, SL06 |
| FR-024 | SL01, SL02, SL04 |
| FR-025, FR-026 | S01, S02, S05, S06, S09, S10, S11, the forbidden additions |
| FR-027, FR-028 | SL §5; N23 to N25; the macOS record |
| FR-029 | no change to `crates/sammy-mail-outlook/` (checked in review); #105 |
| FR-030 to FR-033 | the "Runs on" columns above |
| FR-034 | BK1 to BK4 |
| FR-035 | X29, §7 |
| FR-036 to FR-042 | document-corrections.md; §7; §8; §9 |
