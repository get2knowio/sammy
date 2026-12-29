# Tasks: HTTP Access

**Input**: Design documents from `specs/012-http-access/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md) (R-V1 to R-V6), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: required. The constitution (Principle VI) asks for an automated test of every
access-control requirement, including each refusal, and the spec asks that the checks be shown
able to fail (FR-060). Tests are written first and seen to fail for the right reason before the
code that makes them pass.

**What this run can show**: Linux x86_64, here. Linux aarch64, macOS and Windows only through CI,
after a pull request exists. **Nothing about a real agent, a private network or a second
device, on any platform.** A task that cannot be done in a run says so and stays unchecked.

**Pull requests**: Phases 1 to 5 are **PR 1** (the first pull request). Phases 6 to 10 are
**PR 2**. Phase 11 is the parent session's. Phases 12 to 15 are follow-on work, one pull request
each, never part of PR 1 or PR 2.

**Issues already filed (2026-12-28)**: #111 to #119. No task files them again.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1 to US8)
- Every task names the files it changes

## Path Conventions

- The product: `src/`, `crates/`, tests in `tests/`
- The HTTP program, a workspace of its own: `http/`
- Earlier prototypes, each a workspace: `experiments/mcp/`, `experiments/remote/`
- Evidence: `docs/verification/`

## Rules for every task

- Synthetic data and loopback addresses only. Never a personal inbox, a real account, a real agent or a live credential.
- Never claim an unobserved pass. Report observed, documented and untested results separately, per platform.
- The device makes the final access decision. `crates/sammy-core` keeps zero dependencies and learns nothing of HTTP, tokens, MCP or a network.
- The root `Cargo.toml` and `Cargo.lock` gain no package. Network code and the SDK exist only under `http/`.
- No `unsafe`, no `unwrap` in runtime paths. No shell, generic script, send, delete or attachment tool. No tool is added.
- Platform code behind target configuration, chosen in one file per program. Every platform keeps building.
- No token, part of one, header value, address or other caller text in any answer, record, diagnostic or test output.
- No existing test is skipped, disabled or weakened. A changed assertion is listed in contracts/document-corrections.md §1.
- Work left out becomes a GitHub issue (REST), never a note in code. `CHANGELOG.md` is not edited.
- Words: "HTTP access point", "the HTTP program". "Gateway" only for spec 009's relay.
- Every phase ends with its gates green. A phase that cannot end green stops and says why.

---

## Phase 1: Setup (PR 1)

- [X] T001 Read plan.md, the nine contracts and research R-V1 to R-V6; confirm the file:line table of plan.md "What exists" against the working tree and correct any line that moved, in `specs/012-http-access/plan.md`
- [X] T002 Run the gates of plan.md on the untouched tree (root, `experiments/mcp`, `experiments/remote`) and write the starting results into a new `docs/verification/http-access.md` (commit, host, toolchain, what passed)
- [X] T003 [P] Add the channel-protocol test client `tests/harness/remote.rs` (frame writer and reader of contracts/remote-endpoint.md §2 and §3; no product code) and name it in `tests/harness/mod.rs`

**Checkpoint**: gates green; nothing of the product changed.

---

## Phase 2: Foundational — the core and the policy document (PR 1)

**Purpose**: the second origin and profile. Blocks every story.

### Tests first

- [X] T004 [P] [US3] Unit tests in `crates/sammy-core/src/caller.rs` and `crates/sammy-core/src/engine.rs` for PR01 to PR07 and PR10 to PR12 (contracts/policy-remote-profile.md): a remote caller is decided only by remote rules, a local caller only by local rules, default deny, deny first, no ceiling on a remote read, `mail.send` denied for both; seen to fail to compile or fail
- [X] T005 [P] [US3] `tests/policy_file.rs`: the optional `remote` member loads; each strict refusal of it (repeated key, unknown member, wrong type, repeated rule id across lists) (PR09, PR10); seen to fail
- [X] T006 [P] [US3] New `tests/remote_policy.rs`: PR08, a document without `remote` gives byte-equal answers and audit records for local calls as on the commit before this feature (expected bytes committed as fixtures); seen to pass before any change and kept passing

### Implementation

- [X] T007 [US3] `crates/sammy-core/src/caller.rs`: `Origin::RemoteEndpoint`, `VerifiedCaller::remote_endpoint()`, `Profile::Remote`, `profile()`; update the `compile_fail` doctest so that neither constructor can be reached without the endpoint
- [X] T008 [US3] `crates/sammy-core/src/policy.rs`: `PolicyDraft.remote_rules`, a rule list per profile in `Policy`, ids unique across both, the 256 bound across both
- [X] T009 [US3] `crates/sammy-core/src/engine.rs`: `visible_operations`, `granted()` and `resolve()` take the rule list of the caller's profile; the match on the profile stays exhaustive (line 1283)
- [X] T010 [US3] `src/policy_file.rs`: read the optional `remote` object into `remote_rules`; document it in the policy file's documentation with the five statements of FR-027a
- [X] T011 Gates for the root workspace, and `cargo +1.85 check --workspace --all-targets --locked`; confirm `crates/sammy-core/Cargo.toml` has no dependency

**Checkpoint**: the engine can decide a remote caller; nothing can yet create one outside tests.

---

## Phase 3: User Stories 1, 2 and 5 — clients, tokens, the remote endpoint (PR 1)

**Goal**: an owner registers a client; a request with its token on the remote endpoint is decided as a remote call; nothing else gets in; a revoked client is out.

**Independent Test**: `tests/remote_endpoint.rs` and `tests/clients.rs` through `tests/harness/remote.rs`, with no HTTP anywhere.

### Tests first

- [X] T012 [P] [US1] New `tests/sha256.rs`: the published vectors (empty, `abc`, the 448-bit and 896-bit messages, one million `a`) (CT12); seen to fail
- [X] T013 [P] [US1] New `tests/clients.rs`: CT01, CT02, CT03, CT06, CT07, CT08, CT09 (contracts/clients-and-tokens.md §6); seen to fail
- [X] T014 [P] [US2] New `tests/remote_endpoint.rs`: RE01, RE02, RE03, RE06, RE07, RE09 with the provider's own count (contracts/remote-endpoint.md §8); seen to fail
- [X] T015 [P] [US5] `tests/clients.rs`: CT04, CT05, CT10, CT11; seen to fail
- [X] T016 [P] [US1] `tests/owner_console.rs`: the three commands typed and shown, the token line shown once, each refusal word; seen to fail
- [X] T017 [P] [US2] `tests/independence.rs`: change `only_the_endpoint_declares_a_caller_verified` to "exactly one `local_endpoint` and exactly one `remote_endpoint` in `src/`, both in `endpoint/mod.rs`" (FR-075); record the change in contracts/document-corrections.md §1; seen to fail

### Implementation

- [X] T018 [US1] New `src/sha256.rs` (FIPS 180-4, safe Rust, std only) and `pub mod sha256` in `src/lib.rs`
- [X] T019 [US1] `src/endpoint/unix.rs`: `private_replace()` (new owner-only file in the same directory, then rename), with the checks of `private_new`
- [X] T020 [US1] New `src/clients.rs`: names, the strict loader and writer of the clients file (data-model.md §3), the table, token making (32 random bytes, `sammy1-` and hex), `verify(token)` comparing every entry in constant time
- [X] T021 [US1] `src/audit.rs`: `Actor::Remote(name)` written `remote-<name>`; events `client_registered`, `client_revoked`; reasons `registered`, `client_revoked`, `unknown_credential`; keep every existing record byte-equal (T006)
- [X] T022 [US1] `src/service.rs`: `CallerTag` carries the client's name for a remote call; `OwnerPort::client_add`, `client_list`, `client_revoke`; the shown request names the client
- [X] T023 [US1] `src/control.rs` and `src/owner.rs`: `client add|list|revoke`, their replies and refusal words, the pending line with `remote-<name>` (contracts/clients-and-tokens.md §1, §2)
- [X] T024 [US2] `src/endpoint/mod.rs`: `serve_remote()`: its own listener and `MAX_REMOTE_CONNECTIONS`, the frame reader with its bounds, the six steps of contracts/remote-endpoint.md §4, the one call of `VerifiedCaller::remote_endpoint()`, the answer words
- [X] T025 [US1] `src/cli.rs` and `src/main.rs`: `serve --http-endpoint <path>`; the clients file at `<path>.clients`; exit 69 on Windows with nothing created (RE08); the usage line; change the expected line in `tests/release_claims.rs` (VO01, VF01) and record it in contracts/document-corrections.md §1
- [X] T026 [US5] `src/service.rs` and `src/approvals.rs`: `client revoke` closes that client's waiting requests with `client_revoked` / `abandoned` within one step of the wait, and no other client's
- [X] T027 [P] [US2] `tests/executable.rs` or a new `tests/remote_executable.rs`: RE07 and RE08 through the real program; the existing `revoke` stops a remote call too (FR-029)
- [X] T028 Gates for the root workspace, the 1.85 check, and whole-workspace clippy for `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`

**Checkpoint**: US1, US2 and US5 hold at the remote endpoint. No program listens on a network.

---

## Phase 4: User Stories 3, 4 and 6 at the remote endpoint — records, departure, limits (PR 1)

### Tests first

- [X] T029 [P] [US3] `tests/audit_log.rs`: RA01, RA02; the fourteenth member `count` only on the two counted events; every existing record still thirteen members
- [X] T030 [P] [US4] `tests/remote_endpoint.rs`: RE05, RD01 (200 races), RD02; the owner's line shows the client (FR-034)
- [X] T031 [P] [US6] New `tests/remote_limits.rs`: RE04, RL01, RL02, RL03, RL04, each while a local search through `sammy bridge` succeeds

### Implementation

- [X] T032 [US4] `src/endpoint/mod.rs`: the remote connection's reading side as the request's `Presence` (reuse or generalize `Incoming`); a look before asking, every step, and after an approval, as spec 011
- [X] T033 [US6] New `src/limits.rs`: per-client calls per minute, waiting at once, asked per minute; the answer words `limit` and `busy`
- [X] T034 [US6] `src/audit.rs` and `src/limits.rs`: events `credentials_refused` and `limit_reached`, reasons `rate_limit`, `waiting_limit`, `connection_limit`, the `count` member, written at the first and at the minute's end
- [X] T035 [US3] Amend the audit contract of the earlier spec that defines the record (`specs/006-approvals-revocation-audit/contracts/audit-log.md`) with the new caller form, events, reasons and the `count` member, marked as changed by spec 012

### The checks can fail (contracts/scenario-matrix.md §3)

- [X] T036 [US2] Breakages B1, B14: make each change, see the named row fail, undo; record both runs in `docs/verification/http-access.md`
- [X] T037 [US3] Breakages B3, B4: the same
- [X] T038 [US4] Breakages B8, B9: the same
- [X] T039 [US6] Breakages B10, B11: the same

**Checkpoint**: every service-side requirement is shown without HTTP.

---

## Phase 5: Documents and record for PR 1

- [X] T040 [P] [US7] `SECURITY.md`, `README.md`, `AGENTS.md`: the PR 1 wording of contracts/document-corrections.md §1 (the service can accept remote callers through a private socket; no HTTP program exists yet; a hash of each client token is kept); the five statements of FR-027a where the remote rules are described
- [X] T041 [P] [US7] `docs/verification/readiness.md`: reword C25 for the stored hash; add C44, C45 and the rows of Phases 2 to 4; `tests/release_claims.rs`: VH01 named as a row of the existing test, and VH08 (with the option the service's sockets are all `AF_UNIX`; without it no second socket)
- [X] T042 [US7] Breakage B15: add a package to the root manifest, see VH01 fail, undo; record
- [X] T043 `docs/verification/http-access.md`: what PR 1 shows, per platform; what it does not
- [X] T044 The whole gate list of plan.md for the root and both experiments; `cargo test --release --locked --test release_claims`
- [X] T044a The security review of PR 1: findings fixed with tests, contracts corrected where the code was right; recorded in `docs/verification/http-access.md` §9

**Checkpoint — PR 1 can be opened.** The parent session commits and opens it.

---

## Phase 6: The HTTP program — foundation (PR 2)

**Purpose**: the workspace, the strict reading shared by both paths, a listener that refuses everything.

- [X] T045 New `http/Cargo.toml`, `http/Cargo.lock`, `http/src/main.rs`, `cli.rs`, `diag.rs`, `unsupported.rs` (contracts/ci-and-layout.md §1); root `Cargo.toml` `exclude` gains `"http"`; confirm the root `Cargo.lock` is byte-equal (CL01)
- [X] T046 [P] `http/tests/harness/` (`build.rs` building the root `sammy` as `experiments/remote/e2e/src/build.rs` does, `world.rs` starting both programs on port 0, `raw_http.rs` a raw-socket client) — *Done as one `http/tests/harness/mod.rs` (it builds `sammy` with `cargo build` when first used) and `differences.rs`, not the three files named.*
- [X] T047 [P] [US7] New `http/tests/structure.rs`: CL03, CL04, CL05, HT01; and `http/tests/unsupported.rs`: HU01 — *Written after the code. HU01 was cross-compiled, not run.*
- [X] T048 `tests/mcp_protocol.rs`: tests for a new `sammy::mcp::preflight` giving, for every row of the parity table, the finding of contracts/http-surface.md §3; seen to fail
- [X] T049 `src/mcp/mod.rs`: `pub fn preflight(bytes) -> Finding` extracted from `request()`; `handle_line_watching` calls it first, so the stdio path runs the same code; every existing MCP test still passes unchanged
- [X] T050 [US1] `http/tests/limits.rs` and a start test: the start rows of contracts/http-surface.md §1 (loopback only, `0.0.0.0` and names refused, port 0, the listening line, exit codes); seen to fail — *Start tests are in `http/tests/start.rs`. Written after the code, not first; B13 shows the loopback test can fail.*
- [X] T051 [US1] `http/src/cli.rs` and `http/src/listen.rs`: arguments, the loopback rule as one function, the accept loop (`hyper` `http1::Builder` with a timer, the header time, `keep_alive(false)`, the header bound, the connection bound)
- [X] T052 Gates for `http/` (fmt, clippy, test) and the root

**Checkpoint**: `sammy-http` starts on loopback and answers nothing useful.

---

## Phase 7: User Stories 1, 2 and 3 over HTTP — the gate, the handler, parity (PR 2)

### Tests first

- [X] T053 [P] [US2] `http/tests/credentials.rs`: HC01 (VH06); `http/tests/browser.rs`: HB01, HB02 (VH07); seen to fail — *Written after the code, not first; seen to fail later against a stub gate (http-access.md §12.5).*
- [X] T054 [P] [US1] `http/tests/parity.rs`: HP01, HP02, HP06 with the 23 search and 15 read cases of the root fixtures `mail/cases.json` and `mail/read-cases.json`, as `experiments/remote/e2e/tests/parity.rs` reads them; seen to fail — *As T053; HP06 checks data only.*
- [X] T055 [P] [US2] `http/tests/refusals.rs`: HP03 (all 21 kinds), HP04, HP05; the list of differences as data; seen to fail — *As T053.*
- [X] T056 [P] [US3] `http/tests/policy.rs`: HO01, HO02, HF01; seen to fail — *As T053.*
- [X] T057 [P] [US2] `http/tests/hostile.rs`: HH01, with the net count read after every case; seen to fail — *As T053.*

### Implementation

- [X] T058 [US2] `http/src/answer.rs`: every constant answer and status of contracts/http-surface.md §2 and §3; no function there takes caller text
- [X] T059 [US2] `http/src/gate.rs`: G1 to G8 as a tower layer, with the counters by kind — *The gate is a plain function, not a `tower` layer.*
- [X] T060 [US2] `http/src/gate.rs`: G9 to G11 (`sammy::mcp::preflight` on the bytes as sent, the header-against-body compare, the id rule); the bytes and the token placed in the request's extensions
- [X] T061 [US1] `http/src/channel.rs`: the frame of contracts/remote-endpoint.md over a Unix stream; closing on drop
- [X] T062 [US1] `http/src/handler.rs`: the `ServerHandler` for `discover`, `list_tools`, `call_tool`: raw bytes and token from the extensions, the frame, the service's reply turned into the SDK's result or error; never the SDK's parsed arguments; select on the request's cancellation token and drop the channel
- [X] T063 [US2] `http/src/gate.rs` and `http/src/main.rs`: the safety net (contracts/http-surface.md §4); the SDK's settings of §9; no `tracing` subscriber
- [X] T064 [P] [US1] `http/tests/sdk_client.rs`: HS01 with the SDK's own client
- [X] T065 Gates for `http/` and the root

### The checks can fail

- [X] T066 [US2] Breakages B2, B5, B6, B7, B12: make each change, see the named row fail, undo; record
- [X] T067 [US1] Breakage B13: the same

**Checkpoint**: US1, US2, US3 hold over HTTP; parity holds with six listed differences.

---

## Phase 8: User Stories 4, 5 and 6 over HTTP (PR 2)

- [X] T068 [P] [US4] `http/tests/departure.rs`: HD01, HD02, HD03
- [X] T069 [P] [US5] `http/tests/revocation.rs`: HR01, HR02
- [X] T070 [P] [US6] `http/tests/limits.rs`: HL01, HL02, one test per row of the limits table of plan.md
- [X] T071 [US6] `http/src/gate.rs`: the body time; `http/src/answer.rs`: `limit` → 429, `busy` → 503; anything T068 to T070 show missing
- [X] T072 [P] [US2] `http/tests/privacy.rs`: HV01, HV02 (a canary in every caller-chosen position; every token and every 8-character piece of one)
- [X] T073 Gates for `http/` and the root

**Checkpoint**: every story but US7 and US8 is shown on Linux.

---

## Phase 9: User Story 7 — CI, supply chain, release verification, claims (PR 2)

- [X] T074 [US7] `.github/workflows/ci.yml`: the steps of contracts/ci-and-layout.md §3 (lint, the 1.89 check, the six test legs, the supply-chain job with `EmbarkStudios/cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa # v2.1.5`); confirm the pin again with `git ls-remote https://github.com/EmbarkStudios/cargo-deny-action 'refs/tags/v2.1.5' 'refs/tags/v2.1.5^{}'`
- [X] T075 [P] [US7] New `deny.toml` and `http/deny.toml` (contracts/ci-and-layout.md §4)
- [X] T076 [P] [US7] `.github/dependabot.yml`: the `/http` entry; `release-please-config.json`: `http/Cargo.toml` and the six jsonpath entries for `http/Cargo.lock`
- [X] T077 [US7] `tests/release_claims.rs`: VH02, VH03, each with its list of spellings it must catch; the two-`PROGRAM`-constants rule scans `http/src` too
- [X] T078 [P] [US7] `http/tests/sockets.rs`: VH04, VH05 (Linux; a visible non-selection elsewhere)
- [X] T079 [US7] Breakage B16: add `TcpStream::connect` to `http/src`, see VH02 fail, undo; record
- [X] T080 [US7] `SECURITY.md`, `README.md`, `AGENTS.md`, `http/README.md`: the final wording of contracts/document-corrections.md §1, the five statements of FR-027a in each of the three places, who is served and who is not (FR-054), what is not noticed (FR-039), every limit and its value (FR-042), the dependency cost in the words of C46
- [X] T081 [US7] `docs/verification/readiness.md`: C42, C43, C46, C47 and rows VH02 to VH07; `docs/verification/readiness.sh` runs the `http/` suite
- [X] T082 [US7] Read every sentence about listening, connecting and stored secrets in the three documents and note beside each, in `docs/verification/http-access.md`, the row that backs it or "documented" / "unverified" (SC-012)
- [X] T083 [US7] If spec 013 has merged: add the `sammy-http` line to its allowed-sockets table, its checker constant and its record, with a trace case, in one commit with VC11 and SECURITY.md (contracts/release-verification.md §4). If it has not: comment on its pull request or branch issue with that line. Say which was done — *Spec 013 had merged: line, checker, record, cases TC22 to TC25 added; the runtime row is `vh05_…` on a second trace. Not committed.*

