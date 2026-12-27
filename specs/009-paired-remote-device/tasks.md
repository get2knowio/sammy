# Tasks: Prototype a Paired Remote Device

**Input**: Design documents from `/specs/009-paired-remote-device/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: Required. The spec makes automated tests a deliverable (FR-033 to FR-037) and the
constitution (I, VI) requires a test for every access-control requirement, with a spy for every
case in which nothing may be read. In each phase the tests are written first, against the
contracts, and seen failing before the code that satisfies them is written.

**Organization**: Tasks are grouped by user story. Row identifiers (RP, RQ, RN, RG, RD, RC, RV,
RL, RS, BR) are those of [contracts/scenario-matrix.md](./contracts/scenario-matrix.md). The
phases follow dependency, not priority number: pairing (US3) comes before everything that needs
a link; the device's own checks (US2) are built against a hand-written gateway before the real
gateway exists (US1).

**What this run can finish**: Phases 1 to 11, and Phase 12 once the pull request exists. The
feature ends this run as "**a prototype outside the product; federation not built in the product;
verdict `revise`**". Nothing in it can be marked done on a platform where it was not seen.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1 to US8)
- Every task names the files it touches

## Path Conventions

- The prototype: `experiments/remote/` (`link/`, `gateway/`, `device/`, `e2e/`, `fixtures/`)
- The record: `docs/verification/remote.md`
- Root changes: exactly those of [contracts/ci-and-layout.md](./contracts/ci-and-layout.md) §2
- Not touched: `src/`, `crates/`, the root `Cargo.lock`, `fixtures/`, `tests/release_claims.rs`, `tests/readiness/`, `docs/verification/readiness.sh`, `docs/decisions/`, `experiments/mcp/`, `CHANGELOG.md`

## Rules for every task

- Use synthetic data only. Never query a personal inbox or use live credentials. Private test network only: `127.0.0.1` or `::1` with port 0. Never bind `0.0.0.0`, `::` or any other address; contact no external host; use no real cloud service or identity provider. Every key, code and credential is made by the programs during the test and lives in a temporary directory.
- Never claim an unobserved pass. Report observed, documented and untested results separately. Nothing in the design documents has been run except the spike of research R4: every behaviour they state is an expectation to test. A claim is "observed" only after it has been seen with the committed code, and it names the test and the command or the CI run.
- The device makes the final access decision. Keep the core independent of any model or agent runtime. The product is **not edited**: the prototype reaches it only by starting `sammy bridge`. The gateway may only narrow; no task may give the gateway, or any link message, a way to approve, pair, revoke, read or write policy, or name another endpoint.
- The connector is never given, and never derives, the owner's endpoint or its key. Only the tests' `OwnerClient` speaks the owner's protocol.
- No unsafe code. Expose no shell, generic script, send, delete or attachment tool. The gateway lists no tool the device's service does not list.
- Use established libraries: `rmcp` (pinned `=3.17.0`), `axum`, `tokio`, `tokio-rustls`, `rustls`, `rcgen`, `sha2`, `serde_json`. No hand-written cryptography, TLS, HTTP parsing, certificate verification or `dangerous` TLS configuration. If a task seems to need another crate, stop and record why before adding it; it goes in the experiment's manifest only.
- Platform-specific code stays behind Rust target configuration, only in the files ci-and-layout.md §1 names. Rows that need `sammy serve` are compiled under `#[cfg(unix)]`; a test is never skipped at run time. CI must stay green on Linux, macOS and Windows (six test legs), MSRV 1.85 for the root, clippy `-D warnings` on the current stable.
- No `unwrap`, `expect`, `panic!`, `todo!` or `unimplemented!` outside tests. No environment variable is read by either program.
- Diagnostics are fixed text from the closed sets of [contracts/programs.md](./contracts/programs.md). No type that can hold an argument, a reply, a credential, a code or a key derives a `Debug` that prints it.
- No test sleeps for a fixed time. Every wait is for an event under a 60-second guard. Every child process is killed on drop. Tests that need a timer use the product's `--approval-wait`, the gateway's `--deadline` or a request's `ttl_ms`.
- If something does not behave as a contract says, record what was observed and correct the contract, or file an issue. Never weaken or delete a check to make it pass. If the product does not behave as its own contracts say, that is a finding to record and file; it is not worked around in the prototype.
- Leave no inline deferral marker. An unsettled point becomes a tracked issue (Phase 11), after checking that no open issue already covers it.
- Do not edit `CHANGELOG.md`, `docs/decisions/` or any workflow line other than those ci-and-layout.md §3 and §4 give.
- Do not commit, push or open a pull request unless the session that owns git says so. Run the gates of quickstart.md §1 after each phase. A task that cannot be completed is reported in the record as a skipped check with its reason. It is never marked done on an assumption.

