# Implementation Plan: Prototype a Paired Remote Device

**Branch**: `009-paired-remote-device` | **Date**: 2026-12-26 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/009-paired-remote-device/spec.md`

## Summary

Build, outside the product, a prototype of the federated path F1 of decisions 01 and 03: a
gateway that serves MCP over Streamable HTTP on a loopback address, and a device-side connector
that opens an authenticated connection outward to it and turns each request into one call to the
owner's real `sammy serve` through `sammy bridge`. The product decides every remote call with its
own policy, approval flow, revocation and audit log, because to the product a remote call is one
more local client of a service the owner started for the pairing.

The prototype lives in a new nested workspace, `experiments/remote/`, with its own lock file. The
`sammy` program gains no code, no option, no dependency and no network name; the release-claims
suite is not edited and must pass unchanged.

**The prerequisite is partly met** (research R1): decisions 01 and 03 both say `revise` and both
permit exactly a synthetic-data prototype. So this plan changes no verdict, edits no decision,
and reports the federation area as it is: **not built in the product; a prototype outside it;
`revise`**.

**What success shows**: parity of permitted fields between the local and the remote path, and
that nothing a gateway sends turns a device's denial into data, for this repository's own gateway
and connector, on one machine, with synthetic mail. **What it does not show** is listed in
spec.md and repeated in the record.

**Nothing in the design documents has been run**, except the spike of research R4. Every
behaviour they state is an expectation to test.

## Hard invariants (binding on every task)

- **Use synthetic data only.** Never query a personal inbox or use live credentials. Private test
  network only: loopback (`127.0.0.1`, `::1`) with ephemeral ports inside tests. No public
  listener: never bind `0.0.0.0`, `::` or any non-loopback address, and refuse one given by an
  operator. No external host, no real cloud service, no real identity provider.
- **Never claim an unobserved pass.** Report observed, documented and untested results
  separately, per platform.
- **The device makes the final access decision.** Keep the core independent of any model or agent
  runtime: `crates/sammy-core/` is not edited and gains no dependency. The gateway may only
  narrow access. It must be impossible for the gateway to override a local denial, and tests must
  show it (scenario-matrix RG, RN).
- **No unsafe code.** Expose no shell, generic script, send, delete or attachment tool. The
  gateway offers no tool the device's service does not list.
- **Platform-specific code stays behind Rust target configuration.** CI must stay green on Linux,
  macOS and Windows (x86_64 and aarch64), MSRV 1.85 for the root workspace, clippy `-D warnings`
  on the current stable (1.101 at the time of writing).
- **Deferred work becomes a tracked GitHub issue, never an inline TODO.** Do not edit
  `CHANGELOG.md`.
- **Use established transport and identity libraries.** No hand-written cryptography, TLS,
  HTTP or certificate handling. Dependencies come from crates.io and are pinned in the
  experiment's own `Cargo.lock`.
- **The product is not changed.** Nothing under `src/`, `crates/`, `fixtures/`, the root
  `Cargo.lock`, `tests/release_claims.rs`, `tests/readiness/`, `docs/decisions/` or
  `experiments/mcp/` is edited. The only root changes are those of
  [contracts/ci-and-layout.md](./contracts/ci-and-layout.md) §2.
- **Approval comes only from the owner's interface.** The connector is never given the owner's
  endpoint or its key, and the link has no message that approves, pairs or changes policy.
- **Identity comes from the verified connection.** A device is selected by the caller's
  credential and identified by its certificate; never by a name in arguments, headers or
  metadata.
- **Keep arguments, results, credentials, codes and keys out of diagnostics and errors.**

## Technical Context

**Language/Version**: Rust, edition 2024, stable toolchain. The experiment declares
`rust-version = "1.89"` as `experiments/mcp` does. The root workspace's 1.85 is unchanged and
does not apply to the experiment.

**Primary Dependencies** (experiment only; research R16): `rmcp` `=3.17.0` (features `server`,
`transport-streamable-http-server`; in the tests also `client`,
`transport-streamable-http-client-reqwest`), `axum` 0.8, `tokio` 1, `tokio-rustls` 0.26 and
`rustls` 0.23 with the `aws-lc-rs` provider, `rcgen` 0.14, `sha2` 0.10, `serde_json` 1. All
network, TLS, MCP and process dependencies are under `[target.'cfg(unix)']`. The root package
gains **no** dependency.

**Storage**: Two small state directories, one per program, of owner-only files
(data-model.md §2, §3). Nothing in the repository tree is written at run time.

**Testing**: `cargo test --manifest-path experiments/remote/Cargo.toml`. Unit tests in `link`
(codec, every platform) and `gateway` (registry with an injected clock). End-to-end tests in
`e2e` that build the root `sammy` executable and run it, the gateway and the connector as child
processes on loopback, with two hand-written doubles (a hostile gateway, a fake device). No test
sleeps for a fixed time.

**Target Platform**: The programs run on Linux and macOS. On targets that are not Unix they
report unsupported (research R13; #48). CI lints and tests the experiment on all six legs.

**Project Type**: A nested Cargo workspace of four packages beside the product's workspace.

**Performance Goals**: None. One bridge process per request; at most 4 requests in flight per
link.

**Constraints**: `unsafe_code = "forbid"`; clippy `unwrap_used`; warnings are errors; `--locked`;
no environment variable read; loopback only; bounded frames (2 MiB) and service replies (1 MiB);
diagnostics from a closed set.

**Scale/Scope**: About 25 source files in three crates and a test harness; 16 pairing rows, 8
parity rows, 4 narrowing rows, 14 hostile-gateway rows, 11 device rows, 4 cancellation rows, 4
revocation rows, 5 local rows, 11 structure rows, 14 breakages
([contracts/scenario-matrix.md](./contracts/scenario-matrix.md)).

## What exists in the repository

Read on the branch at `ef43d21`; each path and symbol was checked to exist.

| What | Where | Used how |
| --- | --- | --- |
| The three commands and their options | `src/cli.rs` (`USAGE`, `parse`) | Run as they are. `serve` takes `--endpoint`, `--policy`, `--store`, `--bodies`, `--device`, `--audit`, `--control`, `--approval-wait`, `--exit-when-stdin-closes` |
| The bridge | `src/bridge.rs` (`run`, `copy`): copies bytes, decides nothing; status 74 when the service is not reachable, 69 where unsupported | Started once per remote request |
| The MCP layer | `src/mcp/mod.rs` (`PROTOCOL_VERSION = "2026-07-28"`, `MAX_LINE_BYTES = 1 << 20`): one request line in, at most one reply line out; three methods | The connector writes one line and reads one |
| The connection bound | `src/endpoint/mod.rs` (`MAX_CONNECTIONS = 16`) | Why the connector's bound is 4 and it holds no connection between requests |
| The owner's endpoint | `src/control.rs`, `src/owner.rs`; `specs/006-approvals-revocation-audit/contracts/owner-interface.md` §5 | Driven by the tests' `OwnerClient` as `tests/approvals_executable.rs` does. Never by the prototype |
| The audit record | `src/audit.rs`; `specs/006-approvals-revocation-audit/contracts/audit-log.md` §3 | Read by the tests as a spy |
| The stop line | `sammy: stopped provider_calls=<n>` (`src/diag.rs`) | Read by the tests as a spy |
| One origin, one profile | `crates/sammy-core/src/caller.rs` (`Origin::LocalEndpoint`, `Profile::Local`); `policy.rs` refuses any other `profile` (`PolicyDefect::UnknownProfile`) | Why the remote profile is a second service instance (research R3). **Not edited** |
| The OS permission | `crates/sammy-core/src/host.rs` (`OsPermission`); `src/service.rs`, `src/provider.rs` supply `Granted` | Why the description says "not reported" (research R8). **Not edited** |
| The first experiment | `experiments/mcp/` (workspace manifest, `mock/src/server.rs`, `probe/tests/sammy_local.rs`) | The model: workspace settings, `rmcp` pin, building the root executable from a nested test |
| Fixtures | `fixtures/mail/{store,bodies,cases,read-cases}.json`, `fixtures/policy/example-owner-policy.json` | Read, not changed |
| The release-claims suite | `tests/release_claims.rs` (VF01, VC05, VC09, VK13), `tests/workspace_layout.rs` | Not edited, except one assertion in `workspace_layout.rs`. VK13 scans `experiments/` (not `target`) for the seeded strings |
| The readiness record | `docs/verification/readiness.md` §4, §7, §10 (VF), §24 (G10), §26 (D23 is the last deviation) | Wording only (verification-record.md §5) |
| CI | `.github/workflows/ci.yml` (jobs `lint`, `msrv`, `test`), `.github/dependabot.yml` | The additions of ci-and-layout.md §3 and §4 |
| The SDK | `rmcp` 3.17.0: `StreamableHttpService`, `StreamableHttpServerConfig`, `LocalSessionManager`, `ServerHandler::{list_tools, call_tool}`, `RequestContext::{extensions, ct}`, `StreamableHttpClientTransport`, `ClientLifecycleMode::Discover` | Observed in the spike (research R4), except `ct` |

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | How |
| --- | --- | --- |
| I. The owner decides, on the device | Pass | Every remote request is one call to the owner's real service. The gateway can only remove (narrowing is applied before forwarding). No link message approves, pairs or writes policy; the connector has no path to the owner's endpoint. "A disallowed request MUST never reach a provider … prove this with a spy": the service's `provider_calls` and audit records are the spy (RG01). "A gateway … MUST NOT be able to override a local denial": RG01 to RG04, RN02 |
| II. Identity comes only from a verified connection | Pass, with a stated limit | The device is identified by its certificate and selected by the caller's credential; nothing in arguments, headers or metadata selects anything (RD02, RG03). The device cannot verify the remote caller, so all callers through one pairing share one profile, as the principle requires "where callers cannot be told apart" (#8). In the product the remote call is the local origin: the product has no paired origin (research R3) |
| III. Narrow, typed capabilities | Pass | Two typed requests (`list`, `call`). No new tool; the gateway's list is a subset of the device's (RS04). No shell or script. `unsafe` forbidden. One place starts a program: the connector starts `sammy bridge` with literal arguments (RS05). No cloud fallback: an absent device is an error (RD06) |
| IV. An independent core, native adapters | Pass | The core, the providers and the program are not edited. Transport sits at the edge, in another workspace, and depends on the product's executable, never the reverse. Target configuration is confined to the files of ci-and-layout.md §1; every platform builds |
| V. Returned data is untrusted; private data stays out of logs | Pass | Arguments and replies are opaque values on every hop; nothing interprets them. Diagnostics are a closed set (RS02). The product's audit log is unchanged |
| VI. Evidence over claims | Pass | Synthetic fixtures; loopback; keys made at test time. Every access-control requirement has a row, including each denied case (scenario-matrix §12). Rows that cannot run on a target are compiled out by target and recorded "not selected", never skipped at run time. RV04 is recorded as not observed. No verdict is changed |
| Federation is opt-in; local mode keeps working; no public listening port | Pass | Nothing runs unless started by hand. RL01 to RL04. The device has no listener (RS01) |
| Supply chain | Pass | Dependencies locked in the experiment's own lock file; `--locked` everywhere; no new action; dependabot covers the new lock file |

**Post-design re-check (after Phase 1)**: unchanged. The tensions are recorded under Complexity
Tracking: a large dependency tree (in the experiment only), a second process start, and a
"remote profile" that the core does not know.

## Project Structure

### Documentation (this feature)

```text
specs/009-paired-remote-device/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/requirements.md
├── contracts/
│   ├── protocol-diagram.md        # the diagrams the prompt asks for
│   ├── link-protocol.md           # frames, checks, bounds, reason codes
│   ├── programs.md                # the two programs: arguments, statuses, lines, the MCP surface
│   ├── visibility-and-trust.md    # who sees what; remaining trust; what need not be trusted
│   ├── scenario-matrix.md         # the harness, every row, the breakages, FR to rows
│   ├── ci-and-layout.md           # the workspace, the root changes, the exact CI lines
│   └── verification-record.md     # the record's sections; the other documents; readiness wording
└── tasks.md
```

### Source Code (repository root)

```text
experiments/remote/                # NEW: a workspace of its own (ci-and-layout.md §1)
├── Cargo.toml, Cargo.lock, README.md
├── fixtures/                      # store-b.json, bodies-b.json, policy-deny-all.json, policy-search-only.json
├── link/src/                      # lib.rs, frame.rs | Unix: tls.rs, identity.rs
├── gateway/src/                   # main.rs, lib.rs, cli.rs, diag.rs, unsupported.rs | Unix: state.rs, registry.rs, links.rs, mcp.rs, operator.rs
├── device/src/                    # main.rs, lib.rs, cli.rs, diag.rs, unsupported.rs | Unix: state.rs, describe.rs, pair.rs, bridge.rs, request.rs, run.rs
└── e2e/                           # src/: the harness; tests/: one file per section of the matrix

