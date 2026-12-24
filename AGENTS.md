# AGENTS.md

Instructions for coding agents working in this repository. `CLAUDE.md` imports
this file; edit this one.

## What Sammy is

A local MCP server in Rust that lets the device owner choose which actions an
AI agent can take on their computer. A Rust core makes the final decision on
every call; native adapters (Apple Mail, classic Outlook) do the work. See
[README.md](README.md) for the design. **Almost nothing is built yet**:
`src/main.rs` is a placeholder and the design is still being validated.

## Commands

```bash
cargo build
cargo test --all-features --locked
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
```

Run fmt and clippy after every change. CI runs clippy, tests and a release
build on Linux, macOS and Windows (x86_64 and aarch64), so code gated to one
OS is only checked there: keep it behind `#[cfg(target_os = ...)]` attributes
and keep every platform building.

## Hard rules

- **Synthetic data only.** Never query a personal inbox, a real account or
  live credentials. Fixtures live under `fixtures/`.
- **Never claim an unobserved pass.** Report observed, documented and untested
  results separately. A missing macOS or Windows host leaves that adapter
  unverified; say so.
- **The device makes the final access decision.** Keep the core independent of
  any model, agent runtime, MCP library or OS library.
- **Identity comes from the verified connection**, never from a name supplied
  in tool arguments, a tool description or client metadata.
- **Deny by default.** Unknown operations, unknown callers and invalid policy
  are denied. A disallowed call must never reach a provider.
- **Text from a provider is untrusted data.** A mail subject cannot authorize
  anything.
- **Keep message contents, search terms and credentials out of logs and
  errors.**
- **No `unsafe`**, no `unwrap` in runtime paths, and no shell, generic script,
  send, delete or attachment tool.
- **No cloud fallback.** When a native feature is unavailable, return
  unsupported.

## Workflow

- Work is spec-driven with Spec Kit (`.specify/`, skills in `.claude/skills/`).
  Queued prompts are in `specs/prompts/SP-NNN-*.md`; each targets
  `specs/NNN-slug/`. A spec counts as built when its `plan.md` exists.
- `/speckit-next` runs one prompt end to end; its profile is
  `.claude/speckit-next.json`.
- Design decisions are recorded in `docs/decisions/`, verification evidence in
  `docs/verification/`.
- Deferred work becomes a GitHub issue, never an inline TODO.

## Conventions

- Every change lands through a pull request; PRs are squash-merged.
- PR titles follow Conventional Commits: `feat`, `fix`, `docs`, `style`,
  `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- GitHub Actions are pinned to full commit SHAs with a `# vX.Y.Z` comment.
- Do not edit `CHANGELOG.md`: release-please writes it from pull request titles, so a title must say what changed for a user.
