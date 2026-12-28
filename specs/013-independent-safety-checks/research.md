# Research: Independent Safety Checks

**Feature**: `specs/013-independent-safety-checks` | **Spec**: [spec.md](./spec.md) | **Date**: 2026-12-28

Everything here was produced in a Linux x86_64 container, as uid 0. **Nothing was run on macOS,
on aarch64, on a GitHub runner or on Windows, against Apple Mail, or against Outlook.** The code
was read at commit `2aa2c09` (branch `013-independent-safety-checks`, off `main`). Unlike the
research of specs 010 and 011, small experiments **were** run for this document, with throwaway
scripts in a scratch directory outside the repository and synthetic fixtures only; they are in
"Experiments" below. They are not results of the release-claims suite and no record may cite
them as such.

## How to read the labels

| Label | Meaning |
| --- | --- |
| read | Read in this repository's code or documents at `2aa2c09`, at the cited file and line. |
| experiment | Seen in this session, in this container, with a throwaway script and the debug build of `2aa2c09` (`target/debug/sammy`, rebuilt with `cargo build --locked` on 2026-12-28), unless the row names the release build. Not a result of the suite. |
| observed earlier | Recorded as observed in an issue or a verification record, with its date. Not repeated here. |
| unverified, from familiarity | Recalled from general familiarity with an operating system, a tool or GitHub's runners. **No source was retrieved for it.** It is a hypothesis for a test, not a fact. |
| design | A choice made here. It has not been built or run. |

No host outside the environment's allowed set was fetched, and none was worked around. `strace`
6.8 was already installed in the container; nothing was installed.

## What was read

- Issues #100 and #101 in full, through the GitHub API, on 2026-12-28. Neither has a comment. The open issue list was read on the same day; #102, #104, #106, #107, #48, #78 and #97 bear on this feature.
- `AGENTS.md`, `README.md`, `SECURITY.md`, `.specify/memory/constitution.md`, `.github/workflows/ci.yml`.
- `src/audit.rs`, `src/service.rs`, `src/main.rs`, `src/cli.rs`, `src/provider.rs`, `src/endpoint/unix.rs`, parts of `src/endpoint/mod.rs` and `src/store_file.rs`.
- `crates/sammy-core/src/engine.rs` (`Dispatch::run`), `crates/sammy-mail-memory/src/lib.rs` (the provider), `crates/sammy-mail-apple/src/transport/system.rs` (the path of the script runner).
- `tests/release_claims.rs` (the header, VC05, VC07, VC09, VO01/VF01, VR09), `tests/readiness/{service,evidence,wire,owner}.rs`, `tests/harness/process.rs`.
- The tests the two claims rest on: `tests/revocation.rs`, `tests/audit_log.rs`, `crates/sammy-core/tests/grants.rs`.
- `docs/verification/readiness.md` and `readiness.sh`; `specs/010-release-verification/contracts/*.md` and its research R1, R2, R6, R7; `specs/006-approvals-revocation-audit/contracts/audit-log.md` §2.
- `specs/011-no-orphaned-work/` as the model for these documents.

## The code as it is

### The audit file and its writer

| Fact | Where | Label |
| --- | --- | --- |
| The audit path must be absent, or a regular file not reached through a link, with no group or other bit, owned by the owner of its directory. A FIFO, a device, a directory or a link is refused before anything is written | `src/endpoint/unix.rs:198-215` | read |
| It is opened for reading and appending; an existing file's content and mode are not changed; one byte, the last, is read, and a line feed is appended if the last line was cut | `src/endpoint/unix.rs:215-246` | read |
| A record is one `write_all` of the whole line, then a flush. Any error sets a flag for good and nothing more is written | `src/audit.rs:365-382` | read |
| A call made after the flag is set is answered `denied` before anything is decided | `src/service.rs:320-322` | read |
| A call whose own record cannot be written is answered `denied` and what it held is dropped | `src/service.rs:336-340` | read |
| A read's `approval_requested` record is written before the owner can see the request; if it fails the call is `denied` | `src/service.rs:480-487` | read |
| After the owner's answer, a set flag denies the call before the grant is redeemed | `src/service.rs:511-515` | read |
| `sammy: audit write failed` is reported for the first failure only | `src/service.rs:287-301` | read |
| A service whose start record cannot be written says so and returns status 73 after its endpoints were made; they are removed when `serve` returns | `src/main.rs:201-214`, `src/main.rs:111-131` | read |
| `revoke` "takes effect whether or not it can be recorded"; an owner's `approve` whose record fails is still answered to the owner | `src/service.rs:751-762`, `src/service.rs:731-740`, `src/service.rs:826-831` | read |
| The contract: a failed record makes the call's reply `denied` and drops its result; later calls are `denied` without a provider call, as is a waiting call even if then approved; the diagnostic is written once | `specs/006-approvals-revocation-audit/contracts/audit-log.md:23` | read |
| The key file is 64 characters and a line feed, written once at start | `src/main.rs:194-197`, `src/main.rs:250-251` | read |

