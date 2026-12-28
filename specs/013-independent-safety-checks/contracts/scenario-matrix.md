# Contract: the rows this feature adds

**Feature**: `specs/013-independent-safety-checks` | **Spec**: [../spec.md](../spec.md) | **Research**: R13, R14

An addition to `specs/010-release-verification/contracts/scenario-matrix.md`, in its form and
under its rules: every row is a test of `tests/release_claims.rs` whose name begins with the
row's identifier in lower case; expected values come from the source in the "From" column, never
from what the program does; a row that fails is a finding and its expectation is not changed.
The same rows are added to that file (record-updates.md U05).

**Nothing here has been run.** No row has an outcome until the suite has been built and run.

## 1. Rows

| ID | What it does | Expect | From | Claim | Class | Selected on |
| --- | --- | --- | --- | --- | --- | --- |
| VC10 | reads the five manifests and the program's sources (VC04's set), comments removed | no `[features]` table, no `build` key and no `[profile` section in any manifest; every `cfg` names only `test`, `unix`, `windows`, `target_os`, `any`, `all`, `not`; `std::env` only as `std::env::args_os`; `env!` only with `CARGO_PKG_VERSION`; no `option_env`. The row first shows its patterns catch a made-up source for each | issue #100 ("cannot be enabled in a normal build"); `cli-and-endpoint.md` §1 of spec 005 (everything comes from the arguments) | C11, C16 (that no lever exists) | — | every platform |
| VC11 | checks the trace of a whole run of the suite | [network-trace.md](./network-trace.md) §4: no finding, the control, the coverage | `SECURITY.md` ("makes no network connection"); issue #101 | C25 | D | Linux; ignored by default, run by name with a trace |
| VR10 | the search hunt | [outside-faults.md](./outside-faults.md) §5 | D01 §10(d); AUD §6 | C11 | X | Unix |
| VR11 | the read hunt | outside-faults.md §5 | the same | C11 | X, A | Unix |
| VL11 | a search's `call` record cannot be written | outside-faults.md §2 | AUD §2 "Failure" | C16 | — | Unix |
| VL12 | each other record of the approved-read scenario cannot be written | outside-faults.md §2 | AUD §2 "Failure" | C16 | — | Unix |
| VL13 | the start record cannot be written | outside-faults.md §2 | AUD §2 "Failure" | C16 | — | Unix |
| VX04 | the trace checker on made-up traces | network-trace.md §7, TC01 to TC21 | this feature's contract | (the checker of VC11) | — | every platform |
| VX05 | the pairing check and the three ends of a hunt on made-up replies and records | §3 below | outside-faults.md §5.1, §5.2 | (the checker of VR10, VR11) | — | every platform |

The classes are the claims' own (verdict-rules §2 of spec 010). C16 has none there, and this
feature does not give it one (research R13; listed for the maintainer).

## 2. Rows that are not changed

| ID | Stays as |
| --- | --- |
| VR07 | class R: `rv03_`, `k29_` re-run. Additional evidence for C11 beside VR10 and VR11 |
| VL08 | class R: `l08_`, `l09_` re-run. Additional evidence for C16 beside VL11 to VL13 |
| VC05 | the source scan for C25. Unchanged; cited beside VC11 |
| VC09 | the samples for C25. Unchanged. Its TCP listener is VC11's control and **must not be removed** without changing network-trace.md §4 |
| VC07 | the suite links no product code. Must pass with every new file |
| VO01, VF01 | the usage line. Unchanged: the program gains no option |
| VK13 | the seeded strings are foreign. Its list gains `ZQ7-HELD-SUBJ-7c1e` and `ZQ7-HELD-BODY-7c1e` |

## 3. VX05's cases

Given to the same function VR10 and VR11 use, as made-up reply lines and audit records.

| Case | Input | Expect |
| --- | --- | --- |
| PC01 | served, suppressed (`DENIED`) and refused (`UNKNOWN_TOOL`) attempts, each correctly paired; count right | pass |
| PC02 | a record `suppressed`, a reply that is a served result | fail |
| PC03 | a record `suppressed`, a reply `DENIED` whose line also holds a seeded string | fail |
| PC04 | a record `refused` `policy_changed`, a reply with a `message` member | fail |
| PC05 | a `suppressed` record with no `revoked` record before it | fail |
| PC06 | count one more than served + suppressed; count one less | fail, twice |
| PC07 | no `suppressed` record, everything else right | not caused |
| PC08 | a `served` record after a `revoked` one, correctly answered | pass, and counted in `served_after_revoked` |
| PC09 | fewer replies than `call` records, or more | fail |
| PC10 | a `suppressed` record whose `reason` is not the authorizing one (`revoked`) | fail |
| PC11 | *added 2026-12-28, by the review*: 25 `served` records after a `revoked` one and none `suppressed`; 24; 25 and one `suppressed` | fail; not caused; pass |

## 4. Counts

The matrix of spec 010 gains nine rows: three on every platform (VC10, VX04, VX05), five on
Unix (VR10, VR11, VL11 to VL13) and one on Linux that is ignored by default (VC11). The suite's
count of tests, and the counts the
readiness record states per platform, change accordingly and are **taken from a run**, not from
this file.

## 5. Outcomes

`pass`, `fail`, and for VR10, VR11, VL11, VL12 and VL13 only, `not observed` (the fault was not
caused; the test fails; outside-faults.md §1, §5.2). VC11 without a trace is `skipped` in the
entry command and ignored in an ordinary run; it is never `pass` without a named traced run.

## 6. Breakages: each row shown able to fail on the program

Made by hand in the working tree or a scratch copy, one at a time; the named row run; the
failure's first line kept; the change reverted (`git diff --stat` on product paths empty
afterwards). Recorded in the readiness record §20 and in `independent-checks.md`. No changed
product file is committed.

| Key | Change | Run | Must fail |
| --- | --- | --- | --- |
| BK1 | `crates/sammy-core/src/engine.rs`, `Dispatch::run`: remove the check after the provider returns | `vr10_`, `vr11_` | both, recorded `fail`: no attempt is `suppressed` and 25 or more results follow revocations |
| BK2 | `src/service.rs`, `call`: return the reply even when the record's write fails | `vl11_` | the second search is served |
| BK3 | `src/service.rs`, `call`: remove the early return on `audit.failed()` | `vl11_` | the count is above 2 |
| BK4 | `src/service.rs`, `ask`: remove the return on `audit.failed()` after the owner's answer | `vl12_` | placement 5: the count is 2 |
| BK5 | `src/main.rs`, `serve`: go on when `started()` is false | `vl13_` | `sammy: serving` appears, or the status is not 73 |
| BK6 | `src/main.rs`, `serve`: bind a `TcpListener` to `127.0.0.1:0` and keep it | the traced run, then `vc11_` | F1 and F2 for a `serve` process |
| BK7 | `src/main.rs`, `bridge`: try a `TcpStream::connect` to `127.0.0.1:9` | the traced run, then `vc11_` | F1 and F2 for a `bridge` process |
| BK8 | `Cargo.toml`: add `[features]` with one feature; separately, a `#[cfg(feature = "x")]` item in `src/main.rs` | `vc10_` | once for each |

BK6 and BK7 also fail VC05, and BK6 fails VC09; that is expected and recorded. They are run with
the debug build to keep the disk use small, with the traced command's `--release` left out; the
record says so.
