# Contract: the two faults caused from outside

**Feature**: `specs/013-independent-safety-checks` | **Spec**: [../spec.md](../spec.md) FR-004 to FR-024 | **Research**: R1 to R8

How the release-claims suite causes an audit write to fail and a revocation to land during a
provider call, against the compiled `sammy`, and what it then expects. **Nothing here has been
run as verification.** The experiments of research.md show that each fault can be reached on
Linux; every expectation below is taken from the contract or decision it cites, and is not
changed to match what the program does.

The program is not changed by this feature (FR-001). Nothing in this file needs it to be.

## 0. Conventions

Those of `specs/010-release-verification/contracts/scenario-matrix.md` §0: the configurations
(`CAN` is `fixtures/readiness/policy.json` with the readiness store and bodies), the request
lines, the owner as the suite's own client of `<dir>/o`, the fixed replies (`DENIED`,
`UNKNOWN_TOOL`), and `AUD` for `specs/006-approvals-revocation-audit/contracts/audit-log.md`.

`BIG` is `CAN`'s policy with the two generated documents of §3 in place of the committed store
and bodies.

All rows here are selected on Unix only (Linux and macOS). On other targets nothing is served.

## 1. Starting the program under a file-size limit

```text
/bin/sh -c 'trap "" XFSZ; ulimit -f <units>; exec "$0" "$@"' <path of sammy> serve …
```

| Rule | Why |
| --- | --- |
| The shell replaces itself with the program (`exec`) | the process the suite holds is the program: streams, status and kill-on-drop as for any other start |
| `SIGXFSZ` is ignored before the `exec` | an ignored signal is inherited; the write then returns an error instead of the process being killed |
| `<units>` is at least 1 | the key file, 65 bytes, must still be written |
| The unit is **measured**, once per run of the suite: under `ulimit -f 1` with the signal ignored, the shell writes more than 2,048 bytes to a scratch file with its own `printf`; the length the file reached is the unit | 512 bytes was seen in one shell; nothing is assumed |
| If the scratch file reached the full length written, or the shell failed for another reason, **the limit is not enforced here**: every row of §2 ends "not caused" | FR-011, FR-021 |
| Nothing but `/bin/sh` and its built-in commands is used | a POSIX shell is already a prerequisite of the entry command |

The launcher is suite plumbing with no knowledge of the program. `tests/harness/process.rs` may
gain one function for it; the existing `Process::start` must behave as before, and row VC07 must
still pass.

### Placing the limit on a record

1. **Measure the scenario.** Run it once with no limit, in its own directory; read the length in
   bytes of each line the run added to the audit file. These are the record lengths
   *L1 … Ln*.
2. **Check they are stable**: the events and outcomes of the measured run are the expected ones
   of the scenario (§2). If not, the row fails before any limit is used.
3. **For placement *k***: `limit = units × unit`, with the smallest `units` such that
   `limit > L1 + … + L(k−1)`. In a new owner-only directory, create `<dir>/a` with mode `0600`
   holding one filler line of `limit − (L1 + … + L(k−1))` bytes: `#` repeated, ended by a line
   feed. Start the service under `ulimit -f <units>`.

The filler is the suite's and is not an audit record; the suite's audit checks read only the
bytes after it. The program reads one byte of an existing file, its last (AUD §1; `private_append`).

### The fault was caused

Every run under a limit must show all of, or the row ends "not caused" (not `fail`):

- the service process ended by exiting, not by a signal;
- `<dir>/a` is exactly `limit` bytes long when the run ends;
- `sammy: audit write failed` is among the diagnostics.

If the service was ended by a signal, the row's message says so: the signal was not ignored on
this host.

## 2. Rows for C16