---

## Phase 1: Setup

**Purpose**: the workspace exists, builds on every target, and the root knows it is outside.

- [X] T001 Read `AGENTS.md`, `.specify/memory/constitution.md`, `SECURITY.md`, `docs/decisions/01-trust.md` (§9, §10, §13 F1), `docs/decisions/03-mcp.md` (§12 to §15) and every file under `specs/009-paired-remote-device/`; skim `experiments/mcp/` as the model. Confirm that `specs/prompts/SP-009-paired-remote-device.md` is unchanged since the spec quoted it and that the branch is `009-paired-remote-device`. Record the starting commit, the toolchain version and the digest of the root `Cargo.lock` for the record
- [X] T002 Create `experiments/remote/Cargo.toml` (workspace of `link`, `gateway`, `device`, `e2e`; the settings of ci-and-layout.md §1) and the four package manifests `experiments/remote/{link,gateway,device,e2e}/Cargo.toml` with the dependencies of research R16, everything but `serde_json` under `[target.'cfg(unix)']`; a `lib.rs` or `main.rs` per package that compiles and does nothing; generate and commit `experiments/remote/Cargo.lock`. Record the resolved version of each direct dependency
- [X] T003 In the root `Cargo.toml` change `exclude` to `["experiments/mcp", "experiments/remote"]` and its comment; in `tests/workspace_layout.rs` extend `the_experiment_stays_outside_the_workspace` to assert both entries (RS06). See the test fail before the manifest edit and pass after
- [X] T004 [P] Add to `.github/workflows/ci.yml` exactly the lines of ci-and-layout.md §3 (two cache lines; fmt and clippy in `lint`; clippy and test in `test`; the one comment edit in `msrv`) and to `.github/dependabot.yml` exactly the block of §4. Nothing else in `.github/` changes
- [X] T005 [P] Write `experiments/remote/README.md`: a prototype, not the product; what it is not (spec.md "What the prototype establishes, and what it does not"); the commands of ci-and-layout.md §6; a pointer to the record
- [X] T006 [P] Create the fixtures `experiments/remote/fixtures/{store-b.json,bodies-b.json,policy-deny-all.json,policy-search-only.json}` as scenario-matrix.md §1 describes; check with `sammy serve` that each policy and store loads, and with `cargo test --locked --test release_claims` at the root that VK13 still passes (RS09)
- [X] T007 Run the gates of quickstart.md §1 and §2 on the empty workspace, and `cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings` if that target's standard library is installed. Record the results

**Checkpoint**: an empty fourth workspace builds and lints; the root's tests and lock file are unchanged.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: the codec, the identities, the state files and the test harness. Every story needs them.

**⚠️ CRITICAL**: no user story work can begin until this phase is complete.

### Tests first

- [X] T008 [P] Write the unit tests of `experiments/remote/link/src/frame.rs` for RS08: every frame of link-protocol.md §3 and §4 encodes to one line and decodes to itself; each defect of §2 is rejected (unknown `t`, missing, extra and wrongly typed members, bad hexadecimal lengths, `ttl_ms` 0 and 600 001, a device identifier outside the grammar); the 2 MiB bound at its edges; no panic over prefixes and single-byte changes of valid frames. These run on every platform
- [X] T009 [P] Write the Unix unit tests of `experiments/remote/link/src/identity.rs` and `tls.rs`: an identity round-trips through its PEM files; the fingerprint is the SHA-256 of the DER; a client and a server built from each other's certificates complete a handshake on `127.0.0.1:0`; a client with another certificate is refused; a client holding another server certificate fails before sending a byte; a server with no pairing offers no client authentication; a connection without a certificate is accepted as such *(As built: the identity and handshake tests run on a loopback port in `identity.rs` and `tls.rs`.)*
- [X] T010 [P] Write the Unix unit tests of the state modules `experiments/remote/gateway/src/state.rs` and `experiments/remote/device/src/state.rs`: a created directory is `0700` and its files `0600`; a directory or file with group or other bits, a link, or another owner's directory is refused (RP14); `pairings.json` is replaced by rename and survives a reload; the redacting `Debug` of the secret types prints no content

### Implementation

