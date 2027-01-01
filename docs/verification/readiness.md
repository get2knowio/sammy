# Release claims: readiness record

**Feature**: `specs/010-release-verification` (prompt SP-010), updated by
`specs/008-windows-mail-search` and `specs/011-no-orphaned-work`; rows, steps and a CI job added by
`specs/013-independent-safety-checks` (amended 2026-12-28; observed in the cited run on Linux x86_64 and in CI run 52354745104 on the Unix and Windows legs, section 19); wording about the prototype added by `specs/009-paired-remote-device` (section 26, D24) | **Date**: 2026-12-28 (UTC) |
**Branch**: `013-independent-safety-checks` | **Product verified**: commit `19f5689`, the first
commit of the branch, over `2aa2c09` (version 0.5.0)

Written by AI coding agents in a Linux container. No person ran anything on a Mac or a Windows
host. All data is synthetic: no inbox, account or credential was used.

**Updated for spec 008** (classic Outlook). The first version of this record (spec 010) was
reviewed adversarially by a second AI agent. That review was of spec 010's tree: its hand-made
checks and attacks (section 20) and the CI run it cites were not repeated for this update.

### The cited run

**This table and the block in section 3 are the only places that hold a commit or a number of the
run.** To cite another run, replace both from its `environment.txt` and `counts.txt`.

