# HTTP access: verification record (spec 012)

What was run for [spec 012](../../specs/012-http-access/spec.md), and what was not. It was built in
two parts. §1 to §11 are the record of the **first part** (the service's half: the remote profile,
client tokens, the remote endpoint), written before any HTTP program existed; their statements that
there is none are about that time. §12 to §15 are the **second part**: the HTTP program
`sammy-http`. **No real agent product, private network or second device has been observed**, in
either part.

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
- The hash is the `sha2` package's since §17; this project has audited neither it nor the eight
  packages it brings. Token comparison is written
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

`src/sha256.rs` (then written in this repository; replaced in §17) was compared with `sha256sum` (GNU coreutils) on 617 inputs of random bytes: 14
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

## 12. The HTTP program (second part)

### 12.1 Host and commit

| | |
| --- | --- |
| Commit the work started from | `09b52c7` on the branch `012-http-program`; **everything below was measured on an uncommitted tree** |
| Host | Linux 6.18.44-fc-v5796, x86_64 |
| Toolchain | rustc stable 1.101.0; `cargo +1.89 check` of `http/`; `cargo +1.85 check` of the root; `strace` 6.8 |
| Cited run | **none**. A run of the entry command on a dirty tree is not evidence for a commit |

### 12.2 Gates (observed, Linux x86_64)

