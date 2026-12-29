# Contract: the system-call trace and its checker

**Feature**: `specs/013-independent-safety-checks` | **Spec**: [../spec.md](../spec.md) FR-025 to FR-035 | **Research**: R9 to R12, E5

What is traced, who is judged, what fails, and where it runs. **Nothing here has been run as
verification.** Research E5 is an experiment with a throwaway checker.

The claim is `SECURITY.md`'s "makes no network connection" (C25). This contract is its runtime
check on Linux. It does not replace row VC05 (the sources) or row VC09 (samples); it is cited
beside them.

## 1. The traced run

```text
strace -f -s 16 --seccomp-bpf -o <trace> \
  -e 'trace=socket,socketpair,connect,bind,listen,accept,accept4,io_uring_setup,execve,execveat,clone,clone3,?fork,?vfork' \
  cargo test --release --locked --test release_claims
```

| Part | Rule |
| --- | --- |
| What runs under it | the whole release-claims suite, unfiltered, against the release build; the release build and the test binary are built by an earlier command, so that the traced command compiles nothing |
| `-f` | every process and thread the run starts is followed |
| `-o <trace>` | one file; each line begins with a process number |
| `-s 16` | a string argument is printed up to 16 characters; a longer one ends in `"...`. Paths (a program's, a socket's) are printed whole |
| the list of calls | exactly the fourteen above. **No call that carries what is sent or received is traced** (FR-032). *Amended 2026-12-28, by the review:* `fork` and `vfork` are written `?fork`, `?vfork`: aarch64 has neither call, and a name `strace` does not know is an error without the `?` |
| `--seccomp-bpf` | only the listed calls stop a traced process. If the tracer reports that it cannot use it and falls back, the run is still valid |
| the trace file | lives in the evidence directory or the runner's temporary directory. It holds paths of the run's directories and argument words. It is never committed |

The suite's row records of a traced run are not the cited ones: when the traced run is given an
evidence directory it is `<evidence>/traced/` (§6).

## 2. Reading the trace

A line is `<number> <text>`. The checker reads lines in order and keeps, per number, the
**program** it is running (a path, or unknown) and any unfinished call.

| Text | Meaning |
| --- | --- |
| `name(args) = result` | one call |
| `name(args <unfinished ...>` then, later, `<... name resumed>rest` for the same number | one call: the two texts joined |
| `+++ exited with N +++`, `+++ killed by SIG +++` | the process ended; its number is free |
| `--- SIG… ---` | a signal; ignored |
| `???( <unfinished ...>` (or `????(`) whose number's **next** line is its `+++ … +++` line | *added 2026-12-28 from real lines of `strace` 6.8, during implementation*: the tracer lost a thread's call while the process was ending. It is counted in the summary (`calls_lost_at_exit`) and is not a finding; its call is not known. *Amended 2026-12-28, by the review:* only if no thread of the same process begins a call on a later line; otherwise F7 |
| anything else | unreadable (§4, F7) |

- `execve("<path>", [<words>], …) = 0`: from here the number's program is `<path>`. A failed
  `execve` changes nothing.
- `clone`, `clone3`, `fork`, `vfork` that return a number (as the result, or as
  `parent_tid=[<n>]` for `clone3`): the new number starts with the caller's program.
- *Added 2026-12-28, by the review.* A successful `execveat` with a path counts as an `execve` of it. A successful start
  whose path cannot be read (a program started from a descriptor), and an unreadable line that names
  `execve`, are F7 whoever made them: what then runs cannot be told. An argument list that cannot be
  read has no words.
- *Added 2026-12-28, by the review.* A number other than the first that appears with no known birth (the clone that made
  it never returned) may be a thread of the program: until it starts a program it is held to F1,
  F2 and F3.
- A word of the argument list counts as a given word only if it is printed whole: `"serve"` is
  `serve`; `"--apple-mai"...` is not `--apple-mail`. All the words the coverage rule needs are at
  most 13 characters.

**The program under test** is the canonical path of the suite's `CARGO_BIN_EXE_sammy`, compared
with the canonical form of each `execve` path that exists.

## 3. Who is judged, and the allowed-sockets table

