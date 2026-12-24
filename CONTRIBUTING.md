# Contributing to Sammy

Sammy is at the validation stage: the architecture is agreed and little is
built. Read the [README](README.md) first.

## Setup

A stable Rust toolchain is all you need; `rust-toolchain.toml` pins it with
`rustfmt` and `clippy`.

```bash
cargo build
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

CI runs these on Linux, macOS and Windows (x86_64 and aarch64). Keep
platform-specific code behind Rust target configuration so every platform
still builds.

## How work is planned

Features go through [Spec Kit](https://github.com/github/spec-kit). Queued
prompts live in [`specs/prompts/`](specs/prompts/); each becomes a spec
directory `specs/NNN-slug/` with a spec, plan and tasks before code is
written. Deferred work becomes a tracked issue, not an inline TODO.

## Rules that are not negotiable

- **Synthetic data only.** Never query a personal inbox or use live
  credentials in tests, fixtures, logs or issue reports.
- **Never claim an unobserved pass.** Report observed, documented and
  untested results separately, per platform.
- **The device decides.** Keep the core independent of any model or agent
  runtime. No tool description, client metadata or model-supplied name grants
  access.
- **No `unsafe` code**, and no shell, generic script, send, delete or
  attachment tool.

## Pull requests

- Every change lands through a pull request.
- The **PR title** must follow [Conventional Commits](https://www.conventionalcommits.org/):
  `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`,
  `chore` or `revert`, with an optional scope, e.g. `feat(policy): deny unknown operations`.
  PRs are squash-merged, so the title becomes the commit.
- GitHub Actions are pinned to full commit SHAs with the tag in a comment.
- Do not edit [CHANGELOG.md](CHANGELOG.md): release-please writes it from pull request titles, so make the title say what changed for a user.

## Security

Report vulnerabilities privately; see [SECURITY.md](SECURITY.md).

## License

Contributions are licensed under the [AGPL-3.0](LICENSE).