### The revocation and the provider call

| Fact | Where | Label |
| --- | --- | --- |
| The engine's lock is released before the provider is called, so that the owner can revoke meanwhile | `src/service.rs:414-417`, `src/service.rs:533-536` | read |
| `Dispatch::run` checks for a changed policy, calls the provider, and checks again; a change while the provider ran drops whatever it answered, as `Outcome::Suppressed` | `crates/sammy-core/src/engine.rs:609-633` | read |
| A suppressed call is recorded with `outcome` `suppressed` and the reason that authorized it, and answered `denied` | `src/service.rs:607-612` | read |
| The in-memory provider's search walks every message of the bound mailbox, lower-cases each subject, and sorts the matches | `crates/sammy-mail-memory/src/lib.rs:357-395` | read |
| Its read finds the message and clones its body | `crates/sammy-mail-memory/src/lib.rs:398-412` | read |
| The store and the bodies document are read once, at start, each at most 1 MiB | `src/main.rs:58-86`, `src/store_file.rs:14` | read |
| The Apple Mail provider starts `/usr/bin/osascript` by its absolute path, in the macOS build only | `crates/sammy-mail-apple/src/transport/system.rs:15` | read |
| On macOS the suite sends no call to a service with Apple Mail selected | `specs/010-release-verification/research.md` R13; `docs/verification/readiness.md` §29, 7 | read |
| The tests C11 rests on hold a gate inside a spy provider and revoke while it is closed | `tests/revocation.rs:83-113`, `crates/sammy-core/tests/grants.rs:789-815` | read |
| The tests C16 rests on make the writer fail in process | `tests/audit_log.rs:449-493` | read |

### The command line, the build and the suite

| Fact | Where | Label |
| --- | --- | --- |
| "Everything comes from the arguments: no environment variable, configuration file or default location is read" | `src/cli.rs:1-2` | read |
| The only use of `std::env` in the program is `args_os`; `env!` is used once, for the package version | `src/main.rs:43`, `src/mcp/reply.rs:82` | read |
| No manifest of the five packages has a `[features]` table, a build script or a profile section. Conditions on compilation in the sources name only `test`, `unix`, `windows` and `target_os` | `Cargo.toml`, `crates/*/Cargo.toml`; a search of `src/` and `crates/*/src/` | read |
| CI lints and tests with `--all-features` on every leg and builds the release build without features | `.github/workflows/ci.yml:33`, `:75-77` | read |
| Every action in the workflow is pinned by commit: `actions/checkout` and `Swatinem/rust-cache` | `.github/workflows/ci.yml:24-26` | read |
| The suite starts the program with `Command::new(SAMMY)` and kills it on drop | `tests/harness/process.rs:113-136`, `:203` | read |
| The suite's files may name no product code; the only `#[path]` is `harness/process.rs` | `tests/release_claims.rs:485-517` (VC07) | read |
| VC09 opens a TCP listener in the suite's own process, checks that its sampler sees it, and then samples the service and one bridge at five steps | `tests/release_claims.rs:3364-3408` | read |
| Row records are `pass` or `fail`, appended as each test ends | `tests/readiness/evidence.rs:72-97` | read |
| The entry command runs the suite once against the release build and writes `commands.tsv` and `counts.txt` | `docs/verification/readiness.sh:129-209` | read |
| C11 and C16 are the only claims that may rest on re-run tests; the `go` sentence must name them | `specs/010-release-verification/contracts/verdict-rules.md` §4, §6 | read |
| A change to the verdict rules after the first run is a finding the record must report | `specs/010-release-verification/contracts/verdict-rules.md:5-7` | read |

## Experiments

All on 2026-12-28, Linux x86_64 (kernel 6.18), uid 0, 4 processors, `/bin/sh` is `dash`, the
debug build unless said. The scripts were Python, kept outside the repository, and spoke the
client and owner protocols over the two sockets directly. Fixtures: `fixtures/readiness/*` and
documents generated from the same shapes.

### E1. A file-size limit set by the shell, as uid 0