A number is **judged** while its program is the program under test: from its successful
`execve` of it, or from its creation by a judged number, until its end line. A process started
through a shell is judged from the `execve` that replaces the shell. Every other number is **not
judged**: the suite's own process and threads, `cargo`, the compiler, a shell before its `exec`.

**What a judged process may open** (FR-031). This table is the row's whole expectation; it is
repeated as one constant in the checker and in the readiness record under C25.

| Command of the program | May create | May name in an address |
| --- | --- | --- |
| `serve` (any source of mail) | `AF_UNIX` sockets | `AF_UNIX` |
| `bridge` | `AF_UNIX` sockets | `AF_UNIX` |
| `owner` | `AF_UNIX` sockets | `AF_UNIX` |
| any other argument list (a usage error) | nothing | nothing |
| `sammy-http`, another program, judged by its path (spec 012) | `AF_UNIX` stream; one `AF_INET` or `AF_INET6` stream | `AF_UNIX`; its own listen address in `bind`; a loopback peer in `accept`. A `connect` naming any family but `AF_UNIX` is a finding |

*Added by spec 012.* The HTTP program's line is judged on a second trace, of the suite of `http/`
(`check_http`, row VH05 of `specs/012-http-access/contracts/release-verification.md`), with its own
coverage: a `sammy-http` started with `--listen` and `--service`, a `serve --store` and a
`serve --http-endpoint`. The control is the same. `sendto` is not traced (§1): a datagram needs a
socket that the line does not allow, and a stream socket of the network for which no `bind` named an
address is itself a finding (F1). So is a `listen` after no `bind` that worked, because the system
then listens on every address. Cases TC22 to TC26 of row VX04 check the line.

