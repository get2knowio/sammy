# Quickstart: the Apple Mail provider

**Feature**: `specs/007-macos-mail-search` | **Spec**: [spec.md](./spec.md)

How a reviewer checks everything that can be checked without a Mac, and how a person with a
prepared Mac does the rest. Sections 1 to 4 use synthetic fixtures and a stand-in for Mail; they
need no mail application, account, key or network once dependencies are fetched. Section 5
contacts Apple Mail and is **only** for a profile prepared as
[contracts/native-checklist.md](./contracts/native-checklist.md) §1 says.

These are the commands the implementation must make true. Until `docs/verification/macos.md`
names a run in which they were seen to work, they are a plan, not a result. Nothing in section 5
has been run by anyone.

## 1. The whole gate (any platform)

```bash
cargo fmt --all -- --check
RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features --locked -- -D warnings
RUSTFLAGS="-D warnings" cargo test --all-features --locked
cargo build --release --locked
cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check
RUSTFLAGS="-D warnings" cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings
RUSTFLAGS="-D warnings" cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked
git diff --exit-code main -- crates/sammy-core crates/sammy-mail-memory .github CHANGELOG.md docs/decisions
git diff main -- Cargo.toml Cargo.lock
```

Expected: all succeed; the first `git diff` prints nothing; the second shows one new workspace
member, one new path dependency and one new path package in the lock file, and no registry
package.

If a 1.85 toolchain is installed: `cargo +1.85 check --workspace --all-targets --locked`.

## 2. The provider's own checks

```bash
cargo test --locked --test provider_contract          # P01-P14, both providers
cargo test --locked --test apple_mail_provider        # A-rows over the stand-in
cargo test --locked -p sammy-mail-apple               # parser, time, sender, script text, runner, structure
cargo test --locked --test apple_mail_executable      # X31-X35, as the platform allows
cargo test --locked --test independence --test workspace_layout --test mail_eml
```

On Linux the type-check of the macOS-only code, if the target is installed:

```bash
RUSTFLAGS="-D warnings" cargo clippy --locked --target aarch64-apple-darwin -p sammy-mail-apple --all-targets -- -D warnings
```

This compiles nothing that runs; it shows only that the macOS-gated code type-checks and lints.

## 3. Read the one script

```bash
sed -n '1,200p' crates/sammy-mail-apple/src/script.rs
```

Everything Sammy can ask of Mail is in this file. The allow-list that constrains it is in
`crates/sammy-mail-apple/tests/script.rs`.

## 4. The service with Apple Mail selected, off macOS (Linux)

```bash
cargo build --locked
mkdir -m 700 /tmp/sammy-apple
./target/debug/sammy serve \
  --endpoint /tmp/sammy-apple/s \
  --policy fixtures/policy/example-owner-policy.json \
  --apple-mail \
  --device demo-device \
  --audit /tmp/sammy-apple/audit.jsonl \
  --exit-when-stdin-closes
```

Expected on standard error: `sammy: apple mail unsupported on this platform`, then
`sammy: serving`. In a second terminal, send the search of spec 005's quickstart through
`./target/debug/sammy bridge --endpoint /tmp/sammy-apple/s`: the tool result is an error with
code `unsupported`. Close the first terminal's input: the stop line reports 0 provider calls.

The comparison tool, without a Mac:

```bash
cargo run --locked --example apple_mail_native_check -- cases personal work; echo "status $?"
```

Expected: 23 case lines and a count (`11 of 23 match`: the refused requests), `unsupported` for
every case that would reach the provider, `status 69`.

## 5. On a prepared Mac only

Follow [contracts/native-checklist.md](./contracts/native-checklist.md) (in the repository:
`docs/verification/macos.md`, "The native checklist") from its preconditions to N22, in order.
The two commands that do most of the work:

```bash
osascript -l JavaScript docs/verification/apple-mail-snapshot.js > before.txt
cargo run --locked --example apple_mail_native_check -- cases <personal-id> <work-id>
osascript -l JavaScript docs/verification/apple-mail-snapshot.js > after.txt
diff before.txt after.txt
```

Expected, and **not yet observed by anyone**: `23 of 23 match`, and an empty `diff`. Record each
row in `docs/verification/macos.md` with the date, the macOS and Mail versions and the commit.

## 6. What is not shown by any of this

Sections 1 to 4 show nothing about Apple Mail. The macOS CI legs run the script's logic under
the system's script runner against a JavaScript stand-in; they do not start or address Mail.
Native support is unverified until section 5 has been carried out and recorded.