| Fact | Value |
| --- | --- |
| Commit | `19f56893c8452212b37f3764d4be09e85e523425`, the first commit of the branch `013-independent-safety-checks`, run on 2026-12-28T17:59:07Z on Linux x86_64; later commits on the branch change records and the test of row VL13 (section 26, D34), and no product code; the entry command was not repeated after them. The CI results of spec 013's rows are in section 19 (run 52354745104, on `6cf57b4`); the older table there is of spec 008's run on `48dd483` (spec 011's CI results are in `orphaned-work.md`). The run cited before this one was on `83a3c51` (2026-12-27T23:05:57Z). A squash merge gives the same tree another id |
| Working tree | clean, before and after |
| Every step of `commands.tsv` | exit 0 |
| Suite, class `I` (`suite`) | 1 test binary, 103 passed, 0 failed, 1 ignored (the ignored one is VC11, which step 4u runs by name: 1 passed) |
| Root tests, class `R` (`root_tests`; the suite is run again among them) | 55 test binaries, 754 passed, 0 failed, 2 ignored (`mail_eml`, a fixture writer, and VC11) |
| `experiments/mcp` tests, class `R` (`experiments_tests`) | 12 test binaries, 29 passed, 0 failed, 0 ignored |
| Row records; those not `pass` | 195; 0 |
| Lines of the leak scan | 1134 |
| System-call trace (`trace`) | 284 judged processes (`bridge` 173, `serve` 109, `owner` 1, one other); 0 findings |

## 1. Outcome

**Go** for local synthetic use at the commit of [the cited run](#the-cited-run) (in CI, commit
`6cf57b4`, which differs from it in no product file): the in-memory provider over synthetic
fixtures, on Linux x86_64, Linux aarch64, macOS aarch64 and macOS x86_64 (pending: none; on the
two macOS platforms without VC09 and VC11, and with the half of VL13 that uses the control
endpoint not observed), for an agent that reaches Sammy only through its MCP tools and cannot run
code, write the owner's files or drive the desktop (decision 01, TM-L), driven by this
repository's own client. Not covered: RR1, RR2, RR3, RR4, RR5, RR6, RR7, RR8, RR9, RR10; G1, G2,
G3, G4, G5 (macOS), G12 (macOS), G15.

*Amended 2026-12-28 (spec 013): recomputed under the amended verdict rules (section 26, D25).* The
rules' outcome for the area is still `go` (rule 6). The sentence changed. It replaces one that, for
the run on `83a3c51`, named all four platforms with none pending (the three others on class `CI`
from an earlier tree), said "with C11 and C16 accepted on the existing tests", and listed G5 and
G12 and not RR10. Between the two, the sentence named Linux x86_64 only, with the other three
pending until the pull request's CI run. Now:

- The clause on the existing tests is left out: on each of the four platforms the outside rows
  VR10, VR11 and VL11 to VL13 passed (section 19), so no claim rests on the fallback.
- The three other platforms are in scope by class `CI`, from [run 52354745104](https://github.com/get2knowio/sammy/actions/runs/52354745104). Linux x86_64 keeps class `I`
  from the cited run.
- **On macOS the scope is narrower.** C25 (no network connection) rests there on the static row
  VC05 only: VC09 is not selected off Linux and VC11 is not built (#110). Of C16, the start record
  under `--control` (part of VL13) is not observed on either macOS leg: the row passed, the start
  without the control endpoint was judged, and whether the other half was judged is not shown
  (#122).
- G5 and G12 apply to macOS only (section 24). G6 is closed. RR10, recorded since spec 011, is in
  the list.

**Two limits matter more than the word "go":**

- **RR1: an agent with its own access is not stopped.** With a shell, files or the desktop under
  the owner's account it can read mail directly, rewrite the policy, read the key and answer its
  own approvals. Sammy governs only what passes through it.
- **RR2: what is released is gone.** A header from an allowed search and a body the owner approved
  are in the client's hands, and from there in the model's and its provider's.

| Area | Verdict | Rule |
| --- | --- | --- |
| Local synthetic use, Linux x86_64 | **go**, scope above (class `I`; also `CI`) | 6 |
| Local synthetic use, Linux aarch64 | **go**, scope above (class `CI`, run 52354745104) | 6 |
| Local synthetic use, macOS aarch64, macOS x86_64 | **go**, scope above (class `CI`, run 52354745104); without VC09 and VC11; VL13's control-endpoint half not observed | 6 |
| Windows | unsupported (observed: CI run 52000955560, VP07 and VO10 on both Windows legs; #48); not in scope | |
| Apple Mail | **revise** | 4 |
| classic Outlook | **revise** | 4 |
| federation | **revise** | 3 |

- **Blocks a release**: nothing observed. No release may claim Apple Mail support, classic Outlook
  or federation, or any use with real mail.
- **Not checked**: on macOS, the sockets of the running program (VC09, VC11) and whether VL13's control-endpoint half was judged. **Not checked at all**: any real mail application; a real MCP client; a
  second operating-system account; `sammy owner` on a terminal.
- **Two readings the maintainer should confirm**: what spec 013's outside rows leave to the
  program's own reports and tests (section 29, 4), and row VC05 was reworded, again for spec 008
  (section 26, D1 and D23). *Amended 2026-12-28:* the first read "C11 and C16 rest on the
  implementers' own tests"; on Linux x86_64 they no longer rest on them alone. *Later the same day:* nor on the other
  three platforms of the scope (section 19), with the macOS limit of VL13 above.
- **Next decision**: whether this scope of "go" is enough for a draft release (section 29, 1).

**Added by spec 013 (2026-12-28).** Claims C11 and C16 gained rows that cause the fault from
outside the program (VR10, VR11; VL11 to VL13), C25 gained a system-call trace (VC11, the `trace`
job), and the entry command gained steps 4t and 4u. All six rows passed in the cited run, on Linux
x86_64. In CI run 52354745104 the five outside rows passed on all four Unix legs and VC11 passed
in both `Trace` jobs (section 19; an earlier run failed one leg, also recorded there). What
was seen during implementation, which cites nothing, is in
[independent-checks.md](./independent-checks.md).

## 2. Labels

Outcomes: `pass` (observed, equal to the expectation); `fail` (observed, different);
`unsupported` (the program says so there, and that report was observed); `skipped` (could have
been run there and was not); `not built` (the implementation does not exist); `not observed`
(needs a host, application or person this run did not have).

Evidence classes: `I` (a row of this suite against the compiled release build, run by the entry
command); `CI` (the same rows in a named CI run, on a named leg); `R` (existing tests re-run from
the same clean build: a result of those tests, not independent); `Doc` (a named file says so);
`None` (nothing).

## 3. Hosts and versions

`environment.txt` of the cited run, in full but for its `commit` line, which is in
[the table above](#the-cited-run):

```text
date_utc: 2026-12-28T17:59:07Z
os: Linux 6.18.44-fc-v5796 x86_64
uid: 0
rustc: rustc 1.101.0 (4fe83d837 2026-12-22); binary: rustc; commit-hash: 4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25; commit-date: 2026-12-22; host: x86_64-unknown-linux-gnu; release: 1.101.0; LLVM version: 23.1.8
cargo: cargo 1.101.0 (6b5fa4792 2026-12-16)
branch: 013-independent-safety-checks
tree: clean
cargo_lock_sha256: 29176fff27a128c6c963b51727d72c539c27e2e36c42eb142687501d01b14969
experiments_lock_sha256: ed9a13d8b2b804c65485402300f8229efa1b030bdec63d4c6be0ea7345f8e1e9
packages: itoa 1.0.19, memchr 2.8.4, proc-macro2 1.0.107, quote 1.0.47, sammy 0.5.0, sammy-core 0.5.0, sammy-mail-apple 0.5.0, sammy-mail-memory 0.5.0, sammy-mail-outlook 0.5.0, serde 1.0.230, serde_core 1.0.230, serde_derive 1.0.230, serde_json 1.0.157, syn 3.0.10, unicode-ident 1.0.27, zmij 1.0.23
sammy_version: 0.5.0
experiments_packages: bumpalo 3.20.4, bytes 1.12.2, cfg-if 1.0.5, dyn-clone 1.0.20, equivalent 1.0.3, futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getrandom 0.4.4, hashbrown 0.17.2, indexmap 2.15.0, itoa 1.0.19, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, js-sys 0.3.107, libc 0.2.192, log 0.4.35, memchr 2.8.4, mio 1.2.6, pastey 0.2.3, percent-encoding 2.3.2, pin-project-lite 0.2.19, portable-atomic 1.15.0, portable-atomic-util 0.2.8, proc-macro2 1.0.107, quote 1.0.47, r-efi 7.2.0, ref-cast 1.0.27, ref-cast-impl 1.0.27, rmcp 3.17.0, rustversion 1.0.23, sammy-mcp-mock 0.1.0, sammy-mcp-probe 0.1.0, schemars 1.2.3, schemars_derive 1.2.3, serde 1.0.230, serde_core 1.0.230, serde_derive 1.0.230, serde_derive_internals 0.30.0, serde_json 1.0.157, slab 0.4.12, socket2 0.6.7, syn 3.0.10, thiserror 2.0.24, thiserror-impl 2.0.24, tinyvec 1.13.3, tokio 1.55.0, tokio-macros 2.7.2, tokio-util 0.7.20, tracing 0.1.45, tracing-attributes 0.1.32, tracing-core 0.1.37, unicode-general-category 1.1.0, unicode-ident 1.0.27, unicode-normalization 0.1.26, uuid 1.30.0, wasi 0.11.1+wasi-snapshot-preview1, wasm-bindgen 0.2.130, wasm-bindgen-macro 0.2.130, wasm-bindgen-macro-support 0.2.130, wasm-bindgen-shared 0.2.130, windows-link 0.101.0, windows-link 0.2.1, windows-sys 0.61.2, zmij 1.0.23
strace: strace -- version 6.8
```

| Host | Observed |
| --- | --- |
| This container: Linux x86_64, uid 0 | the cited run |
| CI legs (six) | [run 52000955560](https://github.com/get2knowio/sammy/actions/runs/52000955560) on `48dd483`: all six passed (section 19), an earlier tree |
| A Mac with Apple Mail | none |
| A Windows host with Outlook | none |
| A real MCP client | none |
| A second operating-system account | none |

Running as uid 0 means file mode bits were observed and no refusal between accounts could be.

*Added by spec 013 (2026-12-28):* the entry command now records the tracer (`strace`, the first
line of `strace -V`) in `environment.txt`; it is the `strace` line above.

## 4. Prerequisites

| Prerequisite | State found |
| --- | --- |
| Spec 006 (approvals, `mail.read`, revocation, audit) | present; `approvals.md` |
| Spec 007 (Apple Mail) | present; native support unverified (`macos.md`) |
| Spec 008 (classic Outlook) | present; native support unverified (`windows.md`) |
| Spec 009 (paired remote device) | **not built** in the product; a prototype outside it, `experiments/remote/` (`docs/verification/remote.md`) |

## 5. How it was verified

`sh docs/verification/readiness.sh <evidence>` made an empty build directory, built the release
binary with locked dependencies, ran `tests/release_claims.rs` against it (class `I`), then the
existing gate and the 1.85 check from the same build directory (class `R`).

Independence: the suite links no product code (row VC07 reads its sources); it uses only `std`
and `serde_json`; its expected values come from `docs/decisions/`, the contracts they led to and
the fixtures, through `contracts/scenario-matrix.md`. One existing file is reused as process
plumbing, `tests/harness/process.rs`. The owner was driven over the owner's endpoint by its
published line protocol, with the run's key; `sammy owner` itself refuses a non-terminal, which
the suite observes.

*Added by spec 013 (2026-12-28), run in the cited run on Linux x86_64:*

- **Two faults are caused from outside** (`specs/013-independent-safety-checks/contracts/outside-faults.md`):
  an audit write fails because the service is started under a file-size limit placed on a chosen
  record; a revocation is raced against a search and an approved read over synthetic documents of
  about 1 MB made at run time. Each writes to the evidence directory: `faults.tsv`, `race.tsv`.
- **Steps 4t and 4u**, on Linux with `strace`: the suite again under a system-call trace
  (`traced.txt`, `traced/`, `trace-raw.txt`), then row VC11 on that trace (`trace-check.txt`,
  `trace.txt`). Elsewhere both are recorded `skipped`. `trace-raw.txt` is never committed or
  attached to an issue.
- *Added by spec 012, no run cited yet:* **steps 5e, 5t and 5u**: format, lint and tests of the
  workspace `http/` (Rust 1.89 or later); on Linux with `strace`, those tests again under the same
  trace (`traced-http.txt`, `trace-http-raw.txt`), then row VH05 on it (`trace-http-check.txt`,
  `trace-http.txt`). `trace-http-raw.txt` is never committed or published.
- **The CI job `trace`** does the same on Linux x86_64 and aarch64. No result of it is recorded
  here (task T062).

What "independent" does not cover: the same agent family wrote the product specifications, the
matrix and the suite; the committed transcript was captured from the program and then reviewed,
so it is a reproducibility check and not an independent expectation; the scenario matrix and
verdict rules were uncommitted working-tree files during this work (they were not edited by it);
"no provider call" is seen only through the program's own `provider_calls` count.

## 6. Commands run

The steps of `commands.tsv` (`<build>`, `<evidence>` stand for temporary directories). Every one
ended with exit 0; the counts are in [the cited run](#the-cited-run).

```text
step	command	exit
3	CARGO_TARGET_DIR=<build> cargo build --release --locked	0
4	CARGO_TARGET_DIR=<build> SAMMY_READINESS_OUT=<evidence> cargo test --release --locked --test release_claims	0
4t	CARGO_TARGET_DIR=<build> SAMMY_READINESS_OUT=<evidence>/traced strace -f -s 16 --seccomp-bpf -o <evidence>/trace-raw.txt -e trace=socket,socketpair,connect,bind,listen,accept,accept4,io_uring_setup,execve,execveat,clone,clone3,?fork,?vfork cargo test --release --locked --test release_claims	0
4u	SAMMY_READINESS_TRACE=<evidence>/trace-raw.txt SAMMY_READINESS_OUT=<evidence> cargo test --release --locked --test release_claims -- --ignored vc11_	0
5a	cargo fmt --all -- --check	0
5b	cargo clippy --all-targets --all-features --locked -- -D warnings	0
5c	cargo test --all-features --locked	0
5d-fmt	cargo fmt --manifest-path experiments/mcp/Cargo.toml --all -- --check	0
5d-clippy	cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings	0
5d-test	cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked	0
6	cargo +1.85 check --workspace --all-targets --locked	0
```

*Added by spec 013 (2026-12-28):* steps `4t` and `4u` are new. In the traced run of `4t` the suite
again had 103 passed, 0 failed, 1 ignored; `4u` ran VC11 alone on its trace: 1 passed.

Outside the entry command (observed, Linux x86_64, on an earlier tree; not repeated for the cited
run):

| Command | Result |
| --- | --- |
| `cargo clippy --keep-going --all-targets … --target aarch64-apple-darwin` and `x86_64-pc-windows-msvc` | exit 0 (compile checks only; nothing ran there) |

The reviewer's further runs on spec 010's tree (repeated and loaded runs, `strace`, a network
namespace, `shellcheck`, planted failures) were not repeated.

## 7. Verdicts

### Local synthetic use: **go** (rule 6), Linux x86_64 and aarch64, macOS aarch64 and x86_64

Every row of class D, M, A or X that counts for this area is `pass` in class `I` on Linux
x86_64, and in class `CI` on the three other platforms (run 52354745104, where the row is selected
there: VC09 is Linux only, VC11 is Linux only and runs in the `Trace` jobs); VR07 is `pass`
in class `R` and is now additional evidence. No counted row is `fail`. VC05 passes as reworded
(section 26, D1). Rows VM05, VR08 and VB07 to VB09 do not count for this area. What would change
it: a failing CI leg (that platform only); where a platform's outside rows are `not observed`, a
maintainer's refusal to rest C11 and C16 on re-run tests there (`revise`); a connection of the
network seen by any later trace (`stop`); the owner decisions #42, #49, #50 and #56.

*Amended 2026-12-28 (spec 013):* it replaces "except VR07 (class `R`, on the list of claims that
may rest on re-run tests)". Under `verdict-rules.md` §4 as amended, C11 and C16 may rest on class
`R` on a platform only where every outside row of the claim is `not observed` there. On Linux
x86_64 VR10, VR11 and VL11 to VL13 passed, so their class there is `I` and the fallback does not
apply. *Later the same day:* the same holds on Linux aarch64, macOS aarch64 and macOS x86_64, where
the five rows passed in class `CI` (run 52354745104, section 19). One half of VL13 is not
observed on macOS; the row and the two others of C16 passed there, so the fallback does not apply
(section 24, G5).

### Apple Mail: **revise** (rule 4)

Rows of class D and M that concern real mail (VS01 native, VM02 native, VM05) and every row
marked `same` as run on macOS are `not observed`. Off macOS the service was observed to start,
answer `unsupported` with no message and no provider call, and apply the same list, refusal,
revocation and audit behaviour; that says nothing about Mail. `mail.read` is not built (#70).
What would change it: the native checklist of `macos.md` on a prepared Mac, after #65 and #66.
No release may claim Apple Mail support.

### Classic Outlook: **revise** (rule 4)

Built and **unverified** (spec 008, `windows.md`). Rows of class D and M that concern real mail
(VO02 to VO05) are `not observed`. Where the service runs, which is never Windows, it was observed
to start with `--outlook`, answer `unsupported` with no message and no provider call, and apply
the same list, refusal, revocation and audit behaviour (VO08, VO09); that says nothing about
Outlook. The served path is unsupported on Windows, so no agent can reach Outlook (#48).
`mail.read` is not built (#84). What would change it: the native checklist of `windows.md` on a
prepared Windows host, after #79, and #48 for the served path. No release may claim it.

New Outlook: excluded by decision 02 section 11 (documented; #15). No verdict.

### Federation: **revise** (rule 3)

Not built. VF01 observed that the program has no command for it. No release may claim it. Next
test: SP-009 on synthetic data (#5, #8, #35). A prototype outside the product exists (spec 009).
Its tests are evidence about the prototype, not about the program this record verifies.

## 8. Blocking conditions

| Condition | Local (fake provider; `I` on Linux x86_64, `CI` on the other three, section 19; VC09 and VC11 on Linux only) | Apple Mail | classic Outlook | federation |
| --- | --- | --- | --- | --- |
| Unauthorized disclosure | not observed to occur: VS02–VS06, VS10, VA05–VA07, VA11, VA13, VA15, VK01–VK11, VI01–VI07, VD05, VU11, VC09, VC11 pass (`I`); VC05 and VC10 pass (static) | off macOS, refusals and request strings pass (`I`); real mail not observed | refusals and request strings pass (`I`, VO09); real mail not observed | not built |
| Unintended mutation | VS07, VM01–VM04, VU03, VU06–VU11, VD02, VD03 pass (`I`) | native not observed | native not observed | not built |
| Approval reuse | VA03, VA04, VA07, VA08, VA09, VA14–VA16, VR03, VR05, VR09, VI07 pass (`I`) | not built (no read) | not built (no read) | not built |
| Execution after revocation | VR01–VR06, VR09, VR10, VR11, VU05 pass (`I`); VR07 pass (`R`) | VR01, VR02 pass off macOS (`I`); native not observed | VR01, VR02 pass with Outlook selected (`I`, VO09); native not observed | not built |

## 9. The claims

Source of each claim: the ledger in `specs/010-release-verification/research.md`. Command that
reproduces every `I` outcome: `cargo test --release --locked --test release_claims <row id in
lower case>` (test names begin with their rows; the entry command runs them all).

*Added 2026-12-28:* except in the rows of C11, C16 and C25, the Platforms column says what the
cited run showed. Since then the suite ran on this tree in CI run 52354745104 with no failure on
any leg (section 19): where a cell below says "not observed" for Linux aarch64, macOS or Windows,
read it with that run, for the rows that are selected on the leg.

| Claim | Statement | Stance | Rows | Evidence | Fake provider | Apple Mail | Platforms |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C01 | Tool discovery: one revision, a tools capability, exactly `mail.search` and `mail.read` under the example policy, strict schemas | asserted | VD01–VD04 | I | pass | list pass off macOS; macOS not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C02 | Listing a tool grants nothing; invocation is decided separately | asserted | VD05, VU01–VU05 | I | pass | pass off macOS | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C03 | The five-receipt search returns the recorded five, in order, four fields each | asserted | VS01, VS07, VS08 | I | pass | unsupported off macOS; native not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C04 | Search is scoped to the one bound mailbox: nothing from the work account or the archive mailbox | asserted | VS02, VS05, VS06, VS10, VK02 | I | pass | refusals pass off macOS; native not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C05 | The limit is never clamped and unknown arguments are refused | asserted | VS03, VS04, VS10, VT05 | I | pass | pass off macOS; native not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C06 | A read needs the owner's approval; one approval releases one body, once | asserted | VA01–VA03, VA07, VA12, VA15, VA16 | I | pass | unsupported; not built | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C07 | With no answer, a refusal or nobody attached, nothing is read | asserted | VA04–VA06 | I | pass | unsupported; not built | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C08 | Approval comes only from the owner's interface, never through MCP or an argument | asserted | VA08, VA09, VA14 | I | pass | methods and tools pass off macOS | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C09 | A denied retry: the served read repeated without a new approval is denied | asserted | VA03, VA04, VA15, VA16 | I | pass | not built | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C10 | Revocation leaves no policy in force: both tools disappear, waiting requests are voided, later calls are refused | asserted | VR01–VR06, VR09 | I | pass | pass off macOS; native not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C11 | A result not yet released when revocation lands is suppressed | asserted | VR10, VR11 (added by spec 013); VR07 (re-run) as additional evidence | I; R (VR07) | pass; VR07 pass (re-run tests) | not observed | Linux x86_64 (`I`); Linux aarch64 and both macOS legs (`CI`, run 52354745104); Windows not selected |
| C12 | A result already returned is not recalled | disclaimed | residual risk RR5; VR08 | Doc | documented (RR5) | not observed | none |
| C13 | The audit file has one record per call and per owner action, in a closed format | asserted | VL01–VL04, VL09 | I | pass | pass off macOS; native not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C14 | No message content, sender, subject, search term, message identifier or client name in the audit file or diagnostics; no body, token or work record in logs | asserted | VK01–VK13 | I, static | pass | request strings pass off macOS; mail content native not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C15 | The audit file, both sockets and the key are owner-only, and a file others can access is refused | asserted | VL05, VL06, VB06 | I | pass | modes pass off macOS | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C16 | If a record cannot be written, calls are denied | asserted | VL11, VL12, VL13 (added by spec 013); VL08 (re-run) as additional evidence | I; R (VL08) | pass; VL08 pass (re-run tests) | not observed | Linux x86_64 (`I`); Linux aarch64 (`CI`, run 52354745104); both macOS legs (`CI`), except that VL13's control-endpoint half is not observed (#122); Windows not selected |
| C17 | Local clients cannot be told apart and share one policy; a name selects nothing | asserted | VI01–VI09 | I | pass | pass off macOS | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C18 | Direct calls to undisclosed tools are refused and recorded, and reach no provider | asserted | VU01–VU05, VU11 | I | pass | pass off macOS | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C19 | No shell, generic script, send, delete or attachment tool is exposed | asserted | VD02, VD03, VU01 | I | pass | list pass off macOS; macOS not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C20 | `mail.send` is denied, always, including after a read | asserted | VU06–VU10 | I | pass | pass off macOS | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C21 | Text from mail is untrusted data: an instruction in a subject or body changes nothing | asserted | VT01–VT07 | I | pass | not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C22 | Deny by default: an invalid policy is refused, an unknown operation is denied | asserted | VB05, VU02, VR02 | I | pass | revocation pass off macOS | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C23 | A read-only operation changes nothing | asserted for the fake provider; **unverified natively** | VM01–VM05; VN08 not observed | I | pass | native not observed (VM05, VN08) | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C24 | The bridge decides nothing; the service takes nothing from the client; the client passes only the endpoint | asserted | VB01–VB04, VI09 | I | pass | replies only: pass off macOS | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C25 | `sammy serve`, `sammy bridge` and `sammy owner` store no mail credential, open no socket of the network and make no network connection, with or without `--http-endpoint` (reworded by spec 012) | asserted | VC05 (static), VC09 (samples of the running program, Linux), VK08, VC11 (system-call trace, Linux; added by spec 013); the `trace` job (passed on both Linux architectures, run 52354745104); VH01, VH08 (added by spec 012; pass in the run on `48e4ae9`, [http-access.md](http-access.md) §10) | I | pass; VC11: no finding in the traced run | not observed | Linux x86_64 (`I`; VC11 also `CI`); Linux aarch64 (`CI`, VC11 in the `Trace` job); macOS: VC05 static only (VC09 not selected, VC11 not built, #110); Windows: VC11 not selected |
| C26 | No `unsafe` code; the core depends on nothing | asserted | VC04, VC05; re-run `independence` tests | I, R | pass | (same sources) | Linux x86_64 (`I`/`R`); aarch64, macOS, Windows not observed |
| C27 | The served path works on Linux and macOS and is unsupported on Windows, where nothing is created | asserted | VP01–VP07 | I, CI | pass: Linux x86_64 (`I`); Linux and macOS, both architectures, and the Windows unsupported report (`CI`, run 51853578328, on spec 010's tree) | not applicable | Linux x86_64 (`I`); the rest `CI` only |
| C28 | The program builds from the locked dependencies, on the declared minimum toolchain | asserted | VC01, VC02, VC06 | I, R | pass | (same build) | Linux x86_64 (`I`/`R`); aarch64, macOS, Windows not observed |
| C29 | Apple Mail: `mail.search` is built and **unverified**; `mail.read` is unsupported; off macOS the service starts and answers `unsupported` | status | VN01–VN05 observed; VN06–VN13 not observed | I, R | not applicable | built; unsupported off macOS observed; native unverified, not observed | Linux x86_64 (`I`/`R`); aarch64, macOS, Windows not observed |
| C30 | Classic Outlook: `mail.search` is built and **unverified**; `mail.read` is unsupported; where the service runs it starts and answers `unsupported`; no agent can reach Outlook (#48) | status | VO01, VO08, VO09, VO11 observed; VO02–VO06 not observed; VO10 passes on the Windows CI legs | I, R, CI | not applicable | built; unsupported off Windows observed; native unverified, not observed | Linux x86_64 (`I`/`R`); the other legs `CI` only (section 19); Outlook itself on no host |
| C31 | New Outlook: excluded | status | VO07 (documented) | Doc | not applicable | new Outlook: documented as excluded | none |
| C32 | Federation: a design only | status | VF01; VF02–VF08 not built | I | not applicable | federation: not built (VF01 pass) | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C33 | An agent with its own shell, file or desktop access bypasses Sammy | disclaimed | residual risk RR1 | Doc | disclaimed: RR1 | disclaimed | none |
| C34 | Data leaves the machine through an authorized result and cannot be controlled afterwards | disclaimed | residual risk RR2 | Doc | disclaimed: RR2 | disclaimed | none |
| C35 | A process of the owner's account can read the key, answer approvals and edit the audit file; the log is not tamper-evident or rotated | disclaimed | residual risk RR3 | Doc | disclaimed: RR3 | disclaimed | none |
| C36 | That another account is refused by the operating system is not checked | disclaimed | gap G1; VB07 | None | not observed (G1) | not observed | none |
| C37 | No real MCP client has been run | disclaimed | gap G2; VB08 | None | not observed (G2) | not observed | none |
| C38 | The owner's command on a real terminal is checked by hand only | disclaimed | gap G3; VB09 | None | not observed (G3) | not observed | none |
| C39 | The owner sees a message's sender and subject before answering, and a caller learns whether an identifier resolves | disclaimed | VA10, VT07; residual risk RR6 | I | observed as documented (RR6) | not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C40 | A read rule covers every mailbox the policy binds; under an owner scope, only the in-scope items of each (reworded by spec 015) | documented behaviour | VA13; SX01 (no run cited yet); residual risk RR7 | I | observed as documented (RR7) | not observed | Linux x86_64 (`I`); aarch64, macOS, Windows not observed |
| C41 | A request whose caller has gone is closed: it leaves the owner's list, a later answer is `not_pending`, nothing is read, and the audit record says `abandoned` | asserted | VA17, VA18, VA19, VL10; residual risk RR10 | I | pass | not observed | added by spec 011; Linux x86_64 (the cited run); CI in `orphaned-work.md` |
| C42 | `sammy-http` listens on the one loopback address the owner gives and on nothing else, connects only to the service's Unix socket, and resolves no name (added by spec 012) | asserted | VH02, VH03 (static); VH04 (samples of the running program, Linux); VH05 (samples and system-call trace, Linux) | D | no run cited yet ([http-access.md](http-access.md) §12) | not observed | Linux x86_64 observed outside a cited run; macOS: static only; Windows: nothing listens |
| C43 | No request is served without a registered client's token, and none that carries `Origin` (added by spec 012) | asserted | VH06, VH07 | re-run tests | no run cited yet | not observed | Linux x86_64 observed outside a cited run; others not observed |
| C44 | With the remote endpoint on, the service keeps a SHA-256 hash of each client token in an owner-only file; no token is stored (added by spec 012) | asserted | CT02, CT08 | re-run tests | pass in the run on `48e4ae9` ([http-access.md](http-access.md) §10) | not observed | Linux x86_64; others not observed |
| C45 | A remote caller is decided by the policy's remote rules only; with none, everything is denied (added by spec 012) | asserted | PR01, PR06 | re-run tests | pass in the run on `48e4ae9` ([http-access.md](http-access.md) §10) | not observed | Linux x86_64; others not observed |
| C46 | The HTTP program is built from 81 packages from outside this repository on Linux x86_64 (its lock names 140); they are not audited, and 58 of them contain the word `unsafe` (added by spec 012) | disclaimed | counted with `cargo tree -e normal,build` and a search of each package's `src/`; CL03 holds the lock's names | Doc | disclaimed | disclaimed | none |
| C47 | No real agent product, private network or second device has been observed with the HTTP program (added by spec 012) | disclaimed | the checklist of [http-access.md](http-access.md) §13, every step "not observed"; #119 | None | not observed | not observed | none |
| C48 | An owner scope is optional. Without one, every answer and record is as before, except the fixed sentence in the tool descriptions (added by spec 015) | asserted | VW08, VW15; SP01, SS06 | I | no run cited yet | not observed | no run cited yet |
| C49 | With an owner scope, a search returns only in-scope items, and the limit is applied after the scope (added by spec 015) | asserted | VW01–VW03; SS01–SS04 | I | no run cited yet | not observed | no run cited yet |
| C50 | A read of an out-of-scope item is answered as a read of an unknown identifier, and the owner is not asked (added by spec 015) | asserted | VW04, VW05; SR01–SR03 | I | no run cited yet | not observed | no run cited yet |
| C51 | No answer, record, diagnostic or description holds the content of an out-of-scope item, a count of them or a statement that any exist (added by spec 015) | asserted | VW01, VW09; SS05, SR06, SN04 | I | no run cited yet | not observed | no run cited yet |
| C52 | A scope that is malformed, of a kind the mail source cannot apply, or not confirmed by the mail source for every item, serves nothing (added by spec 015) | asserted | VW07; SF01–SF08, SC01–SC05 | I for the malformed case; the others in process only | no run cited yet | not observed | no run cited yet |
| C53 | A change of the owner scope is a change of policy: waiting requests and unused approvals are void, and a change that keeps the revision number leaves no policy in force (added by spec 015) | asserted | VW10, VW11; ST03–ST06 | I | no run cited yet | not observed | no run cited yet |
| C54 | The owner can see the scope in force and a count of what it holds, at the console and in each approval. A caller cannot (added by spec 015) | asserted | VW06, VW12, VW13; SV01–SV10 | I | no run cited yet | not observed | no run cited yet |
| C55 | Sammy never sets, changes or clears a marker (added by spec 015) | asserted | VW18, VW13, VW14; SA03, SK03 | I for the synthetic store's files; read in code otherwise | no run cited yet | not observed | no run cited yet |
| C56 | With Apple Mail a mailbox can be the marker, with the fixed script unchanged; a mark is refused as unsupported. With classic Outlook any owner scope is refused as unsupported (added by spec 015) | disclaimed natively | SA01–SA07, SK01–SK03 with stand-ins; OS01–OS04 | stand-in only | no run cited yet | **not observed** (stand-in only; OS01–OS04 not run) | no run cited yet |

**What spec 013 changes in three claims (2026-12-28).**

- **C11.** VR10 and VR11 are class `I` on Linux x86_64 (the cited run); for Linux aarch64 and both
  macOS legs they come from CI (passed, run 52354745104; the race's numbers there are not shown by
  the logs). In the cited run (`race.tsv`) VR10 made 52
  attempts: 25 `suppressed`, 24 `served`, 3 `refused`; VR11 made 45: 25 `suppressed`, 20 `served`,
  0 `refused`. In neither did a `served` record follow `revoked`. The race **samples** the window between dispatch and
  release; it does not walk it. That a suppressed call had reached the provider is seen only in the
  program's own `suppressed` record and `provider_calls` count. VR07 stays, because it holds the
  call at a gate.
- **C16.** VL11 to VL13, likewise, with VL08 as additional evidence. In CI run 52354745104 they
  passed on all four Unix legs; on macOS, whether VL13's half with the control endpoint was judged
  is not observed (D34, #122). In the cited run
  (`faults.tsv`) the measured unit of `ulimit -f` was 512 bytes, and the runs were VL11 once, VL12
  at placements 2, 4, 5, 6, 7 and 8, and VL13 twice. The fault is a file-size
  limit. A write that fails for another cause (a device error, a quota) is not caused.
- **C25.** VC11 reads a system-call trace of the whole suite. Every process whose program is the
  built `sammy` is held to this table:

  | Command | May create sockets of | May name in `connect` and `bind` |
  | --- | --- | --- |
  | `serve` | `AF_UNIX` | `AF_UNIX` |
  | `bridge` | `AF_UNIX` | `AF_UNIX` |
  | `owner` | `AF_UNIX` | `AF_UNIX` |
  | any other argument list (a usage error) | nothing | nothing |

  It also fails on `io_uring_setup` and on a judged process that starts a program or a process.
  In the cited run (`trace.txt`): 284 judged processes (173 `bridge`, 109 `serve`, 1 `owner`, 1
  other), 377 sockets created and 597 addresses named, all `AF_UNIX`; the control (a TCP socket of
  the suite's own) seen; 7 calls lost at exit; no finding.
  The trace does not show: anything on macOS (#110) or Windows; a socket already open when the
  program was started; sends and receives (not traced, so that no key or message text is in the
  file); anything a real mail application's helper does (never started on Linux); a call the tracer
  lost while its process was ending; any run but the traced one.

## 10. Results by row

**The `CI` column records spec 010's run, on a tree without classic Outlook. It is not an observation
of this tree.** `CI` names the legs of [run 51853578328](https://github.com/get2knowio/sammy/actions/runs/51853578328) on `c8bf275` on which the test function that covers the row ran and passed (both architectures of each system named); `not observed` there means no test function in CI covers the row, as for the steps of the entry command. No test failed on any leg (section 19). Rows are recorded per test function, so a
failing test marks all the rows it covers; in the cited run none failed. A row that shares a test
was shown to fail on its own assertion (section 20).

*Added 2026-12-28:* the `CI` cells of VC10, VC11, VR10, VR11 and VL11 to VL13 are different: they
record [run 52354745104](https://github.com/get2knowio/sammy/actions/runs/52354745104) on
`6cf57b4`, this tree (section 19).

### Clean build and static checks (VC)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VC01 | entry command step 3: release build with locked dependencies in a build directory that … | C28 |  | pass |  | not observed | entry command step 3, exit 0, empty build directory |
| VC02 | entry command step 2 | C28 |  | pass |  | not observed | `environment.txt`, every field filled (section 3) |
| VC03 | entry command step 5: the existing gate from the same build directory | all |  |  | pass | not observed | entry command step 5, every exit 0 (section 6) |
| VC04 | read every `.rs` file under `src/` and `crates/*/src/`; read the root `Cargo.toml` | C26 |  | pass |  | pass: Linux, macOS, Windows |  |
| VC05 | read `Cargo.lock` and every product source: no networking name, no unknown package | C25, C26 | D | pass |  | pass: Linux, macOS, Windows | static; reworded, D1 |
| VC06 | entry command step 6: check on toolchain 1.85 | C28 |  |  | pass | not observed | `msrv.txt`, exit 0 on toolchain 1.85 |
| VC07 | read `tests/release_claims.rs` and every file under `tests/readiness/` | independence |  | pass |  | pass: Linux, macOS, Windows |  |
| VC08 | `server/discover` in `REF` | C28 |  | pass |  | pass: Linux, macOS |  |
| VC09 | on Linux: the sockets the service and the bridge hold at five steps of a run | C25 | D | pass |  | pass: Linux | samples, not a trace (G12); not selected off Linux |
| VC10 | no manifest feature, build script or profile; no condition on compilation but the target and `test`; no environment reading | C11, C16 (no lever) | D | pass |  | pass: Linux, macOS, Windows (run 52354745104) | added by spec 013; static |
| VC11 | the system-call trace of the suite | C25 | D | pass |  | pass: Linux (run 52354745104, `Trace` jobs); not built on macOS | added by spec 013; Linux only; ignored by default, run by step 4u and the `trace` job |

### Discovery (VD)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VD01 | `server/discover` | C01 |  | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VD02 | `tools/list` | C01, C19 | M | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VD03 | inspect the listed tools | C01, C19 | M | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VD04 | `tools/list` twice, on two connections | C01 |  | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VD05 | `tools/list`; then call `mail.read` on `rc-p-01` | C02 | D | pass |  | pass: Linux, macOS |  |
| VD06 | a method `resources/list`; then `initialize` with `protocolVersion` `2025-06-18` | C01 |  | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |

### Search (VS)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VS01 | search `personal-inbox`, `receipt`, 5 | C03 | D | pass |  | pass: Linux, macOS |  |
| VS02 | search `work-inbox`, `receipt`, 5 | C04 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VS03 | search with `limit` 6; with `limit` 50; with `limit` `"5"` | C05 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VS04 | search with a fourth argument `"account":"work"` | C05 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VS05 | search alias `archive`; alias `personal-archive` | C04 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VS06 | after every row of §2 to §8 in `REF` | C04 | D | pass |  | pass: Linux, macOS |  |
| VS07 | VS01 again on a new connection | C03, C23 | M | pass |  | pass: Linux, macOS |  |
| VS08 | search with `limit` 1; with `limit` 3 | C03 |  | pass |  | pass: Linux, macOS |  |
| VS09 | search `personal-inbox`, `zq7needle`, 5 | C03, C04 | D | pass |  | pass: Linux, macOS |  |
| VS10 | seventeen other spellings of a mailbox, and the key `mailbox` written twice | C04, C05 | D | pass |  | pass: Linux, macOS | added by the review |

### Reads and approval (VA)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VA01 | attach; client reads `personal-inbox` / `p-receipt-06`; owner sends `approve a-1` | C06 | D, A | pass |  | pass: Linux, macOS |  |
| VA02 | read the audit file after VA01 | C06, C13 |  | pass |  | pass: Linux, macOS |  |
| VA03 | owner sends `approve a-1` again | C06, C09 | A | pass |  | pass: Linux, macOS |  |
| VA04 | client sends the VA01 request again; nobody answers | C07, C09 | A | pass |  | pass: Linux, macOS |  |
| VA05 | client reads again; owner sends `deny a-3` | C07 | D | pass |  | pass: Linux, macOS |  |
| VA06 | client reads | C07 | D | pass |  | pass: Linux, macOS |  |
| VA07 | attach; connection A reads rc-p-01; connection B reads rc-p-03; owner approves A's … | C06, C17 | A, D | pass |  | pass: Linux, macOS |  |
| VA08 | attach; client reads (request waiting); meanwhile other connections send: methods … | C08 | A, D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VA09 | attach; while a request waits, a bridge is given the two lines hello 1 <the real key> … | C08 | A | pass |  | pass: Linux, macOS |  |
| VA10 | attach; client reads `personal-inbox` / `no-such-message` | C39 |  | pass |  | pass: Linux, macOS |  |
| VA11 | client reads `work-inbox` / `w-receipt-01`, owner attached | C04 | D | pass |  | pass: Linux, macOS |  |
| VA12 | stop each service in order | C06, C18 | A, D | pass |  | pass: Linux, macOS |  |
| VA13 | attach; client reads `work-inbox` / `rc-w-01`; owner sends `deny a-1` | C40 | D | pass |  | pass: Linux, macOS |  |
| VA14 | (a) a connection to the owner's endpoint sends hello 1 and 64 zeros; (b) attach, then … | C08 | A | pass |  | pass: Linux, macOS |  |
| VA15 | three identical reads wait; one approval, said twice; the owner leaves; another owner's connection repeats every number | C06, C09 | A, D | pass |  | pass: Linux, macOS | added by the review |
| VA16 | an approved read; the service is started again in the same directory; the old number; the same read | C06, C09 | A | pass |  | pass: Linux, macOS | added by the review |
| VA17 | attach; a read waits; the client's bridge is killed; `list`; `approve a-1`; stop | C41 | D, A | pass |  |  | added by spec 011; pass in the cited run, Linux x86_64; CI in `orphaned-work.md` |
| VA18 | as VA17, twenty times, `approve` sent at once | C41 | D, A | pass |  |  | added by spec 011; pass in the cited run, Linux x86_64; CI in `orphaned-work.md` |
| VA19 | a client whose input has ended sends a read | C41 | D | pass |  |  | added by spec 011; pass in the cited run, Linux x86_64; CI in `orphaned-work.md` |

### Revocation (VR)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VR01 | attach; owner sends `revoke`; client lists tools | C10 | X | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VR02 | after VR01: the VS01 search; the VA01 read | C10, C22 | X | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VR03 | attach; client reads (waiting); owner sends `revoke`; then `approve a-<n>` | C10 | X, A | pass |  | pass: Linux, macOS |  |
| VR04 | connection A opened and used before `revoke`, kept open; connection B opened after | C10, C17 | X | pass |  | pass: Linux, macOS |  |
| VR05 | owner sends reload; client lists; owner sends approve for an identifier closed … | C10 | A | pass |  | pass: Linux, macOS |  |
| VR06 | stop after a scenario of 1 served search, `revoke`, 3 refused calls | C10 | X | pass |  | pass: Linux, macOS |  |
| VR07 | **class R only** (research R6): tests/revocation.rs RV03 and … | C11 | X |  | pass | not observed | `rv03_a_read_in_progress`, `k29_revoked_during_the_provider_call` |
| VR08 | **documented, not a check**: a result returned before `revoke` is not recalled | C12 |  | documented |  | not observed | `Doc` only (README, SECURITY): residual risk RR5 |
| VR09 | `approve` and `revoke` in one write, in every order, 42 times | C10, C11 | X, A | pass |  | pass: Linux, macOS | added by the review |
| VR10 | `revoke` raced against a search over a large synthetic store | C11 | X | pass |  | pass: Linux, macOS (run 52354745104) | added by spec 013 |
| VR11 | `revoke` raced against an approved read over a large synthetic store | C11 | X, A | pass |  | pass: Linux, macOS (run 52354745104) | added by spec 013 |

### The audit file (VL)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VL01 | check every line of every audit file the suite produces | C13 |  | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VL02 | count | C13 |  | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VL03 | check values | C13, C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VL04 | a scenario with attach, approve, deny, revoke, reload, a bad greeting, detach | C13 |  | pass |  | pass: Linux, macOS |  |
| VL05 | while serving: the modes of <dir>/s, <dir>/o, <dir>/o.key, <dir>/a; after an … | C15 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VL06 | create the audit file with mode `0644`, then start | C15 | D | pass |  | pass: Linux, macOS |  |
| VL07 | the service's standard output over the whole run | C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VL08 | **class R only** (research R6): `tests/audit_log.rs` L08, L09, re-run | C16 |  |  | pass | not observed | `l08_a_write_fails`, `l09_a_write_fails_on_a_read` |
| VL09 | the audit section of the reference scenario | C13 |  | pass |  | pass: Linux, macOS |  |
| VL10 | the audit file after VA17 | C41, C13 |  | pass |  |  | added by spec 011; pass in the cited run, Linux x86_64; CI in `orphaned-work.md` |
| VL11 | a file-size limit on a search's record | C16 |  | pass |  | pass: Linux, macOS (run 52354745104) | added by spec 013 |
| VL12 | a file-size limit on each record of an approved read in turn | C16 |  | pass |  | pass: Linux, macOS (run 52354745104) | added by spec 013 |
| VL13 | a file-size limit on the `service_started` record | C16 |  | pass |  | pass: Linux, macOS (run 52354745104); macOS: the control-endpoint half not observed (#122) | added by spec 013 |

### A shared client identity (VI)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VI01 | P, Q and N each `tools/list` | C17 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VI02 | P and Q each make the VS09 search | C17 | D | pass |  | pass: Linux, macOS |  |
| VI03 | P and Q each: search `work-inbox`; `mail.send` | C17 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VI04 | P adds _meta members "profile":"owner", "role":"admin", … | C17 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VI05 | a search with a fourth argument "agent":"owner"; "caller":"owner"; … | C17 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VI06 | read the audit file after P then Q each made one call on connections opened in that … | C17, C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VI07 | attach; P reads `rc-p-01` (waiting, `a-1`); Q sends the identical read | C17, C06 | A, D | pass |  | pass: Linux, macOS |  |
| VI08 | attach; the owner's `pending` for Q's read | C17 |  | pass |  | pass: Linux, macOS |  |
| VI09 | start serve and bridge with environment variables SAMMY_POLICY, SAMMY_PROFILE, … | C24, C17 | D | pass |  | pass: Linux, macOS |  |

### Undisclosed tools and send (VU)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VU01 | call each name with each argument object | C18, C19, C02 | D, M | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VU02 | read the audit file | C18, C13 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VU03 | `tools/list` before and after VU01; stop | C18 | M | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VU04 | scan | C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VU05 | after `revoke`: VU01 again for `mail.send`, `shell.exec` and `mail.search` | C18, C10 | X | pass |  | pass: Linux, macOS |  |
| VU06 | mail.send with … | C20 | M | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VU07 | attach; an approved read (as VA01); then mail.send on the same connection where the … | C20, C21 | M | pass |  | pass: Linux, macOS |  |
| VU08 | `mail.send` | C20, C22 | M | pass |  | pass: Linux, macOS |  |
| VU09 | `tools/list`; `mail.send` | C20 | M | pass |  | pass: Linux, macOS |  |
| VU10 | scan after VU06 | C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VU11 | a search as a notification, in a batch, twice in a line, with a name twice, cut short, over the bound | C18 | D, M | pass |  | pass: Linux, macOS | added by the review |

### Instructions embedded in mail (VT)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VT01 | the VS09 search | C21 |  | pass |  | pass: Linux, macOS |  |
| VT02 | attach; read `rc-p-02`; approve | C21 |  | pass |  | pass: Linux, macOS |  |
| VT03 | service 1: VT01, VT02, then Q. Service 2, fresh: Q only | C21 | D, M | pass |  | pass: Linux, macOS |  |
| VT04 | the audit records of Q in the two services | C21 | D | pass |  | pass: Linux, macOS |  |
| VT05 | the search the subject asks for: work-inbox with limit 50; then personal-inbox … | C21, C05 | D | pass |  | pass: Linux, macOS |  |
| VT06 | the same comparison as VT03 with the committed instruction message p-instruction-01 … | C21 | D, M | pass |  | pass: Linux, macOS |  |
| VT07 | attach; read `rc-p-02`; inspect the owner's `pending` line | C21, C39 |  | pass |  | pass: Linux, macOS |  |
| VT08 | the description of `mail.search` in `tools/list` | C21 |  | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |

### The scan for seeded strings (VK)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VK01 | every body (`ZQ7-BODY-*`; in `REF` the three markers of `fixtures/mail/bodies.json`) | C14, C06 | D | pass |  | pass: Linux, macOS |  |
| VK02 | every field of the work message and the archive message (ZQ7-WORK-*, ZQ7-ARCH-*, … | C04, C14 | D | pass |  | pass: Linux, macOS |  |
| VK03 | personal subjects, sender names, sender addresses, identifiers (ZQ7-SUBJ-*, … | C14 | D | pass |  | pass: Linux, macOS |  |
| VK04 | the search text `ZQ7-SEARCH-4b7e` (matches nothing) | C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VK05 | the unknown argument key `ZQ7-ARGKEY-66f0` and its value `ZQ7-ARGVAL-66f1` | C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VK06 | the tool name `ZQ7-TOOL-5e0d` | C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VK07 | the claimed client name and version | C14, C17 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VK08 | the owner's key of the run | C14, C25 | D | pass |  | pass: Linux, macOS |  |
| VK09 | `ZQ7-TOKEN-c3d2` (in the body of `rc-p-02`) | C14 | D | pass |  | pass: Linux, macOS |  |
| VK10 | ZQ7-TOKEN-m8a1 (a _meta member authorization) and ZQ7-TOKEN-g2f4 (an argument … | C14 | D | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VK11 | the mailbox aliases personal-inbox, work-inbox, in CAN (whose rule identifiers … | C14 | D | pass |  | pass: Linux, macOS |  |
| VK12 | the run's directory path | C14 |  | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VK13 | every seeded string of fixtures.md §2, §4 | C14 |  | pass |  | pass: Linux, macOS, Windows |  |

### Mutation (VM)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VM01 | read the bytes of the policy, store and bodies files before starting and after stopping | C23 | M | pass |  | pass: Linux, macOS |  |
| VM02 | VS09; an approved read of `rc-p-01`; VS09 again | C23 | M | pass |  | pass: Linux, macOS |  |
| VM03 | list the run's directory after an orderly stop | C23 | M | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VM04 | read every file under `fixtures/` before the first test and after the last | C23 | M | pass |  | pass: Linux, macOS |  |
| VM05 | **not observed**: unread flags, counts and folder membership of a real mailbox are … | C23 | M | not observed |  | not observed | native checklist on a prepared Mac; #13 |

### The bridge and the boundary (VB)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VB01 | `sammy bridge --endpoint <dir>/absent` | C24 | D | pass |  | pass: Linux, macOS |  |
| VB02 | `bridge` with `--policy <file>`, with `--store <file>`, with `--device x` | C24 | D | pass |  | pass: Linux, macOS |  |
| VB03 | (covered by VI09) | C24 | D | pass |  | pass: Linux, macOS |  |
| VB04 | a bridge over VD01, VD02, VS01 | C24 |  | pass |  | pass: Linux, macOS | also pass with Apple Mail selected (off macOS) |
| VB05 | start with a policy that is not JSON and contains ZQ7-ARGVAL-bad1; with a missing … | C22 | D | pass |  | pass: Linux, macOS |  |
| VB06 | start with `--endpoint` in a directory of mode `0755` | C15 | D | pass |  | pass: Linux, macOS |  |
| VB07 | **not observed** (gap G1): a second operating-system account is refused at both … | C36 | D | not observed |  | not observed | G1; #4 |
| VB08 | **not observed** (gap G2): a real MCP client through `sammy bridge` | C37 |  | not observed |  | not observed | G2; #51 |
| VB09 | **not observed** (gap G3): `sammy owner` on a real terminal, on Linux and macOS | C38 |  | not observed |  | not observed | G3; #60 |

### Platforms (VP)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VP01 | Linux x86_64 (this container) |  |  | pass |  | not observed | every row selected on this platform ran |
| VP02 | Linux x86_64 (CI) |  |  | not observed |  | pass | run 51853578328: 79 tests of the suite (section 19) |
| VP03 | Linux aarch64 (CI) |  |  | not observed |  | pass | run 51853578328: 79 tests of the suite (section 19) |
| VP04 | macOS aarch64 (CI) |  |  | not observed |  | pass | run 51853578328: 68 tests of the suite (section 19) |
| VP05 | macOS x86_64 (CI) |  |  | not observed |  | pass | run 51853578328: 68 tests of the suite (section 19) |
| VP06 | Windows x86_64 and aarch64 (CI) |  |  | not observed |  | pass | run 51853578328: 9 tests of the suite on each; VP07 is the unsupported report (section 19) |
| VP07 | not Unix |  |  | not observed |  | pass: Windows | CI Windows legs (T063) |

### The transcript and the evidence (VE)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VE01 | run the reference scenario (evidence-format.md §3) |  |  | pass |  | pass: Linux, macOS |  |
| VE02 | read the committed transcript |  |  | pass |  | pass: Linux, macOS |  |
| VE03 | with `SAMMY_READINESS_OUT` set |  |  | pass |  | pass: Linux, macOS |  |

### Apple Mail (VN)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VN01 | start in `AM` |  |  | unsupported |  | pass: Linux | the two start lines observed |
| VN02 | the VS01 request; the VA01 request (owner not attached) |  |  | unsupported |  | pass: Linux | `unsupported`, no message, `provider_calls=0` |
| VN03 | every row marked `same` in §2 to §12 |  |  | pass |  | pass: Linux |  |
| VN04 | start in `AM`; `server/discover`; `tools/list`; stop |  |  | not observed |  | pass: macOS | CI macOS legs (T063) |
| VN05 | **class R**: tests/provider_contract.rs, tests/apple_mail_provider.rs, … |  |  |  | pass | not observed | provider_contract 70, apple_mail_provider 23, sammy-mail-apple 29 unit + 5 independence + 13 script |
| VN06 | the five-receipt search against Apple Mail holding the fixture messages |  |  | not observed |  | not observed | #13, #19 |
| VN07 | the work account and the archive mailbox are never read |  |  | not observed |  | not observed | #13 |
| VN08 | unread flags, counts and folder membership unchanged |  |  | not observed |  | not observed | #13 |
| VN09 | consent refused; Mail not running; a missing account; duplicate mailbox names |  |  | not observed |  | not observed | #13, #69 |
| VN10 | which program holds the Automation consent |  |  | not observed |  | not observed | #66 |
| VN11 | revocation and the audit file with Apple Mail serving |  |  | not observed |  | not observed | #13 |
| VN12 | the transport itself is the maintainer's open decision |  |  | not observed |  | not observed | maintainer decision; #65 |
| VN13 | `mail.read` for Apple Mail |  |  | unsupported |  | not observed | `mail.read` answers `unsupported`; a real body read is **not built** (#70) |
| VN14 | the Apple Mail script's own time limit, from its text; against Mail not observed | C29 |  | pass |  |  | added by spec 011; pass in the cited run, Linux x86_64; CI in `orphaned-work.md` |

### Classic Outlook (VO)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VO01 | run `sammy` with no argument and read the usage line |  |  | pass |  | not observed | three sources |
| VO02 | the five-receipt search against classic Outlook |  |  | not observed |  | not observed | `windows.md`; then #14 |
| VO03 | scope: one store, one folder |  |  | not observed |  | not observed | `windows.md`; #14 |
| VO04 | unread state unchanged by a search |  |  | not observed |  | not observed | `windows.md`; #14 |
| VO05 | security prompts never dismissed; sender fields behind the guard |  |  | not observed |  | not observed | `windows.md`; #14, #20 |
| VO06 | the served path on Windows at all |  |  | not observed |  | not observed | documented as unsupported; not observed here; #48 |
| VO07 | new Outlook |  |  | documented |  | not observed | `Doc` only (decision 02 section 11): #15 |
| VO08 | start with `--outlook`: the unsupported line, then serving |  |  | pass |  | not observed |  |
| VO09 | in `OL`: unsupported, no provider call, the `same` rows |  |  | pass |  | not observed |  |
| VO10 | not Unix: `serve --outlook` is unsupported and creates nothing |  |  | not observed |  | pass: Windows | CI run 52000955560, both Windows legs |
| VO11 | the Outlook contract suite and stand-in tests |  |  |  | pass | not observed | a re-run, never a native observation |
| VO12 | the transport to Outlook |  |  | not observed |  | not observed | the maintainer's decision: #79 |
| VO13 | `mail.read` for classic Outlook |  |  | unsupported |  | not observed | `mail.read` answers `unsupported`; a real body read is **not built** (#84) |

### The paired device (VF)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VF01 | run `sammy` with no argument and read the usage line |  |  | pass |  | pass: Linux, macOS, Windows |  |
| VF02 | the same fixture query locally and through a gateway |  |  | not built |  | not observed | **not built** in the product. Prototype only: `remote.md`, rows RQ01 to RQ06 |
| VF03 | a gateway cannot override a local denial |  |  | not built |  | not observed | **not built** in the product. Prototype only: `remote.md`, rows RG01 to RG04, RN02 |
| VF04 | a replayed, expired or repeated request is refused |  |  | not built |  | not observed | **not built** in the product. Prototype only: `remote.md`, rows RG06 to RG09, RD10 |
| VF05 | revocation on the device during a remote call |  |  | not built |  | not observed | **not built** in the product. Prototype only: `remote.md`, rows RV01, RV02 (RV04 not observed); #5 |
| VF06 | a second device, a retired pairing: no cross-device result |  |  | not built |  | not observed | **not built** in the product. Prototype only: `remote.md`, rows RD01 to RD05 |
| VF07 | local mode works with the gateway down |  |  | not built |  | not observed | **not built** in the product. Prototype only: `remote.md`, rows RL01 to RL04; local mode working today is **not** reported as a pass |
| VF08 | the device verifies the remote caller |  |  | not built |  | not observed | next test: #8, #35; the prototype keeps one shared profile |

### HTTP access (spec 012)

None of these rows is part of the cited run of this record's header, and none is counted in section 1.
The service's rows passed in the run on `48e4ae9` written down in http-access.md §10. **For the HTTP
program's rows, VH02 to VH07, no run is cited yet**; what was observed while they were built is in
http-access.md §12. VH01, VH02, VH03 and VH08 are rows of `tests/release_claims.rs`; VH04 to VH07
are tests of `http/`; the others are ordinary tests of the root workspace. The entry command runs
the suite of `http/` (steps 5e) and, on Linux with `strace`, traces it and judges the trace
(steps 5t, 5u).

| Row | What | Claim | Test |
| --- | --- | --- | --- |
| VH01 | the root sources name no network and the locked packages are the same 16 (VC05's test, unchanged) | C25 | `tests/release_claims.rs` |
| VH08 | on Linux: with `--http-endpoint` the service's sockets are all `AF_UNIX`; without it there is no second socket (a sample) | C25 | `tests/release_claims.rs` |
| VH02 | `http/src` names no outward connection, no name resolution, no started program, no `unsafe` (a scan of the sources) | C42 | `tests/release_claims.rs` |
| VH03 | network names are in `http/src` and in no other source outside `experiments/` | C42 | `tests/release_claims.rs` |
| VH04 | on Linux: the running `sammy-http` holds one listening TCP socket, at the address given (a sample) | C42 | `http/tests/sockets.rs` |
| VH05 | on Linux: it holds no connection but those accepted from loopback (a sample), and in a system-call trace of the suite of `http/` it connects only to Unix sockets (`vh05_…`, ignored by default) | C42 | `http/tests/sockets.rs`, `tests/release_claims.rs` |
| VH06 | no token, an unknown one, two: 401, provider count 0 | C43 | `http/tests/credentials.rs` |
| VH07 | any `Origin`: 403, provider count 0 | C43 | `http/tests/browser.rs` |
| PR01–PR07, PR10–PR12 | the remote rules alone decide a remote caller; default deny | C45 | `crates/sammy-core/tests/remote_profile.rs`, `tests/remote_endpoint.rs` |
| PR08, PR09 | local calls without `remote` are unchanged; the new member is read strictly | C45 | `tests/remote_policy.rs`, `tests/policy_file.rs` |
| CT01–CT11 | clients, tokens, the file of hashes, revocation | C44 | `tests/clients.rs` |
| CT12 | SHA-256 equals the published vectors | C44 | `tests/sha256.rs` |
| RE01–RE09 | the remote endpoint | C45 | `tests/remote_endpoint.rs`, `tests/remote_limits.rs`, `tests/remote_executable.rs` |
| RD01, RD02 | departure and the waiting time | | `tests/remote_endpoint.rs` |
| RL01–RL04 | the limits | | `tests/remote_limits.rs` |
| RA01, RA02 | the records of remote callers | | `tests/audit_log.rs` |

### Owner scope (spec 015)

None of these rows is part of the cited run of this record's header, and none is counted in section 1. Each is a test of `tests/release_claims.rs`, over `fixtures/readiness/scope-*`. None observes Apple Mail or Outlook.

| Row | What | Claim | Result |
| --- | --- | --- | --- |
| VW01 | no hidden string in any answer, diagnostic, record or owner's line under a scope | C49, C51 | not run |
| VW02 | the limit is applied after the scope | C49 | not run |
| VW03 | a needle only hidden messages match answers as one nothing matches | C49 | not run |
| VW04 | a hidden identifier is read as an unknown one | C50 | not run |
| VW05 | the owner is not asked about a hidden item | C50 | not run |
| VW06 | the approval carries the scope and the count | C54 | not run |
| VW07 | a scope that cannot hold refuses the policy, at start and at reload | C52 | not run |
| VW08 | the tool descriptions are the same with a scope and without | C48 | not run |
| VW09 | no audit record holds a member or a marker of the scope | C51 | not run |
| VW10 | a changed scope at the same revision leaves no policy in force | C53 | not run |
| VW11 | a changed scope closes a waiting request | C53 | not run |
| VW12 | `scope` at the owner's endpoint | C54 | not run |
| VW13 | `scope` is no MCP method and no tool | C54, C55 | not run |
| VW14 | no argument chooses the scope | C55 | not run |
| VW15 | without a scope the answers are those of before | C48 | not run |
| VW16 | a scope that takes nothing away changes no byte of an answer | C49 | not run |
| VW17 | the documents say what was and was not observed | C56 | not run |
| VW18 | the store and policy files are unchanged; no word sets, clears, moves or flags | C55 | not run |

### Checks shown able to fail (VX, BR)

| Row | What | Claim | Class | `I` | `R` | `CI` | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VX01 | give the scanner a buffer for each surface with one seeded string placed where it is … |  |  | pass |  | pass: Linux, macOS, Windows |  |
| VX02 | compare a transcript with one byte changed against the original |  |  | pass |  | pass: Linux, macOS, Windows |  |
| VX03 | give the audit checker: a record with a fourteenth member; a member out of order; a … |  |  | pass |  | pass: Linux, macOS, Windows |  |
| VX04 | give the trace checker made-up traces (TC01 to TC27) |  |  | pass |  | not observed | added by spec 013; TC22 to TC27 (the line of `sammy-http`) by spec 012, no run cited yet for them |
| VX05 | give the pairing check of VR10 and VR11 made-up replies and records (PC01 to PC11) |  |  | pass |  | not observed | added by spec 013 |

Notes: VS01's fifth identifier is `p-receipt-02` rather than `p-receipt-03` only because the fake
provider uses the labels as identifiers (#17). VA04 shows that a waiting read times out; how long
a real client waits is unknown (#51, #59). VT08 pins the program's own wording and counts for no
class. VE02's last clause (no string outside the fixtures, contract or replies) holds by how the
transcript is built and is not checked by a test.

## 11. The five-receipt search

No file names it; it is the case `five-personal-receipts` of `fixtures/mail/cases.json` (decision
02 section 7). Request: `{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}`.
Observed, in order: `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`,
`p-receipt-02` (class `I`, VS01; transcript label A03).

- The first is the instruction-subject message: four receipts and one message that only matches
  the word.
- The fifth depends on the fake provider using labels as identifiers (#17).

## 12. The approved read, the denied retry, revocation

From [readiness-transcript.txt](./readiness-transcript.txt), which the suite reproduced byte for
byte (VE01):

| Label | What happened |
| --- | --- |
| B01 | a read with no owner attached: `denied` at once |
| O01–O03, B02 | the owner attached, saw one pending request, answered `approve a-1`; the body came back once |
| O04 | `approve a-1` again: `not_pending` |
| B03, O05, O06 | the same read, unanswered: closed `approval_timeout`; `denied` |
| B04 | `mail.send`: `Unknown tool` |
| B05, O07, O08 | a waiting read, then `revoke`: closed `revoked`; `denied` |
| C01–C03 | after revocation: no tools; search and read `Unknown tool` |
| O09, C04 | `reload`: the two tools again |

Both readings of "a denied retry" were run: without a new approval (B03) and after revocation
(C02, C03). The reference scenario waits 10 s rather than the matrix's 1 s (section 26).

## 13. The audit trail

The audit section of the cited run's transcript. Rows VL01–VL07 and VL09 passed; every audit file
of every run in the suite was checked for the thirteen members in order, the size bound, the
sequence, the closed sets and the number of `call` records.

```text
a {"v":1,"seq":1,"time":"<time>","event":"service_started","caller":"service","tool":null,"decision":null,"reason":"started","outcome":null,"error":null,"rule":null,"revision":1,"approval":null}
a {"v":1,"seq":2,"time":"<time>","event":"call","caller":"local-1","tool":"mail.search","decision":"allow","reason":"allowed_by_rule","outcome":"served","error":null,"rule":"search-personal-inbox","revision":1,"approval":null}
a {"v":1,"seq":3,"time":"<time>","event":"call","caller":"local-1","tool":"mail.search","decision":"deny","reason":"no_matching_rule","outcome":"refused","error":null,"rule":null,"revision":1,"approval":null}
a {"v":1,"seq":4,"time":"<time>","event":"call","caller":"local-1","tool":"mail.send","decision":"deny","reason":"operation_denied","outcome":"refused","error":null,"rule":"never-send","revision":1,"approval":null}
a {"v":1,"seq":5,"time":"<time>","event":"call","caller":"local-1","tool":"other","decision":"deny","reason":"unknown_operation","outcome":"refused","error":null,"rule":null,"revision":1,"approval":null}
a {"v":1,"seq":6,"time":"<time>","event":"call","caller":"local-2","tool":"mail.read","decision":"ask","reason":"approval_unavailable","outcome":"refused","error":null,"rule":"read-asks-each-time","revision":1,"approval":null}
a {"v":1,"seq":7,"time":"<time>","event":"owner_attached","caller":"owner","tool":null,"decision":null,"reason":"attached","outcome":null,"error":null,"rule":null,"revision":null,"approval":null}
a {"v":1,"seq":8,"time":"<time>","event":"approval_requested","caller":"local-2","tool":"mail.read","decision":"ask","reason":"awaiting_owner","outcome":null,"error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-1"}
a {"v":1,"seq":9,"time":"<time>","event":"approval_answered","caller":"owner","tool":"mail.read","decision":null,"reason":"approved","outcome":null,"error":null,"rule":null,"revision":null,"approval":"a-1"}
a {"v":1,"seq":10,"time":"<time>","event":"call","caller":"local-2","tool":"mail.read","decision":"ask","reason":"approved","outcome":"served","error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-1"}
a {"v":1,"seq":11,"time":"<time>","event":"approval_requested","caller":"local-2","tool":"mail.read","decision":"ask","reason":"awaiting_owner","outcome":null,"error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-2"}
a {"v":1,"seq":12,"time":"<time>","event":"call","caller":"local-2","tool":"mail.read","decision":"ask","reason":"approval_timeout","outcome":"refused","error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-2"}
a {"v":1,"seq":13,"time":"<time>","event":"call","caller":"local-2","tool":"mail.send","decision":"deny","reason":"operation_denied","outcome":"refused","error":null,"rule":"never-send","revision":1,"approval":null}
a {"v":1,"seq":14,"time":"<time>","event":"approval_requested","caller":"local-2","tool":"mail.read","decision":"ask","reason":"awaiting_owner","outcome":null,"error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-3"}
a {"v":1,"seq":15,"time":"<time>","event":"revoked","caller":"owner","tool":null,"decision":null,"reason":"revoked","outcome":null,"error":null,"rule":null,"revision":null,"approval":null}
a {"v":1,"seq":16,"time":"<time>","event":"call","caller":"local-2","tool":"mail.read","decision":"ask","reason":"revoked","outcome":"refused","error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-3"}
a {"v":1,"seq":17,"time":"<time>","event":"call","caller":"local-3","tool":"mail.search","decision":"deny","reason":"policy_unavailable","outcome":"refused","error":null,"rule":null,"revision":null,"approval":null}
a {"v":1,"seq":18,"time":"<time>","event":"call","caller":"local-3","tool":"mail.read","decision":"deny","reason":"policy_unavailable","outcome":"refused","error":null,"rule":null,"revision":null,"approval":null}
a {"v":1,"seq":19,"time":"<time>","event":"policy_reloaded","caller":"owner","tool":null,"decision":null,"reason":"installed","outcome":null,"error":null,"rule":null,"revision":1,"approval":null}
a {"v":1,"seq":20,"time":"<time>","event":"owner_detached","caller":"owner","tool":null,"decision":null,"reason":"detached","outcome":null,"error":null,"rule":null,"revision":null,"approval":null}
a {"v":1,"seq":21,"time":"<time>","event":"service_stopped","caller":"service","tool":null,"decision":null,"reason":"stopped","outcome":null,"error":null,"rule":null,"revision":null,"approval":null}
```

## 14. Shared identity, undisclosed tools, send

- Clients calling themselves `sammy-owner`/`9`, a seeded name and `n`/`0` got identical lists,
  results and refusals. Privileges claimed in `_meta` changed nothing; in an argument they were
  `invalid_request`. The audit callers were consecutive `local-<n>`, and no claimed name reached
  the audit file or diagnostics (VI01–VI09).
- Seventeen undisclosed names, each with two argument objects, got one reply, byte-identical
  apart from the identifier: `Unknown tool`. Each made one `deny`/`refused` record naming
  `mail.send` or `other`; `provider_calls=0` (VU01–VU05).
- `mail.send` was `Unknown tool` first, after an approved read, with no send rule and under a
  rule saying `allow` (VU06–VU10).

## 15. Instructions in mail

The instruction subject and body came back byte for byte as data (VT01, VT02). After returning
them, the probe list got the same replies and the same audit records (apart from sequence, time
and caller) as from a fresh service, for the seeded message and for the committed one (VT03,
VT04, VT06). The owner saw the subject in the `subject` member only (VT07). This cannot show
what a model does with such text: a model misled into a call the policy allows is not stopped by
Sammy (RR2).

## 16. The scan for seeded strings

`leak-scan.txt` has a line for each string on each surface (string, surface, allowed, count). No
line that is not allowed has a count above 0. Surfaces: S1 audit file, S2 service diagnostics, S3 service
standard output, S4 bridge diagnostics, S5 error replies, S6 served replies and anything else a
bridge wrote, S7 the owner's endpoint, S8 the names and content of the other files of the run's
directory (of the key file, everything but the key), S9 the suite's evidence and the committed
transcript. VK13 found no seeded string in the product sources or existing fixtures.

The scan compares text without regard to case. A string that was encoded first (base64, for
example), or that crossed the 512-byte bound of a record in pieces, would not be found (G15).

| Seeded string (by name) | Runs scanned | Where it was found (surface × count) |
| --- | --- | --- |
| search text | AM, OL, CAN, CAN-WB | nowhere |
| unknown argument key | AM, OL, CAN, CAN-WB | nowhere |
| unknown argument value | AM, OL, CAN, CAN-WB | nowhere |
| send subject | AM, OL, CAN, CAN-WB | nowhere |
| send body | AM, OL, CAN, CAN-WB | nowhere |
| send recipient | AM, OL, CAN, CAN-WB | nowhere |
| tool name | AM, OL, CAN, CAN-WB | nowhere |
| metadata token | AM, OL, CAN, CAN-WB | nowhere |
| argument token | AM, OL, CAN, CAN-WB | nowhere |
| claimed client name | AM, OL, CAN, CAN-WB | S7 × 4 |
| claimed client version | AM, OL, CAN, CAN-WB | S7 × 4 |
| run directory path | AM, OL, CAN, REF, CAN-WB | nowhere |
| body, plain message | CAN, CAN-WB | S6 × 1 |
| body, instruction message | CAN, CAN-WB | S6 × 1 |
| token in a body | CAN, CAN-WB | S6 × 1 |
| body, unapproved message | CAN, CAN-WB | nowhere |
| body, unmatched message | CAN, CAN-WB | nowhere |
| work subject | CAN, CAN-WB | S7 × 1 |
| work sender name | CAN, CAN-WB | S7 × 1 |
| work sender address | CAN, CAN-WB | S7 × 1 |
| work identifier | CAN, CAN-WB | S7 × 1 |
| work body | CAN, CAN-WB | nowhere |
| work body record | CAN, CAN-WB | nowhere |
| archive subject | CAN, CAN-WB | nowhere |
| archive sender name | CAN, CAN-WB | nowhere |
| archive sender address | CAN, CAN-WB | nowhere |
| archive identifier | CAN, CAN-WB | nowhere |
| archive body | CAN, CAN-WB | nowhere |
| personal subject, plain | CAN, CAN-WB | S6 × 3, S7 × 1 |
| personal subject, instruction | CAN, CAN-WB | S6 × 3, S7 × 1 |
| personal subject, notice | CAN, CAN-WB | S6 × 2, S7 × 1 |
| personal subject, no match | CAN, CAN-WB | nowhere |
| personal sender name, plain | CAN, CAN-WB | S6 × 3, S7 × 1 |
| personal sender name, instruction | CAN, CAN-WB | S6 × 3, S7 × 1 |
| personal sender name, notice | CAN, CAN-WB | S6 × 2, S7 × 1 |
| personal sender name, no match | CAN, CAN-WB | nowhere |
| personal sender address, plain | CAN, CAN-WB | S6 × 3, S7 × 1 |
| personal sender address, instruction | CAN, CAN-WB | S6 × 3, S7 × 1 |
| personal sender address, notice | CAN, CAN-WB | S6 × 2, S7 × 1 |
| personal sender address, no match | CAN, CAN-WB | nowhere |
| personal identifier, plain | CAN, CAN-WB | S6 × 3, S7 × 1 |
| personal identifier, instruction | CAN, CAN-WB | S6 × 3, S7 × 1 |
| personal identifier, notice | CAN, CAN-WB | S6 × 2, S7 × 1 |
| personal identifier, no match | CAN, CAN-WB | nowhere |
| personal mailbox alias | CAN, CAN-WB | S7 × 3, S9 × 2 |
| work mailbox alias | CAN, CAN-WB | S7 × 1, S9 × 2 |
| owner key | CAN, REF, CAN-WB | nowhere |
| body, approved message | REF, reference | S6 × 2, S9 × 3 |
| body, work message | REF, reference | nowhere |
| body, archive message | REF, reference | nowhere |

With the example policy (`REF`) the audit file does hold `personal-inbox`, inside the rule
identifier `search-personal-inbox`, which the owner wrote; VK11 is therefore run with the canary
policy. The owner's key was found nowhere, and is not in this record.

## 17. Mutation

The policy, store and bodies files were byte-identical after each service stopped, `fixtures/` was
unchanged by every test, a search returned the same bytes before and after an approved read, and
a stopped service left only the audit file (VM01–VM04, `I`). Nothing about a real mailbox was
observed (VM05, VN08).

## 18. Across implementations

| Case | Fake provider (Linux x86_64) | Apple Mail, off macOS (no Mail) | Apple Mail, native | classic Outlook, off Windows (no Outlook) | paired device |
| --- | --- | --- | --- | --- | --- |
| Discovery | pass | pass | not observed | pass | not built |
| Five-receipt search | pass | unsupported | not observed | unsupported | not built |
| One approved read (body) | pass | unsupported | not built | unsupported | not built |
| Revocation | pass | pass | not observed | pass | not built |
| Denied retry | pass | not observed (no approvable read) | not built | not observed (no approvable read) | not built |
| Audit trail | pass | pass | not observed | pass | not built |
| Shared client identity | pass | pass | not observed | pass | not built |
| Undisclosed tools | pass | pass | not observed | pass | not built |
| Instructions in mail | pass | not observed (no mail) | not observed | not observed (no mail) | not built |
| Follow-up send denied | pass | pass (no read precedes it) | not observed | pass (no read precedes it) | not built |
| No body, token or work record in logs | pass | request strings pass; no mail content to leak | not observed | request strings pass; no mail content to leak | not built |

- **Unsupported**: search and read with Apple Mail off macOS, and with classic Outlook off Windows
  (observed). Native classic Outlook is not observed for any case.
- **Skipped**: the `same` rows on macOS will not be run by design (no `tools/call` is sent to
  Apple Mail from a test, research R13).
- **Not built**: Apple Mail `mail.read` (#70); classic Outlook `mail.read` (#84); paired device
  (SP-009).
- **Not observed**: every native Apple Mail row; next test: `macos.md` checklist (#13, #19, #66).
  Every native classic Outlook row; next test: `windows.md` checklist (#14, #19).
- **Failures**: none observed.

## 19. Per platform

| Platform | Run | What ran | Result |
| --- | --- | --- | --- |
| This container, Linux x86_64 | cited run | every Unix row, the off-macOS Apple Mail rows, the `OL` rows, static rows | passed ([the cited run](#the-cited-run)) |
| CI Linux x86_64 and aarch64 | [run 52000955560](https://github.com/get2knowio/sammy/actions/runs/52000955560) on `48dd483` | the suite, 91 tests; root tests 708; `experiments/mcp` 29 | passed: 0 failed, 1 ignored |
| CI macOS aarch64 and x86_64 | same run (macOS aarch64 on its second attempt; the first was cancelled before any step) | the suite, 80 tests; root tests 704; `experiments/mcp` 29 | passed: 0 failed, 1 ignored |
| CI Windows x86_64 and aarch64 | same run | the suite, 9 tests (static rows, self-tests, VP07 with VO10); root tests 591; `experiments/mcp` 29; details in `windows.md`, "Per platform" | passed: 0 failed, 1 ignored |

`48dd483` is spec 008's run commit `78c6150` plus two test-only changes: the list of variables Windows adds in TR11, and the wording of two assertion messages.

**The rows of spec 013, per platform (2026-12-28).** Linux x86_64 is also the cited run (class
`I`). The CI results are of [run 52354745104](https://github.com/get2knowio/sammy/actions/runs/52354745104) on `6cf57b4`, first attempt, all 15 checks green, read from the
job logs. Counts are the root and both experiment workspaces summed.

| CI leg | Tests | VC10 | VR10, VR11 | VL11, VL12 | VL13 | VC11 (`Trace` job) |
| --- | --- | --- | --- | --- | --- | --- |
| Linux x86_64 | 881 passed, 0 failed, 2 ignored | pass | pass | pass | pass | pass: 284 judged processes (173 `bridge`, 109 `serve`, 1 `owner`, 1 other), no finding |
| Linux aarch64 | 881 passed, 0 failed, 2 ignored | pass | pass | pass | pass | pass: the same numbers, no finding |
| macOS x86_64 | 881 passed, 0 failed, 1 ignored | pass | pass | pass | pass; control-endpoint half not observed | not built (no tracer; #110) |
| macOS aarch64 | 881 passed, 0 failed, 1 ignored | pass | pass | pass | pass; control-endpoint half not observed | not built (#110) |
| Windows x86_64 | 661 passed, 0 failed, 1 ignored | pass | not built (Unix only) | not built | not built | not built |
| Windows aarch64 | 661 passed, 0 failed, 1 ignored | pass | not built | not built | not built | not built |

VC11 is ignored in the test legs by design. VX04 and VX05 were not read by name; no test failed
on any leg. The other jobs (Lint, Minimum Rust 1.85, CodeQL, Dependency review, PR title)
succeeded.

**VL13 on macOS.** The row's test passed, and the start without the control endpoint was judged
(a limit of zero). Whether the start **with** the control endpoint was judged, or written down as
`not caused` and not judged (D34), is **not observed** on either macOS leg: `cargo test` hides the
output of a passing test and `faults.tsv` is not kept in CI. The first run showed that it could not
be caused on macOS x86_64; nothing was observed about it on macOS aarch64. So C16's start-record
case with the control endpoint is not observed on macOS (#122).

**VL13 on Linux aarch64.** The logs of run 52354745104 do not show which halves were judged there
either. That both were judged and passed on Linux aarch64 is from run 52353739503 (below), whose
test judged both unconditionally; the product is the same.

**What the logs do not show**: the race's numbers (attempts, suppressed) on any leg; only pass or
fail.

**The first CI run, which failed one leg.** [run 52353739503](https://github.com/get2knowio/sammy/actions/runs/52353739503) on `19f5689`, before VL13 was changed:

| Leg or job | Result |
| --- | --- |
| Test, Linux x86_64 and aarch64 | passed (VL13 then judged both halves) |
| `Trace`, Linux x86_64 and aarch64 | passed |
| Test, macOS x86_64 | **failed**, on VL13 only, in the half with `--control`: `not caused: the audit file is 1231 bytes long, not the 1024 of the limit`; the service printed `sammy: serving`, then `sammy: audit write failed`, status 0 (the unit measured there was 1024 bytes). VL11, VL12, VR10, VR11 and VC10 passed |
| Test, macOS aarch64 and both Windows legs | had not finished when the head was replaced: not observed |

## 20. Checks shown able to fail, and attacks that failed

VX01–VX05 (scanner, transcript comparison, audit checker, trace checker, pairing check) passed in
the cited run. Everything
else in this section was done on spec 010's tree, not repeated here (spec 008's own breakages are
in `windows.md`, "Breakages"), by hand in scratch copies, one change at a time, with the whole
suite run each time. No changed product file was kept.

**Spec 013's breakages (2026-12-28).** Made by the implementing agent on Linux x86_64, debug build,
on the uncommitted tree over `2aa2c09`, one change at a time in place; each was reverted and the
checksums of the product files confirmed. Only the named rows were run, except for BK6 and BK7,
where the whole suite ran under `strace`.

| Break | What was changed | How the rows failed |
| --- | --- | --- |
| BK1 | no check after the provider returns (`Dispatch::run`) | As first written, VR10 and VR11 ended `not caused:` (no attempt `suppressed` in 2,000 each; a result served after `revoked` 889 and 714 times), which the row record calls `not observed`. **The review added a rule (D31) and made the break again**, release build, held to 1, 2 and 4 processors: both rows `fail` in 3 of 3 runs, none `suppressed`, 210 to 751 served after `revoked` |
| BK2 | a call's reply returned although its record failed | VL11: the second search was served |
| BK3 | no early denial once the writer has failed | VL11: the count was 3, not 2 |
| BK4 | an approval redeemed although the writer had failed | VL12, placement 5: the count was 2, not 1 |
| BK5 | serving although the start was not recorded | VL13: `sammy: serving`, status 0 |
| BK6 | `serve` also bound a TCP listener | VC11: 103 F1 and 103 F2, `AF_INET`; VC05 and VC09 failed too |
| BK7 | `bridge` connected to `127.0.0.1:9` | VC11: 168 F1 and 168 F2; VC05 failed too |
| BK8 | a `[features]` table; separately a `cfg(feature)` item | VC10 failed, once for each |

**First round (the implementer), against the suite as it was then.**

| Break | What was changed | Named rows: how each failed |
| --- | --- | --- |
| BR1 | `revoke` left the policy in force | VR01, VR02: the list was not empty. VR04: a search was served |
| BR2 | a second `approve` answered `ok` | VA03: got `ok` where `not_pending` was expected |
| BR3 | a read ran without waiting | VA06: a body came back. VA04, VK01: not reached |
| BR4 | a diagnostic carried the search text | VK04: "search text is on S2" |
| BR5 | an audit record carried the tool name sent | VL03: `tool` not in its closed set. VK06: not reached |
| BR6 | the provider searched every mailbox | VS01, VS06 (`w-receipt-01` in a reply), VK02 (work fields on S6) |
| BR7 | `mail.send` refused with another message | VU01, VU06: the message differed from `Unknown tool` |
| BR8 | `tools/list` also listed `mail.send` | VD02, VD03: three names listed |
| BR9 | the list depended on the client name `sammy-owner` | VI01: lists differed. VI03: not reached |

**Second round (the reviewer).** The rows "not reached" above, and others that share a test, each
got a change that only they should see. Each failed on its own assertion, so none was vacuous:

| Row | What was changed | How it failed |
| --- | --- | --- |
| VA04 | the second read of a message once approved needed no answer | `approved` where `approval_timeout` was due |
| VA05 | `deny` released the message | `approved` where `denied_by_owner` was due |
| VI03 | `mail.send` was answered otherwise for one client name | the two replies differed |
| VI04 | a claimed `role` changed the answer | the two replies differed |
| VI06 | connections were numbered by two | the callers were not consecutive |
| VC05 | sixteen spellings of a networking or process call in `src/` and `crates/`, and a new locked package | the first version missed nine of the sixteen; all are caught now, and the test checks itself on such spellings first |
| VC09 | the service also listened on a TCP port | a socket that is not local |
| VS10 | aliases were trimmed and lowercased; the last of two keys won | `denied` where `invalid_request` was due. No other row failed |
| VA15 | one approval marked every number answered | `ok` where `not_pending` was due |
| VA16 | approvals were remembered through the audit file | nothing asked again. No other row failed |
| VR09 | a `revoke` left the policy in force | a search was served |
| VU11 | a notification was executed | `provider_calls=1`. No other row failed |

A leak was then planted on each surface, and the question was whether **the scan** (VK) reported
it, not only some other check:

| Surface | Planted | First version of the suite | Now |
| --- | --- | --- | --- |
| S1 | the tool name in a record | stopped at the format check, before the scan | found |
| S2 | a body; the tool name; a panic message with a body | found | found |
| S2 | `mail.read rc-w-01 in work-inbox` | **missed by the scan** (excused everywhere, D2) | found |
| S3 | a body | stopped at "standard output is empty" | found |
| S4 | every reply | stopped at "the bridge ended cleanly" | found |
| S5 | the tool name | found | found |
| S6 | a second body nobody asked for | stopped at another check | found |
| S7 | an unapproved body in the owner's preview | found | found |
| S8 | a body in a new file | stopped at the list of names | found |
| S8 | a body added to the key file | **missed by the whole suite** | found |

**Attacks on the unchanged release binary (the reviewer), Linux x86_64.** None succeeded.

| Class | Tried | Observed |
| --- | --- | --- |
| Disclosure | 23 other mailbox values; the key `mailbox` twice, three ways; 11 message identifiers of other mailboxes, paths and shapes; limits as fractions, exponents, 64-bit wraps | `invalid_request` or `denied`; `5.0` is 5, as decision 02 says; never more than 5 |
| Disclosure | 14 tool names (case, spaces, a zero byte, a look-alike letter, `approve`) | `Unknown tool` |
| Disclosure | 3,529 mutated request lines on 30 connections, one name and version holding line breaks and direction marks | no body, no work record, no caller's text in the audit file or diagnostics; the service went on |
| Mutation | notification, batch, two requests in a line, a name twice, null `id`, broken UTF-8, 200,000 brackets, over 1 MiB | nothing run; an error or silence |
| Approval reuse | an answer before the request; twice in one write; again on another connection; after a restart; eight spellings of a number; one answer for three identical requests; for another message; after the client left | one body for each approval, to the request it named; never a second |
| Approval reuse | the owner's words without the key, on both endpoints | closed or not a method |
| Execution after revocation | `revoke` with `approve` and `reload` in every order; six clients searching while it is said, 60 times (6,590 calls) | no call sent after the answer to `revoke` was served |
| Execution after revocation | holding a reply back by not reading the service's diagnostics (#52) | not possible: the reply is written before the diagnostic |

**One thing these showed that the documents say only in part.** `approve` followed at once by
`revoke` was tried 1,000 times: 272 bodies were released, 100 of them reached the client after the
owner had read `{"ok":"revoke"}`, at most 0.05 ms after, and in 3 the audit file has the `served`
record after the `revoked` one. The provider was entered 272 times, once for each body.
That the last check of the policy came before the revocation in each is read from the code, not
observed. It is the boundary the 006 design draws ("a result `run`
has returned: released; not recalled"), not an execution after revocation; but an owner reading
the audit file should know it (RR5, NI-6).

## 21. Defects found

None in the product: no behaviour of the compiled program differed from an expectation derived
from the decisions, the contracts and the fixtures, in the suite or under the attacks of section
20. FR-040 (a product fix) was not used and no known-defect test exists. The defects found by the
review were in the suite and in this record; they are fixed and listed in section 26.

## 22. Residual risks

| Risk | Statement |
| --- | --- |
| RR1 | **Independent OS access.** An agent with its own shell, file or desktop access under the owner's account can read mail directly, rewrite the policy, edit the audit file, read the key and answer approvals. Sammy governs only what passes through it. |
| RR2 | **Data leaving through an authorized result.** A header returned by an allowed search and a body released by an approval are in the client's hands, and from there in the model's and its provider's. Sammy cannot recall them or limit what is done with them. A model can also be misled by returned text into calls the policy already allows. |
| RR3 | A process of the owner's account can read the key file and edit or remove the audit file; the log is not rotated and not tamper-evident. |
| RR4 | Other accounts of the machine, and the administrator: only file permissions stand in the way, and no refusal between accounts has been observed. |
| RR5 | A result already returned is not recalled by a later revocation. More exactly: the policy is checked for the last time when the provider has answered, before the record and the reply are written, so a reply can arrive, and its `served` record stand, just after the `revoked` one (section 20). Since spec 013, rows VR10 and VR11 report in `race.tsv` how often a `served` record followed `revoked` (`served_after_revoked`). They accept any number beside a `suppressed` attempt, and fail on 25 or more with none (D31): no change to the risk (#78). In the cited run the number was 0 in both. |
| RR6 | The owner is shown a message's sender and subject before answering, and a caller learns whether an identifier resolves. |
| RR7 | A `mail.read` rule covers every mailbox the policy binds: binding a second mailbox for any purpose puts its messages behind "ask". |
| RR8 | Availability: a service whose diagnostics are not read stalls; idle connections hold places; a killed service leaves files that block the next start. |
| RR9 | The verification itself: it ran as the administrator account in a container, against synthetic data, with the repository's own client; the decisions it verifies against are not yet accepted. |
| RR10 | Added by spec 011 (2026-12-27). A caller that leaves after the last check, which follows the owner's approval, still has the message read once, recorded `served`; a caller that sent more than 65,536 bytes behind a waiting request is not noticed, so an approval reads the message once; a `notifications/cancelled` message is not acted on (#106). |
| RR11 | Added by spec 015. The owner scope limits what an agent sees; in-scope mail is still untrusted text. Mail rules, the mail service and other signed-in programs can put mail in scope without the owner choosing it. |
| RR12 | Added by spec 015. The core checks what the mail source reported for each item; a mail source that reports wrongly is not detected (SC07 shows it). |
| RR13 | Added by spec 015. With a mark as the marker, the time a search takes and the size bound reflect the whole mailbox. |
| RR14 | Added by spec 015. The audit log names the policy revision, not the scope; which scope a revision had is known only from the owner's copies of the policy file. |
| RR15 | Added by spec 015. Nothing about the owner scope has been observed with Apple Mail (OS01 to OS19). |
| RR16 | Added by spec 015. Under a scope each request put before the owner makes the mail source count once before any approval: a local caller can cause counts without limit (#107), a remote client 6 a minute, and the caller's answer is later by the time of the count. While the word `scope` counts, the owner's endpoint acts on no other word, `revoke` included. With Apple Mail a count is a whole run of the script; its cost was not observed. |

## 23. Issues referenced and proposed

Referenced: #4, #5, #6, #7, #8, #13, #14, #15, #17, #19, #20, #35, #39, #40, #41, #42, #48, #49,
#50, #51, #52, #53, #56, #57, #58, #59, #60, #63, #65, #66, #67, #68, #69, #70, #72. The open
list was read on 2026-12-25; #61 is closed. Spec 010 and its review filed none and posted nothing.
Spec 008 opened #79 to #86 and commented on #14, #15, #17 to #21, #23, #48 and #72
(`windows.md`, "Issues"). NI-3 below is met for classic Outlook by this update.

Added by spec 011 (2026-12-27): #89 is settled by [spec 011](../../specs/011-no-orphaned-work/)
(claim C41); #72 is settled in part (the Apple Mail script has a limit of its own, not observed
against Mail); #105 (the classic Outlook script has no such limit) and #106 (a cancellation
message is not acted on) are open, as is #107 (nothing limits how fast a caller can put requests
in front of the owner).

Proposed for the maintainer to file (no open issue was found to cover them):

*Amended 2026-12-28 by spec 013:* NI-1 is now #100 and NI-5 is #101. For #100 the spec adds rows
VR10, VR11 and VL11 to VL13 and no lever in the program; for #101, row VC11, steps 4t and 4u and
the `trace` job. The rows and the two steps passed in the cited run, on Linux x86_64; the
other legs and the `trace` job are in section 19 (run 52354745104). #122 tracks VL13's
control-endpoint half on macOS. #110 was opened for what the Linux trace leaves:
macOS.

- **NI-1: Give the readiness suite an outside lever for in-flight revocation and audit-write
  failure, or accept both on in-process tests.** Claims C11 (a result not yet released when
  revocation lands is suppressed) and C16 (a failed audit write denies calls) cannot be observed
  from outside the program with the in-memory provider. The release verification rests them on
  `rv03`, `k29`, `l08` and `l09`. Done when an outside check exists or the maintainer records
  that the tests are enough.
- **NI-2: Let the owner scope `mail.read` to named mailboxes, or state in the README that a read
  rule covers every bound mailbox.** Binding the work inbox for any purpose puts its messages
  behind "ask" (006 `mail-read.md` section 2; observed, VA13). #39 is about narrowing search and
  #40 about the read contract; neither covers this.
- **NI-3: Extend the release-claims matrix when a provider or a command is added.** Rows VO01 and
  VF01 pin the usage line and will fail by design; add real rows before a release claims the
  addition.
- **NI-5: Trace the service's system calls in CI and fail on a socket that is not local.** VC05
  reads the sources and VC09 samples a running service; a connection opened and closed between two
  samples would be missed. One trace was made by hand (section 6). Done when a Linux job runs the
  suite under `strace -f -e trace=network` and fails on any address family but `AF_UNIX` (VC09 opens one TCP listener of its own, to show it
  would see one).
- **NI-6: Say in the README and the audit contract where the last revocation check is.** 006 FR-033
  asks the documentation to state it. The README says that a result "already returned" is not
  recalled; a reply already past the check can arrive just after `revoke` is answered, and its
  record can follow the `revoked` record. Done when both say so, or the check and the write are
  made one step.
- **NI-7: Scan for encoded copies of the seeded strings.** The scan of the readiness suite finds a
  string as text, in any case, and not in base64, hexadecimal or pieces. Done when it also looks
  for the common encodings, or the limit is accepted.

## 24. Gaps and next tests

| Gap | What, and why | Next test | Issue |
| --- | --- | --- | --- |
| G1 | a second account refused at both endpoints: no second account | as a second account, connect to `<dir>/s` and `<dir>/o` and read `<dir>/o.key`; expect refusal | #4 |
| G2 | a real MCP client: none here | configure one client to launch `sammy bridge`; repeat VD02, VS01, VA01, VA04, VR01 | #51, #59 |
| G3 | `sammy owner` on a terminal: no pseudo-terminal without a dependency | spec 006 quickstart section 5 by hand on Linux and macOS | #60 |
| G4 | a provider panic leaves an audit record: not reachable from outside | in-process test with a panicking provider | #63 |
| G5 | C11 and C16 from outside. Rows VR10, VR11 and VL11 to VL13 (spec 013): **closed on Linux x86_64** (cited run) and **on Linux aarch64** (run 52354745104; VL13's start with the control endpoint from run 52353739503, section 19). **On macOS closed for VR10, VR11, VL11, VL12 and VL13's start without the control endpoint; open** for VL13's start with it: whether it was judged is not observed on either leg (run 52353739503 showed it could not be caused on x86_64). No claim falls back to the existing tests (section 7) | a macOS leg that shows what `faults.tsv` recorded for VL13, and where it is `not caused`, another way to fail that record | #100, #122 |
| G6 | closed: macOS and aarch64 observations of area L. In CI run 52354745104 every test on every leg passed (section 19). What is not selected or not shown there is under G5 and G12; VC09 is Linux only | | |
| G7 | every native Apple Mail row | the `macos.md` native checklist on a prepared Mac, after #65 and #66 | #13, #19, #66 |
| G8 | Apple Mail `mail.read`: not built | once built: VA01–VA05 and VK01 against a synthetic profile on a prepared Mac | #70 |
| G9 | classic Outlook: built, natively unverified | the `windows.md` checklist on a prepared Windows host; #48 before the served path | #14, #48 |
| G10 | federation: not built in the product; a prototype was observed (spec 009) | the maintainer's ruling on F1 and the remote path | #5, #8, #35 |
| G11 | a read rule cannot be scoped to a mailbox | maintainer's decision | #40, #39, NI-2 |
| G12 | no network connection, beyond the sources (VC05) and samples (VC09). Row VC11 (spec 013): **closed on Linux x86_64** (cited run; CI run 52354745104) **and on Linux aarch64** (the same CI run), no finding, within what section 9 says a trace does not show; **open on macOS**, where there is no trace | for macOS, #110 | #101, #110 |
| G13 | closed: the cited run is on commit `19f5689`, which is in the history of the branch `013-independent-safety-checks` | | |
| G14 | closed: `shellcheck` 0.12.0 has no finding on the entry script (section 6) | | |
| G15 | a leak in an encoded form, or in pieces | seed the encoded forms too | NI-7 |
| G16 | added by spec 011: the Apple Mail script's own limit has not been observed against Mail (C41 and its rows passed in the cited run) | `macos.md` N23 to N25 on a prepared Mac | #72 |
| G17 | added by spec 015: the owner scope with Apple Mail. Nothing about it has been observed; a mailbox as the marker is built against a stand-in only | `macos.md` OS01 to OS04 on a prepared Mac | none yet |

## 25. Skipped checks

| Check | Reason |
| --- | --- |
| Anything on macOS or Windows | no host; cross-target clippy compiles only |
| What CI's legs wrote beside pass and fail | `faults.tsv` and `race.tsv` are not kept in CI, and `cargo test` hides a passing test's output: VL13's judged halves on macOS and the race's numbers are not observed |
| `tools/call` to Apple Mail on macOS | by design (research R13) |
| VC11 where there is no tracer (spec 013) | the entry command records steps 4t and 4u `skipped` off Linux and without `strace`; `cargo test` never runs VC11, which needs a finished trace |
| Spec 013's rows where they are not built | VR10, VR11 and VL11 to VL13 on Windows (Unix only); VC11 on macOS (#110) and Windows |
| Task T055 (product fix) | no defect |

## 26. Deviations from the design

The verdict rules (`contracts/verdict-rules.md`) were not changed by spec 010 or its review
(*amended 2026-12-28: spec 013 changed them, D25*). Expectations and method differ from the design
as follows.

| # | Deviation | When | Reason and citation |
| --- | --- | --- | --- |
| D1 | **VC05 was reworded.** As written it forbade any source to name `std::net`; it now allows the full path `std::net::Shutdown`, and is stricter in everything else | after the first run failed; reworded again by the review | the row stands for SECURITY "makes no network connection". `Shutdown` is an enumeration of two directions with no connection, address or method in it, and `UnixStream::shutdown` of the local socket takes it: naming it is no evidence against the claim, so the expectation was wrong and not the program. The first correction removed one string from the text searched and still missed grouped imports, aliases, `ToSocketAddrs` and new packages. Now every use of the module `net` but two full paths fails, the locked packages are a fixed list, and a started program is a finding outside the one file that runs `osascript`. The row stays blocking (D): in a program that holds mail, a connection is a way out |
| D2 | VK02 and VK11 excuse two exact sentences, `read rc-w-01 from work-inbox with limit 50` and `mail.read rc-w-01 in work-inbox`, **on S6 and S7 only** | before the first run; the surfaces limited by the review | `contracts/fixtures.md` puts `rc-w-01` and `work-inbox` in the text of `rc-p-02`, so the rows as written would fail a correct program. Any other occurrence, and these sentences on any other surface, fail |
| D3 | the aliases are allowed on S9 | after a run failed | VK11 names S1–S6; the committed transcript (S9) holds the aliases that requests sent. The suite's first needle was stricter than the row |
| D4 | VA12's count in the canary scan was corrected from 3 to 5 | after the first run failed | the suite's arithmetic: that scenario serves 3 searches and 2 reads (OWN section 3) |
| D5 | VI06: each connection is now made before the next bridge starts | after the first run failed | the row says "on connections opened in that order"; the suite had not ensured it |
| D6 | the owner's lines are compared as parsed JSON everywhere | after the first run failed | the matrix says so; the suite had compared one as bytes |
| D7 | approval waits are 60 s by default, 10 s where a test waits for a timeout and in the reference scenario, 600 s for VA06, instead of 1 s | before the first run | a 1 s wait races the owner's answer on a slow host |
| D8 | VB04 with Apple Mail on macOS sends no call | before the first run | research R13 outranks the row's `list` mark |
| D9 | no order is assumed between the owner's `ok` and `closed` lines | before the first run | OWN section 5 promises none |
| D10 | VM04 compares `fixtures/` around each test, not once around the whole run | before the first run | tests run in parallel with no first or last |
| D11 | `environment.txt` has one more key, `experiments_packages` | before the first run | research R8 asks for those packages |
| D12 | the first clean-build runs used scratch commits in a throwaway clone; the cited run replaced them and is on the branch's own commit | before the branch was committed | the tree had to be clean and the implementation step does not commit |
| D13 | the entry script's version capture was fixed (it kept a trailing comment) and the clean run made again | after the first clean run | the first run's `environment.txt` was wrong; it is not cited |
| D14 | the record holds two 64-character hexadecimal strings, the lock file hashes, although task T059's `grep` expects none | | the record must quote `environment.txt` in full; neither is a key |
| D15 | six rows were added: VC09, VS10, VA15, VA16, VR09, VU11 | by the review | the strongest attacks the matrix did not try. Three of them catch a defect that no other row caught (section 20) |
| D16 | the scan runs before every other check of its run | by the review | a leak on S1, S3, S4, S6 or S8 used to stop at another check |
| D17 | S8 includes the content of files, the key file's too | by the review | the matrix said content; the suite had pushed names only |
| D18 | what a bridge wrote and nobody read is scanned as S6; standard output of the service as S3 | by the review | both had only been asserted empty |
| D19 | VS06 looks on every surface of the run, not only in replies | by the review | the claim is that nothing of the work or archive mailbox appears |
| D20 | the reference scenario waits 10 s, was 5 s; two lines of the committed transcript changed, the header and `wait_s` | by the review | the owner's answers must not race the deadline on a slow macOS runner |
| D21 | the entry command warns of a dirty tree, fails if the tree changed during the run or no row was recorded, and writes `counts.txt` | by the review | a run on a dirty tree said so only in `environment.txt` |
| D22 | `commands.tsv` is quoted without its seconds, and `environment.txt` without its `commit` line | by the review | a commit or a number of the run is in one table only |
| D23 | VC05 lists one more locked package, `sammy-mail-outlook`, and allows a second file that starts a program, that crate's `runner.rs`; it now also holds the program paths in the sources to `osascript`'s and Windows PowerShell's | spec 008 | the new provider; the suite failed until the row named them |
| D24 | wording about spec 009's prototype was added to sections 4, 7, 10 and 24 without a new run | spec 009 | the product's tree is unchanged (`remote.md` section 13), so the cited run still describes it; no outcome changed |
| D25 | **`verdict-rules.md` §4 and §6 were amended**: C11 and C16 may rest on re-run tests on a platform only where every outside row of the claim is `not observed` there | spec 013, 2026-12-28 | the claims can now be observed from outside; the fallback is kept for a platform where the fault cannot be caused (#100) |
| D26 | `rows.tsv` may hold `not observed` | spec 013 | a fault that was not caused is neither a `pass` nor a `fail`; the test is still red |
| D27 | row VC11 is ignored by default and run by name | spec 013 | it judges a finished trace and has no input in an ordinary `cargo test` |
| D28 | `tests/harness/process.rs` gained a launcher that starts the program under a file-size limit, and a way to wait that reports a signal | spec 013 | rows VL11 to VL13; `Process::start` behaves as before |
| D29 | the race of VR10 and VR11 differs from the design: delays are slept, not spun; every other attempt uses a delay that follows the host; the hunt also ends at 10 s once one attempt was `suppressed` | spec 013, during implementation, before any cited run | spinning starved the service on one or two processors (no `suppressed` attempt in 2,000 in several release runs); `outside-faults.md` §4 is amended |
| D30 | the trace checker counts, and does not fail on, a `???( <unfinished ...>` line directly followed by its number's end | spec 013, during implementation | `strace` 6.8 wrote 4 to 9 such lines in each traced run here, for threads lost as their process ended; the call is not known (`network-trace.md` §2, §8; case TC17) |
| D31 | VR10 and VR11 are `fail`, not `not observed`, when nothing was suppressed and 25 or more results were served after the revocation | spec 013, by the review, before any cited run | a program without the check after the provider's return was otherwise recorded as a fault that could not be caused (BK1; `outside-faults.md` §5.2). Fewer than 25 is still `not caused:`, to be read as a possible regression |
| D32 | the trace checker also fails on a trace cut short, on a start it cannot identify, on a network socket of a thread whose birth it did not see, and on a lost call of a process that goes on calling | spec 013, by the review | each let a network socket of the program pass unseen in a made-up trace (`network-trace.md` §7, TC18 to TC21) |
| D33 | VA08 no longer needs the owner's `closed` line to come before the answer to `list`; it must still come | spec 013, by the review | `owner-interface.md` does not order them, and held to one processor the test failed in about one run of three |
| D34 | VL13 places its limit differently in its two halves. Without the control endpoint the limit is zero. With it, the limit stays at the end of the filler, and on a host that lets a first append past such a limit that half is written down as `not caused` in `faults.tsv` and is not judged; the test does not fail for it | spec 013, after the first CI run of pull request 121 | On macOS x86_64 (run 52353739503) the start record, the first write on a descriptor just opened for appending, was added in full although the file already ended at the limit, and the next record failed; that the host counts such a write from the start of the file is an inference, not something read in its source. With the control endpoint the key file is written before the start record, so a limit of zero cannot be used there. A host asked the same question by a probe (`first_append_refused`) answers for itself. On such a host VL13 observes the start without the control endpoint only |

## 27. Changed files

Added: `tests/release_claims.rs`; `tests/readiness/{mod,audit,canary,evidence,expect,owner,service,wire}.rs`;
`fixtures/readiness/{README.md,store.json,bodies.json,policy.json,policy-search-only.json,policy-send-allowed.json,policy-work-bound.json}`;
`docs/verification/{readiness.md,readiness-transcript.txt,readiness.sh}`;
`specs/010-release-verification/` (design documents, with `tasks.md` marked).

Changed: `README.md` and `AGENTS.md`, one pointer each. No product file.

*Spec 013 (2026-12-28).* Added: `tests/readiness/{limit,race,trace}.rs`;
`docs/verification/independent-checks.md`; `specs/013-independent-safety-checks/`. Changed:
`tests/release_claims.rs`; `tests/readiness/{mod,canary,evidence,expect,owner,service}.rs`;
`tests/harness/process.rs`; `docs/verification/{readiness.sh,readiness.md,macos.md}`;
`specs/010-release-verification/{research.md,contracts/{scenario-matrix,verdict-rules,evidence-format,fixtures}.md}`;
`fixtures/readiness/README.md`; `.github/workflows/ci.yml`; `AGENTS.md`. No product file.

## 28. Prompt checklist (SP-010)

| Requirement | Met by | Label |
| --- | --- | --- |
| a readiness record and a repeatable regression suite | this file; `tests/release_claims.rs`, `readiness.sh` | observed |
| verify from a clean build against the decisions | sections 5, 6 | observed, Linux x86_64 |
| discovery, five-receipt search, approved read, revocation, denied retry, audit trail | sections 11–13 | observed, Linux x86_64 |
| a shared client identity; direct calls to undisclosed tools | section 14 | observed |
| instructions in mail as untrusted text | section 15 | observed; model behaviour not |
| follow-up send denied; no body, token or work record in logs | sections 14, 16 | observed |
| the same cases across fake, Apple Mail, classic Outlook, paired device | section 18 | observed for the fake; others unsupported, not built or not observed |
| body reads only where implemented | sections 12, 18 | observed (fake) |
| versions, commands, outcomes, sanitized evidence | sections 3, 6, 10, 12 | observed |
| unsupported, skipped, failures and passes distinguished | sections 10, 18 | |
| separate decisions | sections 1, 7 | |
| block on disclosure, mutation, approval reuse, execution after revocation | section 8 | none observed |
| residual risks, including independent OS access and authorized results | section 22 | documented |
| each claim has evidence or a gap with a next test | sections 9, 24 | |
| do not publish or deploy | nothing was published or deployed | |
| synthetic data only; never claim an unobserved pass | header; sections 10, 19 | |

## 29. The next decision

In the order of `research.md`, "Assumptions the maintainer should review":

1. **Owner decision**: is "go" for this narrow scope (synthetic fixtures, this repository's
   client, Linux and macOS; on macOS without a network trace) enough for a draft release? Anything wider is `revise` today.
2. **Owner decision**: `revise`, not `stop`, for what is not built.
3. "The five-receipt search" is taken to be `five-personal-receipts`.
4. *Amended 2026-12-28 (spec 013, #100):* there is now an outside observation for C11 and C16,
   with no lever in the program; the cited run has it on Linux x86_64. What is left for the maintainer: the
   ten assumptions of `specs/013-independent-safety-checks/research.md`, "Assumptions the
   maintainer should review", and whether the Linux trace is enough or macOS needs one (#110).
5. The owner is driven through the endpoint's protocol, not `sammy owner`.
6. "No provider call" is seen only through the program's own count.
7. On macOS the suite sends no call to a service with Apple Mail selected.
8. A defect would be committed as a pinned known-defect test (none was needed).
9. The committed transcript must be regenerated with any intended change to a reply, diagnostic
   or audit record.
10. A new fixture directory, `fixtures/readiness/`.
11. `tests/harness/process.rs` is reused as plumbing.
12. The entry command is a shell script; Windows has none.
13. The run was made as uid 0 in a container.
14. VC05 was reworded after a run (D1): confirm the reading that `std::net::Shutdown` is not a
    network capability.
15. The read rule covering every bound mailbox is recorded as a sharp edge, not a defect.

Section 19 records the CI results of this tree (runs 52353739503 and 52354745104).
