# Implementation Plan: HTTP Access

**Branch**: `012-http-access` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/012-http-access/spec.md`; the maintainer's decisions of 2026-12-28 (`decisions-for-maintainer.md`); the plan-time findings in [research.md](./research.md), R-V1 to R-V6

## Summary

An agent on the owner's own machine or private network reaches Sammy's two tools over MCP's
Streamable HTTP transport, on a loopback address, with a token per client. It is off unless the
owner turns it on. It is built as two changes that meet at one private socket:

1. **The service learns about remote callers, and gains no dependency.** `sammy serve` gets one
   option that opens a second owner-only Unix socket, the **remote endpoint**. A request on it
   carries a client token and the caller's bytes exactly as sent. The service hashes the token
   itself, finds the client, declares the caller a verified **remote** caller, and runs the same
   strict MCP layer and the same policy engine as for a local line, under a second profile,
   `remote`, that is empty unless the owner writes rules into it. Clients are registered, listed
   and revoked at the owner console. Nothing in this half opens a network socket.
2. **A separate program, `sammy-http`, speaks HTTP.** It lives in its own workspace (`http/`)
   with its own lock file, and is built on `rmcp` 3.17.0, `axum` and `tokio`. In front of the
   SDK sits Sammy's own **gate**: it refuses at the HTTP level (verb, path, `Origin`, `Host`,
   credential shape, headers, sizes, times), reads the body **as sent** with the same strict
   code the stdio path uses, and answers every refusal in Sammy's fixed words. Only a well-formed
   request for one of the three methods reaches the SDK, whose handler forwards the bytes as sent
   to the remote endpoint and returns the service's answer. A closed HTTP connection closes the
   socket to the service, which is how spec 011 already learns that a caller has gone.

**What was shown before design** (research R-V2, R-V3): the SDK alone serves five kinds of request
the stdio path refuses, including the repeated argument key of #27, and answers `ping` by
itself. With a gate in front and the raw bytes forwarded, a throwaway stand-in gave the stdio
answer for every row of the parity table against the real service. **Parity can be met**, with
the differences listed below. This was observed on Linux only.

**What cannot be shown here**: anything about a real agent product, a real private network, a
second machine, macOS or Windows behaviour of the HTTP stack (CI only), or another account.

## Hard invariants

- `crates/sammy-core` gains a second origin and a second profile and **nothing else**: no
  dependency, no word of HTTP, tokens or a network.
- The root `Cargo.lock` names the same 16 packages. `sammy serve`, `sammy bridge` and
  `sammy owner` create only `AF_UNIX` sockets, with or without the new option.
- The service decides. The HTTP program is not trusted by the service: it can only hand over a
  token and bytes, and the service checks both again.
- The token is verified in one place, in the service. The HTTP program never sees the clients
  file.
- Two places may declare a caller verified, both in `src/endpoint/`: the local one and the remote
  one. A test names exactly those two.
- No tool is added. No shell, script, send, delete or attachment tool exists.
- No `unsafe` in Sammy's own code, in either workspace.
- The remote profile has no ceiling the local one lacks (FR-027), and is empty by default.
- Nothing received over HTTP or over the remote endpoint can approve, deny, revoke, reload,
  register or change a setting: those commands exist only on the control socket.
- No answer, record or diagnostic carries a token, part of one, a header value, an address or
  other text the caller chose, beyond what stdio returns.
- Synthetic data and loopback only. Nothing is reported as observed that was not.
- FR-064 to FR-071 are not weakened. A difference from stdio is on the list below or it is a
  failing test.

## Technical Context

**Language/Version**: Rust 2024. Root workspace: minimum 1.85, unchanged. `http/` workspace:
minimum **1.89** (declared by `uuid` 1.30.0 in the SDK's tree; research R-V1).

**Primary Dependencies**: root: `serde`, `serde_json`, unchanged. `http/`: `rmcp` `=3.17.0`
(`server`, `transport-streamable-http-server`), `axum` `=0.8.9` (`http1`, `tokio`), `tokio`,
`hyper` `=1.13.1`, `hyper-util`, `tower`, `serde_json`, and `sammy` by path. All under
`[target.'cfg(unix)'.dependencies]`, as `experiments/remote` does.

**Storage**: one new owner-only file beside the remote endpoint, the **clients file** (names,
registration times, token hashes). The audit file, unchanged in place, gains records.

**Testing**: `cargo test`. Root: unit and integration tests, driving the remote endpoint with a
hand-written client of the channel protocol. `http/`: integration tests that start the real
`sammy serve` and the real `sammy-http` on `127.0.0.1:0`, a raw-socket HTTP client, and the SDK's
own client for one happy path.

**Target Platform**: Linux and macOS serve. Windows builds every program; `sammy serve` with the
new option and `sammy-http` report unsupported (exit 69) and create nothing.

**Project Type**: a CLI and service (root) and a second CLI program (`http/`).

**Performance Goals**: none new. A departure is noticed within 1 s (SC-005); a revocation closes
waiting requests within 1 s (SC-006).

**Constraints**: see the limits table. One request per HTTP connection.

**Scale/Scope**: at most 32 clients, 32 HTTP connections, 32 remote-endpoint connections.

## What exists (commit `b9bd27c`)

| Place | What it is today |
| --- | --- |
| `crates/sammy-core/src/caller.rs:41-44, 52-56, 59-63, 67-72` | `Origin { LocalEndpoint }`, `VerifiedCaller::local_endpoint()`, `profile()`, `Profile { Local }` |
| `crates/sammy-core/src/policy.rs:42, 114, 130-131, 200, 212, 450` | `PolicyDraft.profile`, the check that it is `"local"`, `UnknownProfile` |
| `crates/sammy-core/src/engine.rs:1019-1027, 1051, 1277-1296` | `visible_operations`, `decide`, `granted()` with the exhaustive match on `(policy.profile(), profile)` at 1283-1285 |
| `src/endpoint/mod.rs:103, 144-173, 177-201, 215-321` | 16 local places, the accept loop, `connection()` with the one declaration at :180, `Incoming` |
| `src/endpoint/unix.rs:67-104, 138-144, 169-229` | `open()` (directory 0700, socket 0600), `random_bytes`, `private_new`, `private_append` |
| `src/service.rs:114, 139-144, 311, 545, 628, 685` | `Presence`, `CallerTag(u64)`, `call`, `shown`, `CallerPort`, `OwnerPort` |
| `src/audit.rs:21, 177-195, 202, 242` | 512-byte records, `Actor { Local(n), Owner, Service }`, thirteen members |
| `src/control.rs:19, 22, 100-131, 215` | 256-byte lines, the five commands, the constant-time greeting compare, `"local-{n}"` |
| `src/mcp/mod.rs:42, 45, 146-168, 170-277`; `src/mcp/wire.rs:125-202` | revision, 1 MiB bound, `handle_line_watching`, the strict reading (`pub(crate)`) |
| `src/policy_file.rs` | the strict loader: repeated keys and unknown members refused |
| `tests/independence.rs:41, 78, 112` | six dependencies (seven since `sha2`, 2026-12-29); no network name in `src/`; only `endpoint/` names `local_endpoint` |
| `tests/release_claims.rs:348, 391-442, 470-480, 548-556` | `LOCKED` (16), VC05, the two `PROGRAM` constants, the usage line |
| `experiments/remote/e2e/src/build.rs:36` | a nested workspace building the product with `cargo build`: the pattern `http/` reuses |

## Constitution Check

| Principle | How this plan meets it | Result |
| --- | --- | --- |
| I. The owner decides, on the device | every call is decided by the service's engine; approvals only at the owner console; the HTTP program holds no policy | pass |
| II. Identity only from a verified connection | a remote caller is verified by the service from its token; headers, arguments and names select nothing; the peer address is not identity | pass |
| III. Narrow, typed capabilities | no tool added; same two tools, same strict schemas | pass |
| IV. An independent core, native adapters | the core gains one enum variant twice and a second rule list; no dependency; SDK only in `http/` | pass |
| V. Untrusted data, private data out of logs | no caller text in answers or records; tokens never written; `tracing` has no subscriber | pass |
| VI. Evidence over claims | each property has a loopback test of Sammy's own; breakage tasks; per-platform labels; the manual checklist is "not observed" | pass |
| "the device MUST NOT need a public listening port" | the listener is opt-in, loopback only, and not needed for local use. The constitution is **not** amended (FR-055); the pull request says so | pass |

Re-checked after design: no violation. Complexity Tracking lists two costs that need saying.

## Project Structure

### Documentation (this feature)

```text
specs/012-http-access/
├── plan.md  research.md  data-model.md  quickstart.md  tasks.md
└── contracts/
    ├── remote-endpoint.md        # the channel between sammy-http and the service
    ├── clients-and-tokens.md     # clients file, token, owner commands, audit
    ├── policy-remote-profile.md  # the policy document and the core
    ├── http-surface.md           # what sammy-http answers, the gate, limits, listed differences
    ├── ci-and-layout.md          # workspace, CI, release-please, dependabot, cargo-deny
    ├── release-verification.md   # claims per program, new rows, spec 013
    ├── scenario-matrix.md        # every test row and every breakage
    ├── document-corrections.md   # the sentences that change
    └── follow-on.md              # issues #111 to #119: order, hooks, questions
