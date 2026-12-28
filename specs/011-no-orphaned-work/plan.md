# Implementation Plan: No Orphaned Work

**Branch**: `011-no-orphaned-work` | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/011-no-orphaned-work/spec.md`; the maintainer's decisions of 2026-12-27 on #89 and #72

## Summary

Two changes with one theme: work must not outlive whoever asked for it.

1. **A waiting request whose caller has gone is closed (#89).** The thread that serves a
   connection is given a way to see that the caller's input has ended while it waits for the
   owner. The presence is asked in three places: before the owner is asked, on every step of the
   wait, and once after an approval before the message is read. A departure closes the request
   with a sixth reason, `caller_gone`; the owner is told; a later answer is `not_pending`; the
   audit record says `caller_gone` / `abandoned`. The policy core is not touched.
2. **The Apple Mail script counts its own time (#72).** The entry line passes a limit equal to
   the service's 30 s deadline; the body notes its start and checks before each of its ten
   requests of Mail; past the limit it answers `timed-out`, which the provider reports as
   `unavailable`. The allow-list test gains what the limit needs and two rules that hold it.

Around them: the documents that said otherwise are corrected and marked; the remote prototype's
seven rows assert the new behaviour; the release verification gains a claim and five rows; the
macOS checklist gains three steps.

**What can be shown.** On Linux, here: all of the approval change, the script's text rules, the
parser and the provider against the Rust stand-in. On macOS, through CI only: the approval change
through the executable, and the script's body against a slow stand-in under the system's script
runner. **Against Apple Mail: nothing.** Native support stays unverified.

## Hard invariants (binding on every task)

- **Synthetic data only.** Never query a personal inbox, a real account or live credentials.
- **Never claim an unobserved pass.** Observed, documented and untested results are reported separately, per platform. Nothing here can be run on a Mac; say so wherever it matters.
- **The device makes the final access decision.** The core stays independent of any model, agent runtime, MCP library or OS library. `crates/sammy-core` has zero dependencies and is not edited by this feature.
- **Identity comes from the verified connection.** A caller's presence is read from its own connection by the thread that serves it, and from nothing a caller writes.
- **Approval comes only from the owner's interface.** Nothing here lets a caller approve, deny or close another caller's request.
- **Locks in one order: engine, registry, audit.** No input or output is done under any of them for this feature.
- **No `unsafe`; no `unwrap` in runtime paths; no new dependency.** No shell, generic script, send, delete or attachment tool.
- **The script is fixed.** Its text is a constant; it is changed only together with its allow-list, spec 007's contract and the macOS record (S11). No value reaches it but the target's two arguments.
- **Platform-specific code stays behind target configuration.** `src/endpoint/mod.rs` remains the only file under `src/` that chooses code by target. CI stays green on the six test legs and the Rust 1.85 check.
- **Message contents, search terms and credentials stay out of logs, errors and audit records.**
- **No test is skipped, disabled or weakened.** A test that asserted the old behaviour is changed to assert the new one, and the change is recorded.
- **Deferred work is a tracked issue**, never an inline TODO: #105, #106.
- **`CHANGELOG.md` is not edited.**

## Technical Context

**Language/Version**: Rust, edition 2024, stable; minimum 1.85 (`rust-version`)

**Primary Dependencies**: none added. Root package: `serde`, `serde_json`, the four workspace crates. `sammy-core`: none

**Storage**: none. The audit file gains two values in existing members

**Testing**: `cargo test --all-features --locked` (the workspace's five packages); the same for `experiments/mcp` and `experiments/remote`; unit tests gated by target for the endpoint (`cfg(unix)`) and the script runner (`target_os = "macos"`)

**Target Platform**: Linux and macOS serve; Windows builds and tests everything but the served path. x86_64 and aarch64

**Project Type**: a Cargo workspace whose root is the `sammy` program; two nested experiment workspaces

**Performance Goals**: a departure is noticed within 1 s while a request waits (designed: one 25 ms step). No other goal

**Constraints**: standard library only for the probe (non-blocking read on the connection's own socket); look-ahead bounded at 65,536 bytes; the script stays ASCII, comment-free, under 8 KiB, within its allow-list

**Scale/Scope**: about six source files of the program, three of the Apple crate, five test files changed and one added; seven prototype tests; about twenty documents amended; one new record. Disk is tight (about 5 GB free): no extra target directories

## What exists in the repository

Read at `cce040a`; anchors in [research.md](./research.md).

| Area | State |
| --- | --- |
| The approval registry (`src/approvals.rs`) | one lock, three states, five closing reasons; the wait reads only the clock |
| The service (`src/service.rs`) | `ask`: preview, register, wait, redeem, run; one `call` record per call |
| The connection (`src/endpoint/mod.rs`) | one thread per connection; nothing reads the socket during a call |
| The audit log (`src/audit.rs`) | closed sets by macro, each with `ALL`; the contract of spec 006 is compiled into a test |
| The owner's console (`src/owner.rs`) | accepts five listed reasons on a `closed` line |
| The bridge (`src/bridge.rs`) | shuts down its writing half when its input ends; **not changed** |
| The Apple crate | a fixed script, a bounded runner (macOS), a parser, a provider; an allow-list test of the text |
| The remote prototype | keeps the bridge's input open and kills it when the exchange ends; **connector not changed**; seven tests assert the old behaviour |
| The release verification | claims C01 to C40; rows; a record that must cite a run |

## Constitution Check

*GATE: checked before research and again after design. No violation; nothing in Complexity Tracking.*

| Principle | How this plan meets it |
| --- | --- |
| I. The owner decides, on the device | An approval can no longer read for nobody; the owner is told why a request closed. The recheck for revocation before execution is unchanged; the new check stands beside it. A disallowed or abandoned request never reaches the provider, shown by the provider's count (CG01 to CG09) |
| II. Identity only from a verified connection | Presence is a fact about the connection the service accepted, read by its own thread. No argument, name or metadata is involved |
| III. Narrow, typed capabilities | No tool, method or option is added. The script stays one fixed text within its allow-list; `delay`, `new`, `this` and the libraries stay denied |
| IV. An independent core, native adapters | `sammy-core` is not edited. The probe is in `src/endpoint/`, behind the existing target split. The Apple crate still depends on the core alone |
| V. Returned data is untrusted; private data out of logs | The two new audit values are fixed words. No new type holds caller or message text |
| VI. Evidence over claims | Every access rule has a test, including the cases where nothing is read. Results are reported per platform. Nothing about Mail is claimed. Four breakages show the checks can fail. X29 and the prototype rows are corrected, not weakened |
| Security and platform requirements | No mutation by reads is unchanged. All six legs keep building. Dependencies are unchanged and locked |
| Development workflow | Spec, plan and tasks precede the code. Evidence goes to `docs/verification/`. Deferred work is #105 and #106 |

**After design**: unchanged. The one judgment a reviewer should weigh is research R1 (the end of
input means gone); it narrows what a caller can get, never widens it.

## Project Structure

### Documentation (this feature)

```text
specs/011-no-orphaned-work/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── abandoned-requests.md      # the three checks, the registry, the audit records, the owner
│   ├── apple-script-limit.md      # the script's text, its allow-list, what it bounds
│   ├── scenario-matrix.md         # every row, the breakages, requirements to rows
│   └── document-corrections.md    # D01 to D24, the new record, the readiness run
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── service.rs          # Presence, Present; ask(): checks 1 and 3; Note::abandoned; reason_of
├── approvals.rs        # Closed::CallerGone; wait() asks the presence (check 2)
├── audit.rs            # ReasonCode::CallerGone; OutcomeCode::Abandoned
├── mcp/mod.rs          # handle_line_watching; handle_line delegates with Present
├── endpoint/mod.rs     # the connection's reader with look-ahead and the non-blocking look; it is the Presence
├── endpoint/unsupported.rs  # the stub's counterpart, if the shared code needs one
└── owner.rs            # the sixth reason on a closed line

