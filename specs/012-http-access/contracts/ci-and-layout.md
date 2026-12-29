# Contract: the workspace, CI and release files

**Feature**: `specs/012-http-access` | **Spec**: FR-049, FR-050, SC-014, SC-017 | **Research**: R-V1, R-V5

## 1. `http/`

```text
http/
├── Cargo.toml   # [workspace] of one package; edition 2024; rust-version "1.89"; AGPL-3.0-only; publish = false
├── Cargo.lock   # its own; committed; 101 entries when written (R-V1)
├── deny.toml
├── README.md    # what it is, how to start it, the limits, what it does not do
├── src/         # main.rs, cli.rs, diag.rs, unsupported.rs (every platform); the rest #[cfg(unix)]
└── tests/
```

- `version = "0.5.0" # x-release-please-version`, equal to the root's.
- Lints as the root: `unsafe_code = "forbid"`; clippy `all` and `unwrap_used` warned, and CI
  denies warnings.
- Dependencies pinned exactly where the plan names a version; every network, MCP and runtime
  package under `[target.'cfg(unix)'.dependencies]`; `sammy = { path = ".." }`.
- Platform choice in one file, `src/main.rs`, as the root's rule.

## 2. Root changes

| File | Change |
| --- | --- |
| `Cargo.toml` | `exclude` gains `"http"`. Nothing else: no dependency, no member |
| `Cargo.lock` | **none** from the HTTP program. Amended 2026-12-29: `sha2` and the eight packages it brings, by the maintainer's choice; `LOCKED` in `tests/release_claims.rs` was edited for those nine only |
| `release-please-config.json` | `extra-files` gains `http/Cargo.toml` and six jsonpath entries for `http/Cargo.lock` (`sammy-http`, `sammy`, `sammy-core`, `sammy-mail-memory`, `sammy-mail-apple`, `sammy-mail-outlook`) |
| `.github/dependabot.yml` | a `cargo` entry for `/http`, weekly, the same cooldown as the others |

## 3. `.github/workflows/ci.yml`

| Job | Added steps |
| --- | --- |
| Lint | `cargo fmt --all --manifest-path http/Cargo.toml -- --check`; `cargo clippy --manifest-path http/Cargo.toml --all-targets --all-features --locked -- -D warnings` |
| Minimum Rust | a second job or step: `rustup toolchain install 1.89 --profile minimal`; `cargo +1.89 check --manifest-path http/Cargo.toml --all-targets --locked`. The 1.85 step is unchanged |
| Test (six legs) | clippy, `cargo test --manifest-path http/Cargo.toml --all-features --locked`, `cargo build --release --locked --manifest-path http/Cargo.toml` |
| **Supply chain** (new job, Linux) | `EmbarkStudios/cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa # v2.1.5`, twice: `manifest-path: Cargo.toml` and `manifest-path: http/Cargo.toml` |

Every action stays pinned to a commit. The dependency-review job is unchanged; it already reads
every lock file a pull request changes.

## 4. `deny.toml`

`[advisories]` deny; `[licenses]` allow the identifiers seen in R-V1 and AGPL-3.0-only for
Sammy's own packages; `[sources]` unknown registry and unknown git denied; `[bans]` multiple
versions warned, wildcards denied. The root's file is the same with a shorter licence list.

## 5. Rows

CL01 the root lock is byte-equal before and after PR 2; CL02 `cargo +1.85 check --workspace
--all-targets --locked` passes; CL03 the `http/` lock equals a fixed list of names held in
`http/tests/structure.rs`; CL04 the two versions are equal; CL05 `http/src` names no platform
`cfg` outside `main.rs`; CL06 Windows builds `sammy-http` and it exits 69; CL07 cargo-deny
passes for both (CI only; **unverified until it runs**); CL08 the tree checks on 1.89 (CI only).