```

### Source Code (repository root)

```text
crates/sammy-core/src/
├── caller.rs        # Origin::RemoteEndpoint, VerifiedCaller::remote_endpoint(), Profile::Remote
├── policy.rs        # PolicyDraft.remote_rules; Policy keeps a rule list per profile
└── engine.rs        # granted()/resolve() choose the rule list by the caller's profile
src/
├── sha256.rs        # NEW: SHA-256, std only, checked against the published vectors
├── clients.rs       # NEW: the clients file (strict load, atomic owner-only write), names, hashes
├── limits.rs        # NEW: per-client counters and the counted audit records
├── endpoint/mod.rs  # serve_remote(): the second listener, the frame, the second declaration
├── endpoint/unix.rs # private_replace() (temp file and rename)
├── mcp/mod.rs       # pub preflight(): the strict reading as one function, used by both paths
├── service.rs       # CallerTag carries the client; client_add/list/revoke on OwnerPort
├── audit.rs         # Actor::Remote(name); three events; six reasons; the count member
├── control.rs       # client add | client list | client revoke; the pending line names the client
├── owner.rs         # the three commands typed and shown; the token shown once
├── policy_file.rs   # the optional `remote` member
├── cli.rs  main.rs  # serve --http-endpoint <path>
tests/
├── remote_endpoint.rs  remote_policy.rs  clients.rs  remote_limits.rs  sha256.rs
├── harness/remote.rs   # a client of the channel protocol
└── independence.rs  release_claims.rs  owner_console.rs  audit_log.rs  policy_file.rs   # changed
http/                # NEW nested workspace; root Cargo.toml `exclude` gains "http"
├── Cargo.toml  Cargo.lock  deny.toml  README.md
├── src/
│   ├── main.rs  cli.rs  diag.rs  unsupported.rs
│   └── (unix) listen.rs  gate.rs  answer.rs  handler.rs  channel.rs
└── tests/
    ├── harness/ (build.rs, world.rs, raw_http.rs)
    ├── parity.rs  refusals.rs  credentials.rs  browser.rs  hostile.rs  limits.rs
    ├── departure.rs  revocation.rs  policy.rs  privacy.rs  structure.rs  sockets.rs
    ├── sdk_client.rs  unsupported.rs
