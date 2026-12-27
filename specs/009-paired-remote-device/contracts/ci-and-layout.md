# Contract: the workspace, the root changes and CI

**Feature**: `specs/009-paired-remote-device` | **Spec**: [../spec.md](../spec.md) FR-001, FR-036, FR-037 | **Research**: R2, R13, R16

## 1. The experiment's workspace

```text
experiments/remote/
├── Cargo.toml            # [workspace] members = ["link", "gateway", "device", "e2e"]; resolver "3"
├── Cargo.lock            # its own; committed
├── README.md             # "this is a prototype"; what it is not; the commands
├── fixtures/             # store-b.json, bodies-b.json, policy-deny-all.json, policy-search-only.json
├── link/                 # package sammy-remote-link (library)
│   └── src/              # lib.rs, frame.rs (every platform), tls.rs and identity.rs (Unix)
├── gateway/              # package sammy-remote-gateway (binary and library)
│   └── src/              # main.rs, lib.rs, cli.rs, diag.rs, unsupported.rs; Unix: registry.rs, state.rs, links.rs, mcp.rs, operator.rs
├── device/               # package sammy-remote-device (binary and library)
│   └── src/              # main.rs, lib.rs, cli.rs, diag.rs, unsupported.rs; Unix: state.rs, pair.rs, run.rs, request.rs, bridge.rs, describe.rs
└── e2e/                  # package sammy-remote-e2e (tests only, publish = false)
    ├── src/              # the harness of scenario-matrix.md §1
    └── tests/            # pairing.rs, parity.rs, narrowing.rs, hostile_gateway.rs, devices.rs, cancel.rs, revocation.rs, local_mode.rs, privacy.rs, structure.rs, unsupported.rs
```

Workspace settings, as `experiments/mcp/Cargo.toml` has them: `edition = "2024"`,
`rust-version = "1.89"`, `license = "AGPL-3.0-only"`, `publish = false`;
`[workspace.lints.rust] unsafe_code = "forbid"`;
`[workspace.lints.clippy] all = { level = "warn", priority = -1 }`, `unwrap_used = "warn"`.

Dependencies (research R16). `rmcp` is pinned `=3.17.0`. Everything that touches the network,
TLS, MCP or child processes is declared under `[target.'cfg(unix)'.dependencies]` (or
`dev-dependencies`); on other targets the packages depend on `serde_json` alone.

Target configuration appears only in: `link/src/lib.rs` (which modules exist),
`gateway/src/main.rs` and `gateway/src/lib.rs`, `device/src/main.rs` and `device/src/lib.rs`,
and at the top of each file under `e2e/tests/` and `e2e/src/lib.rs`.

No file of the experiment is named in, or depended on by, the root package or its crates.

## 2. Root changes: all of them

| File | Change |
| --- | --- |
| `Cargo.toml` | the line `exclude = ["experiments/mcp"]` becomes `exclude = ["experiments/mcp", "experiments/remote"]`, and the comment above it names both experiments |
| `tests/workspace_layout.rs` | `the_experiment_stays_outside_the_workspace` also asserts that `exclude` contains `experiments/remote` |
| `.github/workflows/ci.yml` | §3 |
| `.github/dependabot.yml` | §4 |
| `README.md`, `AGENTS.md`, `SECURITY.md`, `docs/verification/readiness.md`, `specs/010-release-verification/contracts/scenario-matrix.md` and `verdict-rules.md` | wording only: verification-record.md §4 and §5 |
| `docs/verification/remote.md` | new: the record |

Not changed: `src/`, `crates/`, `Cargo.lock`, `fixtures/`, `tests/release_claims.rs`,
`tests/readiness/`, `docs/verification/readiness.sh`, `docs/decisions/`, `CHANGELOG.md`,
`experiments/mcp/`, `release-please-config.json`, the other workflows.

## 3. `.github/workflows/ci.yml`: the exact additions

Nothing is removed or reordered. Each addition sits directly after the `experiments/mcp` line it
mirrors.

**Job `lint`**, in the `Swatinem/rust-cache` step's `workspaces`, one line after
`experiments/mcp -> target`:

```yaml
            experiments/remote -> target
```

**Job `lint`**, after the two `experiments/mcp` run steps, a comment and two steps:

```yaml
      # experiments/remote is a workspace of its own too (spec 009): a prototype, not the product.
      - run: cargo fmt --all --manifest-path experiments/remote/Cargo.toml -- --check
      - run: cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked -- -D warnings
```

**Job `test`**, in its `Swatinem/rust-cache` step's `workspaces`, one line after
`experiments/mcp -> target`:

```yaml
            experiments/remote -> target
```

**Job `test`**, after the two `experiments/mcp` run steps, a comment and two steps:

```yaml
      # The paired-device prototype (spec 009). Its end-to-end tests need the served path, so
      # they are compiled for Unix only; elsewhere the programs are checked to report unsupported.
      - run: cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked -- -D warnings
      - run: cargo test --manifest-path experiments/remote/Cargo.toml --all-features --locked
```

**Why.** FR-037: a nested workspace is invisible to the root's commands, so without these lines
the prototype would be neither linted nor tested, on any platform. The cache lines keep its
dependency build out of every run's critical path.

**Job `msrv`** is unchanged. Its comment already says the experiment workspaces need a newer
Rust and are outside the workspace; the comment's `experiments/mcp needs` becomes
`experiments/mcp and experiments/remote need`, and the rest of the sentence is made plural. That is the one edit to an existing line.

No new job, no new action, no new permission, no secret, no service container, no network
access beyond what fetching crates already needs. The tests bind `127.0.0.1` only.

## 4. `.github/dependabot.yml`: the exact addition

After the block for `/experiments/mcp`, the same block for the new workspace:

```yaml
  # The paired-device prototype has its own workspace and lock file (spec 009).
  - package-ecosystem: cargo
    directory: /experiments/remote
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
      semver-major-days: 14
    commit-message:
      prefix: "build(deps)"
    groups:
      cargo-minor-patch:
        update-types: [minor, patch]
```

**Why.** The experiment's lock file holds a TLS library and an HTTP stack. Without an entry
nobody is told when one of them has an advisory.

## 5. What each CI leg is expected to run

| Leg | Lint and clippy | Tests |
| --- | --- | --- |
| `lint` (Linux) | fmt and clippy of the experiment | — |
| Linux x86_64, Linux aarch64 | clippy | every row; RS07 not selected |
| macOS aarch64, macOS x86_64 | clippy | every row; RS07 not selected. First build of the TLS library's native code on macOS in this repository: a measurement (research R13) |
| Windows x86_64, Windows aarch64 | clippy of the stubs and the codec | RS07 and RS08 only: everything else is not compiled there |
| `msrv` | — | not applicable to the experiment |

A row that does not run on a leg is recorded for that leg as "not selected (target)" with the
reason, never as passing.

## 6. Local commands

```bash
cargo fmt --all --manifest-path experiments/remote/Cargo.toml -- --check
cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked -- -D warnings
cargo test --manifest-path experiments/remote/Cargo.toml --all-features --locked
# the Windows stubs, checked from Linux without a Windows host (lint only; nothing is run):
cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings
```

The last command needs the Windows target's standard library (`rustup target add`). If it is not
installed, the Windows stubs are first compiled on CI, and the record says so.