| What was done | What was seen |
| --- | --- |
| `sh -c 'ulimit -f 1; head -c 4096 /dev/zero > f'` | the shell reports "File size limit exceeded", status 153 (128 + 25); `f` is 512 bytes |
| the same with `trap "" XFSZ;` first | `head` reports "File too large", status 1; `f` is 512 bytes |
| `sh -c 'trap "" XFSZ; ulimit -f 2; exec sammy serve …'` (`CAN` configuration), then 8 searches and a read | 3 searches served; the 4th `denied`; the rest `denied`; `sammy: audit write failed` once; `sammy: stopped provider_calls=4`; status 0; the audit file is exactly 1,024 bytes and ends in a cut line |
| `ulimit -f 0`, with `--control` | status 73, `sammy: control endpoint cannot be created` (the key file is the first write to fail); nothing served |
| `ulimit -f 0`, without `--control` | status 73, `sammy: audit write failed`; the audit file is empty; the directory holds only it |

So: the limit applies to uid 0; an ignored signal is inherited through the shell's `exec`; the
unit of `ulimit -f` in this shell is 512 bytes; the program turns the refused write into the
flag, as the contract says.

### E2. The limit placed on a chosen record

A scenario was run once without a limit (attach; a search; a read; `approve`; a second search;
stop) and its eight records were measured: 207, 208, 227, 231, 219, 215, 227 and 210 bytes. It
was then run again under a limit, with the audit file made beforehand as one filler line whose
length put the limit at the first byte of record *k*.

| First record that could not be written | What was seen |
| --- | --- |
| 1, `service_started` | status 73; `sammy: audit write failed`; nothing served |
| 2, `owner_attached` | the owner's greeting was answered `ok`; the search was `denied`; `provider_calls=0` |
| 3, the search's `call` | the search was `denied`; `provider_calls=1` (the provider was reached and its result dropped) |
| 4, `approval_requested` | the search was served; the owner was never sent a `pending` line; `provider_calls=1` |
| 5, `approval_answered` | the owner was answered `{"id":"a-1","ok":"approve"}`; the read was `denied`; the second search `denied`; `provider_calls=1`: nothing was read |
| 6, the read's `call` | the read was `denied` although it had been approved and made; `provider_calls=2` |
| 7, the second search's `call` | the read was served; the second search `denied`; `provider_calls=3` |
| 8, `service_stopped` | everything served; `sammy: audit write failed` at the stop; status 0 |

These runs had `--control`. What the run directory held after the status 73 of run 1 was
**not looked at** with `--control` (E1 looked without it).

In every run from 2 to 8 the file was exactly as long as the limit, ended with a whole line, and
held exactly the records before *k*. The diagnostic appeared once.

### E3. A revocation raced against a search

A store of 4,900 synthetic messages in one mailbox, each matching the search (1,029,192 bytes;
5,400 messages made a document of 1,134,192 bytes, which was refused: `sammy: store file cannot
be read`). One search took about 5.7 ms as seen by the client (debug build). Each attempt: send
the search; wait a delay stepped through 20 values; send `revoke`; read the reply; send `reload`.

| Build | Attempts | `suppressed` | `served` | `refused` | Stop line |
| --- | --- | --- | --- | --- | --- |
| debug | 300 in 1.8 s | 146 | 141 | 14 (`policy_unavailable`) | `provider_calls=287` |
| release (found in `target/release`, built 2026-12-27; **not rebuilt** for this) | 300 in 1.8 s | 34 | 259 | 8 | `provider_calls=293` |
| debug, replies paired with records | 200 | 95 | 96 | 9 | `provider_calls=191` |

In the paired run: all 95 suppressed calls were answered `{"error":{"code":"denied"}}` and none
held the subject text; all 96 served calls held it; the 9 refused calls were answered `Unknown
tool`. Every `suppressed` record followed a `revoked` record. **Two `served` records also
followed a `revoked` record**: the call had passed its last check just before. That is residual
risk RR5 (issue #78), seen from outside.

### E4. A revocation raced against an approved read

The same store, and a bodies document with one body of about 985 KB for the last message
(989,123 bytes; one of 1,081,123 bytes was refused). The reply carries at most 16,384 characters
of a body (`crates/sammy-core/src/mail.rs:540`). Each attempt: send the read; read the owner's
`pending` line; send `approve`; wait the delay; send `revoke`; read the reply; `reload`.

| Build | Delay step | Attempts | `suppressed` | `served` | `refused` (`policy_changed`) |
| --- | --- | --- | --- | --- | --- |
| debug | 20 µs | 200 | 114 | 0 | 86 |
| debug | 200 µs | 200 | 67 | 121 | 12 |
| release (as above) | 10 µs | 400 | 182 | 1 | 217 |
| release | 30 µs | 400 | 227 | 89 | 84 |
| release | 100 µs | 400 | 69 | 290 | 41 |

In each run `provider_calls` equalled served plus suppressed.

### E5. The suite under `strace`

`strace` 6.8. `/proc/sys/kernel/yama/ptrace_scope` does not exist here; `pid_max` is 32,768.

| What was done | What was seen |
| --- | --- |
| the suite's test binary (debug), alone | 95 passed in 20.44 s |
| the same under `strace -f -o <file> --seccomp-bpf -s 256 -e trace=%network,execve,execveat,clone,clone3,fork,vfork,io_uring_setup` | 95 passed in 20.67 s; a trace of 19,888 lines, 2.4 MB |
| a prototype checker (Python, about 60 lines) over that trace, judging processes by the program they last started | 260 starts of the program: 96 `serve` (69 with `--store`, 14 with `--apple-mail`, 14 with `--outlook`), 162 `bridge`, 1 `owner`, 1 with no argument; for those processes 317 sockets and 503 addresses, **all `AF_UNIX`**, no finding; for the suite's own process 68 sockets `AF_UNIX` and **one `AF_INET`** with its `bind` to 127.0.0.1 (VC09's listener), reported as two findings; no line from a process whose program was unknown |
| the trace's shape | a new process's first line is its `execve`; threads appear as `clone3` with `CLONE_THREAD` and the new number in `parent_tid=[…]`; 7,793 lines are split as `<unfinished ...>` / `<... resumed>`; each process ends with a `+++ exited with N +++` line |
| `-s 0` and `-s 16` on `sammy bridge` | the program's path and a socket's path are printed whole at any length; with `-s 0` the argument list is `[...]`; with `-s 16` each argument is printed up to 16 characters, so `serve`, `bridge`, `owner`, `--store`, `--apple-mail` and `--outlook` are whole |