```

**Structure Decision**: a nested workspace at the top level, named for what it is. It is not
under `experiments/`, because it is product and is released with the product.

## Design notes

### 1. Packaging (FR-049, FR-050, SC-017)

**Decision: a nested workspace `http/` with one package, `sammy-http`, one binary of the same
name, its own `Cargo.lock`, and `rust-version = "1.89"`.**

| Option | Why not |
| --- | --- |
| A member of the root workspace | one lock file for both: the root `Cargo.lock` would name 95 more packages, `LOCKED` and SC-017 fail, and `cargo +1.85 check --workspace` fails on `rmcp` (observed, R-V1) |
| A feature of the `sammy` package | the same lock, and one binary that can listen: the claim could not be made program by program |
| **A nested workspace** (chosen) | the root lock, the 1.85 check and VC05 are untouched; the cost is a second set of CI steps, which `experiments/mcp` and `experiments/remote` already show how to carry |

- `sammy-http` depends on the root package by path (`sammy = { path = ".." }`) for one thing: the
  strict reading (`sammy::mcp::preflight`). Its lock therefore names 101 entries (observed).
- **Name and start.** The program is `sammy-http`. The owner turns HTTP access on with two
  commands, both explicit (FR-003): `sammy serve … --http-endpoint <path>` and
  `sammy-http --listen 127.0.0.1:<port> --service <path> [--host <name>]…`. Without the first,
  `sammy-http` has nothing to connect to and exits 73. Without the second, nothing listens.
  SC-001 counts this as one action, "turn HTTP access on"; quickstart.md shows it as one step
  with two commands.
- **Usage line.** `sammy serve`'s usage line gains `[--http-endpoint <path>]`. VO01 and VF01 pin
  the line: the expected text changes in the same commit, and the change is recorded (FR-061).
  No source of mail and no command is added, which is what those rows protect.
- **release-please.** `http/Cargo.toml` carries `version = "0.5.0" # x-release-please-version`
  and is added to `extra-files`, with `toml` jsonpath entries for `http/Cargo.lock` for
  `sammy-http` and the five `sammy*` packages. A test in `http/tests/structure.rs` fails if the
  two workspaces disagree on the version.
