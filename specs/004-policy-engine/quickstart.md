# Quickstart: verifying the policy engine

**Feature**: `specs/004-policy-engine` | **Spec**: [spec.md](./spec.md)

How a reviewer checks the delivered engine. Everything runs offline once dependencies are
fetched, with no mail application and no account. Commands are run at the repository root.

## 1. The whole gate

```bash
cargo fmt --all -- --check
RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features --locked -- -D warnings
RUSTFLAGS="-D warnings" cargo test --all-features --locked
cargo build --release --locked
```

Expected: all four succeed; the test run lists the root package's tests, `sammy-core`'s unit
tests and `sammy-core`'s documentation tests (including the `compile_fail` ones).

## 2. Nothing disallowed reaches a provider

```bash
cargo test --all-features --locked --test policy_matrix
cargo test --all-features --locked --test policy_revisions
cargo test --all-features --locked -p sammy-core --doc
```

Expected: every deny and ask row reports zero spy calls; V01–V13 hold; each `compile_fail` block
passes and each twin compiles.

```bash
cargo test --all-features --locked --test policy_identity
```

Expected: no claimed name or version, no extra argument and no returned subject changes a
decision; an unverified caller is always denied.

## 3. The matrix and the positive search

Open `docs/verification/policy-matrix.md`. Row M01 names rule `search-personal-inbox`, revision 1
and the five identifiers of case `five-personal-receipts` in `fixtures/mail/cases.json`.

```bash
cargo test --all-features --locked --test policy_matrix committed_matrix_is_current
cargo test --all-features --locked --test policy_fixture_conformance
```

## 4. The example policy and invalid policies

```bash
cargo test --all-features --locked --test policy_file
```

Expected: `fixtures/policy/example-owner-policy.json` loads and equals the README table; every
file and policy defect is refused with its defect and position; no error contains the marker.

## 5. Showing the checks can fail

Each change is made in the working tree, the named test is run and seen to fail, and the change
is reverted (`git diff --exit-code` is clean afterwards). None is committed.

| # | Case | Breakage | Must fail |
| --- | --- | --- | --- |
| B1 | disabled OS access | skip check 8 | M40, M42 |
| B2 | unsupported operations | skip check 7; and accept any name as `mail.search` | M43, M44; M08–M12 |
| B3 | unknown identity | treat `Unknown` as the local profile | M04–M06 |
| B4 | conflicting rules | first matching rule wins | M35 or M36; M38 |
| B5 | malformed limits | clamp the limit into 1–5 | M20, M21, M25 |
| B6 | work mailbox access | ignore a rule's alias scope | M31–M33 |
| B7 | changed policy revision | skip the generation check in `execute` | V01, V03–V06, V11 |
| B8 | attempted `mail.send` | ignore operation-wide deny | M13, M14, M19 |
| B9 | the seal | make a field of `Authorized` public | CF-1 (the `compile_fail` block compiles, so the test fails) |
| B10 | invalid policy | keep the old policy when a replacement is an error | V04 |
| B11 | redaction | derive `Debug` on `SubjectNeedle` | the redaction test |
| B12 | the matrix file | edit one cell of the committed matrix | `committed_matrix_is_current` |

## 6. Independence and the workspace

```bash
cargo tree -p sammy-core -e normal          # prints one line: sammy-core
cargo test --all-features --locked -p sammy-core --test independence
cargo test --all-features --locked --test workspace_layout
cargo run --locked                           # unchanged placeholder output
cargo build --locked --manifest-path experiments/mcp/Cargo.toml
```

## 7. Platforms

Local commands show one platform. The other five are read from the CI run of the pull request and
recorded in `docs/verification/policy.md` as observed only when the run was seen.