`%network` also traces what is sent and received, and with `-s 256` the trace held the start of
every message, including the owner's greeting with its key. The design therefore does not trace
those calls (R9).

## Decisions

### R1. No lever: the program is not changed — Review, and the maintainer's to confirm

Issue #100 expects a lever and asks that it "cannot be enabled in a normal build". Three kinds
were weighed.

| Option | For | Against |
| --- | --- | --- |
| A Cargo feature that compiles in a slow or gated provider and a failing writer | deterministic; small | CI's gate is `--all-features` on every leg (`ci.yml:33`, `:75-76`), so every test leg would test the lever build, not the normal one; "cannot be enabled" would need a proof about the shipped binary (a marker absent from its bytes, a refused option) that proves only the binary that was tested; and the observation of C11 would be of a sibling build, with code in the provider path that the release does not have |
| A condition on the build profile (`debug_assertions`) | no feature table | `cargo build` is a normal build for anyone building from source; the lever would be in it |
| **No lever: operating-system means and the program's own inputs** | the observation is of the binary the release check built; nothing to prove about builds; no code added to the program; meets the suite's rules unchanged | C11 becomes a repeated race (R4, R5); both rest on behaviour of the host that must be found per platform (R6) |

**Decision (design).** The third. E1 to E4 show both faults can be caused on Linux without
touching the program. "Cannot be enabled in a normal build" is met by there being nothing to
enable, and row VC10 (R8) keeps it so.

*What the maintainer should weigh.* If CI shows that the race cannot be landed on some platform
(R6), the choice there is between accepting the re-run tests for that platform (the fallback of
R7) and adding a lever after all; this document does not design the lever.

### R2. C16: a file-size limit, set by a shell before the program starts — Review

Ways to make a write to the audit file fail from outside, against `src/endpoint/unix.rs:198-229`:

| Way | Verdict |
| --- | --- |
| Remove write permission from the file or its directory | does nothing to a file already open, and nothing at all to uid 0, which is how this container and some CI images run |
| A FIFO, `/dev/full`, or a link to one, as the audit path | refused at start: the path must be a regular file not reached through a link |
| A file system that is full (a small `tmpfs`) | needs the right to mount; not available to an ordinary account, differs on macOS |
| An immutable or append-only flag | needs privilege, differs per system, and is not checked on a descriptor already open on every file system (unverified, from familiarity) |
| **`RLIMIT_FSIZE`**, set with the shell's `ulimit -f` and inherited | available to every account; applies to uid 0 (E1); POSIX on Linux and macOS; needs no code |

**Decision (design).** The suite starts the program as

```text
/bin/sh -c 'trap "" XFSZ; ulimit -f <units>; exec "$0" "$@"' <sammy> serve …
```

The shell replaces itself with the program, so the process the suite holds *is* the program: its
streams, its exit status and kill-on-drop are unchanged. Ignoring `SIGXFSZ` is inherited across
`exec`, so the write fails with an error (which is what a full disk gives) instead of the process
being killed (E1). Rust's standard library, the only "unsafe-free" way the suite has to start a
program, cannot set a resource limit; the shell can. A POSIX shell is already a prerequisite of
the entry command (`contracts/evidence-format.md` of spec 010, §1).

**Placing the limit.** The limit is on the file's length, so the suite controls which record
fails by how long the file already is when the service starts (E2):