- **CI and dependabot**: contracts/ci-and-layout.md. Lint, test and build steps for
  `http/Cargo.toml` on all six legs; a second minimum-Rust step, `cargo +1.89 check
  --manifest-path http/Cargo.toml --all-targets --locked`; a dependabot entry for `/http`.
- **The spec-010 suite keeps passing and gains rows.** `LOCKED` is not edited. VC05's scan of the
  root sources is not edited. The two-`PROGRAM`-constants rule is not edited and is extended to
  scan `http/src` too, where the count must be zero. New rows: contracts/release-verification.md.

### 2. The channel: the remote endpoint (FR-072 to FR-076)

**How the service tells remote from local (FR-073).** By which listener accepted the connection.
The remote endpoint is a different socket at a different path, served by a different function.
A local client that connects to the local socket cannot arrive there by accident, and nothing an
HTTP caller sends chooses the socket.

**How the service knows the client (FR-074).** Every request on the remote endpoint carries the
token the caller presented. The service computes its SHA-256 and compares, in constant time,
with every stored hash. Sending a hash from the HTTP program was rejected: any process of the
owner's account can read the hash file, so a hash proves nothing; the token does.

**Amended 2026-12-29 (maintainer, 2026-12-29: "Use the sha2 crate"): the hash is the `sha2` package's, behind the same function; see `docs/verification/http-access.md` §17. The paragraph below is the superseded design.**

**No new dependency for the hash.** `src/sha256.rs`: the function as published in FIPS 180-4,
about 90 lines of safe Rust over `u32` arithmetic, tested against the published vectors (empty
input, `abc`, the 448-bit and 896-bit messages, one million `a`). A token is 32 random bytes, so
no slow password hash is needed. See Complexity Tracking.

**The frame** (contracts/remote-endpoint.md). One connection carries one request:

```text
request:  "sammy-remote 1 " <token> " " <decimal length> "\n" <length bytes: the body as sent>
answer:   <word> " " <decimal length> "\n" <length bytes>
```

