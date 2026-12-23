# Sammy Constitution

## Core Principles

### I. The Owner Decides, on the Device

The device owner sets policy, and the local Rust core makes the final decision on every call.

- Policy is deny by default. Unknown operations, unknown callers and invalid policy MUST be denied.
- An explicit deny MUST take precedence over any allow.
- A disallowed request MUST never reach a provider. Tests MUST prove this with a spy, not by
  inspecting output.
- A gateway or remote party MAY narrow access. It MUST NOT be able to override a local denial.
- Approvals MUST come through an owner-only interface separate from MCP, MUST be bound to the
  exact request, and MUST be rechecked for revocation immediately before execution.

Rationale: Sammy exists so the owner, not the agent or a cloud service, controls what happens on
their computer. A decision made anywhere else is not one the owner can rely on.

### II. Identity Comes Only from a Verified Connection

- Privileges MUST be selected by the identity verified by the local service or paired connection.
- An agent name in tool arguments, a tool description, or client metadata MUST NOT grant or
  select privileges.
- Where callers cannot be told apart, they MUST share one least-privilege profile or be denied.
- Discovering a tool grants no authority to run it. Listing and invocation MUST be enforced
  separately, including for direct calls to tools that were not advertised.

Rationale: anything the model can write, the model can forge.

### III. Narrow, Typed Capabilities

- Each capability gets its own narrow interface (for example `MailProvider`) with typed requests
  and results. Only an authorized, typed request may enter a provider.
- Sammy MUST NOT expose a shell, a generic script runner, desktop control, or any tool that
  subsumes another capability's policy. Send, delete and attachment tools are excluded unless a
  later spec adds them with their own policy.
- Tool schemas MUST be strict and reject unknown keys.
- When a native feature is unavailable, Sammy MUST return unsupported. It MUST NOT fall back to
  a cloud service; that changes where requests go and needs separate consent.
- `unsafe` code is forbidden.

Rationale: granting mail access must never amount to granting a general command runner.

### IV. An Independent Core, Native Adapters

- The policy core MUST NOT depend on any model, agent runtime, MCP library or OS library.
- MCP transport and native adapters sit at the edges and depend on the core, never the reverse.
- Platform-specific code MUST sit behind Rust target configuration (`#[cfg(...)]` attributes),
  and every supported platform MUST keep building.
- The same tools and permission rules MUST behave the same on every platform. A platform that
  cannot enforce the approved scope reports unsupported rather than approximating it.

Rationale: portability and auditability both depend on one small core that can be tested without
a mail app, a model or a network.

### V. Returned Data Is Untrusted, and Private Data Stays Out of Logs

- Text returned by a provider (a mail subject, a sender name) is untrusted data. It MUST NOT be
  interpreted as an instruction or as authority for another action.
- Responses MUST be filtered to the fields the policy permits.
- Logs, errors and audit records MUST NOT contain message contents, search terms, raw arguments
  or credentials. The audit log records time, a pseudonymous caller, tool, decision, reason code
  and outcome.

Rationale: the mailbox is both the asset being protected and a channel an attacker can write to.

### VI. Evidence Over Claims (NON-NEGOTIABLE)

- Development, tests, fixtures and reports MUST use synthetic data only. Never query a personal
  inbox, a real account or live credentials.
- Never claim an unobserved pass. Observed, documented and untested results MUST be reported
  separately, per platform.
- A missing host or prepared test profile leaves that adapter unverified. It is reported as
  unverified, with the exact remaining steps, and never as passing.
- Every access-control requirement MUST have an automated test, including the denied cases.
- A test MUST NOT be skipped, disabled or weakened to make a check pass.

Rationale: a permission system that is believed to work, but was never observed to, is worse than
none.

## Security and Platform Requirements

- **Threat boundary.** Sammy enforces rules only on actions that pass through it. An agent with
  independent shell or desktop access can bypass it. Documentation MUST state this limit and MUST
  NOT imply otherwise.
- **Least privilege.** Adapters run with the minimum OS privileges available and request the
  smallest native permission that satisfies the capability.
- **No mutation by reads.** A read-only operation MUST leave unread flags, counts and folder
  membership unchanged, and this MUST be verified on each native platform.
- **Supported platforms.** Linux, macOS and Windows, on x86_64 and aarch64. CI builds, lints and
  tests all of them.
- **Toolchain.** Stable Rust, edition 2024. `cargo fmt --all -- --check` and
  `cargo clippy --all-targets --all-features -- -D warnings` MUST pass.
- **Supply chain.** GitHub Actions are pinned to full commit SHAs. Workflows declare top-level
  `permissions`. Dependencies are locked and builds use `--locked`.
- **Federation is opt-in.** Local mode MUST keep working when a gateway is down, and the device
  MUST NOT need a public listening port.

## Development Workflow

- **Spec-driven.** Features go through Spec Kit: prompt (`specs/prompts/`), then spec, plan and
  tasks in `specs/NNN-slug/`, before implementation. A spec is built when its `plan.md` exists.
- **Decisions and evidence are written down.** Design decisions go in `docs/decisions/`,
  verification evidence in `docs/verification/`.
- **PR-first.** Every change lands through a pull request. PRs are squash-merged, and the PR
  title MUST follow Conventional Commits (`feat`, `fix`, `docs`, `style`, `refactor`, `perf`,
  `test`, `build`, `ci`, `chore`, `revert`).
- **Green CI before merge.** A red check is fixed at its root cause or shown not to be caused by
  the change. Merging past a check that could not run is the maintainer's explicit decision.
- **Deferred work becomes a tracked issue**, never an inline TODO.
- **User-visible changes** are noted in `CHANGELOG.md`.

## Governance

This constitution supersedes other practices in this repository. Where `AGENTS.md`, a spec or a
plan conflicts with it, the constitution governs and the other document is corrected.

- **Amendments** are made by pull request that changes this file, states the reason, and updates
  any dependent document (`AGENTS.md`, `CONTRIBUTING.md`, templates) in the same PR. The
  maintainer approves amendments.
- **Versioning** follows semantic versioning: MAJOR for removing or redefining a principle,
  MINOR for adding a principle or section or materially expanding guidance, PATCH for
  clarifications.
- **Compliance.** Every plan includes a constitution check, and every PR review verifies
  compliance. A deviation MUST be justified in the plan's complexity tracking, and a deviation
  from Principles I, II or VI is not permitted.
- **Runtime guidance** for coding agents lives in `AGENTS.md`.

**Version**: 1.0.0 | **Ratified**: 2026-12-23 | **Last Amended**: 2026-12-23