1. Measure the unit: write more than a few units under `ulimit -f 1` with the signal ignored and
   read the length the file reached. Never assume 512.
2. Run the scenario once without a limit and read the length of each record it wrote. Record
   lengths are fixed for a fixed scenario: the time has a fixed width, and the sequence numbers,
   request numbers and rule names are the same in every run.
3. For placement *k*, make the audit file beforehand as one filler line of `limit − (lengths of
   records 1 to k−1)` bytes, owner-only, and start the service under the limit.

The program accepts the existing file and reads only its last byte (`unix.rs:232-246`). The
suite's audit checker already starts at the length the file had (`tests/readiness/service.rs:187`,
`audit_from`).

*Why not let the limit fall mid-record.* It works (E1) but leaves a cut line and makes "which
record failed" depend on arithmetic the reader cannot see. At a boundary the file holds whole
records only, and a cut line would be a finding.

*What is not shown by this.* Other ways a write can fail (a device error, a quota, a removed
disk) are not caused; they reach the same `Err` branch (`src/audit.rs:372-379`), which is an
argument from reading, not an observation. The record says so.

### R3. C16: what is asserted, per placement — Review

From the contract (`audit-log.md` §2 "Failure"), not from E2; E2 only shows each is reachable.
The full table is in [contracts/outside-faults.md](./contracts/outside-faults.md) §2. Two points
that are easy to get wrong:

- **The call whose own record fails did reach the provider.** The stop line counts it. The
  assertion is that its reply is `denied` and carries nothing, and that no *later* call adds to
  the count.
- **The owner is still answered.** An `approve` whose record cannot be written is answered `ok`,
  and a greeting whose `owner_attached` record cannot be written is answered `ok`. The contract
  does not say otherwise, and `revoke` is documented to take effect unrecorded. The rows assert
  what the contract states (nothing is read; calls are denied) and **report** what the owner was
  told, without requiring it. It is listed for the maintainer under "Assumptions".

### R4. C11: the largest synthetic documents, raced — Review, and the maintainer's to confirm

Ways to hold a provider call open from outside:

| Way | Verdict |
| --- | --- |
| A FIFO as `--store` or `--bodies`, fed slowly | the documents are read once at start (`src/main.rs:58-86`); a slow FIFO delays the start, not a call |
| The Apple Mail path with a stand-in for the script runner | the runner's path is absolute and compiled in, macOS only; a stand-in cannot be put in its place without changing the program or the system; and on macOS the suite must not send a call to Apple Mail (spec 010, R13) |
| Stop the process with a signal while it reads | stops every thread, the one that would apply the revocation too |
| Freeze one thread (ptrace, a cgroup) | needs `unsafe` or privilege, Linux only |
| **Make the call long enough with the program's own input, and race it** | no change, no privilege, works wherever the service runs |

**Decision (design).** The suite writes, into the run's directory, a store whose one bound
mailbox holds as many matching messages as fit under 1 MiB, and a bodies document whose one body
is as long as fits. A search then walks and sorts thousands of summaries, and a read clones about
1 MiB, between the two checks of `Dispatch::run` (`engine.rs:609-633`). The owner's `revoke` is
sent after a delay swept across the time one undisturbed call takes. An attempt ends one of
three ways, all of which the audit file distinguishes: refused (the revocation came first),
suppressed (it landed in the window), served (it came after the last check).

E3 and E4 give 11% to 57% of attempts suppressed on this host, for both operations and both
builds. A hunt of some hundreds of attempts takes a few seconds.

*What makes this an outside observation, and what does not.* From outside alone: the reply to
each call, and that a `denied` reply holds nothing. From the program's own reports: that a
particular denied call had reached the provider (`suppressed` in the audit file; the count on the
stop line, which equals served plus suppressed). This is the same standing spec 010 gives the
count (its R7): "outside view, self-reported", beside the spy tests of class R. No outside means
without privilege can see a provider call that makes no system call.

*What it does not show.* That the result is suppressed for a revocation landing at every point
of the window: the race samples the window; it does not walk it. `rv03` and `k29` hold the call
at a gate and remain the deterministic evidence. The two are cited together.

### R5. C11: bounds, pairing and the ends of a hunt — Review

- **One connection, one exchange at a time**, so that the *n*-th reply belongs to the *n*-th
  `call` record. The owner's `revoke` is answered before the reply is read; `reload` is answered
  before the next attempt.
- **The sweep.** Measure one undisturbed call (the median of a few). Step the delay through at
  least 20 values from zero to twice that time, repeatedly.
- **The bounds.** A hunt stops at 25 suppressed attempts, or 2,000 attempts, or 60 seconds,
  whichever is first. One suppressed attempt is enough to pass; 25 are sought so that the count
  in the evidence means something.
