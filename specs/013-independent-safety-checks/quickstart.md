# Quickstart: Independent Safety Checks

**Feature**: `specs/013-independent-safety-checks`

How to run what this feature adds, once it is built. Synthetic data only. **Nothing below has
been run as verification yet**; the expected lines come from the contracts.

## 1. The new rows, on Linux or macOS

```sh
cargo build --release --locked
cargo test --release --locked --test release_claims -- vl11_ vl12_ vl13_ vr10_ vr11_ --nocapture
```

Expect five tests to pass. With `--nocapture` each prints what it measured: the limit's unit, the
placements, and for the two hunts a line such as

```text
vr10: attempts=212 suppressed=25 served=141 refused=46 served_after_revoked=1 T_us=2300
```

The numbers differ per host and run. Only "at least one suppressed" is required.

If a test fails with a message beginning `not caused:`, the host did not let the suite cause the
fault (the limit is not enforced, or too few revocations landed in the window). That is **not** a
pass, and for VR10 and VR11 it is to be read as a possible regression until a hunt on that host has
reached `suppressed`: record the row as `not observed` for that platform,
with the message.

## 2. The static row and the self-tests, on any platform

```sh
cargo test --locked --test release_claims -- vc10_ vx04_ vx05_
```

## 3. The trace, on Linux with `strace`

```sh
cargo build --release --locked
cargo test --release --locked --test release_claims --no-run
strace -f -s 16 --seccomp-bpf -o /tmp/sammy-trace.txt \
  -e 'trace=socket,socketpair,connect,bind,listen,accept,accept4,io_uring_setup,execve,execveat,clone,clone3,?fork,?vfork' \
  cargo test --release --locked --test release_claims
SAMMY_READINESS_TRACE=/tmp/sammy-trace.txt \
  cargo test --release --locked --test release_claims -- --ignored --nocapture vc11_
```

Expect `test result: ok. 1 passed`, and a summary: the judged processes by command, their sockets
by family (only `AF_UNIX`), and the control's two lines (the suite's own `AF_INET` listener).

Without `SAMMY_READINESS_TRACE` the row fails with "no trace given". In an ordinary run it is
listed as ignored. Delete the trace file afterwards; do not commit or attach it.

## 4. Everything, as the release check does

```sh
sh docs/verification/readiness.sh /tmp/sammy-evidence
```

On Linux with `strace` installed this now also runs steps 4t and 4u. Look at
`/tmp/sammy-evidence/rows.tsv` (the new rows), `faults.tsv`, `race.tsv`, `trace.txt` and
`commands.tsv` (a `skipped` line for 4t and 4u where there is no tracer).

## 5. Seeing a row fail

Each breakage of `contracts/scenario-matrix.md` §6 is one small change to the program, made by
hand, never committed. For example BK1:

1. In `crates/sammy-core/src/engine.rs`, `Dispatch::run`, remove the check after the provider returns.
2. `cargo test --locked --test release_claims -- vr10_ vr11_` — both must fail, and not with `not caused:`.
3. `git checkout -- crates/sammy-core/src/engine.rs`, and check `git status --short` shows no product file.

## 6. In CI

The job `Trace (Linux x86_64)` and `Trace (Linux aarch64)` of `.github/workflows/ci.yml`. The
six test legs run the other new rows as part of `cargo test --all-features --locked`. A macOS
leg that turns red with `not caused:` is a finding about the mechanism on macOS, to be recorded,
not worked around.
