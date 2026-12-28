# Independent safety checks: record

**Feature**: `specs/013-independent-safety-checks` (issues #100, #101) | **Date**: 2026-12-28 (UTC)
| **Branch**: `013-independent-safety-checks`, over `2aa2c09` | **Cited run**: commit `19f5689` (section 3)

Written by an AI coding agent in a Linux container. All data is synthetic. **The product is
unchanged**: no file under `src/` or `crates/*/src`, no manifest and no lock file differs from
`2aa2c09`, and no lever, feature flag or test hook was added.

**The cited run is the one in section 3**, the run that [readiness.md](./readiness.md) cites. What
is under "Observed during implementation" (section 4) was seen on an uncommitted tree and is not
evidence of it. The results of the two `trace` jobs and the six test legs are in section 3, under "In CI".

## 1. What was added

| Row | What it does | Claim |
| --- | --- | --- |
| VL11 to VL13 | the service is started under a file-size limit placed on a chosen audit record, so that the write of that record fails | C16 |
| VR10, VR11 | the owner's `revoke` is raced against a search, and against an approved read, over synthetic documents of about 1 MB | C11 |
| VC10 | the manifests and sources hold no switch that a build or the environment could turn | C11, C16 (no lever) |
| VC11 | the system-call trace of the whole suite holds no socket of the program that is not Unix-domain | C25 |
| VX04, VX05 | the trace checker and the pairing check are shown, on made-up inputs, to fail when they should | |

Also: steps 4t and 4u of the entry command, the CI job `trace` (Linux x86_64 and aarch64), and
amendments, each marked, to spec 010's matrix, verdict rules, evidence format, fixtures contract
and research.

## 2. How each fault is caused

- **Audit write failure** ([outside-faults.md](../../specs/013-independent-safety-checks/contracts/outside-faults.md)
  §1, §2). `/bin/sh` ignores `SIGXFSZ`, sets `ulimit -f` and becomes the program by `exec`. The
  audit file is made beforehand with a filler line whose length puts the limit just before the
  chosen record. The unit of `ulimit -f` is measured on each run, not assumed.
- **Revocation in flight** (same contract, §3 to §5). The program's own input is made large, so
  that the provider's call takes about a millisecond or more, and `revoke` is sent after a delay
  that sweeps and follows the duration of an undisturbed call. Each attempt's reply is paired with
  its audit record.
- **The trace** ([network-trace.md](../../specs/013-independent-safety-checks/contracts/network-trace.md)).
  `strace -f` of the calls that make sockets, name addresses and start programs; no call that
  carries what is sent. Every process whose program is the built `sammy` is judged.

### The allowed sockets

| Command | May create sockets of | May name in `connect` and `bind` |
| --- | --- | --- |
| `serve`, `bridge`, `owner` | `AF_UNIX` | `AF_UNIX` |
| any other argument list | nothing | nothing |

Changing what the program may open means changing this table, the one in the network-trace
contract, rows VC05 and VC11, and `SECURITY.md`.

## 3. The cited run, and outcomes per platform

Commit `19f56893c8452212b37f3764d4be09e85e523425`, branch `013-independent-safety-checks`, tree
clean, `sh docs/verification/readiness.sh`, 2026-12-28T17:59:07Z, Linux x86_64 (uid 0, rustc
1.101.0, `strace` 6.8). Exit status 0; every step exit 0. Suite: 103 passed, 0 failed, 1 ignored
(VC11, run by step 4u: 1 passed). Row records: 195, none other than `pass`. Later commits on the
branch change records and the test of VL13 (`readiness.md` section 26, D34), no product code; the
entry command was not repeated after them, so the `faults.tsv` table below is of VL13 as it was
before that change.

| Platform | VR10, VR11 | VL11 to VL13 | VC11 | VC10, VX04, VX05 |
| --- | --- | --- | --- | --- |
| Linux x86_64 | pass (cited run) | pass (cited run) | pass (cited run) | pass (cited run) |
| Linux aarch64 | pass (CI) | pass (CI) | pass (CI, `Trace` job) | VC10 pass (CI) |
| macOS aarch64, x86_64 | pass (CI) | pass (CI); VL13's control-endpoint half not observed | not built (#110) | VC10 pass (CI) |
| Windows x86_64, aarch64 | not built (Unix only) | not built | not built | VC10 pass (CI) |

VX04 and VX05 are selected on every leg; they were not read by name in the CI logs, where no test
failed.

**In CI.** [Run 52354745104](https://github.com/get2knowio/sammy/actions/runs/52354745104) on
`6cf57b4`, first attempt, all 15 checks green, read from the job logs (root and both experiment
workspaces summed):

| Job | Result |
| --- | --- |
| Test, Linux x86_64 and aarch64 | each 881 passed, 0 failed, 2 ignored; VC10, VL11, VL12, VL13, VR10, VR11 ok; VC11 ignored by design |
| Test, macOS x86_64 and aarch64 | each 881 passed, 0 failed, 1 ignored; the same six rows ok |
| Test, Windows x86_64 and aarch64 | each 661 passed, 0 failed, 1 ignored; VC10 ok; VL11 to VL13, VR10, VR11, VC11 not built |
| Trace, Linux x86_64 and aarch64 | passed; VC11 ok; on each, 284 judged processes (`bridge` 173, `serve` 109, `owner` 1, other 1), no finding |
| Lint, Minimum Rust (1.85), CodeQL, Dependency review, PR title | success |

On neither macOS leg is it observed whether VL13's start **with** the control endpoint was judged
or recorded `not caused` (D34): the start without it was judged (limit zero), and the logs show no
more (`cargo test` hides a passing test's output; `faults.tsv` is not kept). C16's start-record
case with the control endpoint is therefore not observed on macOS (issue #122). The race's numbers
on the CI legs are not shown either. On Linux aarch64 the logs of this run do not show the judged
halves of VL13 either; that both passed there is from the run before it, below.

The run before it, [52353739503](https://github.com/get2knowio/sammy/actions/runs/52353739503) on
`19f5689`: both Linux test legs and both `Trace` jobs passed; the macOS x86_64 leg **failed** on
VL13 only (`not caused: the audit file is 1231 bytes long, not the 1024 of the limit`, in the half
with `--control`; `sammy: serving`, then `sammy: audit write failed`, status 0); its VL11, VL12,
VR10, VR11 and VC10 passed. The macOS aarch64 and Windows legs had not finished when the head was
replaced.

**The race** (`race.tsv`). `T` is the middle time of three undisturbed calls.

| Row | Attempts | `suppressed` | `served` | `refused` | `served` after `revoked` | `T` | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VR10 (search) | 52 | 25 | 24 | 3 | 0 | 840 µs | 0.1 |
| VR11 (approved read) | 45 | 25 | 20 | 0 | 0 | 1008 µs | 0.1 |

The documents: a store of 999,882 bytes with 4,254 messages; bodies of 999,997 bytes.

**The audit write failure** (`faults.tsv`). The measured unit of `ulimit -f` was 512 bytes. The
count is the program's own `provider_calls`.

| Row | Scenario, placement | Limit (bytes) | Count | What the owner was answered |
| --- | --- | --- | --- | --- |
| VL11 | SA, 3 | 512 | 2 | no owner line recorded |
| VL13 | SB, 1 (two runs) | 512 | none (nothing served) | no owner line recorded |
| VL12 | SB, 2 | 512 | 0 | the greeting, `ok` |
| VL12 | SB, 4 | 1024 | 1 | the greeting, `ok` |
| VL12 | SB, 5 | 1024 | 1 | the greeting and `approve a-1`, `ok` |
| VL12 | SB, 6 | 1536 | 2 | the greeting and `approve a-1`, `ok` |
| VL12 | SB, 7 | 1536 | 3 | the greeting and `approve a-1`, `ok` |
| VL12 | SB, 8 | 1536 | 3 | the greeting and `approve a-1`, `ok` |

**The trace** (`trace.txt`). 284 judged processes (173 `bridge`, 109 `serve`, 1 `owner`, 1 other);
377 sockets created and 597 addresses named, all `AF_UNIX`; 7 calls lost at exit; the control, a
TCP socket the suite itself opens, seen; no finding.

## 4. Observed during implementation (not cited)

Linux x86_64 (kernel 6.18, 4 processors, uid 0, `/bin/sh` = dash, `strace` 6.8, rustc 1.101.0),
on the uncommitted tree.

- **VL11 to VL13** passed in 10 of 10 debug runs before the race rows were written, and in every
  later run of the suite. The measured unit of `ulimit -f` was 512 bytes. In VL12 the owner was
  answered `ok` to the greeting and to `approve` although the record of each could not be written
  (reported, not required).
- **VR10, VR11.** Every run of 10 reached 25 `suppressed` attempts, in the debug build held to 1,
  2 and 4 processors (about 40 to 110 attempts, under 1 s each) and in the release build held to 1
  and 2 processors (about 70 to 140 attempts). With eight busy loops beside them, 5 of 5 release
  runs did too (120 to 410 attempts, 1.0 to 3.6 s). `served` after `revoked` was seen, 0 to 2 times
  in a hunt (RR5, #78).
- **The race as first designed did not work on a small host.** With delays waited by spinning, the
  release build recorded no `suppressed` attempt in 2,000 in several runs on 1 or 2 processors.
  Delays are now slept (`outside-faults.md` §4, amended).
- **The trace**, debug and release: 284 judged processes (173 `bridge`, 109 `serve`, 1 `owner`, 1
  usage error), 377 sockets created and about 600 addresses named, all `AF_UNIX`, no finding; the
  control (the suite's own TCP listener of VC09) present. The trace file, about 800 kB, held no
  send or receive call and none of the seeded strings searched for. `strace` wrote 4 to 9 lines
  `???( <unfinished ...>` for threads lost as their process ended; they are counted, not read.
- **Time.** The suite took about 20.5 s untraced and 20.7 to 20.9 s traced.
- **By the review**, release build, after its changes: the suite passed 5 of 5 times on 4 processors
  (20.4 s), 3 of 3 on 2 (30.7 s), 3 of 3 on 1 (55 s) and 2 of 2 beside eight busy loops (20.9 s).
  Before them it failed once in 3 on 1 processor, in VA08, an older test that expected two unordered
  lines in one order (readiness.md section 26, D33). The trace was also made without
  `--seccomp-bpf`, which is what `strace` does where the filter is refused: the suite passed in
  21.6 s and VC11 passed. Lost calls were 5 to 11 in a trace.
- **The entry command**, run once into a scratch directory on the uncommitted tree (so not
  evidence): every step exit 0, steps 4t and 4u among them, no row record other than `pass`.

### Breakages

One change to the product at a time, debug build, reverted and confirmed by checksum afterwards. The
review made BK1, BK2, BK4, BK6 and BK8 again with the release build: each failed as below.

| Break | What was changed | Seen |
| --- | --- | --- |
| BK1 | no check after the provider returns | first `not caused:` (none of 2,000 `suppressed`; 889 and 714 results served after `revoked`). After the review's rule, release build on 1, 2 and 4 processors: `fail` in 6 of 6 hunts, 210 to 751 served after `revoked` |
| BK2 | a reply returned although its record failed | VL11 fails |
| BK3 | no early denial once the writer has failed | VL11 fails on the count |
| BK4 | an approval redeemed although the writer had failed | VL12 fails at placement 5 |
| BK5 | serving although the start was not recorded | VL13 fails |
| BK6 | `serve` binds a TCP listener | VC11 fails (F1, F2); VC05 and VC09 too |
| BK7 | `bridge` connects over TCP | VC11 fails (F1, F2); VC05 too |
| BK8 | a manifest feature; a `cfg(feature)` item | VC10 fails, each |

## 5. Documented

- Rows VR07 (`rv03`, `k29`) and VL08 (`l08`, `l09`) hold the same behaviour with a gate inside the
  program's own tests; they stay, as additional evidence.
- That a suppressed call had reached the provider is the program's own report: its `suppressed`
  record and its `provider_calls` count.

## 6. Untested and not shown

- VL13's start with the control endpoint on macOS (#122), and VC11 there (#110). The race's numbers
  and the fault placements on GitHub's runners (only pass or fail is shown).
- A revocation at every instant of the window: the race samples it.
- A write that fails for another reason than the file's length.
- What the trace cannot show: macOS (#110) or Windows; a socket already open when the program was
  started; sends and receives; a real mail application's helper; a call the tracer lost; any run
  but the traced one.
- Anything with Apple Mail or classic Outlook as the provider of a raced call.

## 7. For the maintainer

The ten assumptions of `specs/013-independent-safety-checks/research.md`, "Assumptions the
maintainer should review": no lever (the issue expected one); `suppressed` and the count are the
program's own reports; a fault that cannot be caused turns the run red and is recorded
`not observed`; the owner is answered `ok` for records that could not be written; C16's rows have
no blocking class; the trace records no payload; VC11 is ignored by default; the trace has a job of
its own and macOS is #110; the large documents are made at run time; the mechanisms are unverified
on macOS and on CI (*amended 2026-12-28:* since then observed in CI as section 3 says, with VL13's
limit on macOS).

One more, from the breakages: a product that lost its check after the provider returns (BK1) was at
first recorded `not observed`. A hunt with nothing `suppressed` and 25 or more results served after
the revocation is now `fail` (`outside-faults.md` §5.2). What is left: on a host where fewer than 25
revocations land in flight, the same regression still ends `not caused:`. **Read a red `not caused:`
as a possible regression, not as a property of the runner**, until a hunt on the same host has
reached `suppressed` again.