crates/sammy-mail-apple/
├── src/script.rs       # ENTRY with the limit; BODY with late() and ten checks
├── src/answer.rs       # Kind::TimedOut
├── src/provider.rs     # TimedOut -> Unavailable
├── src/transport/system.rs  # macOS rows SL03 to SL06 (tests only)
└── tests/script.rs     # the lists; S01; S12; S13; forbidden additions

tests/
├── abandoned.rs               # NEW: CG01 to CG12
├── approvals_executable.rs    # X29 amended; CG40 to CG43
├── audit_log.rs               # CG20 to CG22
├── owner_console.rs           # CG25
├── apple_mail_provider.rs     # SL02
├── support/apple_stand_in.rs  # only if a helper is needed for SL02
├── release_claims.rs          # VA17 to VA19, VL10, VN14, C41
└── readiness/audit.rs         # the two words

experiments/remote/e2e/
├── tests/{cancel,hostile_gateway,devices,pairing}.rs   # the seven rows
└── src/harness.rs                                      # Owner: not_pending, closed caller_gone

docs/verification/
├── orphaned-work.md    # NEW: this feature's record
├── approvals.md, remote.md, macos.md, readiness.md     # amended and marked
```

**Structure Decision**: no new crate, no new module. `tests/abandoned.rs` is a new test binary
because the rows need a presence the existing files do not build; it uses `tests/harness/` and
`tests/support/` as the others do.

## Design notes

- **The seam.** `Presence` lives in `src/service.rs` because the service is what asks; the
  endpoint implements it; the MCP layer only passes it through. `handle_line` and `call` keep
  their signatures so that no existing test changes.
- **Check 2 is made outside the lock.** `Registry::wait` already releases the lock for each
  step. The presence is asked after the step's wake, with the lock released; only if gone is the
  lock taken again to close. `Inner::close` refuses an entry that is not waiting, which is the
  whole of the race argument (research R3).
- **Check 3 is what makes the order harmless.** An approval that beats the closing still reads
  nothing, because the end of input is already there when check 3 asks.
- **The reader.** One struct replaces the connection's `BufReader`; it implements `BufRead` over
  the held bytes so that `read_line` keeps its shape, and `Presence` by a non-blocking read into
  the same buffer. The stream is set blocking again before `gone()` returns, on every path.
- **The record.** `Note::abandoned()` sets `reason` and `outcome` together, so that one cannot be
  written without the other.
- **The script.** The limit is on the entry line so that the macOS tests, which already replace
  that line, can give the real body a short limit. `late` takes its two values as parameters;
  nothing in the script is assigned through a member; `Date` is used only as `Date.now()`.
- **Order of work.** The approval change first (it is observable here and closes the observed
  defect), then the script, then the prototype, then the release rows, then the records. Each
  user story is testable on its own.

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
```