| Gate | Result |
| --- | --- |
| `cargo fmt --check` and `cargo clippy -D warnings`, root, both experiments, `http/` | clean |
| `cargo test --all-features --locked`, root | 826 passed, 0 failed, 3 ignored (the fixture writer, VC11, the trace row VH05) |
| the same, `experiments/mcp`; `experiments/remote`; `http/` | 29; 98; 58 passed, 0 failed |
| `http/` tests 5 times in a row, and once under `taskset -c 0` | 58 passed, 0 failed, each time |
| `cargo +1.85 check --workspace --all-targets --locked` (root) | passed |
| `cargo +1.89 check --manifest-path http/Cargo.toml --all-targets --locked` | passed (a check, not a test run) |
| Clippy for `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`, root and `http/` | clean (cross-checked; **nothing was run there**) |
| `cargo test --release --locked --test release_claims` | 106 passed, 0 failed, 2 ignored |
| `cargo deny check` (0.22.3), root and `http/` | advisories, bans, licences and sources ok; one warning, two versions of `windows-link` under `http/` |
| `sh docs/verification/readiness.sh` into a scratch directory (not cited; **before the review of §16, not run again**) | every step exit 0; 200 row records, none other than `pass` |
| The trace of the release suite (VC11), 34 times with the checker as it now is | 286 `sammy` processes; no finding in 33, one F7 in one, not explained ([#127](https://github.com/get2knowio/sammy/issues/127)) |
| The trace of the suite of `http/` (VH05) | 306 processes judged (107 `sammy-http`, 149 `bridge`, 50 `serve`); 85 `AF_INET` sockets, all `sammy-http` listeners as the line requires; no finding |

The first traced run of `http/` failed in one test: a read with a time limit returned "interrupted"
under the tracer and the test harness took that for a failure. The harness now reads again. The
program was not changed.

**Not run at all:** CI for this part; anything on macOS, Windows or Linux aarch64; the tests (as
opposed to the check) on Rust 1.89.

### 12.3 Parity (FR-064 to FR-071)

Over one loopback connection to the real program and service, against the same service over stdio.
38 committed cases (23 search, 15 read) compare equal. Every refused kind below was refused on both
paths, and **the provider's call count was 0 after every refused row on both**.

| Kind | Over HTTP | Over stdio |
| --- | --- | --- |
| P1 | 413, `-32600`, no id | `-32600`, no id |
| P2 (5 cases) | 400, `-32700`, no id | silent (D1) |
| P3 (3) | 400, `-32600`, no id | the same, no id |
| P4 (2), P5 (2) | 400, `-32600`, id | the same, id |
| P6 (6), P7 (4) | 400, `-32600`, the id where stdio gives it | the same |
| P8 (2) | 400, `-32022` or `-32602` | the same |
| P9 (3) | 404, `-32601` | the same |
| P10 (3), P11 (3) | 400, `-32602` | the same |
| P12 | 400, `-32022` | the same |
| P13 | 202 for a notification and a response; 400 `-32700` for an empty body | silent (D2; D1) |
| T1 (5) | 200, `-32602` "Unknown tool" | the same |
| A1 (4), A2 (2), A3 (4), A4 (5), A5 (5), A6 (5), A7 (3), A3 with A5, A3 with A6 | 200, a tool error `invalid_request` with its field | the same, field for field |

The differences are six (D1 to D6), held in `http/tests/harness/differences.rs` and tracked by
[#124](https://github.com/get2knowio/sammy/issues/124), each with why it could not be removed. The
program's count of answers the SDK would have given by itself (`net`) was asserted zero for every
`sammy-http` any test started and stopped.

### 12.4 Limits

| Limit | Value | Test (`http/tests/limits.rs` unless named) |
| --- | --- | --- |
| HTTP connections at once | 32 | `hl01_the_thirty_third_connection_is_closed` |
| Requests on one connection | 1 | `hl02_one_request_to_a_connection` |
| Time for the headers | 5 s | `hl02_headers_that_do_not_arrive_are_given_up` |
| Header block | 16 KiB | `hl02_a_header_block_over_sixteen_kibibytes_is_refused` |
| Time for the body | 5 s | `hl02_a_slow_body_is_given_up_with_408`, `hl02_a_body_that_never_ends_is_refused` |
| Body | 1 MiB | `hl02_a_body_of_the_bound_is_served_and_one_byte_more_is_not` |
| Time for the answer to be taken | 5 s | `an_answer_that_is_not_taken_is_given_up` (`http/src/listen.rs`) |
| Bytes behind a request that waits | 64 KiB, thrown away | HD03, `http/tests/departure.rs` |
| Service's remote places | 32 | `hl01_the_services_remote_places_are_all_taken` |
| Calls of one client a minute | 60 | `hl01_the_sixty_first_call_of_a_minute_is_refused` |
| Waiting requests of one client | 2 | `hl01_the_third_waiting_request_is_refused` |
| Requests put before the owner a minute | 6 | `hl01_the_seventh_request_put_before_the_owner_in_a_minute_is_refused` |
| Registered clients | 32 | `hl01_there_are_at_most_thirty_two_clients` |

### 12.5 Checks shown able to fail

Each change was made, the named test run and seen to fail, and the files restored (checksums equal).

| | Change | Failed |
| --- | --- | --- |
| B2 | the `Origin` check removed | HB01 |
| B5 | the handler forwards the request parsed and written again, not the bytes sent | HP03, HP04 |
| B6 | the gate lets `initialize` through to the SDK | HP03, HP05 |
| B7 | the same for `ping` | HP03, HP05, HH01 |
| B12 | the caller's method named in a refusal | HV01 |
| B13 | a wildcard listen address accepted | the start test of other addresses |
| B16 | an outward `TcpStream::connect` in `http/src` | VH02 |
| (trace) | the running program connects to a loopback port | VH05 by trace, 18 findings |
| (stub) | the gate answers 404 to everything | HB01, HB02, HC01, HH01, HP01 to HP05, HO01, HO02, HF01 |

The review (§16) made 39 more changes to the program, one at a time. 37 were seen by a named test,
some only after the test had been made stricter. One is no difference (the token's hexadecimal
letters: the service refuses the same tokens). One is seen by no test: the account check at each
connection ([#126](https://github.com/get2knowio/sammy/issues/126)).

**Order of writing.** Only the tests of `preflight` were written, and seen to fail, before their
code. The tests of `http/` were written after the program; the stub row above, made afterwards,
shows that they can fail. It does not make them test-first.

### 12.6 What it is built from

`http/Cargo.lock` names 140 packages (6 of them Sammy's): the program's tree and, for its tests,
the SDK's client and `reqwest`. CL03 holds the list. On Linux x86_64 the program itself is built
from 81 outside packages (80 on macOS aarch64), 70 of them not in the root lock; **none was
audited**, and 58 (57) contain the word `unsafe` in their sources. Licences in the lock: MIT,
Apache-2.0, BSD-3-Clause, Unicode-3.0, Unlicense, Zlib and LGPL-2.1-or-later (both only as one
choice of several), Apache-2.0 WITH LLVM-exception (likewise), AGPL-3.0-only (Sammy). Minimum Rust
declared: 1.89. The root lock was byte for byte what it was when this was counted; §17 then added nine packages
to it and six to this one, and the counts in this paragraph are from before that.

### 12.7 Per platform

| | Linux x86_64 | Linux aarch64 | macOS | Windows |
| --- | --- | --- | --- | --- |
| Gate, parity, limits, hostile client | observed | not observed | not observed | not applicable: unsupported |
| Listens and connects only as claimed | observed (socket table; trace) | not observed | static rows only | unsupported; `http/tests/unsupported.rs` is compiled, not run |
| Build | observed | not observed | cross-checked | cross-checked |

## 13. Manual checklist: one real agent (issue #119)

For the maintainer. Synthetic mail only.

| Step | State |
| --- | --- |
| 1. Start the service with the synthetic store and `--http-endpoint`; start `sammy-http` | not observed |
| 2. `client add` a client for the agent; allow `mail.search` in the remote rules | not observed |
| 3. Configure one HTTP-capable agent with the address and the token as a fixed bearer token; record the product and version | not observed |
| 4. Does it connect? Which MCP revision does it ask for? | not observed |
| 5. Does it send `initialize`, a session header, `GET`? (`sammy-http`'s counts `strict`, `header`, `verb`) | not observed |
| 6. Does it send an `Origin` header (count `origin`)? | not observed |
| 7. Does it accept a fixed token, or insist on a sign-in flow? | not observed |
| 8. Run a search. Is the result shown as structured data? | not observed |
| 9. Add an `ask` rule for `mail.read`; how long does it wait, and does the request leave the owner's list when it gives up? | not observed |
| 10. Revoke the client during a wait. What does the agent show? | not observed |
| 11. Repeat 3 to 8 from a second device through the private network's forwarder; record the `Host` needed for `--host` | not observed |
| 12. Write each answer here and into #119; open #118 or #117 only if steps 4 to 6 call for it | not observed |

## 14. Sentences about listening, connecting and stored secrets (SC-012)

| Sentence (in SECURITY.md, README.md, AGENTS.md) | Backed by |
| --- | --- |
| `serve`, `bridge` and `owner` open no network socket and make no connection | VC05, VC09, VC11, VH01, VH08; on macOS VC05 only (#110) |
| `sammy-http` listens on the loopback address given and on nothing else | VH04 (sample, Linux), VH05 (trace), the start tests; macOS: unverified |
| `sammy-http` connects only to the service | VH02, VH03 (static); VH05 (Linux); what the packages beneath it could do in another run is unverified |
| No part of Sammy connects to another machine | the two rows above, with the same bounds |
| No password, token or key for a mail account is held | VC05, VK08, CT02 |
| Only a hash of each client token is kept | CT02, CT08, HV02 |
| The token travels unencrypted on loopback; the private network must encrypt | documented; no network was tried |
| A request with `Origin` is refused; `Host` is checked | HB01, HB02 |
| A forwarder's connection can hide that a caller left | documented, unverified |

## 15. Where the build differs from the design

1. **The SDK is not given the caller's request.** The gate builds a request of its own for it, with
   the same id and method and nothing a caller wrote otherwise; the caller's bytes and token travel
   beside it to the handler, which sends the bytes to the service. The SDK's typed reading refuses
   input that stdio serves (for example a `cursor` that is a number) and repeats input in errors.
2. There is no `tower` layer type: the gate is a function. `axum` is used for its body and HTTP
   types; `http-body-util` and `serde` are also direct dependencies.
3. When the service cannot be reached the answer is 503, `-32603` "Unavailable"; the contract gave
   no answer for that.
4. A refusal is sent after the rest of the body has been read and dropped (at most 4 MiB, 5 s), so
   that closing does not lose the answer.
5. The lock names 140 packages; research measured 101 to 103 for a server without the test client.
6. `--host` entries are compared exactly (without regard to case). The start check asks that
   the socket and its directory belong to the account `sammy-http` runs under, so it must run under
   the service's account. The other end's account is checked again at each connection, before the
   token is sent (§16).
7. An `Mcp-Name` in base64 form is not decoded (#124).
8. The trace row for `sammy-http` is a second trace and row (`vh05_…`), judged by the same checker,
   beside VC11 and not inside it.
9. The SDK's own body bound is 1 MiB and 1 KiB (§16, 3).

## 16. The review of this part

On the same uncommitted tree, Linux x86_64, loopback, synthetic mail. Each defect was reproduced
before it was fixed.

| | Defect | Seen | Now |
| --- | --- | --- | --- |
| 1 | The token was sent to whatever listened at the service's path. If the directory was replaced after the start, another account's listener received it; this record said the system checks that, and it does not | by hand, a listener under another uid received the frame | that listener receives nothing, the caller gets 503; no automated test ([#126](https://github.com/get2knowio/sammy/issues/126)) |
| 2 | One byte behind a request hid the caller's departure: the request stayed on the owner's list until its time ran out | HD03, which had pinned it as known | the bytes are read and thrown away, up to 64 KiB; HD03 is now three tests |
| 3 | A body near 1 MiB that is nearly all `id` was refused by the SDK by itself, where stdio answers "Unknown tool" (the count `net` was 1) | by hand | the same answer as stdio; HP03 |
| 4 | A target in absolute form naming another host was served | by hand: 200 | 403; HB02 |
| 5 | Nothing bounded the time for an answer to be taken. No harm could be caused on Linux; 32 callers that read nothing held no place | by reading | 5 s; a unit test |
| 6 | `Content-Type` and `Accept` were compared with regard to case | by hand: 415, 406 | HH01 |
| 7 | The trace checker let `sammy-http` listen without a `bind`, which is listening on every address | TC26 failed on the checker as it was | F1 |
| 8 | VH02 did not see another type used under the name `UnixStream`, nor an HTTP client of a library | the new spellings failed on the row as it was | both are in its list of spellings |
| 9 | The trace checker (spec 013) failed at random with F5: `strace` writes a `clone3` without its flags if the process ends meanwhile. The CI run of `main` at `09b52c7` failed on it | 3 of 4 traced runs here; TC27 failed on the checker as it was | such a call is counted as lost at exit, as `???(` was |

D5 was wider than the truth: no reply has a number that is written in two ways, so only the order of
members is left, and the tests compare without rewriting numbers.

VH05 was seen to fail on an added connection to loopback and on a listener bound to `0.0.0.0` while
the program printed `127.0.0.1`. 9,000 made-up bodies, sent over both paths, gave no difference
beyond D1 to D6 (133 got the limit of 60 calls a minute and so were not compared).

Still open to a reader: a request with both `Content-Length` and `Transfer-Encoding` is read by the
second alone, because `hyper` removes the first before the gate; one request on each connection
leaves nothing to smuggle. `Content-Encoding` is ignored and the body read as sent.

## 17. Two answers from the maintainer, applied after the review (2026-12-29)

**"Use the sha2 crate."** The hash written in this repository (139 lines) is replaced by
`sha2` 0.11.0 behind the same one function, `sammy::sha256::digest`. Nothing else in `src/`
changed. This reverses a decision of the plan and success criterion SC-017, which held the
service's lock file to the 16 packages it had; both are amended in place.

| What | Before | After |
| --- | --- | --- |
| Root dependencies | 6 | 7 (`sha2`, without default features) |
| Packages in the root lock | 16 | 25: `sha2`, `digest`, `block-buffer`, `crypto-common`, `hybrid-array`, `typenum`, `cpufeatures`, `cfg-if`, `libc` |
| Packages in `http/Cargo.lock` | 140 | 146 |
| The pins | `LOCKED` of 16; six dependencies | `LOCKED` of 25; seven dependencies. Both were edited on purpose, in the same commit |

- `sha2` 0.11.0 was taken, not 0.11.3, because the later ones need Rust 1.88 and the root's
  minimum is 1.85. `cargo +1.85 check --workspace --all-targets --locked` passes.
- `libc` is the system's C interface, so the lock now names a package that declares networking
  calls. `cpufeatures` asks for it on some targets to find out what the processor can do. That
  Sammy's own sources call no networking function is still VC05; what the running programs
  open is still VC09 and VC11; the entry command's run on the commit of this change is in §18. Whether `sha2`'s processor-specific code contains `unsafe` was
  not looked at; none of the nine packages was audited.
- The published vectors (`tests/sha256.rs`, CT12) pass against the package, unchanged.

**"Keep clients working."** When the clients file cannot be written, the clients already
registered keep working, a new one is refused, and a revoked one is stopped at once. That is
what part 1 built (§9); FR-018 and the edge case beside it said "no client MUST be accepted"
for a file that cannot be read *or written*, and now say it for a file that cannot be read or
is open to another account.

## 18. The entry command on the commit of §17

`sh docs/verification/readiness.sh` was run on commit `e44f32d` with a clean tree, on Linux
x86_64, on 2026-12-29. It ended with status 0.

| What | Observed |
| --- | --- |
| The release suite | 106 passed, 0 failed, 2 ignored (the two trace rows, run by their own steps) |
| Root tests | 62 test binaries, 826 passed, 0 failed, 3 ignored |
| `http/` tests | 16 test binaries, 58 passed, 0 failed |
| `experiments/mcp` | 29 passed, 0 failed |
| Row records | 200, none other than `pass` |
| Trace of `sammy` (VC11) | 286 processes judged (173 bridge, 111 serve, 1 owner, 1 other), no finding |
| Trace of the `http/` suite (VH05) | 306 processes judged (107 `sammy-http`, 149 bridge, 50 serve), no finding |

So with `sha2` and `libc` in the lock, no traced `sammy` process opened a socket other than a
local one, and `sammy-http` did nothing but listen on loopback and connect to the service's
socket. This is one run on one machine. The header of [readiness.md](readiness.md) still cites
the run on `19f5689`.

Not run here: anything on macOS, Windows or Linux aarch64; CI on this commit.

## 19. Per platform, from CI on pull request 128

The first run (52431410393, on `3484e95`) failed on one leg, macOS x86_64, in one test of the
remote experiment of spec 009, `rl03_a_killed_connector_does_not_stop_the_service`, which this
part does not touch: the test denied a request whose caller it had just killed, and the service
had already closed it as `caller_gone` (spec 011). Both orders are right, and the test now
takes either. That leg stopped there, before the `http/` tests. Only the first order has been
seen here; the second was seen in that run.

The run on `44cb474` passed on every leg, first attempt:

| Leg | The four workspaces summed | The HTTP program |
| --- | --- | --- |
| Linux x86_64 | 1011 passed, 0 failed, 3 ignored | its tests ran |
| Linux aarch64 | 1011 passed, 0 failed, 3 ignored | its tests ran |
| macOS x86_64 | 1009 passed, 0 failed, 1 ignored | its tests ran |
| macOS aarch64 | 1009 passed, 0 failed, 1 ignored | its tests ran |
| Windows x86_64 | 692 passed, 0 failed, 1 ignored | unsupported there; HU01 (it says so and listens nowhere) passed |
| Windows aarch64 | 692 passed, 0 failed, 1 ignored | the same |

- **Trace**, Linux x86_64 and aarch64, each: `sammy` 286 processes judged, no finding; the
  `http/` suite 307 judged (108 `sammy-http`, 149 bridge, 50 serve), no finding. The aarch64
  job is the one that fails on `main` at `09b52c7` (finding F5).
- **Supply chain** (`cargo deny check`, both workspaces, with `sha2` in the lock): passed.
- **Minimum Rust**: 1.85 for the root and a `cargo +1.89 check` of `http/`: passed. The `http/`
  tests were not run on 1.89.
- Lint, CodeQL, dependency review: passed.

The logs were read for totals and for the tests named here; a passing test not named is
covered only by "0 failed" on its leg. Still not observed anywhere: a real agent product, a
private network, a second device (#119), and the per-connection account check under two
accounts (#126).

## 20. Token expiry and "last used" (issue #116, follow-on Phase 12)

On a tree based on `29a06d8`, **uncommitted when measured**, Linux x86_64, synthetic mail, tokens
made by the runs. No readiness run is cited and `readiness.sh` was not run.

### 20.1 What it does

`client add <name> expires=<days>` (1 to 3650) gives a token an end; without it a token does not
expire. The end is in the clients file (schema 2). An expired token is answered `credential`, as
an unknown one is; the audit reason is `credential_expired`. `client list` shows `expires_at` or
`never`, and `last_used` or `not since start`.

### 20.2 Observed

| What | Test (`tests/clients.rs` unless named) |
| --- | --- |
| Refused after the header, with the same bytes as an unknown token; counted by the minute | CT15 |
| Refused after the body | CT16 |
| Nothing for a call admitted in time and decided afterwards | CT17 |
| Waiting requests closed at the next step of the wait; other clients' stay | CT18 |
| An approval given in time is not redeemed afterwards | CT19 |
| A result the provider was looking up is dropped, `suppressed` | CT20 |
| The owner is not asked for a token that expired during the preview | CT21 |
| A token found expired stays so when the clock is set back; a clock that reports no time ends every expiring token; an end that cannot be written registers nothing | CT22 |
| Within a run a clock set back does not lengthen a life, for a client added in it or read from the file | CT27 |
| `expires=` is refused while the clock reports no time | CT28 |
| An error the provider failed with, in a read or a preview, is dropped for a client expired or revoked meanwhile | CT25 |
| Neither the list of tools nor a refusal by argument is given to a client that ended after it was admitted | CT26 |
| 32 expiring clients with the longest names fit in the file and are read again | CT29 |
| An expired token stays refused while the clients file cannot be written | CT30 |
| Schema 2 is read strictly; a bad `expires_at` stops `sammy serve` | CT23 |
| A schema-1 file keeps its meaning and is not rewritten by being read | CT13 |
| The bounds 1 and 3650 | CT14 |
| "Last used" is of accepted requests, writes no file and is lost at a restart | CT24 |
| Every stored hash is compared, expired entries among them | CT09 |
| The real program with the system's clock refuses a token that ended | `tests/remote_executable.rs` |

The tests other than the last use a clock the test sets; none waits for time to pass.

**Checks shown able to fail.** With the expiry check removed, ten rows failed, CT15 among them.
Then each place was switched off alone, and in each case one test failed: after the header
(CT15), after the body (CT16), before the decision (CT17), before the owner is asked (CT21),
after the approval (CT19), in the wait (CT18), before release (CT20). The sources were restored
and their checksums matched. The review then made 37 changes to the product, one at a time (bounds,
clocks, schema, comparison, each check, counting, "last used", the console); each failed at least one
test, one of them (a waiting place not given back) in `tests/remote_limits.rs` and not here.

**Found by the review and fixed**, each with a test seen to fail first: an error the provider failed
with reached a client expired or revoked meanwhile (CT25); a call with a repeated argument told such
a client that the operation is granted (CT26); a clock set back while the service ran lengthened a
life (CT27); a token was made while the clock reported no time (CT28).

**An older program.** `sammy` built from `29a06d8` was started on a clients file of schema 1,
which it served, and on one of schema 2, which it refused (`clients file refused`, exit 73).
This was done by hand and is not in the suite.

| Gate | Result |
| --- | --- |
| `fmt --check`, `clippy -D warnings`: root, `http/`, both experiments | clean |
| Tests: root; `http/`; `experiments/mcp`; `experiments/remote` | 852 passed, 0 failed, 3 ignored; 58; 29; 98 passed, 0 failed |
| `tests/{clients,owner_console,remote_executable,audit_log}.rs` and `http/tests/hostile.rs`, five times and once on one processor | 87 and 4 passed, 0 failed, each time |
| `cargo +1.85 check` (root), `cargo +1.89 check` (`http/`) | passed |
| Clippy for `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, root and `http/` | clean (cross-checked; nothing was run there) |
| `cargo test --release --locked --test release_claims` | 106 passed, 0 failed, 2 ignored |

No manifest, lock file or file under `crates/` changed.

### 20.3 Documented, not tested

- After a restart, a clock set back gives a life back to an expired token: nothing on disk records
  that it was found expired. Within a run the count of time that passes may leave out the time the
  computer sleeps, so a clock set back and a sleep together can lengthen a life.
- The first refusal of a kind in a minute writes a record before the answer, and expired and
  unknown tokens are counted apart. Someone who holds an expired token and times answers might
  learn that it was once a client's. The difference was not measured.
- The default is still no expiry. An "allow" rule for `mail.read` then goes on unattended until
  the client is revoked (FR-027a).

### 20.4 Not observed

Anything on macOS, Windows or Linux aarch64; CI; the system-call traces (VC11, VH05) on this
tree; a real agent meeting an expired token (#119); the two new columns on a real terminal.

## 21. The entry command on the commit of §20

`sh docs/verification/readiness.sh` was run on commit `4f0d5ec` with a clean tree, on Linux
x86_64, on 2026-12-29. It ended with status 0.

| What | Observed |
| --- | --- |
| The release suite | 106 passed, 0 failed, 2 ignored (the two trace rows, run by their own steps) |
| Root tests | 62 test binaries, 852 passed, 0 failed, 3 ignored |
| `http/` tests | 16 test binaries, 58 passed, 0 failed |
| `experiments/mcp` | 29 passed, 0 failed |
| Row records | 200, none other than `pass` |
| Trace of `sammy` (VC11) | 286 processes judged, no finding |
| Trace of the `http/` suite (VH05) | 306 processes judged (107 `sammy-http`), no finding |

Not run here: anything on macOS, Windows or Linux aarch64; CI on this commit.

## 22. Per platform, from CI on pull request 129 (token expiry)

Run 52446268562 on `83f4119`:

| Leg | The four workspaces summed |
| --- | --- |
| Linux x86_64 | 1037 passed, 0 failed, 3 ignored |
| Linux aarch64 | 1037 passed, 0 failed, 3 ignored |
| macOS x86_64 | 1035 passed, 0 failed, 1 ignored |
| macOS aarch64 | 1035 passed, 0 failed, 1 ignored, on the leg's second attempt: the first was cancelled before any step ran |
| Windows x86_64 | 696 passed, 0 failed, 1 ignored |
| Windows aarch64 | 696 passed, 0 failed, 1 ignored |

Both Trace jobs, the supply-chain check, the minimum-Rust checks, lint, CodeQL and dependency
review passed. The logs were read for totals only; a passing test is covered by "0 failed" on
its leg. On Windows the remote endpoint is unsupported, so the expiry tests that need it are
not built there. Still not observed: a real clock change, a sleeping computer, a real agent.