A later opt-in listener (issue #102) changes a row of this table. It must change with row VC11
of the scenario matrix, row VC05 and the sentence in `SECURITY.md`, in one commit, towards
"listens only where the owner says, connects nowhere". Until then the row fails on it. **This
feature adds no such entry.**

## 4. Findings, the control, the coverage

For a judged number, each of these is a finding, **whether or not the call succeeded**:

| Key | Finding |
| --- | --- |
| F1 | `socket(` or `socketpair(` whose first argument is not `AF_UNIX` (or its synonym `AF_LOCAL`) |
| F2 | `sa_family=` followed by anything but `AF_UNIX` in any traced call |
| F3 | `io_uring_setup(` |
| F4 | `execve(` or `execveat(` after the one that made it judged |
| F5 | `fork(`, `vfork(`, or a `clone`/`clone3` whose flags do not include `CLONE_THREAD`. *Changed 2026-12-29, by the review of the HTTP program*: a `clone3` whose flags the tracer could not read, never returned and followed by its number's end line, is a call lost at exit, as `???(` is (TC17, TC27); a number it may have started is judged as before (TC19) |
| F6 | a socket created by a command whose row of §3 says "nothing" |
| F7 | a line that is none of the shapes of §2, or a call left unfinished at the end of the trace |
| F8 | no end line for the number |

The check passes only if **all** of:

1. there is no finding;
2. **the control**: some number that is not judged has a `socket(AF_INET, SOCK_STREAM…` and a
   `bind(` naming `sa_family=AF_INET` and `inet_addr("127.0.0.1")`. It is row VC09's listener;
   without it the trace has not been shown to record a network socket, or the suite was not run
   whole;
3. **the coverage**: among the argument lists that made a number judged there is at least one
   with `serve` and `--store`, one with `serve` and `--apple-mail`, one with `serve` and
   `--outlook`, one with `bridge`, and one with `owner`;
4. at least one judged number exists, and the trace file is not empty;
5. *added 2026-12-28, by the review*: the first number, which is the traced command, has its end line: the trace was not
   cut short.

A failure names the key, the number and the line.

**The summary**, printed and, with an evidence directory, written to `<evidence>/trace.txt`:
the tracer's version line if given; judged processes by command; sockets created and addresses
named by judged processes, by family; the control's two lines; the findings (none on a pass).

## 5. Row VC11, and CI

Row **VC11** is one test of the suite, compiled for Linux only (`target_os = "linux"`), marked
ignored with the reason "needs the trace of a whole run: the trace job and the entry command run
it by name". It reads the path in `SAMMY_READINESS_TRACE`; if the variable is not set it fails.
An ordinary run of the suite reports it as ignored (FR-033).

The job, added to `.github/workflows/ci.yml` after `test`. It uses only the two actions the
workflow already pins, at the same commits:

```yaml
  trace:
    name: Trace (${{ matrix.name }})
    runs-on: ${{ matrix.os }}
    strategy:
      fail-fast: false
      matrix:
        include:
          - { name: Linux x86_64, os: ubuntu-latest }
          - { name: Linux aarch64, os: ubuntu-24.04-arm }
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup show active-toolchain || rustup toolchain install
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
      # Spec 013 (#101): "makes no network connection" is watched, not only read from the sources.
      - run: command -v strace || { sudo apt-get update && sudo apt-get install -y --no-install-recommends strace; }
      - run: strace -V
      - run: cargo build --release --locked
      - run: cargo test --release --locked --test release_claims --no-run
      - name: The release-claims suite under a system-call trace
        run: >
          strace -f -s 16 --seccomp-bpf -o "$RUNNER_TEMP/sammy-trace.txt"
          -e "trace=socket,socketpair,connect,bind,listen,accept,accept4,io_uring_setup,execve,execveat,clone,clone3,?fork,?vfork"
          cargo test --release --locked --test release_claims
      - name: No process of the program opened a socket that is not local (row VC11)
        env:
          SAMMY_READINESS_TRACE: ${{ runner.temp }}/sammy-trace.txt
        run: |
          cargo test --release --locked --test release_claims -- --ignored --nocapture vc11_ | tee "$RUNNER_TEMP/vc11.txt"
          grep -q '^test result: ok. 1 passed; 0 failed; 0 ignored' "$RUNNER_TEMP/vc11.txt"
```

| Rule | Why |
| --- | --- |
| a job of its own, both Linux architectures | research R11 |
| the last `grep` | a filter that matches no test makes `cargo test` succeed with "0 passed"; the step must fail then |
| no `continue-on-error`, no condition that skips a step | a tracer that cannot be installed or used fails the job (FR-034) |
| no new action | every action stays pinned by commit; nothing new to pin |
| the workflow's `RUSTFLAGS: -D warnings` and `permissions: contents: read` apply as to every job | unchanged |

The exact spelling of the two `run` blocks may change in implementation if `shellcheck` or the
runner requires it; the rules above may not.

**Unverified until the job runs**: that `strace` is present or installable on both runner
images; that a process may trace its own children there; that `--seccomp-bpf` is accepted on
aarch64. A job that cannot trace is red and is recorded "not observed in CI", with what it said.

## 6. The entry command

`docs/verification/readiness.sh` gains, after step 4 and only if step 3 succeeded:

| Step | Command | Evidence class | Output |
| --- | --- | --- | --- |
| 2 (addition) | `strace -V`, first line, or `unavailable` | | `environment.txt`, key `strace` |
| 4t | on Linux with `strace` installed: the traced run of §1 with `CARGO_TARGET_DIR=<build>`, `SAMMY_READINESS_OUT=<evidence>/traced` and `-o <evidence>/trace-raw.txt`; otherwise the line `skipped: strace not installed` (or `skipped: not Linux`) | I (VC11's input) | `traced.txt`; `trace-raw.txt`; `traced/` |
| 4u | if 4t ran: `SAMMY_READINESS_TRACE=<evidence>/trace-raw.txt SAMMY_READINESS_OUT=<evidence> cargo test --release --locked --test release_claims -- --ignored vc11_`, and the same check that one test passed; otherwise `skipped` with 4t's reason | I (VC11) | `trace-check.txt`; `trace.txt`; a line of `rows.tsv` |

- Step 4, untraced, stays the source of every other row record.
- A skipped 4t or 4u is recorded in `commands.tsv` with its reason and does not make the entry
  command fail; **the readiness record then says VC11 is `skipped` in class `I`**, with the
  reason, and cites the CI job for it or says "not observed".
- `counts.txt` gains `trace`: the judged processes and the findings, from `trace.txt`, or
  `skipped`.

## 7. The checker's self-test (row VX04, every platform)

Made-up trace text, each case one or a few lines, given to the same function row VC11 uses, with
`/x/sammy` as the program under test. The control and coverage lines are present unless the case
is about them.

| Case | Input | Expect |
| --- | --- | --- |
| TC01 | a judged `serve` that creates, binds and listens on `AF_UNIX`, accepts, and ends | pass |
| TC02 | a judged process: `socket(AF_INET, SOCK_STREAM…) = 3` | F1 |
| TC03 | the same, with result `-1 EACCES` | F1 |
| TC04 | a judged process: `socket(AF_INET6, SOCK_DGRAM…`; another: `socket(AF_NETLINK…` | F1, twice |
| TC05 | a judged process: `connect(3, {sa_family=AF_INET, sin_port=htons(443), …}, 16)` | F2 |
| TC06 | a thread of a judged process, created by `clone3(… CLONE_THREAD … => {parent_tid=[7]})`, creates an `AF_INET` socket | F1, for number 7 |
| TC07 | a judged call split as `<unfinished ...>` and `<... socket resumed>`, with another number's line between | the call is read once; F1 if its family is `AF_INET`, pass if `AF_UNIX` |
| TC08 | a number ends; the same number is later created by the suite's process and opens an `AF_INET` socket | pass: the later process is not judged |
| TC09 | the only `serve` with Apple Mail is printed as `"--apple-mai"...` | the coverage fails |
| TC10 | a judged process: a second `execve`; another: `vfork()`; another: `clone(…)` without `CLONE_THREAD` | F4, F5, F5 |
| TC11 | a judged process: `io_uring_setup(` | F3 |
| TC12 | `/bin/sh` is started, then `execve("/x/sammy", ["/x/sammy", "serve", …]) = 0` by the same number, then an `AF_INET` socket | F1: judged from the second `execve`; a socket of the shell before it would not be |
| TC13 | no `AF_INET` listener anywhere | the control fails |
| TC14 | a judged number with a line of no known shape; a judged number with no end line | F7; F8 |
| TC15 | a judged process with no argument after the program's name creates an `AF_UNIX` socket | F6 |
| TC16 | an empty trace; a trace with no judged number | fails by rule 4 |
| TC17 | *added during implementation*: `???( <unfinished ...>` before the end line of a judged number; the same line with another call of the number after it | pass, counted; F7 |
| TC18 | *TC18 to TC21 added 2026-12-28, by the review*: `???( <unfinished ...>` and the end line of one thread, then of another thread of the process: the rest of a call begun before; a new call | pass; F7 |
| TC19 | a thread of a judged process whose `clone3` never returned creates an `AF_INET` socket | F1 |
| TC20 | the program started by `execveat`, or with an unreadable argument list, creates an `AF_INET` socket; `execveat` of a descriptor; `<... execve resumed>` with no first half | F1, twice; F7; F7 |
| TC21 | a failed `execve` of the program, then an `AF_INET` socket of that number; a trace without the end line of its first number | pass; fails by rule 5 |
| TC22 to TC26 | *added by spec 012*: the `sammy-http` line, §3 | F1, F2 |
| TC27 | *added 2026-12-29*: `clone3(0x…, 88 <unfinished ...>` before the end line of its number; the same with the process going on to call; the same returned, or with readable flags, or `clone`; a child of it with an `AF_INET` socket | pass, counted; F7; F5; F1 |

## 8. What the trace does not show

- Anything on macOS (issue #110) or Windows (nothing is served, #48).
- A socket handed to the program already open by whoever started it. The suite gives it three
  pipes; that is known from reading the suite, not from the trace.
- Sends and receives: they are not traced, so that no key and no message text is in the file. A
  datagram to a network address needs a socket of a network family, whose creation is F1.
- What a real mail application's helper does: on Linux it is never started (F4 would fail).
- *Added during implementation*: the call of a thread that the tracer lost while the process was
  ending (§2). It is counted, not read.
- Any run but the traced one. The claim for other runs rests on the program being the same.
