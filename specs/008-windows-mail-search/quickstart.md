# Quickstart: the classic Outlook provider

**Feature**: `specs/008-windows-mail-search` | **Spec**: [spec.md](./spec.md)

How a reviewer checks everything that can be checked without a Windows host, and how a person
with a prepared Windows host does the rest. Sections 1 to 4 use synthetic fixtures and a stand-in
for Outlook; they need no mail application, account, key or network once dependencies are
fetched. Section 5 contacts Outlook and is **only** for a profile prepared as
[contracts/native-checklist.md](./contracts/native-checklist.md) §1 says.

These are the commands the implementation must make true. Until `docs/verification/windows.md`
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
git diff --exit-code main -- crates/sammy-core crates/sammy-mail-memory crates/sammy-mail-apple .github CHANGELOG.md docs/decisions
git diff main -- Cargo.toml Cargo.lock
```

Expected: all succeed; the first `git diff` prints nothing; the second shows one new workspace
member, one new path dependency and one new path package in the lock file, and no registry
package.

If a 1.85 toolchain is installed: `cargo +1.85 check --workspace --all-targets --locked`.

The local clippy may be older than CI's (1.101): a clean local run does not show that the lint
job will pass. The result that counts is CI's, recorded per platform in the record.

## 2. The provider's own checks

```bash
cargo test --locked --test provider_contract          # P00-P14, three providers
cargo test --locked --test outlook_provider           # O-rows over the stand-in
cargo test --locked -p sammy-mail-outlook             # parser, time, sender, script text, runner, structure
cargo test --locked --test outlook_executable         # X41-X45, as the platform allows
cargo test --locked --test independence --test workspace_layout --test outlook_tools
cargo test --locked --test release_claims             # VO01, VO08-VO13 among the rest
```

On Linux the type-check of the Windows-only code, if a Windows target is installed
(`rustup target add x86_64-pc-windows-gnu`; the lint needs no linker):

```bash
RUSTFLAGS="-D warnings" cargo clippy --locked --target x86_64-pc-windows-gnu -p sammy-mail-outlook --all-targets -- -D warnings
```

This compiles nothing that runs; it shows only that the Windows-gated code type-checks and lints.
If the target cannot be installed in the container, say so in the record: the Windows CI legs are
then the first place that code is compiled.

## 3. Read the one script

```bash
sed -n '1,200p' crates/sammy-mail-outlook/src/script.rs
```

Everything Sammy can ask of Outlook is in this file. The allow-list that constrains it is in
`crates/sammy-mail-outlook/tests/script.rs`.

## 4. The service with Outlook selected, off Windows (Linux)

```bash
cargo build --locked
mkdir -m 700 /tmp/sammy-outlook
./target/debug/sammy serve \
  --endpoint /tmp/sammy-outlook/s \
  --policy fixtures/policy/example-owner-policy.json \
  --outlook sammy-test \
  --device demo-device \
  --audit /tmp/sammy-outlook/audit.jsonl \
  --exit-when-stdin-closes
```

Expected on standard error: `sammy: outlook unsupported on this platform`, then
`sammy: serving`. In a second terminal, send the search of spec 005's quickstart through
`./target/debug/sammy bridge --endpoint /tmp/sammy-outlook/s`: the tool result is an error with
code `unsupported`. Close the first terminal's input: the stop line reports 0 provider calls.
`grep -c sammy-test /tmp/sammy-outlook/audit.jsonl` prints 0.

The comparison tool, without Windows:

```bash
z=0000000000000000000000000000000000000000000000000000000000000000
cargo run --locked --example outlook_native_check -- cases sammy-test $z 00 $z 01; echo "status $?"
```

Expected: 23 case lines and a count (the refused requests match), `unsupported` for every case
that would reach the provider, `status 69`.

The readiness run, which the release record cites:

```bash
sh docs/verification/readiness.sh
```

## 5. On a prepared Windows host only

Follow [contracts/native-checklist.md](./contracts/native-checklist.md) (in the repository:
`docs/verification/windows.md`, "The native checklist") from its preconditions to NW27, in order.
The commands that do most of the work, in a PowerShell window, with Outlook already running in
the test profile:

```text
(paste docs\verification\outlook-identifiers.ps1)            # the profile, fingerprints, folder ids
(paste docs\verification\outlook-snapshot.ps1)  > before.txt
cargo run --locked --example outlook_native_check -- cases sammy-test <p-fingerprint> <p-inbox-id> <w-fingerprint> <w-inbox-id>
(paste docs\verification\outlook-snapshot.ps1)  > after.txt
fc before.txt after.txt
```

Expected, and **not yet observed by anyone**: `23 of 23 match`, and no difference. Record each
row in `docs/verification/windows.md` with the date, the Windows and Outlook versions and the
commit.

`sammy serve --outlook ...` on that host prints `sammy: unsupported on this platform` and exits
69 (issue #48). That is expected and is row NW26.

## 6. What is not shown by any of this

Sections 1 to 4 show nothing about Outlook. The Windows CI legs run the script's logic under the
system's PowerShell against a PowerShell stand-in; they do not start or address Outlook. Native
support is unverified until section 5 has been carried out and recorded, and no agent can reach
Outlook through Sammy until the served path exists on Windows.
