# Quickstart: no orphaned work

**Feature**: `specs/011-no-orphaned-work`

Everything here uses the synthetic fixtures. **Sections 1 to 4 run on Linux (and macOS).
Section 5 needs the macOS CI legs. Section 6 needs a prepared Mac and has not been run.**
Nothing in this file was run when it was written: it is what the implementation must make true.

## 1. The whole gate (any platform)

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

## 2. This feature's own checks

```bash
cargo test --locked --test abandoned                      # CG01 to CG12, every platform
cargo test --locked --test audit_log cg2                  # CG20 to CG22
cargo test --locked --test owner_console cg25
cargo test --locked --lib cg3                             # CG30 to CG35, Unix
cargo test --locked --test approvals_executable           # X29 amended, CG40 to CG43, Unix
cargo test --locked -p sammy-mail-apple                   # S01 to S13, SL01; SL03 to SL06 on macOS only
cargo test --locked --test apple_mail_provider sl02
cargo test --release --locked --test release_claims va17  # and va18, va19, vl10, vn14
cargo test --manifest-path experiments/remote/Cargo.toml --locked -p sammy-remote-e2e
```

(The package and filter names are those of the repository at the time of the change; if one
differs, the test's own name is right and this file is corrected.)

## 3. By hand: a caller that leaves (Linux or macOS, three terminals)

Terminal 1, the service, as in spec 006's quickstart §2, with `--approval-wait 300` so that the
wait's own end does not get in the way.

Terminal 2: `./target/debug/sammy owner --control /tmp/sammy-demo/o`.

Terminal 3, a caller that keeps its input open:

```bash
{ printf '%s\n' '<the read request of spec 006 quickstart §4>'; cat; } \
  | ./target/debug/sammy bridge --endpoint /tmp/sammy-demo/s
```

Terminal 2 shows the request `a-1`. Now, in terminal 3, press Ctrl-C.

Expected in terminal 2, within a second: `closed a-1: caller_gone`. Then:

- `list` shows nothing waiting.
- `approve a-1` prints `not waiting`.
- End the service (close terminal 1's input): its last line says `provider_calls=0`.
- The audit file has, for `a-1`: `approval_requested`, then a `call` line with
  `"reason":"caller_gone","outcome":"abandoned"`, and no `approval_answered`.

## 4. By hand: a caller whose input has ended

```bash
printf '%s\n' '<the same read request>' | ./target/debug/sammy bridge --endpoint /tmp/sammy-demo/s
```

Expected: the reply is `"code":"denied"` at once, and terminal 2 is not left with a waiting
request. **This is a change**: before this feature the command waited for the owner. A caller
that wants an answer keeps its input open, as section 3 does.

## 5. The script's limit, without Mail (macOS CI legs only)

```bash
cargo test --locked -p sammy-mail-apple sl0
```

On macOS this runs the script's body under `/usr/bin/osascript` against a stand-in that addresses
no application. SL03 shows a script with a 300 ms limit ending by itself although its starter
would have waited 120 s. On Linux and Windows these four rows are not compiled; the text rules
(S12, S13), the parser (SL01) and the provider (SL02) run everywhere.

**This shows the script runner and the language. It shows nothing about Mail.**

## 6. On a prepared Mac only (not run)

`docs/verification/macos.md` §3, steps N23 to N25, before N22, with a synthetic profile:

- N23: suspend Mail, search once with the comparison tool, record its line, resume Mail.
- N24: the same, killing the tool two seconds in; record whether and when `osascript` ends.
- N25: end `sammy serve --apple-mail --exit-when-stdin-closes` during a search; record whether
  `osascript` remains.

## 7. What is not shown by any of this

- That Apple Mail behaves as the script assumes. Every Mail term stays unverified.
- What ends a single request that Mail never answers. The script's check cannot run during it.
- That a real MCP client keeps its input open while it waits (#51).
- Anything on Windows beyond building, linting and the in-process tests.
- That a reply was delivered. Sammy records that a result was released, not that it arrived.