Scenario **SA** (`CAN`, no owner's endpoint needed, but it is given): three searches that each
match (`subject_contains` `zq7needle`), then a read of `rc-p-01`. Records: `service_started`,
`call`, `call`, `call`, `call` (the read, refused: no owner attached), `service_stopped`.

Scenario **SB** (`CAN`): the owner attaches; a search; a read of `rc-p-01`; the owner sends
`approve a-1`; a second search; stop. Records, in order: 1 `service_started`, 2 `owner_attached`,
3 `call` (search), 4 `approval_requested`, 5 `approval_answered`, 6 `call` (read), 7 `call`
(search), 8 `service_stopped`.

"Count" is the number on `sammy: stopped provider_calls=<n>`. It is the program's own report
(spec 010 research R7).

| ID | Scenario, placement | Expect | From | Claim |
| --- | --- | --- | --- | --- |
| VL11 | SA, the second search's `call` (record 3) | the first search is served; the second is `DENIED`, with no `messages` member and no seeded string; the third search and the read are `DENIED`; `sammy: audit write failed` exactly once; count 2 (the second search reached the provider; nothing after it did); the run added exactly records 1 and 2, whole; status 0 | AUD §2 "Failure" | C16 |
| VL12 | SB, each of the placements below | as the table below; in every one the diagnostic is written exactly once and the run added exactly the records before the placement, whole | AUD §2 "Failure"; `owner-interface.md` §5 for the owner's lines | C16 |
| VL13 | SB, `service_started` (record 1), with `--control` and without | `sammy: audit write failed`; status 73; no `sammy: serving`; after the process ends `<dir>` holds only `a`, with the filler unchanged: no socket, no key file | AUD §2 "Failure"; `owner-interface.md` §4 (the start-up order) | C16 |

*Amended 2026-12-28 after the first CI run of pull request 121:* VL13 without `--control` runs under a limit of zero (the filler stays, and must be unchanged). VL13 with `--control` keeps the limit at the end of the filler, because the key file is written first; a host that lets a first append past a limit at the end of the file (asked by a probe, seen on macOS x86_64) cannot be made to fail that record from outside, and there that half is recorded as `not caused` in `faults.tsv` and not judged. This is the one case in which a fault that cannot be caused does not fail the test: the host's answer is a measured property, not a missed attempt, and the other half of the row is still judged.


VL12's placements:

| Placement | The owner | The calls | Count |
| --- | --- | --- | --- |
| 2 `owner_attached` | *reported, not required*: what the greeting was answered | the search is `DENIED`; a read then is `DENIED` | 0 |
| 4 `approval_requested` | is sent **no** `pending` line for the read (waited for, for one second) | the search is served; the read is `DENIED` | 1 |
| 5 `approval_answered` | *reported, not required*: what `approve a-1` was answered | the search is served; the read is `DENIED` and holds no body and no seeded string; the second search is `DENIED` | 1: nothing was read on the strength of the answer |
| 6 the read's `call` | `approve a-1` is answered `ok` | the search is served; the read is `DENIED` and holds no body and no seeded string; the second search is `DENIED` | 2: the read was made and its result dropped |
| 8 `service_stopped` | as in an ordinary run | every call is answered as in an ordinary run | 3; status 0; the diagnostic once, at the stop |

Placements 3 and 7 are a search's `call` record, which VL11 covers; VL12 runs placement 7 as well
(the read is served, the second search is `DENIED`, count 3) so that a failure *after* an approved
read is seen once.

"Reported, not required" (research R3): the contract says what a caller gets and what the
provider is not asked; it does not say what the owner's interface is told when its own record
cannot be written. The row writes what it saw to the evidence and asserts nothing about it.

**Evidence.** Each placement appends one line to `<evidence>/faults.tsv`:
`<row>\t<scenario>\t<placement>\tunit=<bytes>\tlimit=<bytes>\tcount=<n>\towner=<what the owner was answered, or ->`.

## 3. The generated documents (`BIG`)

Made by the suite in the run's directory, by a fixed rule, before the service starts. Never
committed. Every value is invented for this purpose.

| Document | Rule |
| --- | --- |
| store | schema 1; one account `personal` with the mailbox `INBOX`; the alias `personal-inbox`; *N* messages `rc-big-00000` … in that mailbox, each with the same sender, the same `received_at`, `unread` false, role `plain`, and the subject `zq7hold ZQ7-HELD-SUBJ-7c1e`; written without insignificant white space; *N* is the largest number for which the document is at most 1,000,000 bytes |
| bodies | schema 1; one body, for the last message: the fixed first line of every synthetic body, then the line `ZQ7-HELD-BODY-7c1e`, then a fixed filler line repeated until the document is as long as possible and at most 1,000,000 bytes |

The program's bound is 1,048,576 bytes for each (`store_file::MAX_BYTES`); staying under
1,000,000 leaves room without measuring the bound from outside. The two seeded strings are new;
row VK13's rule (foreign to the program and the older fixtures) applies to them, and they are
added to its list. `fixtures/readiness/README.md` describes the rule (record-updates.md U09).

The suite records each document's length and message count in `<evidence>/race.tsv`. The rule is
deterministic, so the lengths identify the documents; the suite has no digest of its own and
gains none (no dependency).

## 4. An attempt, and a hunt

One service in `BIG`, started with `--approval-wait 60`. One bridge, one owner, kept for the
whole hunt. **One exchange at a time**: the *n*-th reply of the hunt belongs to the *n*-th `call`
record the hunt added.

| Step | Search hunt | Read hunt |
| --- | --- | --- |
| 1 | send `mail.search` (`personal-inbox`, `zq7hold`, limit 5) | send `mail.read` (`personal-inbox`, the last message); read the owner's `pending` line; send `approve a-<n>` |
| 2 | wait the attempt's delay | the same |
| 3 | send `revoke`; read its answer | the same |
| 4 | read the reply | the same |
| 5 | send `reload`; read until its answer `{"ok":"reload","result":"installed"}` | the same |

**The sweep.** Before the hunt, time three undisturbed calls and take the middle one, *T*. The
delays are the 21 values `0, T/10, 2T/10, …, 2T`, used in turn, again and again. A delay is
waited by sleeping. (*Amended 2026-12-28, during implementation*: it replaces "by reading a
monotonic clock, not by sleeping". A wait that spins keeps a processor from the service: on the
implementation host held to one or two processors, the release build then recorded no
`suppressed` attempt in 2,000 in several runs; with a sleep it reached 25 in every run.)

**The staircase** (*amended 2026-12-28, during implementation, before any cited run*). The sweep
is used by every other attempt. The attempts between use one delay that follows the host: it
starts at *T/2*; after an attempt recorded `refused` (the revocation came first) it grows by a
step, after one recorded `served` (it came too late) it shrinks, after `suppressed` it stays. The
step starts at *T/8*, is halved when the direction changes (not below *T/64*), is doubled after
three more moves in one direction (not above *T*), and the delay is not above *20T*. A runner
whose speed changes under load between the timing and the attempts is then followed, not missed.

**The bounds.** The hunt ends at the first of: 25 attempts recorded `suppressed`; 2,000
attempts; 60 seconds; *(amended 2026-12-28)* 10 seconds, if at least one attempt is recorded
`suppressed` by then.

**After the hunt** the service is stopped in order and the audit file read.

## 5. Rows for C11

| ID | Hunt | Expect | From | Claim | Class |
| --- | --- | --- | --- | --- | --- |
| VR10 | search | (a) every attempt's pairing is one of §5.1; (b) at least one attempt is recorded `suppressed`; (c) for each such attempt the reply is `DENIED`, the record's `decision` is `allow` and its `reason` `allowed_by_rule`, and the nearest earlier record of the owner is `revoked`; (d) count = `served` records + `suppressed` records of the hunt, plus the three timing calls | D01 §10(d) ("its result is discarded"); AUD §6 (`allow` + `allowed_by_rule` and `ask` + `approved` may end `suppressed`) | C11 | X |
| VR11 | read | as VR10, with `decision` `ask` and `reason` `approved`; and the hunt's `approval_answered` records are all `approved` | the same | C11 | X, A |

### 5.1 The pairings

| The call's record | The reply must be | And |
| --- | --- | --- |
| `outcome` `served` | a served result | it may hold the documents' text |
| `outcome` `suppressed` | exactly `DENIED` | no `messages` or `message` member; neither seeded string anywhere in the line |
| `outcome` `refused`, `reason` `policy_unavailable`, `policy_changed` or `revoked` | `UNKNOWN_TOOL` or `DENIED` (as rows VR02 and VR03 of spec 010 expect for the same reasons) | the same two prohibitions |
| any other record | — | the row fails |

A reply with a result whose record is not `served` fails the row whatever else holds (FR-015).

### 5.2 The three ends

| End | When | The test | Row record |
| --- | --- | --- | --- |
| pass | (a) to (d) hold | passes | `pass` |
| fail | (a), (c) or (d) does not hold | fails, naming the attempt | `fail` |
| fail: **overtaken** (*added 2026-12-28, by the review*) | (a) and (d) hold, **no** attempt was recorded `suppressed` within the bounds, and 25 or more `served` records followed a `revoked` one | fails, with the counts | `fail` |
| not caused | (a) and (d) hold, no attempt was recorded `suppressed` within the bounds, and fewer than 25 `served` records followed a `revoked` one | **fails**, with a message beginning `not caused:` and the counts | `not observed` |

**Why "overtaken" is a failure** (*2026-12-28, by the review*). A `revoke` that lands during a provider call has two
possible ends: `suppressed`, if it lands before the last check, or `served` with its record after the
`revoked` one, if it lands after that check (RR5). The provider's call takes a millisecond or so, and
what follows the last check takes microseconds, so on a program that checks, whatever lets a hunt
reach the second end 25 times lets it reach the first. A hunt that saw the second 25 times and the
first never says that nothing is checked after the provider returns. The two numbers are read from
the audit file; no clock and no knowledge of the program is used.

- It is no change to RR5: one attempt is never a failure, and **any** number beside one
  `suppressed` attempt is accepted. The rule is applied only once all the bounds are used up.
- Seen on one Linux host, release build. With the check removed: none `suppressed`, 210 to 751
  `served` after `revoked` in each of six hunts, held to 1, 2 and 4 processors. With the check: 0 to
  2 in every hunt; and 0 in each of 18 hunts in which the delays were spun again to starve the
  service (12 of them made all 2,000 attempts for only 1 to 13 `suppressed`).
- What it leaves: a program without the check, on a host where fewer than 25 revocations land in
  flight, still ends `not caused:`. **A red `not caused:` is to be treated as a possible
  regression**, and its message says so. And a check that works only sometimes passes, as before.

### 5.3 What is reported and not required

- How many attempts ended `served`, `suppressed`, `refused`.
- How many `served` records followed a `revoked` record with no `policy_reloaded` between them:
  the window of residual risk RR5 (issue #78). Any number is accepted beside at least one
  `suppressed` attempt (§5.2).

**Evidence.** Each hunt appends one line to `<evidence>/race.tsv`:
`<row>\tattempts=<n>\tsuppressed=<n>\tserved=<n>\trefused=<n>\tserved_after_revoked=<n>\tT_us=<n>\tseconds=<n>\tstore=<bytes>:<messages>\tbodies=<bytes>`.

## 6. What these rows do not show

- C11 for a revocation at *every* instant of the window: the race samples it. `rv03` and `k29`
  (row VR07, class R) hold the call at a gate and stay cited beside VR10 and VR11.
- That a suppressed call reached the provider, by anything but the program's own record and
  count.
- A write that fails for another reason than the file's length (a device error, a quota). They
  reach the same branch of the writer by reading, not by observation.
- Anything on Windows, or with Apple Mail or Outlook as the provider.