**Checkpoint**: the claims are true and each is backed or labelled.

---

## Phase 10: User Story 8 and the record (PR 2)

- [X] T084 [US8] `http/src/cli.rs` and `http/src/gate.rs`: `--host <name[:port]>` entries in G4; `http/tests/browser.rs`: a listed name is accepted, an unlisted one refused; `http/README.md`: a forwarder section that names no product as observed
- [X] T085 [US8] `docs/verification/http-access.md`: the manual checklist of quickstart.md §6, every step "not observed" (FR-062, SC-013)
- [X] T086 `docs/verification/http-access.md`: the final record of contracts/release-verification.md §6: commit, hosts, commands, parity counts, each limit and its test, the package count and declared minimum Rust, observed / documented / unverified per platform
- [X] T087 Search every document changed by this feature for a statement that a real agent, private network or second device was observed; there must be none (SC-013)
- [X] T088 The whole gate list of plan.md, with `http` in the loop, the 1.89 check, and cross clippy for `http/` on both other targets — *Run on Linux x86_64 on an uncommitted tree; CI not run.*
- [ ] T089 Comment by REST on #102, #90, #9, #36, #53, #106, #107, #101 and #27 with what this feature settles and leaves (contracts/document-corrections.md §3); the body ends with a blank line, `---`, and the generated-by line