The two cross lints compile the code gated to macOS and Windows from Linux; they run nothing.
`sh docs/verification/readiness.sh` is run by the parent session on the clean commit.

## Risks

| Risk | Sign | Response |
| --- | --- | --- |
| An existing test ends its input while a read waits and now gets `denied` | a failure in `approvals_executable`, `read_session`, `release_claims` or the probe of `experiments/mcp` | keep that test's input open until its reply; record it under "tests of earlier specs that changed". Do not treat end of input as present to make it pass |
| A real MCP client ends its input early and still expects an approved read | found only when #51 is done | research R1 is reopened; the zero-length-write and `poll` alternatives are the candidates, each needing evidence on both systems |
| The non-blocking look leaves the socket non-blocking on some path | a spurious "would block" on a reply's write; CG32 fails | set blocking again on every return of `gone()`; CG32 checks it |
| Looking ahead loses or reorders a pipelined request | CG33 or CG35 fail; spec 005's X rows fail | the reader hands out held bytes first; one buffer, one thread |
| The step's extra read slows the wait or the owner's interface | timing-sensitive rows of spec 006 (Q10, Q19, RV15) fail | the probe is one non-blocking read per 25 ms per waiting request, outside the lock; if a row is tight, the probe is made every step and no oftener |
| CG05 or CG40 is flaky on a loaded host | an intermittent failure | the row requires only "no read"; it must not require either answer. A read in any repetition is a real defect, not flakiness |
| `Date.now()` is not accepted by the script runner | SL03 to SL06 fail on the macOS legs | that is an observation: record it, and choose another source of time within the allow-list's rules or stop and report; do not weaken S05 |
| The new checks change what Mail is asked, or its order | S10 fails | S10 is unchanged by design: the checks ask Mail nothing |
| The S11 blocks drift | S11 fails | the script, spec 007's contract and `macos.md` change in one commit |
| A prototype row cannot be made to pass | one of the seven fails for a reason other than its old assertion | that would be a finding about the connector or the product: record it, do not paper over it |
| The readiness record cites a run on a dirty tree | — | the run is the parent session's, after the commit (document-corrections.md §4) |
| Disk fills | a build fails for space | no extra target directories; the cross lints reuse the workspace's `target/` |

## Complexity Tracking

No constitution violation to justify.