Length-prefixed, because an HTTP body may contain line feeds and must not be changed to remove
them. The service then gives the bytes to the same `handle_line_watching` a local line goes to.
A body that contains a line feed outside a string is still valid JSON over HTTP; over stdio it
would be two lines. The gate refuses nothing for that: the service's reader takes the whole
frame as one message.

Answer words: `reply` (the MCP reply), `silent` (the strict layer answers nothing: a
notification, a response, an unreadable message), `credential` (no such client), `limit` (a
bound was reached; the body names which), `busy` (no free place).

**Departure (FR-035).** The connection stays open while the answer is pending. Its reading side
is the request's `Presence`: end of input or an error means the caller has gone, exactly as
`Incoming` reports for a local connection (spec 011). `sammy-http` closes the socket when the
SDK cancels the request. Two hops, two bounds: the SDK's token fired about 0 ms after the close
(observed); the service looks every 25 ms.

**Its own places (FR-076, FR-043).** `MAX_REMOTE_CONNECTIONS = 32`, counted apart from the 16.
The socket is opened by the same `open()` as the local one: directory 0700, socket 0600, refused
otherwise.

**The second declaration (FR-075).** `VerifiedCaller::remote_endpoint()` is called in one place,
in `endpoint::serve_remote`, after the hash matched. `tests/independence.rs` changes from "only
`endpoint/` names `local_endpoint`" to: `local_endpoint` occurs exactly once and
`remote_endpoint` exactly once in `src/`, both in `endpoint/mod.rs`, and neither occurs in
`http/src`.

**What changes in the core** (contracts/policy-remote-profile.md):

- `caller.rs`: `Origin::RemoteEndpoint`; `VerifiedCaller::remote_endpoint()`; `Profile::Remote`;
  `profile()` maps each origin to its profile.
- `policy.rs`: `PolicyDraft` gains `remote_rules: Vec<RuleDraft>`; a `Policy` holds the two rule
  lists; rule ids are unique across both; `profile` in the draft still must be `"local"`.
- `engine.rs`: `granted()` and `resolve()` take the rule list of the caller's profile. The
  exhaustive match at 1283 becomes a match on the caller's profile alone, so a third profile
  still fails to compile until someone decides what it gets.
- The policy document gains one optional member, `remote`, an object with one member `rules`. A
  document without it loads as today and denies every remote call (FR-025).

### 3. Clients and tokens (FR-014 to FR-021, FR-031)

- **Commands**, at the owner console only: `client add <name>`, `client list`,
  `client revoke <name>`. A name is `[a-z][a-z0-9-]{0,31}`.
- **The token** is made by the service: 32 bytes from the system's random source (the function
  the key already uses), written as `sammy1-` and 64 lowercase hex digits. It appears once, in
  the control reply to `client add`, and the console prints it once. It is never written to a
  file, a record or a diagnostic.