**Checkpoint — PR 2 can be opened.**

---

## Phase 11: The parent session

- [X] T090 The readiness run on a clean commit of PR 2 (`docs/verification/readiness.sh`), its transcript committed *(Done by the parent session; recorded in `docs/verification/http-access.md` §18.)*
- [X] T091 After each pull request exists: the six CI legs, the 1.89 check and the supply-chain job, per platform, written into `docs/verification/http-access.md` as CI results; CL07 and CL08 stop being "unverified" only then *(Done by the parent session; recorded in `docs/verification/http-access.md` §19.)*
- [ ] T092 The pull request text carries the sentence on the constitution (FR-055) and the list of changed assertions

---

## Phase 12: Follow-on — #116 token expiry and "last used" (its own pull request)

Needs PR 1 merged only: it changes the service and the console, not the HTTP program, so it can land beside PR 2. Design: contracts/follow-on.md §3. Default per question Q1, option (a), unless the maintainer answers otherwise.

- [X] T093 [P] `tests/clients.rs`: schema 2 read and written; a schema-1 file still loads and is not rewritten by reading; `expires=` bounds; an expired token is refused like an unknown one with the reason `credential_expired`; a waiting request of an expiring client closes; `client list` shows `expires_at` and `last_used`; seen to fail
- [X] T094 `src/clients.rs`: schema 2 with optional `expires_at`; `last_used` in memory
- [X] T095 `src/control.rs`, `src/owner.rs`, `src/service.rs`: `client add <name> expires=<days>`; the list's two new columns; the close on expiry
- [X] T096 `src/audit.rs`: the reason `credential_expired`, counted
- [X] T097 `SECURITY.md`, `README.md`, `http/README.md`, `docs/verification/http-access.md`: expiry and what "last used" does and does not show (not kept across a restart)
- [X] T098 A breakage: the expiry check removed, the expired-token test fails; gates; comment on #116