Cargo.toml                         # exclude gains "experiments/remote"
tests/workspace_layout.rs          # one assertion
.github/workflows/ci.yml           # the lines of ci-and-layout.md §3
.github/dependabot.yml             # the block of ci-and-layout.md §4
docs/verification/remote.md        # NEW: the record
docs/verification/readiness.md     # wording only
specs/010-release-verification/contracts/{scenario-matrix,verdict-rules}.md   # wording only
README.md, AGENTS.md, SECURITY.md  # wording only
```

**Structure Decision**: a nested experiment workspace, as `experiments/mcp/` (research R2). The
product's workspace keeps its five members and its sixteen locked packages.

## Design notes

**Order of work.** The codec first (pure, every platform), then identity and TLS, then the
gateway's registry (pure, injected clock), then the connector's request path against a real
service through a hand-written gateway, then the gateway's HTTP side against a hand-written
device, and only then the two real programs together. Each layer is tested against a double
before it meets the real counterpart, so a failure names one side.

**The two doubles are the proof.** "The gateway cannot override a denial" is a statement about
every possible gateway, so it is tested with a gateway that is not ours: `HostileGateway` sends
frames the real gateway never would. The symmetric statements about the gateway (late results
are dropped, nothing is resent) are tested with `FakeDevice`.

**What holds a call open.** Interruption rows need a call that stays in flight without a timer.
A `mail.read` under the example policy's `ask` rule waits for the owner; the test attaches an
`OwnerClient` and simply does not answer. That is the product's own behaviour, not a test hook.

**The spies are the product's.** `sammy: stopped provider_calls=<n>` and the audit file say what
the service did. The prototype's own counts (`bridges`, `frames`, `connections`) say what never
reached it.

**The first CI run is a measurement.** Pre-authorized corrections, each recorded with what
failed and what changed (research R13): a lint of the newer clippy; a row recorded as not
observed on a leg that refuses a loopback listener; the `ring` provider with one
`#[expect(deprecated)]` if `aws-lc-sys` does not build on a macOS leg. Not pre-authorized: any
change to the product, to a check of the release-claims suite, or to what a row expects.

