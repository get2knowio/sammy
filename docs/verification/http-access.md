# HTTP access: verification record (spec 012)

What was run for [spec 012](../../specs/012-http-access/spec.md), and what was not. This record
covers the **first part** only: the service's half (the remote profile, client tokens, the remote
endpoint). **No HTTP program exists yet**, so nothing here says anything about HTTP, a network,
an agent product or a second device.

## 1. Host and commit

| | |
| --- | --- |
| Commit the work started from | `4db62aa` (spec, plan and tasks); the changes below were uncommitted when measured |
| Host | Linux 6.18.44-fc-v5796, x86_64 |
| Toolchain | rustc 1.101.0 (4fe83d837 2026-12-22); minimum checked with 1.85 |

## 2. Before any change (on `4db62aa`)

`fmt` and `clippy` clean for the root and both experiments; root tests 746 passed, 0 failed,
1 ignored; `experiments/mcp` 29 passed; `experiments/remote` 98 passed; `cargo +1.85 check` passed.

## 3. After (observed, Linux x86_64)

| Gate | Result |
| --- | --- |
| `cargo fmt --all -- --check`, root and both experiments | clean |
| `cargo clippy --all-targets --all-features --locked -- -D warnings`, root and both experiments | clean |
| `cargo test --all-features --locked`, root | 812 passed, 0 failed, 1 ignored |
| the same on one processor (`taskset -c 0`) | 812 passed, 0 failed, 1 ignored |
| the same, `experiments/mcp` | 29 passed, 0 failed |
| the same, `experiments/remote` | 98 passed, 0 failed |
| `cargo +1.85 check --workspace --all-targets --locked` | passed |
| `cargo clippy --workspace …` for `aarch64-apple-darwin` and `x86_64-pc-windows-msvc` | clean (cross-checked; nothing was run there) |
| `cargo test --release --locked --test release_claims`, three times | 96 passed, 0 failed, each time |

These are the results after the security review of this part (§9); before it the root count was 804.

This is not a readiness run: `docs/verification/readiness.sh` was not run, and no run is cited for
the new claims. No manifest or lock file changed.

## 4. What is shown, and by what

All with synthetic mail, through the channel, with no HTTP anywhere.

| What | Rows | Test |
| --- | --- | --- |
| The remote rules alone decide a remote caller; with none, nothing is listed or served | PR01–PR07, PR10–PR12 | `crates/sammy-core/tests/remote_profile.rs`, `tests/remote_endpoint.rs` |
| Local calls under a document without `remote` answer and record as before (bytes captured before the change) | PR08 | `tests/remote_policy.rs` |
| The `remote` member is read strictly | PR09 | `tests/policy_file.rs` |
| Tokens: shown once, only the hash kept, revocation, the file's checks | CT01–CT11 | `tests/clients.rs` |
| SHA-256 against the published vectors and the block boundaries | CT12 | `tests/sha256.rs` |
| What a provider finds for a client revoked meanwhile is dropped; an approval does not outlive its client; a revocation stands without its record or its file | CT03, CT05, CT10 | `tests/clients.rs` |
| The frame, the answer words, a bad or slow frame, the socket's restriction | RE01–RE07, RE09 | `tests/remote_endpoint.rs`, `tests/remote_limits.rs`, `tests/remote_executable.rs` |
| A caller that leaves; approval raced with departure 200 times | RE05, RD01, RD02 | `tests/remote_endpoint.rs` |
| Records of remote callers | RA01, RA02 | `tests/audit_log.rs` |
| The product sources name no network; the locked packages are unchanged | VH01 | `tests/release_claims.rs` |
| With the option the service's sockets are all `AF_UNIX`; without it no second socket (Linux sample) | VH08 | `tests/release_claims.rs` |

The token scan: `tests/clients.rs` CT02 searches every file of the service's directory, the audit
log, the diagnostics and the owner's later replies for every 8-character piece of a token;
`tests/remote_executable.rs` searches the files, standard output and standard error of the real
program for the whole secret.

## 5. Limits

| Limit | Value | Test |
| --- | --- | --- |
| Connections to the remote endpoint at once | 32; the next is answered `busy`, while 16 local clients are served | RE04 |
| Calls of one client in a minute | 60 | RL01 |
| Requests of one client waiting for the owner | 2 | RL02 |
| Requests of one client put before the owner in a minute | 6 | RL03 |
| Records of refusals | one at the first, one at the minute's end with the count | RL04 |
| Header line; body | 128 bytes; 1 MiB | RE03 |
| Time for the header, then for the body | 5 s each | RE03 (slow sender) |
| Time for the whole answer to be taken | 5 s | RE03 (a caller that takes nothing, and one that takes a little at a time) |
| Clients; clients file | 32; 16 KiB | CT03, CT07 |

## 6. Checks shown able to fail (Linux x86_64)

Each change was made, the named test run and seen to fail, and the file restored.

| | Change made | Failed |
| --- | --- | --- |
| B1 | the service accepts any token | RE02 |
| B3 | a remote caller is given the local rule list | PR01/PR02, PR03–PR05, PR06, PR07, PR11 |
| B4 | a local caller is given the remote rule list | PR08 |
| B8 | the end of input is ignored on the remote endpoint | RE05 |
| B9 | `client revoke` leaves the table untouched | CT04 |
| B10 | the per-client call bound removed | RL01 |
| B11 | remote connections counted with other endpoints' | RE04 |
| B14 | a second place declares a caller verified | `only_the_endpoint_declares_a_caller_verified` |
| B15 | a package added to the root manifest | VC05 / VH01 |

