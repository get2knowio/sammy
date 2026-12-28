# Implementation Plan: Independent Safety Checks

**Branch**: `013-independent-safety-checks` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/013-independent-safety-checks/spec.md`; the maintainer's decisions of 2026-12-27 on #100 and #101

## Summary

Three claims of the release verification get a check made from outside the program, **with no
change to the program**.

1. **C16, a record that cannot be written.** The suite starts `sammy serve` through `/bin/sh`
   with `SIGXFSZ` ignored and a file-size limit, and makes the audit file long enough beforehand
   that a chosen record is the first that does not fit. Rows VL11 to VL13
   ([contracts/outside-faults.md](./contracts/outside-faults.md) §1, §2).
2. **C11, a revocation during a provider call.** The suite generates the largest synthetic store
   and bodies the program accepts, so that a search and a read take milliseconds inside the
   provider, and races the owner's `revoke` against them with a swept delay until the audit file
   says `suppressed`. Every attempt's reply is paired with its record. Rows VR10, VR11 (§3 to §5).
3. **C25, no network connection.** On Linux the whole suite runs under `strace`; a checker judges
   every process that runs the built `sammy` and fails on a socket or address that is not
   Unix-domain, on a started program, and if the suite's own TCP listener (the control) is not in
   the trace. Row VC11, a CI job `trace` on both Linux architectures, and two steps of the entry
   command ([contracts/network-trace.md](./contracts/network-trace.md)).

Beside them: row VC10 keeps the program free of any lever; VX04 and VX05 test the two checkers on
every platform; eight breakages show each row failing on a broken program; the records of spec
010 are amended openly ([contracts/record-updates.md](./contracts/record-updates.md)).

**What can be shown.** On Linux x86_64, here: everything, except the CI job itself. On Linux
aarch64 and macOS: only through CI, after the pull request exists; whether the file-size limit
and the race work on macOS is **not known**. On Windows: the static row and the self-tests only.

## Hard invariants (binding on every task)

- Synthetic data only. Never query a personal inbox or use live credentials.
- Never claim an unobserved pass. Observed, documented and untested results are reported separately, per platform.
- **No product file changes**: nothing under `src/`, `crates/*/src/`, no `Cargo.toml`, not `Cargo.lock`. The only permitted edits to them are the breakages, by hand, reverted before anything else is done.
- The device makes the final access decision; `crates/sammy-core` keeps zero dependencies and is not edited.
- No `unsafe`. No new dependency, product or test. No shell, generic script, send, delete or attachment tool. (The suite starting the program through `/bin/sh` is not a tool of the program.)
- The suite links no product code (VC07) and uses the standard library and `serde_json` only.
- Platform-specific test code stays behind Rust target configuration; all six CI legs and the Rust 1.85 check stay green.
- Expected values come from contracts and decisions. A row that fails is a finding; its expectation is not changed.
- Every action in the workflow stays pinned by commit.
- `CHANGELOG.md` is not edited. Deferred work is a tracked issue, never an inline TODO.

## Technical Context

**Language/Version**: Rust, edition 2024, stable; minimum 1.85 (`rust-version`). POSIX `sh` for the entry command and the launcher

**Primary Dependencies**: none added. The suite: standard library, `serde_json` (already a dependency of the root package)

**Storage**: none in the program. The suite writes run directories under the system's temporary directory and, when asked, an evidence directory

**Testing**: `cargo test --all-features --locked`; `cargo test --release --locked --test release_claims`; the traced run and `-- --ignored vc11_` on Linux

**Target Platform**: Linux and macOS for the fault rows; Linux for the trace; every platform for VC10, VX04, VX05

**Project Type**: a Cargo workspace whose root is the `sammy` program; this feature touches its test suite, one shell script, one workflow and documents

**Performance Goals**: each hunt at most 60 s and 2,000 attempts (a few seconds seen); the traced run at most twice the untraced (1% seen)

**Constraints**: generated documents at most 1,000,000 bytes each; the trace records no payload; `/bin/sh` built-ins only for the launcher; disk is tight (about 11 GB free): no extra target directories, breakages BK6 and BK7 with the debug build

**Scale/Scope**: no product file; three new suite modules and nine new tests in `tests/release_claims.rs`; one function in `tests/harness/process.rs`; `readiness.sh`; `ci.yml`; one new record and about ten documents amended

## What exists in the repository

| Thing | Where | Use here |
| --- | --- | --- |
| The suite and its helpers | `tests/release_claims.rs`, `tests/readiness/{service,wire,owner,audit,evidence,expect,canary}.rs` | the new rows use `Service`, the bridge and owner clients, the audit reader and the row guard |
| Process plumbing | `tests/harness/process.rs` (`Process::start`, kill on drop, run directories) | gains a start through the limiting shell |
| A service started in a directory with an existing audit file | `Service::start_in`, `audit_from` | the filler |
| The readiness fixtures | `fixtures/readiness/` | scenarios SA and SB; the policy of `BIG` |
| VC09's TCP listener | `tests/release_claims.rs` (`vc09_`) | the trace's control; not changed |
| The entry command | `docs/verification/readiness.sh` | steps 4t, 4u |
| CI | `.github/workflows/ci.yml` (`lint`, `msrv`, `test`) | a fourth job |
| The contracts the expectations come from | `specs/006-…/contracts/audit-log.md` §2, §6; `specs/010-…/contracts/*` | unchanged sources; 010's are amended |

Anchors for every statement about the program are in [research.md](./research.md), "The code as it is".

## Constitution Check

*GATE: checked before research and again after design. No violation; nothing in Complexity Tracking.*

| Principle | How this plan meets it |
| --- | --- |
| I. The owner decides, on the device | The program is not changed. The rows observe that revocation suppresses a result in flight and that nothing is released without a record |
| II. Identity only from a verified connection | Untouched. The suite connects as the tests of spec 010 do |
| III. Narrow, typed capabilities | No tool, option or method is added; VC10 fails if a build feature or environment switch appears |
| IV. An independent core, native adapters | `sammy-core` is not edited. Suite code for Unix is behind `cfg(unix)`, the trace row behind `target_os = "linux"` |
| V. Returned data is untrusted; private data out of logs | The trace leaves out every call that carries payload, so no key and no message text is in it. The generated documents are synthetic |
| VI. Evidence over claims | Each claim gains an outside row; each row is shown able to fail (BK1 to BK8, VX04, VX05); a fault that cannot be caused is `not observed` and red, never a pass. **On "a test MUST NOT be skipped":** VC11 is ignored by default because it has no input until a trace of the finished run exists; it is run by name by the trace job and the entry command, both of which fail if it does not run; an ordinary run reports it as ignored |
| Security and platform requirements | No dependency, no `unsafe`, all legs keep building. The new job uses only already pinned actions |
| Development workflow | Spec, plan and tasks precede the code. Evidence goes to `docs/verification/`. Deferred work is #110 |

**After design**: unchanged. What a reviewer should weigh is research R1 (no lever, hence a
repeated race for C11) and R7 (the amended rule of spec 010).

## Project Structure

### Documentation (this feature)

```text
specs/013-independent-safety-checks/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/requirements.md
├── contracts/
│   ├── outside-faults.md     # the limit, the placements, the hunts, rows VL11–VL13, VR10, VR11
│   ├── network-trace.md      # the traced run, the checker, row VC11, the CI job, the entry command
│   ├── scenario-matrix.md    # the nine rows, VX05's cases, the breakages
│   └── record-updates.md     # every document changed (U01–U13)
└── tasks.md
```

### Source Code (repository root)

```text
tests/
├── release_claims.rs          # + vc10_, vc11_ (linux, ignored), vr10_, vr11_, vl11_, vl12_, vl13_, vx04_, vx05_; header comment
├── harness/process.rs         # + a start through /bin/sh with a file-size limit (cfg(unix))
└── readiness/
    ├── mod.rs                 # + the three modules
    ├── limit.rs      (new)    # the unit probe, placements, "caused"            cfg(unix)
    ├── race.rs       (new)    # generated documents, attempts, the pairing check (the check itself: every platform)
    ├── trace.rs      (new)    # the trace checker and its table                  every platform
    ├── evidence.rs            # + the `not observed` ending; faults.tsv, race.tsv, trace.txt
    ├── service.rs             # + the BIG configuration; a start under a limit
    └── canary.rs              # + the two seeded strings
docs/verification/
├── readiness.sh               # + strace in the environment, steps 4t and 4u, counts
├── readiness.md               # amended (U01)
├── independent-checks.md (new)
└── macos.md                   # + one native step
.github/workflows/ci.yml       # + job `trace`
fixtures/readiness/README.md   # + the rule of the generated documents
specs/010-release-verification/{contracts/{scenario-matrix,verdict-rules,evidence-format,fixtures}.md,research.md}
AGENTS.md                      # one sentence
```

**Structure Decision**: no new crate, no new test binary: the rows belong to the release-claims
suite and its rules (VC07 reads every file of `tests/readiness/`). Nothing under `src/` or
`crates/`.

## Design notes

1. **The launcher keeps the process identity.** `sh -c '…; exec "$0" "$@"'`: after the `exec` the
   child the suite holds is `sammy`. VC09's process count, kill-on-drop and exit statuses are
   unaffected. The launcher is used only by VL11 to VL13.
2. **Placement by filler, not by a tiny limit.** The limit is a whole number of units and at
   least one; the file is made longer so that the boundary of the wanted record meets it.
3. **A row first proves its fault.** "Caused" (exit, exact length, diagnostic) is checked before
   any expectation, so that a host that does not enforce the limit gives `not observed`, not a
   confusing failure.
4. **A hunt is one connection, one exchange at a time**, so that replies pair with records by
   order. The three timing calls are part of the same pairing.
5. **Delays by sleeping** (amended during implementation, outside-faults.md §4): a spinning wait
   starved the service on one or two processors.
6. **The pairing check is pure** (lines in, an `End` out) so that VX05 runs it everywhere.
7. **The trace checker is pure** (text and a path in, findings and a summary out); VX04 runs it
   everywhere; only `vc11_` is Linux-only.
8. **VC11 after the run, by name.** The traced command is the plain suite; the checker is a second
   invocation with `--ignored vc11_`, guarded by a check that exactly one test ran.
9. **The allowed-sockets table is one constant**, quoted in three places (network-trace.md §3).
10. **Evidence lines are numbers and fixed words**; the trace is the only file with paths, and it
    is not committed.
11. **Breakages are made last**, on a clean tree, one at a time, and the tree is checked clean
    of product changes after each.

## Gates (every one must pass before the pull request)

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked

cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check
cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings
cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked

cargo fmt --all --manifest-path experiments/remote/Cargo.toml -- --check
cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked -- -D warnings
cargo test --manifest-path experiments/remote/Cargo.toml --all-features --locked

cargo +1.85 check --workspace --all-targets --locked

cargo clippy --workspace --all-targets --all-features --locked --target aarch64-apple-darwin -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings

cargo test --release --locked --test release_claims
```

And, for this feature, on Linux with `strace`: the traced run and `-- --ignored vc11_`
(quickstart §3); `sh -n docs/verification/readiness.sh`; `git diff --stat main -- src crates Cargo.toml Cargo.lock`
empty. The two cross lints compile the test code gated to macOS and Windows from Linux; they run
nothing. `sh docs/verification/readiness.sh` on the clean commit is the parent session's.

## Risks

| Risk | Sign | Response |
| --- | --- | --- |
| macOS does not enforce the limit through `/bin/sh`, or kills the process despite the ignored signal | VL11 to VL13 red on the macOS legs with `not caused:` | an observation: record `not observed` for macOS; C16 falls back to VL08 there (U06). Do not weaken the row. The maintainer decides whether that is enough (research R1) |
| No revocation lands in the window on a CI host (slow, one processor, or a very fast release build) | VR10 or VR11 red with `not caused:` | first check the counts in the log: all refused → the sweep starts too late; all served → it ends too early; widen the sweep within the contract's bounds only by amending the contract. Otherwise `not observed` for that leg |
| A hunt is flaky: usually lands, sometimes not | intermittent red | the bounds (2,000 attempts) are far above what was needed here (25 hits in about 100); if a leg lands in under 1 of 3 runs, treat as the row above. Never retry a failed run silently |
| A *violation* in a hunt (a result with a `suppressed` record) | VR10 or VR11 `fail` | a real defect in class X: stop, report, do not touch the row |
| `strace` cannot be installed or ptrace is refused on a runner | the `trace` job red at its install or trace step | record "not observed in CI" with the message; the maintainer decides (a container option, another runner); the job is not made to pass without tracing |
| `--seccomp-bpf` is refused on aarch64 | a warning or an error from `strace` | a warning is fine (it falls back); on an error, drop the flag for that leg and say so in the record |
| The tracer's line format differs by version and the checker misreads it | F7 findings in CI, none here | fails closed by design; extend the reader and VX04 with the new shape, from the real line |
| The traced run changes timing so a timing-sensitive row of spec 010 fails | a row red only under trace | the traced run's rows are not the cited ones, but the job is red: find the row, report; do not exclude it from the traced run without amending network-trace.md §1 |
| The key file or a socket path appears in the trace | — | paths only, no payload; the file stays in the runner's temp or the evidence directory and is never uploaded as an artifact |
| A new suite file trips VC07 or VC03 | those rows fail | the modules use `std` and `serde_json` only and no `#[path]` |
| The seeded strings of the generated documents collide with VK13's rule | VK13 fails | they are new, foreign strings, added to its list in the same commit |
| The 1 MiB documents fill a small temporary directory | a start fails with "cannot be read" or an I/O error | two files of 1 MB per hunt, removed with the run directory |
| The readiness record cites a run on a dirty tree, or an experiment | — | the run is the parent session's, after the commit; research.md's experiments are never cited |
| Disk fills | a build fails for space | no extra target directories; BK6 and BK7 with the debug build |

## Complexity Tracking

No constitution violation to justify.
