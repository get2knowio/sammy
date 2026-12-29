# AGENTS.md

Instructions for coding agents working in this repository. `CLAUDE.md` imports
this file; edit this one.

## What Sammy is

A local MCP server in Rust that lets the device owner choose which actions an
AI agent can take on their computer. A Rust core makes the final decision on
every call; native adapters (Apple Mail, classic Outlook) do the work. See
[README.md](README.md) for the design. **Little is built yet**: the policy core
and a first served path exist and are tested (`sammy serve`, `sammy bridge` and
`sammy owner`; two tools, `mail.search` and `mail.read`, over synthetic mail,
Linux and macOS), with owner approval of each read, revocation and an audit
log. A waiting request closes when its caller's connection input ends. With
`serve --http-endpoint <path>` the service also accepts remote callers, told apart
by client tokens, on a second owner-only socket; they are decided by the policy's
`remote` rules alone, and only a hash of each token is kept. A separate program,
`sammy-http` (`http/`, spec 012), listens on a loopback address the owner gives,
speaks MCP 2026-07-28 over plain HTTP and hands each request unchanged to that
socket; it decides nothing, and has been tried only on loopback with synthetic
mail and the SDK's own client (no real agent, private network or second device).
`sammy serve`, `sammy bridge` and `sammy owner` open no network socket. The Apple
Mail script has a time limit of its own, unverified against Mail. The audit file is readable by the owner's account only, and is neither
rotated nor tamper-evident. A result already returned is not recalled. An Apple
Mail adapter for `mail.search` (`serve --apple-mail`) is built and **unverified**:
it has never been run against Apple Mail (`docs/verification/macos.md`). A classic
Outlook adapter for `mail.search` (`serve --outlook <profile>`) is built and
**unverified**: it has never been run against Outlook
(`docs/verification/windows.md`). Windows is unsupported for the served path
(#48), so no agent can reach Outlook through Sammy. No real MCP
client has been run against it, and the design is still being validated.
Federation is not built: a prototype gateway and device connector live in
`experiments/remote/` and are not part of the program.

## Layout

The repository is a Cargo workspace whose root is also the `sammy` package.

- `crates/sammy-core/`: the policy core. It has no dependency and does no input
  or output.
- `crates/sammy-mail-memory/`: the in-memory mail provider over synthetic data.
  It depends on the core alone and knows nothing of MCP or of files.
- `crates/sammy-mail-apple/`: the Apple Mail provider, unverified natively. It
  depends on the core alone. It holds the one script Mail is ever given and one
  of the two places in the workspace that start another program, compiled into
  the product only for macOS. Never run it against a real mail profile.
- `crates/sammy-mail-outlook/`: the classic Outlook provider, unverified
  natively. It depends on the core alone. It holds the one script Outlook is
  ever given (run by Windows PowerShell) and the other place that starts a
  program, compiled into the product only for Windows. Never run it against a
  real mail profile.
- `src/`: the program, and what may use libraries: the document loaders, the
  three commands, the approval registry, the audit log, `src/mcp/` (the MCP
  layer) and `src/endpoint/` (the local sockets, the remote endpoint among them; `mod.rs` there is the only file under `src/` that chooses code by
  target).
- `fixtures/mail/`, `fixtures/policy/`: synthetic data.
- `docs/decisions/`, `docs/verification/`: decisions and evidence.
- `http/`: the HTTP program `sammy-http`, a workspace of its own with its own
  lock file and minimum Rust (1.89). **The one place where network code and the
  MCP SDK may be.** It depends on the root `sammy` package for `preflight`; the
  root never depends on it, and no package enters the root lock because of it. (The root's own
  `sha2`, for the hash of a client token, is the maintainer's choice.)
  It listens only on loopback, connects only to the service's Unix socket, and
  holds no decision. Its tests start the real service and program.
- `experiments/`: prototypes, each with its own workspace. Its independent probe
  also checks the built `sammy` against
  `experiments/mcp/transcripts/sammy-local.txt`. `experiments/remote/` is the
  paired-device prototype (spec 009): it starts `sammy bridge` and binds
  loopback only.

## Commands

```bash
cargo build
cargo test --all-features --locked
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
# the HTTP program, a workspace of its own (needs Rust 1.89):
cargo fmt --all --manifest-path http/Cargo.toml -- --check
cargo clippy --manifest-path http/Cargo.toml --all-targets --all-features --locked -- -D warnings
cargo test --manifest-path http/Cargo.toml --all-features --locked
# the paired-device prototype, a workspace of its own:
cargo fmt --all --manifest-path experiments/remote/Cargo.toml -- --check
cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked -- -D warnings
cargo test --manifest-path experiments/remote/Cargo.toml --all-features --locked
```

Run from the root, these commands cover all five packages (`default-members` in
`Cargo.toml`). Run fmt and clippy after every change. CI runs clippy, tests and a release
build on Linux, macOS and Windows (x86_64 and aarch64), so code gated to one
OS is only checked there: keep it behind `#[cfg(target_os = ...)]` attributes
and keep every platform building. One Linux job also runs `cargo check` on the
declared minimum Rust (`rust-version`), which rejects syntax that stable accepts.
The `trace` job runs the release-claims suite, and then the suite of `http/`,
under `strace` on both Linux architectures; it fails on a socket of `sammy` that
is not Unix-domain, and on anything of `sammy-http` beyond its one listener,
loopback peers and Unix sockets. A `supply-chain` job runs `cargo-deny` over both
dependency trees (`deny.toml`, `http/deny.toml`);
changing what the program may open means changing the table in
`specs/013-independent-safety-checks/contracts/network-trace.md` §3 with it.

The release verification is `sh docs/verification/readiness.sh`; its record is
`docs/verification/readiness.md`, with the record of the checks that cause faults
from outside and trace the program in `docs/verification/independent-checks.md`.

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
- **Approval comes only from the owner's interface.** Never accept it through
  MCP or a model's arguments. Locks are taken in one order: engine, approval
  registry, audit.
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