- [X] T011 Write `experiments/remote/link/src/frame.rs`: the `Frame` enum, the strict decoder, the one-line encoder, the value types of data-model.md §1 with redacting `Debug`, and `experiments/remote/link/src/lib.rs` declaring `frame` everywhere and `identity`, `tls` under `cfg(unix)`. Make T008 pass
- [X] T012 Write `experiments/remote/link/src/identity.rs` (key pair and self-signed certificate by `rcgen`, PEM in and out, fingerprint by `sha2`, random hexadecimal values from the TLS provider's random source) and `tls.rs` (the device's and the gateway's TLS 1.3 configurations of link-protocol.md §1, a bounded line reader and writer over the stream). No `dangerous` configuration. Make T009 pass
- [X] T013 [P] Write `experiments/remote/gateway/src/state.rs` and `experiments/remote/device/src/state.rs` (data-model.md §2 and §3: the owner-only directory check, the files, atomic replacement, the presence check of `pairing.json`). Make T010 pass
- [X] T014 [P] Write `experiments/remote/gateway/src/{cli.rs,diag.rs,unsupported.rs,main.rs,lib.rs}` and `experiments/remote/device/src/{cli.rs,diag.rs,unsupported.rs,main.rs,lib.rs}`: argument parsing for the commands of programs.md §2 and §3 with unit tests (each option once; a loopback check that refuses `0.0.0.0`, `::`, `192.0.2.1` and host names; the bounds of `--deadline`), the closed diagnostic sets with a unit test of every line's text, and, off Unix, the unsupported answer. The Unix commands answer "not built yet" until their phases
- [X] T015 Write `experiments/remote/e2e/tests/unsupported.rs` for RS07 (compiled only off Unix: each command of both programs gives the unsupported line and status 69 and creates nothing) and see it compile for `x86_64-pc-windows-msvc` if that target is installed; it first runs on CI (Phase 12): say so
- [X] T016 Write the harness `experiments/remote/e2e/src/` (scenario-matrix.md §1): `Sammy` (builds the root executable as `experiments/mcp/probe/tests/sammy_local.rs` does; fresh owner-only directory; `serve`; the serving line; the stop line's `provider_calls`; the audit records), `OwnerClient` (the owner's protocol of `specs/006-approvals-revocation-audit/contracts/owner-interface.md` §5), `LocalClient` (one `sammy bridge`, one line each way), process guards that kill on drop, the 60-second guard, and a JSON comparison that reports the first differing path. A smoke test: a local `tools/list` and one fixture search against a served instance, and an approved read through `OwnerClient` *(As built: no separate smoke test or first-differing-path helper; RQ01 lists locally, and replies are compared with `assert_eq!`.)*

**Checkpoint**: frames, identities and state are tested; the harness can run the product locally. No gateway or connector logic exists.

---

## Phase 3: User Story 3 - Pair with the owner's explicit consent, and retire a pairing (Priority: P1)

**Goal**: a pairing exists only after the owner's typed confirmation on the device, and can be retired on either side.

**Independent Test**: `cargo test --manifest-path experiments/remote/Cargo.toml --locked --test pairing`.

### Tests first

- [X] T017 [P] [US3] Write the unit tests of `experiments/remote/gateway/src/registry.rs` for RP04 and data-model.md §2: codes redeem once, expire after 120 seconds on an injected clock, the ninth offer drops the oldest; a pairing is made only from a redeemed code; a second active pairing with the same device identifier or certificate is refused; `active → retired` only; a retired credential and certificate resolve nothing; the allow-list survives a save and load (RN04's storage half)
- [X] T018 [P] [US3] Add `Gateway` and `Connector` to the harness in `experiments/remote/e2e/src/` (start, read `ready`, operator commands and lines, counts at stop; run `pair` feeding a confirmation line; start `run` and wait for the gateway's `link … up`)
- [ ] T019 [US3] Write `experiments/remote/e2e/tests/pairing.rs` for RP01 to RP03, RP05 to RP08, RP10 to RP12 and RP14 to RP16 as the matrix states them, using the gateway's `connections` count and the absence of the state directory as the spies of RP02. See them fail for the reason "not built yet" **Not checked:** the tests are written and pass, but they were written after the code and not seen failing first (record section 14).

### Implementation

- [X] T020 [US3] Write `experiments/remote/gateway/src/registry.rs`: codes, pairings, credentials (stored as SHA-256), allow-lists, retirement, the trust store's certificate list; no network. Make T017 pass
- [X] T021 [US3] Write `experiments/remote/gateway/src/links.rs` (the link listener on a loopback address; the TLS configuration rebuilt from the active pairings; enrolment on a connection without a certificate; `hello` and `welcome` on a connection with one; replacement of an older link; counts) and `operator.rs` (the standard-input commands and standard-output lines of programs.md §2, `ready`, orderly stop at the end of input). The HTTP side is not built yet: `--http` is bound and answers nothing
- [X] T022 [US3] Write `experiments/remote/device/src/bridge.rs` (the one place that starts a program: `sammy bridge --endpoint <path>`, one line in, one bounded line out, the exit-status mapping of link-protocol.md §7, kill on drop) and `describe.rs` (a `tools/list` through it; the description of link-protocol.md §8; the `describe` command's output)
- [X] T023 [US3] Write `experiments/remote/device/src/pair.rs`: the steps of programs.md §3 `pair` in their order, with nothing created and nothing connected before the confirmation, the files removed if enrolment fails; and `unpair` in `experiments/remote/device/src/state.rs` or `main.rs`
- [X] T024 [US3] Write the minimal `experiments/remote/device/src/run.rs` needed by the pairing rows: connect with the stored identity, `hello`, read `welcome`, status 77 when the certificate is refused, status 66 without a pairing, end on `retired` or at the end of standard input. Requests are answered in Phase 4. Make T019 pass
- [X] T025 [US3] Make BR08 (remove the confirmation check in a scratch copy): see RP02 fail; revert. Record it

**Checkpoint**: a device can be paired and unpaired; an unpaired or retired certificate cannot connect; nothing is paired without the confirmation.

---

## Phase 4: User Story 2 - The device's denial is final, whatever the gateway sends (Priority: P1)

**Goal**: the connector's request path, tested against a gateway that is not ours.

**Independent Test**: `cargo test --manifest-path experiments/remote/Cargo.toml --locked --test hostile_gateway`.

### Tests first

- [X] T026 [US2] Write `HostileGateway` in `experiments/remote/e2e/src/`: over the `link` crate's TLS and codec only, it answers a real `pair` (enrolment), accepts the link, and sends raw lines or frames a test gives it, recording every frame received. It has no HTTP side and no registry
- [ ] T027 [US2] Write `experiments/remote/e2e/tests/hostile_gateway.rs` for RG01 to RG14, RP09 and RP13: each row ends by stopping the service and asserting `provider_calls`, the audit records and the connector's `bridges`; RG02 compares each reply with `LocalClient`'s for the same call. See them fail **Not checked:** the tests are written and pass, but they were written after the code and not seen failing first (record section 14).
- [X] T028 [P] [US2] Write the unit tests of `experiments/remote/device/src/request.rs`: the checks of link-protocol.md §5 in their order on plain values (wrong connection, wrong device, seen identifier, in-flight bound, the 65 536 limit); the MCP line built from a tool name and an arguments value is exactly that of §7 and holds nothing else of the frame; a line over 1 MiB is refused; the reply parser accepts only `"jsonrpc":"2.0"`, `"id":1` and one of `result` and `error`

### Implementation

- [X] T029 [US2] Write `experiments/remote/device/src/request.rs`: the per-link state (connection value, identifiers seen, requests running), the checks, the MCP line, the reply parser, the last check before `result`. Make T028 pass
- [X] T030 [US2] Complete `experiments/remote/device/src/run.rs`: serve `list`, `call` and `cancel` on a link with one bridge per request, the per-request timer, the stop rules of link-protocol.md §7, the diagnostics and counts of programs.md §3, link closure on any bad frame. Make T027 pass
- [X] T031 [US2] Write `experiments/remote/e2e/tests/structure.rs` for RS03, RS05, RS10 and RS11 (the device crate starts a program in exactly one place with literal arguments and names none of the owner's words; no `unsafe`; `cfg(` only where ci-and-layout.md §1 allows; `gateway` and `device` depend on `link` and not on each other and read no environment variable) and the source half of RS01 (the device crate names no listener)
- [X] T032 [US2] Make BR01, BR02, BR03, BR04 and BR13 in a scratch copy, one at a time: see RG06, RG07, RG05, RG13 and RG09 fail; revert each. Record them

**Checkpoint**: against a hand-written gateway, a denying service is asked nothing, and every stale, repeated, misaddressed, oversized or pretending frame is refused.

---

## Phase 5: User Story 1 - The same question, locally and remotely, gets the same permitted answer (Priority: P1) 🎯 MVP

**Goal**: the gateway's MCP side; a remote client's answers equal the local ones.

**Independent Test**: `cargo test --manifest-path experiments/remote/Cargo.toml --locked --test parity`.

### Tests first

- [X] T033 [US1] Write `FakeDevice` and `RemoteClient` in `experiments/remote/e2e/src/`: a device over the `link` crate that pairs with the real gateway and answers frames as a test scripts; the SDK's Streamable HTTP client at 2026-07-28 with a bearer credential and optional extra headers, giving results as parsed JSON and protocol errors as code and message
- [ ] T034 [US1] Write `experiments/remote/e2e/tests/parity.rs` for RQ01 to RQ08 over every case of `fixtures/mail/cases.json` and `fixtures/mail/read-cases.json`, comparing as research R10 says. See it fail **Not checked:** the tests are written and pass, but they were written after the code and not seen failing first (record section 14).
- [ ] T035 [P] [US1] Write `experiments/remote/e2e/tests/narrowing.rs` for RN01 to RN04 and RS04, with the connector's `bridges` and the gateway's `frames` as the spies. See it fail **Not checked:** the tests are written and pass, but they were written after the code and not seen failing first (record section 14).
- [ ] T036 [P] [US1] Write the gateway-side tests in `experiments/remote/e2e/tests/cancel.rs` that need only `FakeDevice`: RC01, RC04, RD09, RD10 and RD11, and the `401` for no credential, a wrong one and a malformed header. See them fail **Not checked:** the tests are written and pass, but they were written after the code and not seen failing first (record section 14).

### Implementation

- [X] T037 [US1] Write `experiments/remote/gateway/src/mcp.rs`: the SDK's Streamable HTTP service on `/mcp` behind `axum` on the loopback address; the credential layer that answers `401` or attaches the pairing; `server/discover` about the gateway itself; `tools/list` and `tools/call` forwarded as `list` and `call` with a fresh identifier, the link's connection value, the device identifier and the deadline; the allow-list applied before forwarding; the reply mapped as programs.md §2 says; the gateway errors `-32001`, `-32002`, `-32003`; `cancel` when the request's cancellation token fires; nothing queued, resent or cached (link-protocol.md §9)
- [X] T038 [US1] Complete `experiments/remote/gateway/src/links.rs`: requests in flight per link, results matched by identifier and connection value, a link closed on an unknown identifier or a wrong value, late and repeated results dropped, requests failed when the link ends or is replaced. Make T036 pass
- [X] T039 [US1] Make T034 and T035 pass. If the SDK's types change or drop a member of the device's reply or tool list, do not loosen the comparison: record the member, apply the fallback of plan.md "If the SDK cannot do something", and note the deviation for the record
- [X] T040 [US1] Make BR05, BR09 and BR12 in a scratch copy: see RN01, RD11 and RD10 fail; revert each. Record them

**Checkpoint**: both pass conditions of the prompt can now be observed for the prototype on this platform: parity (RQ) and no override of a denial (RG, RN).

---

## Phase 6: User Story 4 - Two devices never see each other's calls (Priority: P1)

**Goal**: routing by credential and certificate only.

**Independent Test**: `cargo test --manifest-path experiments/remote/Cargo.toml --locked --test devices`.

### Tests first

- [X] T041 [US4] Write `experiments/remote/e2e/tests/devices.rs` for RD01 to RD03: two services (the fixture store and `store-b.json`), two connectors, two pairings; the cross-store string check of RD01; the headers, query string and argument of RD02; device B's `bridges` as the spy

### Implementation

- [X] T042 [US4] Make T041 pass; correct `experiments/remote/gateway/src/mcp.rs` or `links.rs` if anything but the credential can affect the route
- [X] T043 [US4] Make BR07 in a scratch copy (route by a header when present): see RD02 fail; revert. Record it

**Checkpoint**: with two devices, no answer crosses.

---

## Phase 7: User Story 7 - Local mode never depends on the gateway (Priority: P1)

**Goal**: show, not assume, that the product is unaffected.

**Independent Test**: `cargo test --manifest-path experiments/remote/Cargo.toml --locked --test local_mode`, and quickstart.md §2.

- [X] T044 [US7] Write `experiments/remote/e2e/tests/local_mode.rs` for RL01 to RL04: the local half of the parity cases with nothing else running; with a linked connector, after the gateway is killed and after it is restarted; after the connector is killed during a waiting read; and a second, local service whose audit log and `provider_calls` do not move under remote calls
- [X] T045 [US7] Run RL05 at the root: `cargo test --locked --test release_claims --test workspace_layout` and `git diff --exit-code main -- src crates Cargo.lock fixtures tests/release_claims.rs tests/readiness docs/decisions CHANGELOG.md experiments/mcp`. Record the commands, the suite's count and the lock file's digest beside the one of T001

**Checkpoint**: the local path gives the same answers whatever the gateway does, and the product's own release checks pass unchanged.

---

## Phase 8: User Story 5 - Deadlines, cancellation, link loss and reconnection (Priority: P2)

**Goal**: no stale execution, no repeated read, nothing queued.

**Independent Test**: `cargo test --manifest-path experiments/remote/Cargo.toml --locked --test devices --test cancel`.

### Tests first

- [X] T046 [US5] Add to `experiments/remote/e2e/tests/devices.rs` the rows RD04 to RD08 (unpair while running; retire while a read waits; the absent device and nothing queued; the killed connector and the late approval; the gateway restarted on the same state and ports) and to `experiments/remote/e2e/tests/cancel.rs` the rows RC02 and RC03, each holding a call open with an unanswered `mail.read`. See them fail or pass and record which

### Implementation

- [X] T047 [US5] Add the reconnection loop to `experiments/remote/device/src/run.rs` (delay from 0.1 s doubling to 5 s; the pairing record checked before each attempt; a new `hello` and `welcome`; nothing of the old link kept) and whatever T046 shows missing in `experiments/remote/gateway/src/links.rs` and `mcp.rs` (retirement closing the link and failing its requests; the deadline's `cancel`). Make T046 pass
- [X] T048 [US5] Make BR06 and BR14 in a scratch copy: see RD06 and RD05 fail; revert each. Record them

**Checkpoint**: every interruption ends with the client told, the device stopped, and the provider asked at most once.

---

## Phase 9: User Story 6 - The owner's revocation on the device reaches remote calls (Priority: P2)

**Goal**: issue #5's remote half, as far as it can be observed from outside.

**Independent Test**: `cargo test --manifest-path experiments/remote/Cargo.toml --locked --test revocation`.

- [X] T049 [US6] Write `experiments/remote/e2e/tests/revocation.rs` for RV01 to RV03: revoke then call; revoke while a remote read waits; reload to `policy-search-only.json` and back. No prototype code is expected to change: if a row fails, the cause is recorded and fixed where it lies
- [X] T050 [US6] Record RV04 as **not observed remotely**, with the reason (the in-memory provider gives no outside lever; readiness NI-1) and what covers the service (`tests/revocation.rs` at the root). Do not write a test that pretends to observe it

**Checkpoint**: a grant revoked on the device is gone for remote callers at the next call and for a waiting one at once.

---

## Phase 10: User Story 8 - Trust the record (Priority: P3)

**Goal**: one record that says what was seen, and documents that all say the same true thing.

**Independent Test**: the record has every section of contracts/verification-record.md §2; no document says federation is supported.

### Tests first

- [X] T051 [US8] Write `experiments/remote/e2e/tests/privacy.rs` for RS02: capture the standard error of the gateway and the connector over a run that makes the parity cases, a narrowed call, a refused frame and a retirement; assert that every line is in the closed sets of programs.md and that none holds a fixture subject, sender, search text, alias, message identifier, the credential, the code or key material. Complete RS01's process half in `experiments/remote/e2e/tests/structure.rs` (the four non-loopback addresses; the offer with a non-loopback link address)
- [X] T052 [US8] Make BR10 and BR11 in a scratch copy: see RS02 and RS01 fail; revert each. Record them

### Implementation

- [X] T053 [US8] Write `docs/verification/remote.md` to contracts/verification-record.md §1 to §3: every section in order; the diagrams of contracts/protocol-diagram.md with each correction marked; the visibility and trust tables with each cell marked observed (and its row) or design; every row of the matrix with its test and its result on this container, and the CI columns "not yet run"
- [X] T054 [P] [US8] Update `README.md`, `AGENTS.md` and `SECURITY.md` exactly as contracts/verification-record.md §4 says
- [X] T055 [P] [US8] Make the wording edits of contracts/verification-record.md §5 in `docs/verification/readiness.md`, `specs/010-release-verification/contracts/scenario-matrix.md` and `specs/010-release-verification/contracts/verdict-rules.md`, and nothing else in them; then run `cargo test --locked --test release_claims` at the root and record that it still passes. If a check reads an edited cell, follow the last paragraph of §5
- [X] T056 [US8] Correct `specs/009-paired-remote-device/quickstart.md` §3 and §4 from what was observed by hand (the headers the SDK's server required; the lines actually printed), and `experiments/remote/README.md` likewise

**Checkpoint**: every document says: not built in the product; a prototype outside it; `revise`.

---

## Phase 11: Evidence, issues and hand-off

- [X] T057 Put BR01 to BR14 into the record: for each, the change, the row seen to fail, and that it was reverted. Make any not yet made
- [X] T058 Run every gate of quickstart.md §1 and §2 on the finished tree, and the Windows-target clippy of ci-and-layout.md §6 if the target is installed. Put every command and its observed result into the record, with test counts per binary; say which rows did not run on this platform and why
- [X] T059 [P] Check requirement by requirement that each of FR-001 to FR-041 has a passing row, a row recorded as not observed with its reason, or a document (scenario-matrix.md §12), and put the table into the record with the prompt checklist of verification-record.md §2 item 19
- [X] T060 Comment on issue #5 with the remote half: RV01, RV02, RD05, RD07, RG09 as observed; RV04 not observed; it stays open unless the maintainer closes it
- [X] T061 [P] Comment on #8 (the prototype keeps one shared profile per pairing; no proof the device checks was specified; what the gateway asserts and the device cannot check) and on #35 (ContextForge was not rechecked; a device-initiated link of our own carried the content of 2026-07-28 tool calls; whether that answers the issue is the maintainer's call). Both stay open
- [X] T062 [P] Comment on #43 (pairing stores the identifier the owner gives; nothing ties it to the service's), #48 (both prototype programs are unsupported off Unix for the same reason), #9 (the gateway's tool list varies by the credential presented, which the revision allows), #53 (the connector holds no connection between requests) and #36 (the gateway has no rate limit)
- [X] T063 File NI-1 (give the core a paired origin and a remote profile, and let the audit record say a call was remote; until then the remote profile is a second service instance), after checking that no open issue covers it
- [X] T064 [P] File NI-2 (let the owner, and a paired link, read the supported operations and the current OS permission from the service; relates to #69 and #83), after the same check
- [X] T065 [P] File NI-3 (the caller's hop: TLS, an authorization server and audience-bound tokens in place of a static bearer secret over plain HTTP)
- [X] T066 [P] File NI-4 (pairing consent, pairing status and link status through the owner's interface, and a protected channel for the offer; relates to #56)
- [X] T067 [P] File NI-5 (storage, rotation and expiry of the device's and the gateway's keys)
- [X] T068 [P] File NI-6 (owner decision: is a gateway that reads every argument and result acceptable, or is protection between caller and device required first; relates to #8)
- [X] T069 [P] File NI-7 (owner decision: with the prototype's evidence, do F1 and the remote recommendation move from `revise`, and is federation built into the program or kept beside it)
- [X] T070 File an issue for every finding of the run that is not covered above (an SDK type that changed a reply; a product behaviour that differed from its contract; a leg that could not run a row), after the same check
- [X] T071 Put every issue number filed or commented on into the record's "Issues" section and replace each NI key in the record, the READMEs and module documentation with its number. Search the tree for inline deferral markers and record the command and its empty result
- [X] T072 Final check before hand-off: the gates pass; `git status --short` lists only files the rules allow; the root `Cargo.lock` digest equals T001's; every task of Phases 1 to 11 is checked or reported in the record as skipped with its reason; the record's first paragraph says federation is not built in the product and the verdict is `revise`
- [X] T073 Write the hand-off report the prompt asks for: changed files, commands run, actual results, skipped checks (RV04; #35's recheck; rows not run on other platforms; nothing with a real client or a second machine), and the next decision (NI-6, NI-7, #8)

**Checkpoint**: everything this run can show locally is in the record.

---

**Issues filed**: NI-1 #90, NI-2 #91, NI-3 #92, NI-4 #93, NI-5 #94, NI-6 #95, NI-7 #96; findings #89 (a waiting request is not closed when its caller goes) and #97 (the `stopped` line). Commented: #5, #8, #9, #27, #35, #36, #43, #48, #53.

---

## Phase 12: After the pull request exists — CI, fixed forward, and per-platform results

**These are the last tasks of the feature. They need the pull request and a finished CI run; the
session that owns git opens the pull request.**

- [X] T074 After the pull request exists and CI has run: read the result of the `lint` job, the `msrv` job and each of the six `test` legs, for the root, `experiments/mcp` and `experiments/remote`. If a job failed on something this feature caused (a lint of the newer clippy; the TLS library's native code not building on a macOS leg; a listener refused on a hosted runner; the Windows stubs or RS07 not compiling or failing), fix it forward within the rules above and the pre-authorized corrections of plan.md ("The first CI run is a measurement"), and record what failed and what changed. If a row cannot run on a hosted leg, record the leg and the cause and report the row as not observed there; never remove or weaken it. Repeat until the run is green or the remaining red is shown not to be caused by this change
- [X] T075 From the final green run, fill the per-platform table and the CI columns of `docs/verification/remote.md` with the run's URL: clippy and test counts per leg for `experiments/remote`; which rows ran on each leg and which were not selected there and why (Windows: RS07 and RS08 only); that the root's tests and `experiments/mcp` were unchanged in count. State in the record that these results are CI's, with the run named, that they say nothing about a real client, a real network, Apple Mail or Outlook, and that the federation verdict is unchanged

**Checkpoint**: everything this run can show is in the record, with the CI run named. Federation remains not built in the product.

---

## Dependencies & Execution Order

- **Phase 1** first; T003 to T006 can run together after T002.
- **Phase 2** blocks everything: T008 to T010 (tests) → T011 → T012 → T013, T014 → T015, T016.
- **Phase 3 (US3)** needs Phase 2. T017, T018 → T019 → T020 → T021, T022 → T023 → T024 → T025.
- **Phase 4 (US2)** needs Phase 3 (a paired connector). T026 → T027, T028 → T029 → T030 → T031 → T032.
- **Phase 5 (US1)** needs Phases 3 and 4. T033 → T034, T035, T036 → T037 → T038 → T039 → T040.
- **Phase 6 (US4)**, **Phase 7 (US7)**, **Phase 8 (US5)** and **Phase 9 (US6)** each need Phase 5 and are independent of one another.
- **Phase 10 (US8)** needs Phases 3 to 9. T051 → T052; T053 → T054, T055 → T056.
- **Phase 11** needs Phase 10. The issue tasks need the record's findings.
- **Phase 12** needs the pull request. T074 → T075.

Within every phase: tests first and seen failing, then the implementation, then the breakages.

## Parallel Opportunities

- Phase 1: T004, T005, T006.
- Phase 2: T008, T009, T010; then T013, T014.
- Phase 3: T017, T018.
- Phase 5: T035, T036 beside T034.
- Phases 6 to 9 after Phase 5, by different people in different test files (`devices.rs` is shared by Phases 6 and 8: one author in order).
- Phase 10: T054, T055.
- Phase 11: the comments and the new issues.

## Implementation Strategy

1. **The pure parts first** (Phase 2): the codec on every platform, identities, state.
2. **Pairing** (Phase 3), then **the device against a hostile gateway** (Phase 4): the half of the pass condition that is about the device is settled before our own gateway exists.
3. **MVP** (Phase 5): the real gateway; parity. Stop and validate with `cargo test --manifest-path experiments/remote/Cargo.toml --locked --test parity --test hostile_gateway --test narrowing`.
4. **The other stories** (Phases 6 to 9), each a test file.
5. **The record and the documents** (Phase 10), then Phase 11.
6. **Phase 12** after the pull request: the first time the experiment builds on macOS and the stubs run on Windows.
7. **Stop.** Whether F1 moves from `revise` is the maintainer's decision; the prototype does not make it.

## Notes

- 75 tasks: 7 setup, 9 foundational, 9 for US3, 7 for US2, 8 for US1, 3 for US4, 2 for US7, 3 for US5, 2 for US6, 6 for US8, 17 for evidence and issues, 2 after the pull request.
- The prompt's sentences map to: a cloud MCP client over Streamable HTTP — T033, T037, RQ; the device initiates an outbound authenticated connection — T012, T024, RP06, RS01; established libraries — the rules, T012; separate processes — the harness; who can see arguments and results — contracts/visibility-and-trust.md, T053; no public listener, no live credentials — RS01, the rules; pair with explicit owner consent — RP01, RP02; show the supported commands and current OS permissions — RP01, RP15, RP16 (the permission is "not reported": NI-2); route a typed request — T029, T037; a trusted gateway may narrow — RN; every request passes the device's current policy and local approval flow — RQ04 to RQ06, RV; bind identity and target device to the authenticated connection — RD01, RD02, RG05; request IDs, deadlines, cancellation, disconnection — RG06 to RG09, RC, RD07; same fixture query locally and remotely — RQ; second device — RD01; retired pairing — RD04, RD05; repeated request — RD10, RG07; revoked local grant — RV01, RV02; offline device — RD06; reconnection — RD08; no cross-device results, stale execution or duplicate reads — RD01, RD07, RG09, RD10; local mode usable while the gateway is down — RL; remaining trust and blockers — T053.
- Every requirement of spec.md is mapped to its rows in contracts/scenario-matrix.md §12; T059 turns that table into observed results.
- Nothing in this file is done until it has been observed. A checked box means the task's check was run and seen to pass, on the platform the record names.
- An analysis pass over spec, plan and tasks (2026-12-26) found and fixed: the spec still assumed the Windows legs build the TLS library (they compile stubs; the risk is on macOS); FR-001 allowed fewer root changes than the plan makes (CI, dependency updates, documentation); FR-013 described a fingerprint comparison where the design pins the offered certificate; FR-022 called a bad time to live a refusal where the protocol closes the link; FR-002 and FR-003 had no row (RS11 added); the trust table cited rows that the matrix numbers differently; the enrolment answer did not cover a duplicate device identifier. Left as stated, not fixable in this run: RV04 cannot be observed from outside the service (readiness NI-1); the constitution says user-visible changes are noted in `CHANGELOG.md` while `AGENTS.md` and release-please forbid editing it, which is older than this feature and is the maintainer's to reconcile; the prerequisite is only partly met (#35's recheck was not done).