- **Every attempt is checked**, not only the suppressed ones (FR-015): a reply with a result
  needs a `served` record; a reply to a `suppressed` or `refused` call holds no `message` or
  `messages` member and none of the documents' seeded strings.
- **Three ends.** Pass: at least one suppressed, no violation. Fail: a violation. Not caused: no
  suppressed attempt within the bounds; the test fails with that message and the row is recorded
  `not observed` (R7). *Amended 2026-12-28, by the review: with 25 or more served after a revocation, fail.*
- **RR5 is counted, not failed**: a `served` record after a `revoked` record (E3 saw 2 in 200).

### R6. Where the mechanisms are not yet known to work

| Platform | C16 (file-size limit) | C11 (race) |
| --- | --- | --- |
| Linux x86_64, this container | experiment: works (E1, E2) | experiment: works (E3, E4) |
| Linux x86_64 and aarch64, GitHub runners | unverified, from familiarity: the same kernel interface | unverified: depends on the runner's speed and on having at least two processors |
| macOS aarch64 and x86_64, GitHub runners | unverified, from familiarity: `RLIMIT_FSIZE` and `SIGXFSZ` are in POSIX and `/bin/sh` there offers `ulimit -f`; the unit may differ, which is why it is measured | unverified |
| Windows | not applicable: nothing is served (#48) | not applicable |

CI is the only way this project has to find out. A leg on which a mechanism does not work turns
red (R7) and is recorded as `not observed`; it is not made green by weakening the row.

### R7. A fault that cannot be caused: red run, `not observed`, a fallback named per platform — Review

Spec 010 has two words for a row record, `pass` and `fail`, and a rule that a `fail` in a
blocking class gives the verdict `stop`. A hunt that never lands is neither: nothing wrong was
seen, and nothing was shown. Passing would break "never claim an unobserved pass"; failing would
produce a false `stop`.

**Decision (design).** A third row record, `not observed`, written only by the rows that must
first cause a fault (VR10, VR11, VL11 to VL13), when they could not. The test still fails, so
the leg is red and a person looks. The verdict rules' §4 changes from "C11 and C16 may rest on
class R" to "…on a platform only where their outside rows are `not observed` there", and the
`go` sentence names the claim and the platform in that case and says nothing in the other. Both
amendments are marked and listed in the record's deviations, as the rules themselves require.

### R8. Row VC10: no lever, kept so — Review

A static row, selected on every platform, in the manner of VC04 and VC05:

- none of the five manifests has a `[features]` table, a `build` key or a `[profile` section;
- in the sources of VC04, comments removed, a `cfg` names only `test`, `unix`, `windows`,
  `target_os` and the combinators `any`, `all`, `not`; the words `feature` and `debug_assertions`
  do not occur in one;
- `std::env` occurs once, as `std::env::args_os`; `env!` occurs once, with `CARGO_PKG_VERSION`;
  `option_env`, `var`, `var_os` and `vars` after `env` do not occur.

Expectations come from the command-line contract ("everything comes from the arguments",
`src/cli.rs:1-2` and spec 005's `cli-and-endpoint.md` §1) and from issue #100. The row checks
itself first on made-up sources, as VC05 does. All three hold today (the table above).

### R9. The trace: which calls, and no payload — Review

**Decision (design).**

```text
strace -f -s 16 --seccomp-bpf -o <trace> \
  -e trace=socket,socketpair,connect,bind,listen,accept,accept4,io_uring_setup,execve,execveat,clone,clone3,fork,vfork \
  cargo test --release --locked --test release_claims
```

- `-f` follows every process and thread. One output file, lines prefixed by the process number,
  so that a reused number is handled by reading in order (E5: `pid_max` can be as low as 32,768).
- **No call that carries payload is traced.** `sendto`, `recvfrom`, `read` and `write` are left
  out: with them the trace holds the start of every message (E5). What is traced carries
  addresses, paths and argument words only.
- `-s 16` prints each argument word up to 16 characters: enough for `serve`, `bridge`, `owner`,
  `--store`, `--apple-mail`, `--outlook` to appear whole, which the coverage rule needs. A
  longer word is printed with a trailing `...` and is never equal to one of those.
- `--seccomp-bpf` stops the traced processes only at the listed calls (E5: 1% slower).
- `io_uring_setup` is traced and forbidden for a judged process: that interface can create and
  connect sockets without the calls above (unverified, from familiarity; forbidding it costs
  nothing, since the program does not use it).
- `cargo` and the compiler are traced too and are not judged; the release build and the test
  binary are built by an earlier step so that little else runs.

*A limit, stated.* A datagram sent to a network address needs a socket of a network family,
whose creation is caught. A socket handed to the program already open is not caught: the suite
gives the program three pipes, and the standard library opens every descriptor close-on-exec;
that is an argument from reading. Leaving out the sending calls is what keeps the key and the
message text out of the trace.

### R10. The trace: who is judged — Review

Options for keeping the suite's own TCP probe out of the judgment:

| Option | Verdict |
| --- | --- |
| Start `sammy` through a wrapper named by an environment variable, one tracer per start | the process the suite holds becomes the tracer: VC09 counts processes by their command line and would count the tracers; kill-on-drop would kill the tracer and leave the program; every start pays the tracer's start-up. It changes how every row runs |
| Attach the tracer to each process after it starts | misses what the process did before the attach |
| **Trace the whole run and judge each process by the program it is running** | the suite is unchanged and its processes are the real ones; the suite's own sockets, the control among them, are in the same trace |

**Decision (design).** A process is *judged* from a successful `execve` of the path of the built
`sammy` (the suite's `CARGO_BIN_EXE_sammy`, made canonical) until its exit line; a thread or
child it creates is judged from its first line. A process started through a shell (R2) becomes
judged when the shell is replaced. Everything else, the suite's own process included, is *not
judged*. E5's prototype did exactly this and found no line it could not attribute.

For a judged process, a finding is: `socket` or `socketpair` whose family is not `AF_UNIX`;
`sa_family=` anything but `AF_UNIX` in any traced call; `io_uring_setup`; any `execve` or
`execveat` (the program starts nothing on Linux: with `--apple-mail` or `--outlook` it answers
`unsupported`, and the helpers are compiled for macOS and Windows only); `fork`, `vfork`, or a
`clone` without `CLONE_THREAD`; a line the checker cannot read; a missing end line.

**The control.** The check fails unless a process that is not judged created an `AF_INET` stream
socket and bound it to 127.0.0.1: VC09's listener (`tests/release_claims.rs:3372`). This shows,
in the same run, that the tracer records such a socket and the checker reads it. It also ties
the trace to a run of the whole suite.

**The coverage.** The check fails unless judged processes were started with each of: `serve`
and `--store`; `serve` and `--apple-mail`; `serve` and `--outlook`; `bridge`; `owner`.

### R11. The trace row and where it runs — Review

**Row VC11** is a test of the suite, compiled for Linux only and **ignored by default**: it needs
a finished trace of a run of the suite, so it cannot be part of that run. It is run by name with
the trace's path in `SAMMY_READINESS_TRACE`; without that variable it fails. An ordinary run
therefore reports "1 ignored", which is how FR-033 is met: not run, visibly, and not passed.

*On Principle VI ("a test MUST NOT be skipped, disabled or weakened to make a check pass").* The
row is not ignored to make anything pass; it has no input until the trace exists. It is run in
two named places, and each fails if it does not run.

**The checker** is a module of the suite, `tests/readiness/trace.rs`, std only, with no
platform condition, so that its self-test (VX04) runs on all six legs.

**CI.** A new job `trace` in `.github/workflows/ci.yml`, a matrix of Linux x86_64
(`ubuntu-latest`) and Linux aarch64 (`ubuntu-24.04-arm`), with the two actions the workflow
already pins and nothing else. Steps: check out; toolchain; cache; install `strace` with `apt-get`
if `command -v strace` fails; `strace -V`; build the release build and the test binary; the
traced run (R9); the checker. The text is in [contracts/network-trace.md](./contracts/network-trace.md) §5.

| Choice | Reason |
| --- | --- |
| A job, not a step of the test legs | its name is what the record cites; a package that cannot be installed must not turn a test leg red; the test legs stay as they are |
| Both Linux architectures | both are CI legs; the cost is one more job |
| The release build | it is what the entry command verifies; the debug build is traced by nobody |
| Not macOS | no tracer is known to be usable there (#110) |

Whether `strace` is preinstalled on the runners, whether `apt-get` reaches a mirror, and whether
ptrace of one's own children is permitted there are **unverified, from familiarity** (commonly
yes). If the job cannot trace, it fails; it is then fixed or the maintainer decides, and the
record says "not observed in CI".

**The entry command** gains step 4t (the traced run, with its row records kept apart under
`<evidence>/traced/`) and step 4u (the checker, writing VC11 to the main `rows.tsv`), on Linux
where `strace` is installed; otherwise both are recorded `skipped: strace not installed`. Step 4,
untraced, stays the source of every other row. `environment.txt` gains `strace`.

### R12. A later opt-in listener (#102) — Review

The trace row's expectation is a table: command of the program → families it may create and
address. Today every row of the table says `AF_UNIX`. The table is in the contract
(`network-trace.md` §3), in the checker as one constant, and in the readiness record under C25.
A listener makes the row fail; to pass, the table, the matrix row VC11, row VC05 and the sentence
of `SECURITY.md` change in one commit, to something like "listens only where the owner says,
connects nowhere" (the issue's words). This feature writes no such entry.

### R13. Rows, claims and the records

New rows: VC10 (no lever), VC11 (the trace), VR10 and VR11 (the race, search and read), VL11
(a `call` record), VL12 (every other placement of the approved-read scenario), VL13 (the start
record), VX04 (the trace checker on made-up traces), VX05 (the pairing check on made-up replies
and records). VR07 and VL08 are not touched. The classes are those of the claims: VR10 and VR11
are X (and A for the read); VL11 to VL13 have none, as VL08 has none; VC11 is D, as VC09.

*A reading the maintainer may want to change.* C16's rows have no blocking class in spec 010.
A reply released without a record would be a disclosure without a trace of it; whether that
should block is not this feature's to decide and is listed under "Assumptions".

Every document changed is in [contracts/record-updates.md](./contracts/record-updates.md), with
this feature's own record, `docs/verification/independent-checks.md`.

### R14. Showing the checks can fail — Review

By self-test, on every platform (VX04, VX05), and by breaking the program in place or in a
scratch copy, one change at a time, observed and reverted (`contracts/scenario-matrix.md` §6):

| Key | Change to the program | Row that must fail |
| --- | --- | --- |
| BK1 | `Dispatch::run` no longer checks after the provider returns (`engine.rs:629-632`) | VR10, VR11: no attempt is suppressed, and results follow revocations |
| BK2 | a call's reply is returned although its record failed (`service.rs:336-340`) | VL11 |
| BK3 | the flag no longer denies later calls before they are decided (`service.rs:320-322`) | VL11: the provider's count rises after the failure |
| BK4 | an approval is redeemed although the flag is set (`service.rs:513-515`) | VL12, placement `approval_answered`: a read is counted |
| BK5 | the service serves although its start was not recorded (`main.rs:212-214`) | VL13 |
| BK6 | `serve` also binds a TCP listener | VC11 (and VC05, VC09, independently) |
| BK7 | `bridge` also connects to a TCP port | VC11 (and VC05) |
| BK8 | a `[features]` table in a manifest; a `cfg(feature = …)` in a source | VC10 |

BK1 fails as "not caused" would: the hunt never sees `suppressed`. To tell the two apart the
breakage is also judged by FR-015: with the check removed, replies carry results after a
revocation at a rate far above RR5's, which the evidence's counts show. The record reports both
numbers. *Superseded 2026-12-28, by the review:* the row itself now tells them apart (`contracts/outside-faults.md` §5.2,
"overtaken").

### R15. No product change; no CHANGELOG edit

No file under `src/` or `crates/*/src/`, no manifest and no lock file changes. The pull request's
title is of type `test` or `ci`; release-please writes `CHANGELOG.md`.

## Issues

| Issue | State | What this feature does |
| --- | --- | --- |
| #100 | open | settled for the in-memory provider on the platforms where the rows pass; a comment says what and what is left (T064) |
| #101 | open | settled for Linux; a comment says so, and that macOS is #110 (T064) |
| #110 | **filed by this design session, 2026-12-28** | "Observe on macOS that the service opens no network socket (what the Linux trace of #101 leaves of gap G12)" |
| #78 | open | the race rows report how often a `served` record follows a `revoked` one; nothing is changed |
| #97 | open | the stop line can precede a finishing call's diagnostic; the new rows read the count from the stop line and the call lines by content, not by order |
| #102 | open | R12 |
| #13, #14 | open | a revocation during a call to a real mail application is a native step (`macos.md`), not observed |

No other work is deferred. A lever in the program is not deferred work: it is decided against
(R1), and reopened only if CI shows a platform where the race cannot be landed.

## Assumptions the maintainer should review

1. **No lever** (R1). The issue expected one. The claim is now observed on the shipped binary by
   a repeated race, with the gate-held tests beside it.
2. **`suppressed` and the provider's count are the program's own reports** (R4). No outside means
   shows a provider call that makes no system call.
3. **A fault that cannot be caused turns the run red and is recorded `not observed`** (R7); the
   verdict rules of spec 010 are amended for it.
4. **The owner is answered `ok`** to a greeting and to an `approve` whose record could not be
   written (E2; R3). The contract does not forbid it. The rows report it and do not require it.
5. **C16's rows stay without a blocking class** (R13).
6. **The trace does not record sends and receives** (R9), so that no key and no message text is
   in it; a socket handed over already open would not be seen.
7. **The trace row is ignored by default** and run by name (R11).
8. **A job of its own on both Linux architectures** (R11); macOS is #110.
9. **About 1 MiB documents are generated at run time**, not committed (R4).
10. The mechanisms are **unverified on macOS and on GitHub's runners** (R6); CI decides.