**If the SDK cannot do something the contracts assume** (the `401` layer in front of the service,
the handler's cancellation token, deserializing the service's tool list into the SDK's types),
the implementer first looks for the SDK's own way, then records the difference as a deviation and
adjusts the contract, never the requirement. If parity cannot be kept through the SDK's types,
the gateway may answer that one method from the device's bytes with `axum` directly; that is a
recorded deviation.

## Risks

| Risk | Effect | Handling |
| --- | --- | --- |
| The SDK's typed results change or drop a member of the device's reply | RQ rows differ | A finding: recorded with the member; an issue; the fallback of the design notes |
| `aws-lc-sys` does not build on a macOS leg | red CI | Pre-authorized switch to `ring` with a recorded `#[expect(deprecated)]` |
| A hosted runner refuses loopback listeners | rows cannot run there | Recorded "not observed" for that leg, with the leg and the cause |
| Rebinding the same port after a gateway restart is refused (RD08) | a flaky row | Retry the bind for a bounded time, waiting on the bind's own result and never a fixed sleep; if still refused, record RD08 as not observed on that leg |
| Killing a bridge does not close a waiting request as the 006 contract says | RG09, RG13, RC02, RD07 fail | That would be a product finding: record it, file an issue, do not paper over it in the connector. *Amended by spec 011 (2026-12-27): the risk came true, was filed as #89 and is settled by [spec 011](../011-no-orphaned-work/); the matrix is unchanged* |
| A socket path too long for the platform | services do not start | Short names in a short temporary directory, as `tests/harness/process.rs` |
| Build time of the experiment on CI | slower runs | The cache lines of ci-and-layout.md §3 |
| The prototype is read as "federation works" | a false claim | The record's first paragraph, the documents' wording, and no change of verdict |

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| About 200 locked packages (an HTTP stack, a TLS library with native code) enter the repository | "Use established transport and identity libraries"; Streamable HTTP is the prompt's hop 1 | Hand-written HTTP or TLS is forbidden by the same sentence. They are confined to the experiment's lock file; the product's stays at sixteen packages |
| A second kind of place that starts a program (`sammy bridge`, from the connector) | The connector must reach the service the way a client does, without the product gaining a network or pairing concept | Linking the product's library into the connector would make the experiment part of the trusted program. Connecting to the socket directly bypasses the supported entry and its own "unsupported" answer |
| The "remote profile" is a second service instance whose policy says `local` | Decision 01 requires a separate remote profile; the core has one | Adding `Profile::Remote` changes the zero-dependency core for a path under `revise`. Filed as an issue |
| Both programs are unsupported off Unix | The served path does not exist there and key files cannot be restricted without `unsafe` (#48) | Approximating owner-only files on Windows is what the constitution forbids ("reports unsupported rather than approximating") |
| Consent is a typed line on standard input, with no terminal check | Tests must be able to give and withhold it | A terminal check with a hidden bypass is worse than none; the limit is recorded and is a production blocker |