- **The clients file** is at `<http-endpoint path>.clients`, JSON, read by a strict loader like
  the policy's (repeated keys and unknown members refused), written whole to a new owner-only
  file and renamed into place. Its `schema` is 1. data-model.md gives the members and says how
  schema 2 adds an expiry and a profile name without breaking schema 1 (issues #116, #114).
- **Revocation** takes the client out of the file and the table, and closes that client's
  waiting requests with the reason `client_revoked` within one step of the wait (25 ms).
- **Comparison (FR-021)**: the hash of the presented token is compared with every stored hash,
  each in constant time, without stopping at a match.
- **Audit.** `Actor::Remote(name)` writes `remote-<name>` in the caller member (FR-030). New
  events `client_registered`, `client_revoked`, and two counted events, `credentials_refused`
  and `limit_reached`, written at most once a minute each with a fourteenth member, `count`.
  Existing records keep their thirteen members byte for byte. See Complexity Tracking.

### 4. The HTTP program and parity (FR-045 to FR-048, FR-064 to FR-071)

Order of the gate, each step answering in fixed words and counting itself:

1. verb is `POST`, path is `/mcp` (else 405 / 404, no body);
2. no `Origin` header of any value (403); `Host` equals the listen address or a listed name (403);
3. exactly one `Authorization` header, of the form `Bearer sammy1-<64 hex>` (401 with
   `WWW-Authenticate: Bearer`); a token in the query or the body is never looked for (FR-016);
4. `Content-Type` and `Accept` as the transport requires (415, 406); no `Mcp-Session-Id` (400);
5. the body, within 1 MiB and within the body time (413, 408);
6. **Sammy's strict reading of the bytes as sent** (`sammy::mcp::preflight`): the same function
   the stdio path runs first, so the two cannot drift;
7. the three transport headers equal to the body (`MCP-Protocol-Version`, `Mcp-Method`,
   `Mcp-Name`), compared by the gate, never echoed;
8. an `id` the SDK cannot carry is refused (listed difference D3).

What passes is a well-formed request for `server/discover`, `tools/list` or `tools/call` at
revision 2026-07-28. The SDK routes it to Sammy's `ServerHandler`, which takes the raw bytes and
the token from the request's extensions, sends the frame, and turns the service's reply into the
SDK's result or error. **The SDK's own parse of the arguments is never used.**

**The safety net (FR-068, FR-071).** The gate marks every request it passes; the handler marks
every request it receives. An answer for a passed request that the handler never saw is an SDK
answer of its own: it is replaced by the fixed `-32600` refusal and counted. The hostile suite
asserts the count is zero after every case; a breakage task makes it non-zero.

**SDK settings, as a second line only**: `legacy_session_mode = false`, `json_response = true`,
no keep-alive stream, `enforce_origin_validation()`, the owner's host list,
`with_stateless_protocol_metadata_required(true)`, body bound 1 MiB. Each property is proven by
Sammy's own test with the gate, and the gate's test fails with the gate step removed.

**Listed differences from stdio (FR-067).** These are all of them; the parity test holds the list.

| | Difference | Kind |
| --- | --- | --- |
| D1 | Where stdio answers nothing (P2 unreadable input; an empty body), HTTP answers 400 with `-32700` "Parse error" and no `id` | (b) the transport needs an answer |
| D2 | A notification or a response (P13) gets 202 and no body | (b) the transport defines it |
| D3 | An `id` that is not a string or an integer written plainly within ±(2⁶³−1) is refused over HTTP with `-32600` "Invalid request" and no `id`. Stdio serves `2.0` and 18446744073709551615. The SDK cannot return them unchanged (observed) | (a) narrower |
| D4 | HTTP status codes exist: `-32601` → 404; `-32600`, `-32700`, `-32022`, an envelope `-32602` → 400; everything that reaches a tool → 200 | (b) |
| D5 | Members of a result may be in a different order | (b) serialization; values equal |
| D6 | Refusals that only HTTP has: credential, `Origin`, `Host`, headers, limits | (b) |

**Leaking (FR-070).** Every gate answer is a constant. The service's answers are what stdio
gives. The SDK's error texts never leave, because the gate refuses first and the net replaces the
rest. `tests/privacy.rs` sends a canary in every header, method, name, argument and id position
and searches every answer, the audit file and both programs' stderr.

**If parity could not be met** the task was to stop. It can: 84 of 100 stand-in cases equalled
stdio, the 16 others are header cases the product's gate takes over (D6), one verb, and D3.

### 5. Limits (FR-041 to FR-044)

| Bound | Value | Where | Answer |
| --- | --- | --- | --- |
| HTTP connections at once | 32 | `sammy-http` accept loop | the connection is closed |
| Time to send the headers | 5 s | hyper `header_read_timeout` | closed |
| Time to send the body | 5 s | the gate | 408 |
| Header block | 16 KiB | hyper buffer bound | 431 |
| Body | 1,048,576 bytes, as stdio | the gate, and the service again | 413 with stdio's "Invalid request" (P1) |
| Time to take the answer | 5 s, as the service gives | `sammy-http` | the connection is closed |
| Bytes behind a request that waits | 64 KiB, read only to see the end of input and thrown away | `sammy-http` | the connection is closed |
| Requests per connection | 1 | `keep_alive(false)` | `Connection: close` |
| Remote-endpoint connections at once | 32 | the service | `busy` → 503 |
| Calls per client | 60 a minute | the service | `limit` → 429 |
| Requests waiting for the owner, per client | 2 | the service | `limit` → 429 |
| Requests put before the owner, per client | 6 a minute (SC-008) | the service | `limit` → 429 |
| Clients | 32 | the service | `client add` refused |

A limit answer is HTTP 429 or 503 with the JSON-RPC error `-32010` "Limit reached", which no
policy denial uses (FR-044). Bounds that matter for safety are in the service, because the HTTP
program is not what the service trusts. None of them touches the 16 local places.

**What is not noticed (FR-039)**: a caller that leaves after the last look; a departure hidden by
an intermediary. Each ends at the service's waiting time, and the per-client bounds cap how many.

### 6. Release verification and claims (FR-052, FR-053, SC-009)

The claim is made per program (contracts/release-verification.md, document-corrections.md):

- `sammy serve`, `sammy bridge`, `sammy owner`: make no network connection and open no network
  socket. Unchanged, and still true with `--http-endpoint`, which opens a Unix socket.
- `sammy-http`: listens on the one loopback address the owner gives; connects only to the
  service's Unix socket; resolves no name.
- Stored secrets: no mail credential anywhere. With HTTP access on, the service keeps a hash of
  each client token; the tokens are not stored.

New rows VH01 to VH08: source scan of `http/src` (no `connect`, no name lookup, no `process`, no
`include!`, no `unsafe`; network names allowed there and nowhere else); the `http/` lock pinned as
a fixed list; the root lock unchanged; the listener at the given address and no other socket of
the network (on Linux, from the process's own socket table, as VC09 does); no outward connection;
refusal without a token; refusal of `Origin`; with the option off, no socket at all.

**Spec 013 (not merged; its allowed-sockets table says `AF_UNIX` for every command).**

- *If 013 merges first*: this feature adds one line to its table, for the program `sammy-http`
  ("may create `AF_UNIX` and `AF_INET` stream sockets; may `bind` its listen address; any
  `connect` with a family other than `AF_UNIX` is a finding"), makes the trace judge that program
  too, and changes row VC11, VC05's sentence and SECURITY.md in the same commit, as 013's
  contract requires. The rows for `serve`, `bridge` and `owner` do not change.
- *If this merges first*: VH04 and VH05 stand on the socket-table sample. A task tells 013's
  branch what to add; the line above is written in contracts/release-verification.md for it.

Either way the design keeps 013's central fact: the three existing commands stay `AF_UNIX` only.

### 7. Supply chain (R-S6)

`cargo-deny` in CI, by `EmbarkStudios/cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa
# v2.1.5` (the commit the annotated tag points to; observed with `git ls-remote`), once for the
root and once for `http/`, with `http/deny.toml`: advisories denied; licences allowed by list
(the ones observed in R-V1); sources limited to crates.io; no git dependency. Whether it passes
is unverified until CI runs it. `cargo-audit` was the alternative; `cargo-deny` also checks
licences and sources, which the first review of 95 new packages needs.

### 8. Documents (FR-027a, FR-052, FR-054, FR-055)

contracts/document-corrections.md lists each sentence in SECURITY.md, README.md and AGENTS.md
that changes, the five statements of FR-027a that each of the three places must carry, and the
sentence the pull request carries about the constitution. `CHANGELOG.md` is not edited.

### 9. Tests on loopback (FR-056 to FR-062)

contracts/scenario-matrix.md. In short: parity over both paths for the 23 search and 15 read
cases that `experiments/remote/e2e/tests/parity.rs` reads, and for all 21 refused kinds; the
hostile client; default deny and an allow-rule read with the provider's own count; revocation
mid-wait; departure over HTTP, 200 races; each limit held while a local search succeeds; port 0;
Linux and macOS legs; Windows builds and reports unsupported.

## Phases and pull requests

| PR | Phases of tasks.md | What it delivers | Alone, is it honest? |
| --- | --- | --- | --- |
| **1 (first)** | 1 to 5 | the core's second origin and profile, the policy document's `remote` member, SHA-256, the clients file and owner commands, the remote endpoint, its limits and records, all tested through the channel | yes: no listener, no new package, the option is off by default; the documents say an HTTP program does not exist yet |
| 2 | 6 to 10 | `http/`, the gate, parity, hostile client, limits, CI, cargo-deny, release rows, the reworded claims, the verification record | completes the feature |
| 3 and later | 12 onward | follow-on issues, one PR each (contracts/follow-on.md) | each on its own |

PR 1 is the first slice because everything that decides is in it and none of it needs the SDK.

## Follow-on work (issues #111 to #119)

Order, reasons, what the first version shapes now, and the open questions: contracts/follow-on.md.
In short: **#116** (expiry, last used) and **#114** (a profile per client) and **#117** (origin
allow-list) have tasks and need no further decision; **#113**, **#112**, **#115** and **#118**
each wait on one question for the maintainer; **#119** is a hands-on checklist in quickstart.md;
**#111** is researched elsewhere and the hooks left for it are listed.

## Gates

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo +1.85 check --workspace --all-targets --locked
cargo test --release --locked --test release_claims
cargo clippy --workspace --all-targets --all-features --locked --target aarch64-apple-darwin -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings
for m in experiments/mcp experiments/remote http; do
  cargo fmt --all --manifest-path $m/Cargo.toml -- --check
  cargo clippy --manifest-path $m/Cargo.toml --all-targets --all-features --locked -- -D warnings
  cargo test --manifest-path $m/Cargo.toml --all-features --locked
done
cargo +1.89 check --manifest-path http/Cargo.toml --all-targets --locked
cargo clippy --manifest-path http/Cargo.toml --all-targets --all-features --locked --target aarch64-apple-darwin -- -D warnings
cargo clippy --manifest-path http/Cargo.toml --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings
```

`http` joins the loop in PR 2. Until then the loop is the two experiments.

## Risks

| Risk | What is done |
| --- | --- |
| The SDK changes what it answers by itself in a later release | exact pin; the safety-net count; the parity suite runs on every dependabot pull request |
| The gate and the stdio layer drift | one function, `preflight`, used by both |
| A hand-written hash is wrong (superseded: the hash is `sha2`'s since 2026-12-29) | the published vectors; it guards 256-bit random tokens, not passwords |
| macOS differs (socket options, close detection) | CI legs; departure tests use the service's bound, not the SDK's speed |
| The tree does not build on 1.89 | the CI step; if it fails, the declared minimum is raised and said, never the root's |
| A forwarder hides a close | documented; bounded by the waiting time |
| 95 packages, 56 of them with `unsafe`, none audited | said in SECURITY.md in those words; cargo-deny; the program is separate and opt-in |

## Complexity Tracking

| Cost | Why it is needed | Simpler alternative rejected because |
| --- | --- | --- |
| A hand-written SHA-256 in `src/` (superseded 2026-12-29: the maintainer chose `sha2` and amended SC-017) | FR-018 wants a one-way hash, FR-074 wants the service to check the token itself, and `sammy serve` must keep its dependency list | adding `sha2` to the root lock breaks SC-017; hashing in `sammy-http` breaks FR-074; storing tokens breaks FR-018 |
| A fourteenth audit member, `count`, on two new events | FR-031 and FR-044 want a count per period, and the format has no place for a number | one record per refusal lets a hostile caller fill the log; a count hidden in another member would break that member's grammar |
| A second workspace | the root lock and the 1.85 check must not change | see Packaging |