The review of §9 made these changes in the same way:

| Change made | Failed |
| --- | --- |
| a result found for a client revoked meanwhile is released | CT05 |
| an approval is redeemed after its client was revoked | CT05 |
| a revocation that cannot be stored leaves the token in use | CT03 |
| a clients file with one token under two names is accepted | CT07 |
| the token is checked only after the body | RE02 |
| the time limit of an answer is for each write and not for the whole | RE03 |

B2, B5 to B7, B12, B13 and B16 belong to the HTTP program and were not made.

## 7. Per platform

Linux x86_64 is from the runs of §3 and §10. The other columns are from CI on pull request 123.

| | Linux x86_64 | Linux aarch64 | macOS x86_64 | macOS aarch64 | Windows x86_64, aarch64 |
| --- | --- | --- | --- | --- | --- |
| Test leg, run 52370606361 on `ecab0a8` (three workspaces summed) | 939 passed, 0 failed, 1 ignored | 939 passed, 0 failed, 1 ignored | 938 passed, 0 failed, 1 ignored | 938 passed, 0 failed, 1 ignored, on the leg's second attempt: the first was cancelled before any step ran | 678 passed, 0 failed, 1 ignored each |
| Remote endpoint | observed | observed (CI) | observed (CI) | observed (CI) | unsupported there: RE08 (the option is refused and creates nothing) passed on x86_64; not read by name on aarch64 |
| VH08 | observed | passed (CI) | not built (Linux only) | not built (Linux only) | not built |

The first CI run (52369169898, on `2d761d7`) failed on both macOS legs in one test,
`re03_an_answer_is_given_five_seconds_to_be_taken`: after the service had closed the connection,
as it should, the test set a time limit on its own end of it, which macOS refuses
(`Invalid argument`) and Linux allows. The test now sets that limit before it sends. The
service was not changed. The test passed on both macOS legs of the run on `ecab0a8`.

The logs were read for totals and for the tests named here. Passing tests are not read one by
one, so a row not named here is covered only by "0 failed" on its leg.

## 8. Not shown

- No HTTP program, no network listener, no real MCP client, agent product, private network or
  second device.
- That another operating-system account is refused at the socket (gap G1, as for the local one).
- The hash in `src/sha256.rs` has had no review outside the project. Token comparison is written
  to take the same time for every entry; that is by reading and by counting comparisons (CT09),
  not by timing.
- A connection that sends no request is counted in memory only; no record and no diagnostic shows
  the count.

## 9. The security review of this part

Made on the uncommitted tree, before the first commit of the code, by reading and by running it.
What it changed:

- A search or a read that was already with the provider when its client was revoked was still
  answered. It is now dropped, as after the owner's `revoke`.
- `client revoke` left the token in use if the clients file could not be written. It now stops
  the client at once and says `store_failed`, because the next start would accept it again.
- The body of a request, up to 1 MiB and 5 s, was read before its token was checked. The token is
  now checked as soon as the header is there, and again after the body.
- The 5 s to take an answer were counted anew for each write, so a caller that took a little at a
  time could keep its place. They are now for the whole answer.
- A clients file with one hash under two names was accepted, so that revoking one name left the
  token in use. It is refused.
- The directory of the clients file is flushed after a change, so that a revocation is on disk
  before it is answered. This was not tested with a power cut.
- The test of RE03 read the count of bad frames after sending one, and failed in 4 of 6 runs on two
  processors when the service was quicker. It now reads the count first; 15 further runs passed.

`src/sha256.rs` was compared with `sha256sum` (GNU coreutils) on 617 inputs of random bytes: 14
boundary lengths, 600 random lengths from 0 to 2000, and three of 5 to 8 MiB. All were equal, in a
build with overflow checks and in an optimized one. The comparison was made once and is not in the
suite.

## 10. The entry command on the clean commit

`sh docs/verification/readiness.sh <evidence>` was run on commit `48e4ae9`, the first commit of
this part on the branch `012-http-core`, with a clean tree, on Linux x86_64, on
2026-12-28T19:27:02Z. It ended with status 0.

| What | Observed |
| --- | --- |
| The release suite | 1 test binary, 96 passed, 0 failed, 0 ignored |
| Root tests | 62 test binaries, 812 passed, 0 failed, 1 ignored (the fixture writer) |
| `experiments/mcp` tests | 12 test binaries, 29 passed, 0 failed |
| Row records | 188, none other than `pass`; VH01 and VH08 among them |
| Lines of the leak scan | 1134 |

The cited run of [readiness.md](readiness.md) is not replaced by this one: that record's header
is being rewritten by pull request 121, which this branch does not contain. Until the two are
brought together, this section is where this run is written down. Nothing was run on macOS,
Windows or Linux aarch64, and no CI result of this commit is recorded yet.


## 11. After main was merged in (specs 012 and 013 together)

Pull request 121 (spec 013) was merged into `main` first, and `main` was then merged into this
branch as commit `7424a18`. The entry command was run on that commit with a clean tree, on
Linux x86_64, on 2026-12-28. It ended with status 0.

| What | Observed |
| --- | --- |
| The release suite | 104 passed, 0 failed, 1 ignored (VC11, run by step 4u) |
| Root tests | 62 test binaries, 820 passed, 0 failed, 2 ignored |
| Row records | 197, none other than `pass` |
| The system-call trace (VC11) | 286 `sammy` processes judged (173 bridge, 111 serve, 1 owner, 1 other), no finding: with the remote endpoint in the suite, every socket of the program is still a local one |

The header of [readiness.md](readiness.md) still cites the run on `19f5689`, which did not
contain this part.
