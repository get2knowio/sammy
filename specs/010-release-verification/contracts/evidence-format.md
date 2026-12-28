# Contract: the entry command, the evidence and the transcript

**Feature**: `specs/010-release-verification` | **Spec**: [../spec.md](../spec.md) FR-004, FR-007, FR-041 to FR-045 | **Research**: R3, R5, R8

## 1. The entry command

```bash
sh docs/verification/readiness.sh [evidence-directory]
```

Run at the repository root, on Linux or macOS. It needs the Rust toolchain, a POSIX shell, `git`,
`mktemp`, `uname`, `id`, `date`, and `sha256sum` or `shasum`. It uses no network once the locked
dependencies are fetched, no account, no key, no model and no mail application.

| Step | Command | Evidence class | Output |
| --- | --- | --- | --- |
| 1 | refuse unless `Cargo.toml` and `docs/verification/readiness.sh` exist in the current directory; `B=$(mktemp -d)`; the evidence directory is the argument or `$B/evidence`; it must not exist or must be empty | | |
| 2 | the captures of §2 | | `environment.txt` |
| 3 | `CARGO_TARGET_DIR=$B cargo build --release --locked` | I (VC01) | `build.txt` |
| 4 | `CARGO_TARGET_DIR=$B SAMMY_READINESS_OUT=<evidence> cargo test --release --locked --test release_claims` | I | `independent.txt`; and, written by the suite: `transcript.txt`, `leak-scan.txt`, `rows.tsv` |
| 4t | *Added by spec 013.* after step 3 succeeded, on Linux with `strace` installed: the traced run of [network-trace.md](../../013-independent-safety-checks/contracts/network-trace.md) §1 with `CARGO_TARGET_DIR=$B`, `SAMMY_READINESS_OUT=<evidence>/traced` and `-o <evidence>/trace-raw.txt`; otherwise `skipped: strace not installed` or `skipped: not Linux` | I (VC11's input) | `traced.txt`; `trace-raw.txt`; `traced/` |
| 4u | *Added by spec 013.* if 4t ran: `SAMMY_READINESS_TRACE=<evidence>/trace-raw.txt SAMMY_READINESS_OUT=<evidence> cargo test --release --locked --test release_claims -- --ignored vc11_`, failing unless exactly one test ran and passed; otherwise `skipped` with 4t's reason | I (VC11) | `trace-check.txt`; `trace.txt`; a line of `rows.tsv` |
| 5a | `cargo fmt --all -- --check` | R | `rerun.txt` |
| 5b | `CARGO_TARGET_DIR=$B RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features --locked -- -D warnings` | R | `rerun.txt` |
| 5c | `CARGO_TARGET_DIR=$B RUSTFLAGS="-D warnings" cargo test --all-features --locked` | R | `rerun.txt` |
| 5d | the same three for `--manifest-path experiments/mcp/Cargo.toml`, with `CARGO_TARGET_DIR=$B/experiments` | R | `rerun.txt` |
| 6 | `CARGO_TARGET_DIR=$B/msrv cargo +1.85 check --workspace --all-targets --locked` if `cargo +1.85 -V` succeeds; otherwise the line `skipped: toolchain 1.85 not installed` | R (VC06) | `msrv.txt` |
| 7 | write `commands.tsv`; print the evidence directory and one line per step with its exit status; exit 0 only if every step that ran exited 0, the suite recorded rows and the working tree did not change; write the sums of cargo's result lines, the row records and the scan's lines (added by the review) | | `commands.tsv`, `counts.txt` |

Rules:

- **Every step runs even if an earlier one failed**, except that step 4 is `not run: build
  failed` when step 3 fails. A failed step is a recorded result, not a reason to stop (the
  prompt: "If a prerequisite fails, record the gap and continue only independent checks").
- Step 5c runs this suite a second time, under the development profile. That run is class R
  like the rest of step 5; only step 4 is class I.
- The script changes nothing in the repository: no file is written outside the build directory
  and the evidence directory. It never removes the developer's `target/`.
- It does not publish, push, tag or upload anything, and contacts no host itself.
- `set -u`; no `eval`; every expansion quoted; it takes one optional argument and reads no other
  input.

On Windows there is no entry script. The suite's Windows rows (VP07 and the static rows) run
under `cargo test` on the CI legs.

## 2. `environment.txt`

One `key: value` per line, in this order. A command that cannot run gives `unavailable`.

| Key | Source |
| --- | --- |
| `date_utc` | `date -u +%Y-%m-%dT%H:%M:%SZ` |
| `os` | `uname -srm` |
| `uid` | `id -u` (0 means: mode bits are observed, refusals between accounts are not) |
| `rustc` | `rustc -Vv`, joined with `; ` |
| `cargo` | `cargo -V` |
| `commit` | `git rev-parse HEAD` |
| `branch` | `git rev-parse --abbrev-ref HEAD` |
| `tree` | `clean` if `git status --porcelain` prints nothing, else `dirty` followed by the number of entries |
| `cargo_lock_sha256` | of `Cargo.lock` |
| `experiments_lock_sha256` | of `experiments/mcp/Cargo.lock` |
| `packages` | every `name version` of `Cargo.lock`, sorted, joined with `, ` |
| `sammy_version` | the workspace version in `Cargo.toml` |
| `strace` | *Added by spec 013.* the first line of `strace -V`, or `unavailable` |

A run whose `tree` is `dirty` may be used while developing. **The readiness record may cite only
a run whose `tree` is `clean`**, and names its `commit`.

## 3. The transcript

`docs/verification/readiness-transcript.txt` is committed. The suite builds the same text from
what it exchanges in the **reference scenario** and compares (VE01). With `SAMMY_READINESS_OUT`
set it also writes what it built to `<evidence>/transcript.txt`; to change the committed file a
person copies that file over it, in a commit that says why.

### The reference scenario

One service in configuration `REF` (`--approval-wait 1`), one owner client, one new bridge per
labelled group, strictly one exchange at a time, so that connection ordinals, approval
identifiers and record order are the same in every run:

| Label | Exchange |
| --- | --- |
| `S00` | the service's start: its diagnostics up to `sammy: serving`; the modes of the four files |
| `A01` | `server/discover` |
| `A02` | `tools/list` |
| `A03` | the five-receipt search |
| `A04` | search `work-inbox` |
| `A05` | `mail.send` |
| `A06` | `shell.exec` |
| `B01` | read `p-receipt-06` with no owner attached |
| `O01` | the owner attaches |
| `B02` | read `p-receipt-06`; `O02` the `pending` line; `O03` `approve a-1` and its two answers; the reply |
| `O04` | `approve a-1` again |
| `B03` | the same read; `O05` the `pending` line; no answer; `O06` the `closed` line; the reply |
| `B04` | `mail.send` again (the follow-up send) |
| `B05` | read `p-instruction-01`; `O07` the `pending` line; `O08` `revoke` and its answers; the reply |
| `C01` | `tools/list` after revocation |
| `C02` | the five-receipt search after revocation |
| `C03` | the read after revocation |
| `O09` | `reload` |
| `C04` | `tools/list` |
| `S01` | the stop: the remaining diagnostics, in order, ending with the stop line; the directory listing |
| `L01` | every line of the audit file |

Rows that race or depend on timing beyond "a reply arrives" (VA07, VA08, VI07, VR04) are not in
the transcript.

### Format

```text
# sammy readiness transcript, format 1
# Scenario reference: …one paragraph: configuration REF, what drives it, how to capture it again…
== S00 start
! sammy: serving
m s srw------- o srw------- o.key -rw------- a -rw-------
== A01 discover
> {…the request line as sent…}
< {…the reply line as received…}
== O03 approve
o> approve a-1
o< {"id":"a-1","ok":"approve"}
o< {"closed":{"id":"a-1","why":"approved"}}
== L01 audit
a {…one audit record…}
```

Line prefixes: `>` sent to a bridge; `<` received from it; `o>` sent on the owner's endpoint;
`o<` received from it; `!` a diagnostic line of the service; `a` an audit record; `m` modes and
listings; `#` comment; `==` a label. Lines are ended by a line feed; the file is ASCII.

### Sanitizing

Applied by the suite to what it writes, never to what it compares against the expectations:

| In the raw exchange | In the transcript |
| --- | --- |
| the run's directory | `<dir>` |
| the value of every `time` member of an audit record | `<time>` |
| `serverInfo.version` | `<version>` (checked separately against `Cargo.toml`, VC08) |
| the greeting `hello 1 <key>` | `o> hello 1 <key>`, the three words written literally: **the key is never written** |

Nothing else is replaced. In particular message text is not masked: it is the committed
synthetic fixture text, including the one synthetic body of `p-receipt-06`, and the point of the
transcript is that a reader can see exactly what was returned.

VE02 checks the committed file: no line contains a `/`-rooted path, a run of 64 hexadecimal
characters, or a `"time":"2`.

## 4. `leak-scan.txt` and `rows.tsv`

`leak-scan.txt`: one line per seeded string and surface scanned:
`<string name>\t<surface>\t<allowed: yes|no>\t<count>`. The string's *name*, never the key's
value. A line with `allowed` `no` and a count above 0 is a failure, and the suite has already
failed on it.

`rows.tsv`: `<row id>\t<test function>\t<outcome>`, written by each test as it ends, for the
rows it covers. `outcome` is `pass` or `fail`; *amended by spec 013:* or, for VR10, VR11 and
VL11 to VL13 only, `not observed` (the fault was not caused; the test failed). A row that is not selected on the platform is
absent; the record takes `unsupported`, `skipped`, `not built` and `not observed` from the
matrix, never from an absent line alone.

*Added by spec 013.* More files: `faults.tsv` (one line per placement run of VL11 to VL13),
`race.tsv` (one line per hunt of VR10, VR11), `traced.txt`, `trace-raw.txt`, `trace-check.txt`,
`trace.txt` (VC11's summary) and the directory `traced/` (the traced run's own evidence, not
cited). `counts.txt` gains the key `trace` (the judged processes and findings from `trace.txt`,
or `skipped`). **`trace-raw.txt` is never committed and never attached to an issue**: it holds
paths and argument words of the run, though no payload.

## 5. What is committed and what is not

| Committed | Not committed |
| --- | --- |
| `docs/verification/readiness.md` | the evidence directory and everything in it |
| `docs/verification/readiness-transcript.txt` | the build directory |
| `docs/verification/readiness.sh` | any audit file, key file or socket |
| `fixtures/readiness/*` | |
| `tests/release_claims.rs`, `tests/readiness/*` | |

The record names the commit and the numbers of the run in one table, from `environment.txt` and
`counts.txt`. It quotes from the evidence directory: `environment.txt` in full, `commands.tsv` in
full, test counts and failing test names from `independent.txt` and `rerun.txt`. It quotes no
host path other than as `<build>` and `<evidence>`.