## Phase 13: Follow-on — #114 a profile per client (its own pull request)

Needs Phase 12 (schema 2). Touches the core: reviewed as such.

- [ ] T099 [P] Tests in `crates/sammy-core/src/engine.rs` and `tests/remote_policy.rs`: named profiles under `remote.profiles`; a client with a profile is decided by it alone; a client whose profile is undefined is denied everything; a client without one uses `remote.rules`; `tools/list` per profile; seen to fail
- [ ] T100 `crates/sammy-core/src/caller.rs`, `policy.rs`, `engine.rs`: a named remote profile; the core still knows no client
- [ ] T101 `src/policy_file.rs`, `src/clients.rs`, `src/control.rs`, `src/owner.rs`, `src/endpoint/mod.rs`: `remote.profiles`; `profile` in the client record; `client add <name> profile=<name>`; the profile passed with the caller; the pending line shows it
- [ ] T102 `http/tests/policy.rs`: two clients, two profiles, over HTTP; a breakage (a client given another's profile) fails it
- [ ] T103 Documents, the policy file's documentation, the record; gates; comment on #114, #9 and #90

## Phase 14: Follow-on — #117 an allow-list of browser origins (its own pull request)

Build only after quickstart.md §6 step 6 has been done by hand, or the maintainer answers Q2 with (a).

- [ ] T104 [P] `http/tests/browser.rs`: a listed origin passes; an unlisted one, `null` and a near miss (other port, other scheme, a suffix) are 403; the permission probe from a listed origin gets that origin and nothing wider; no wildcard is accepted at start; seen to fail
- [ ] T105 `http/src/cli.rs`, `http/src/gate.rs`, `http/src/answer.rs`: `--allow-origin`, G3 with the list, the probe answer
- [ ] T106 `SECURITY.md`, `http/README.md`, the record; a breakage (the compare made a prefix match) fails the near-miss test; gates; comment on #117

## Phase 15: Follow-on — design tasks that wait on a question

Each produces a spec, not code, after the maintainer answers (contracts/follow-on.md §4).

- [ ] T107 #113 and #112 together: after Q3 and Q4 are answered, write `specs/NNN-*/spec.md` for binding beyond loopback and TLS; until then nothing is built
- [ ] T108 #115: after Q5 and a hands-on look at one private network's forwarder with synthetic mail, write its spec
- [ ] T109 #118: after quickstart.md §6 steps 4 and 5 are recorded and Q6 is answered, write its spec, with a parity table for the older revision on both paths
- [ ] T110 #111: when the separate research reports, check its needs against the hooks of contracts/follow-on.md §5 and say which hook was not enough

---

## Dependencies

- Phase 2 blocks everything. Phase 3 needs Phase 2. Phase 4 needs Phase 3. Phase 5 needs 2 to 4.
- Phase 6 needs PR 1's code (the remote endpoint) but not its merge. Phase 7 needs Phase 6. Phase 8 needs Phase 7. Phase 9 needs 6 to 8. Phase 10 needs everything before it.
- Phase 11 needs a commit and a pull request. Phase 12 needs PR 1 merged; Phases 13 to 15 need PR 2 merged; 13 needs 12.
- Within a phase: tests before the code that passes them; T049 before T060; T024 before T032; T061 before T062; T059 before T060 before T063.

## Parallel Opportunities

- T004 to T006; T012 to T017; T029 to T031; T053 to T057; T068 to T070 and T072; T075, T076, T078.
- Phase 9's CI and document tasks beside Phase 8.

## Implementation Strategy

1. **First pull request**: Phases 1 to 5. Everything that decides, no listener, no new package.
2. **Second pull request**: Phases 6 to 10. The HTTP program and the claims.
3. Hand back to the parent session for commits and Phase 11.
4. Follow-on, in the order of contracts/follow-on.md §1: Phase 12, the manual checklist, Phase 13, Phase 14; Phase 15 only after the maintainer's answers.

## Notes

- 110 tasks: 92 for the first version (T090 to T092 are the parent session's), 18 follow-on.
- CL07 (cargo-deny) and CL08 (Rust 1.89) cannot be observed locally; they are CI results (T091).
- VH04, VH05 and VH08 are Linux only; macOS is "not observed" for them.
- If the SDK is found to answer something by itself that the gate cannot stop, **stop and report**; FR-064 to FR-071 are not weakened.
