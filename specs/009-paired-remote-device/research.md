# Research: Prototype a Paired Remote Device

**Feature**: `specs/009-paired-remote-device` | **Date**: 2026-12-26 (UTC) | **Spec**: [spec.md](./spec.md)

Labels: **observed** (seen in this run, with the command), **documented** (a named file or source
says so), **inferred** (reasoning from what was read), **untested** (a design statement nothing
has checked). Nothing of the prototype exists yet, so every statement about its behaviour is
**untested** unless it says "observed (spike)".

The owner was not available. Each decision below was made on the owner's behalf with the most
defensible option; the ones that are really the owner's are listed again in "Decisions made on
the owner's behalf" and "Open questions for the owner" at the end.

## What was read

| Source | What it settled |
| --- | --- |
| `AGENTS.md`, `README.md`, `SECURITY.md`, `.specify/memory/constitution.md` | the hard rules; "Federation is opt-in"; the product "makes no network connection" |
| `docs/decisions/01-trust.md` §9, §10, §13 (F1) | F1 verdict `revise`, its seven required changes, and the evidence that would change it |
| `docs/decisions/03-mcp.md` §12 to §16 | remote recommendation `revise`; "SP-009 may proceed … as a prototype against a small broker we own"; responsibilities table; failure table |
| `src/cli.rs`, `src/bridge.rs`, `src/service.rs`, `src/mcp/mod.rs`, `src/control.rs`, `src/owner.rs`, `src/endpoint/` | the three commands and their options; the bridge copies bytes and decides nothing; one request line in, one reply line out at revision 2026-07-28; at most 16 connections; the owner's endpoint and key |
| `crates/sammy-core/src/caller.rs`, `policy.rs`, `host.rs`, `device.rs` | one origin (`LocalEndpoint`), one profile (`Profile::Local`); a policy whose `profile` is not `local` is refused (`PolicyDefect::UnknownProfile`); `OsPermission` is an input the host supplies and nothing exposes |
| `specs/005-…/contracts/`, `specs/006-…/contracts/` (`owner-interface.md`, `audit-log.md`) | the owner's protocol (`hello 1 <key>`, `approve`, `deny`, `revoke`, `reload`); `sammy: serving`; `sammy: stopped provider_calls=<n>`; the audit record's closed members |
| `experiments/mcp/` (manifests, `mock/src/server.rs`, `probe/tests/sammy_local.rs`, README) | the precedent: a nested workspace with its own lock file and `rmcp` pinned at `=3.17.0`; a test there builds the root `sammy` executable with `cargo build --manifest-path <root>` and drives it |
| `tests/release_claims.rs`, `tests/readiness/`, `tests/workspace_layout.rs`, `docs/verification/readiness.md`, `specs/010-…/contracts/` | VF01 pins the usage line; VC05 pins "no networking name in any product source, no unknown locked package"; VC09 samples the sockets of a running service; VK13 scans `experiments/` for the seeded strings; rule 3 gives FED `revise` while every non-pinning VF row is `not built` |
| `.github/workflows/ci.yml`, `.github/dependabot.yml` | CI runs fmt, clippy and tests for the root and for `experiments/mcp` on six legs; MSRV 1.85 covers the root workspace only |
| Issues #5, #8, #9, #35, #43, #48 with comments; the open issue list (read 2026-12-26) | the remote half of #5 is this spec's; #8 "specifies and tests a proof … or keeps the shared profile"; #35 asks which revision a device link carries; #43 asks whether pairing uses the device identifier; #48 keeps Windows unsupported |
| `rmcp` 3.17.0 sources in the local registry (`src/transport/streamable_http_server/tower.rs`, `tests/test_stateless_http_server_requests.rs`, `tests/test_streamable_http_disconnect_cancel.rs`) | the Streamable HTTP server and client exist behind features; requests at 2026-07-28 are always served statelessly; the HTTP request's parts reach the handler; the SDK has its own test that a dropped stateless request cancels the handler |

## R1. The prerequisite: partly met; build a prototype and change no verdict

**Decision.** Record the prerequisite as **partly met** and build only an opt-in prototype.

**Findings.**

- Decision 01 gives F1 `revise`, defined there as "the approach stays but the named changes are
  required". It is not `proceed`. Its "evidence that would change it" to `proceed` is "a
  prototype on synthetic data showing replayed, expired and post-revocation requests refused, a
  gateway unable to widen access, and local work with the gateway down" (documented, 01 §13).
- Decision 03 gives the remote path `revise` and says "Let SP-009 proceed only as a
  synthetic-data prototype against a small broker we own. Do not build a remote production path
  on anything read here" (documented, 03 §1 and §15). One of its conditions, "ContextForge is
  rechecked first (#35)", is **not met**: nothing ran ContextForge, and this feature does not.
- Spec 006 is merged; its checks pass in CI on Linux and macOS (documented,
  `docs/verification/approvals.md` and `readiness.md` §19). On Windows the served path is
  unsupported (#48).
- Neither decision has been accepted or changed by the maintainer (documented: 03 §17 "Next
  decision for the maintainer"; readiness.md §29).

**Why "partly" and not "met".** The prompt says "viable federation findings". `revise` with a
prototype explicitly allowed is viable for prototyping. It is not a finding that federation may
be shipped.

**Why "partly" and not "failed".** Both decisions name this prototype as the next step. Treating
the prerequisite as failed would stop the one piece of work that can move the verdict.

**Consequence.** The prompt's rule, "if a prerequisite fails, record the gap and continue only
independent checks", is applied to the part that is not met: the ContextForge recheck is recorded
as a gap (#35, commented, left open); the choice "extend a gateway or own a broker" is settled
only for the prototype (own a small one, as 03 recommends). Nothing here claims federation is
supported, and decisions 01 and 03 are not edited.

**Rejected.** *Treat as met and add `sammy gateway` to the product*: contradicts 03 ("do not
build a remote production path") and breaks three blocking release rows by design. *Treat as
failed and write a paper design only*: the prompt's deliverable is a prototype with integration
tests, and both decisions ask for one.

## R2. Where the code lives: a nested experiment workspace, `experiments/remote/`

**Decision.** A new Cargo workspace `experiments/remote/` with its own `Cargo.lock`, excluded
from the root workspace. Four packages: `link` (the protocol), `gateway`, `device` (the
connector) and `e2e` (the integration tests). The `sammy` program is not changed.

**Reasoning.**

- The release-claims suite pins three things a product change would break: VF01 (the usage line
  names `serve`, `bridge`, `owner` and no other command), VC05 (no product source names the
  network; the root lock holds sixteen known packages), VC09 (a running service holds only local
  sockets). `SECURITY.md` says Sammy "makes no network connection". A gateway or a link inside
  the product would make all four false at once, for a path two decisions say must not ship.
- `experiments/mcp/` is the precedent for exactly this: code that needs `rmcp`, `tokio` and a
  large dependency tree, kept apart "so the shipped package gains no dependency" (documented,
  its README).
- The connector does not need to be inside the service. `sammy bridge` is the documented way any
  MCP client reaches the service; a connector that launches it is, to the service, one more local
  client. So every remote call is decided by the real engine, with the real approval registry and
  the real audit log, at the time of the call. That is the property the prompt asks to prove
  ("every request still passes the device's current policy and local approval flow"), and it is
  proved about the product, not about a copy of it.
- The constitution's dependency direction is kept: transport at the edge depends on the product,
  never the reverse.

**What this costs, said plainly.** The device cannot tell a remote call from a local one: to the
service the connector is `local-<n>` on the shared local profile. R3 deals with that. The audit
record of a remote call says `local-<n>`. A product integration would need a verified origin for
a paired link in the core (`VerifiedCaller`, `Profile`), which is a production blocker (R15).

**Root changes, all of them.** One entry in the root manifest's `exclude` list; one assertion in
`tests/workspace_layout.rs`; CI and dependabot entries (R13); documentation.

**Rejected.** *A feature flag in the root package*: `--all-features` is what CI and the release
suite build, so the flag would be on wherever it matters. *A fifth workspace member*: it would
enter the root lock file and VC05. *A copy of the engine inside the experiment*: it would prove
nothing about the product.

## R3. The remote profile: a second service instance the owner starts for the pairing

**Decision.** Remote calls are served by their own `sammy serve`, started by the owner with its
own `--endpoint`, `--policy`, `--control` and `--audit`. The connector is given that endpoint.

**Reasoning.** Decision 01's first required change is "one remote profile per paired gateway,
deny by default", "separate from the local profile, and empty (deny) until the owner grants
something on the device". The core has one profile and refuses a policy document that names
another (observed in the source: `policy.rs` `UnknownProfile`). Without touching the core, the
only separation available is a separate deciding process with its own policy document. That gives
what the requirement is for: what the owner grants locally is not thereby granted remotely; the
remote grant starts empty because the owner has to write its policy file; revoking one does not
touch the other; each has its own audit log and its own owner console.

**Limits, said plainly.**

- The policy document of the remote instance says `"profile": "local"`, because nothing else
  loads. The name is wrong for what it holds.
- Any local process of the owner's account can also connect to the remote instance's endpoint
  (decision 01, L2: all local callers share what an endpoint serves). The separation protects the
  local grants from the gateway. It does not hide the remote grants from local processes.
- The parity test (R10) uses this to its advantage: the local path and the remote path are
  compared on the **same** instance.
- Nothing stops an owner from pointing the connector at their everyday local service. The
  connector's pairing display says which endpoint it will serve; it cannot know what else uses it.

**Rejected.** *Attach the connector to the owner's one local service*: remote callers would get
the local profile, which decision 01 forbids. *Add `Profile::Remote` to the core now*: a product
change to a zero-dependency core for a path under `revise`; it is the right production design and
is filed as an issue.

## R4. The device link: TLS 1.3 with certificates on both sides, then one JSON object per line

**Decision.** The device opens a TCP connection to the gateway's link address and both sides run
TLS 1.3 (`rustls` through `tokio-rustls`). Each side has a key pair and a self-signed certificate
made on its own machine by `rcgen`. Each side's trust store holds exactly the other's
certificate. After the handshake the link carries UTF-8 lines, one JSON object each, bounded in
size. Details: [contracts/link-protocol.md](./contracts/link-protocol.md).

**Reasoning.**

- Decision 01 asks that "the device signs a gateway challenge with its own key, and checks the
  gateway's pinned certificate". TLS client authentication is that: the device signs the
  handshake transcript, which contains the gateway's fresh random, with its private key, and the
  handshake fails unless the gateway's certificate is the one the device holds. Doing it inside
  TLS means no nonce, signature or comparison is written by hand ("use established transport and
  identity libraries").
- Pinning by trust store, not by a custom verifier: a self-signed end-entity certificate added to
  a `RootCertStore` is accepted only if the peer presents that certificate and proves possession
  of its key. This uses the library's ordinary verifier. No `dangerous()` API is needed.
- Decision 03 §12: "a custom transport over a byte stream SHOULD reuse the stdio framing and
  message rules". Lines of JSON are that framing, and it is what the product's own endpoint
  speaks.
- One connection, opened outward, satisfies "the device MUST NOT need a public listening port".

**Observed (spike, 2026-12-26, Linux x86_64, rustc 1.101.0; throwaway code outside the
repository, not committed).** With `rmcp` 3.17.0, `axum` 0.8.9, `tokio` 1.55.0, `tokio-rustls`
0.26.6, `rustls` 0.23.49 (provider `aws-lc-rs` 1.20.0), `rcgen` 0.14.12:

| Checked | Result |
| --- | --- |
| An `rmcp` Streamable HTTP server and a TLS link acceptor in one process, each on `127.0.0.1:0` | both served |
| A paired device (its certificate in the gateway's store) connects with client authentication | accepted; the gateway reads the peer certificate and its SHA-256 equals the registered one |
| A device with another self-signed certificate | refused by the gateway (`invalid peer certificate`); the device sees a fatal alert on its first read, not in `connect` |
| A device whose trust store holds a different gateway certificate | the device fails the handshake before sending anything |
| Client authentication optional, device presents no certificate | accepted with no peer certificate (the enrolment case, R5) |
| A client verifier built from an empty trust store | the builder returns an error: with no pairing the gateway must use "no client authentication" |
| A tool call from an `rmcp` Streamable HTTP client at 2026-07-28 forwarded over the link and back | the client received `structuredContent`, `isError`, `content` and `resultType` as the device end sent them |
| The `Authorization` header in the handler | readable from `http::request::Parts` in the request's extensions |
| No link | the handler returned a JSON-RPC error with a code of its own, and the client received it |

Two things follow for the design. A device is not "connected" when `connect` returns: it is
connected when it has read the gateway's `welcome`. And the `ring` provider of `rustls` is marked
deprecated in 0.23.46 and later (observed: a compiler warning, which `-D warnings` makes an
error), so the provider is `aws-lc-rs`.

**Not verified.** Anything on macOS or Windows; the middleware that answers `401`; cancellation
of the handler when the HTTP client goes away (the SDK has a test of its own for it, read and not
run); `Tool` and `ListToolsResult` deserialized from the service's own listing; behaviour under
`rust-version` 1.89.

**Rejected.** *WebSocket over TLS*: a second framing and library for nothing the line framing
lacks. *HTTP/2 or gRPC from device to gateway*: more machinery than two message types need.
*MCP's own Streamable HTTP client on the device, polling the gateway*: the device would be an MCP
client of the gateway, which inverts who serves whom and needs server-to-client requests that
2026-07-28 stateless mode refuses (documented in the SDK's own test). *A hand-written
challenge-response over plain TCP*: hand-written cryptography. *A custom certificate verifier
comparing fingerprints*: needs the library's `dangerous` configuration.

## R5. Pairing: an offer from the gateway, consent typed on the device

**Decision.**

1. The gateway operator asks the running gateway for an **offer**: the link address, the
   gateway's certificate, and a one-time code (128 random bits, valid 120 seconds, single use).
2. The owner runs `sammy-remote-device pair` on the device with the offer. Before anything is
   created or sent, it asks the device's service for its tool list (through `sammy bridge`) and
   prints: the gateway's address and certificate fingerprint; the device identifier; the endpoint
   it will serve; the tools listed; the OS permission state (R8); and "the gateway will be able
   to read the arguments and results of every remote call". The owner compares the fingerprint
   with the one the gateway operator shows and types `pair <last eight characters of the
   fingerprint>`.
3. Only then: a key pair and certificate are made on the device and stored in the state directory
   (`0700`; files `0600`), the device connects to the link address with the offered certificate
   as its only trust anchor and **without** a client certificate, and sends `enrol` with the
   code, the device identifier and its new certificate.
4. The gateway checks the code, records the pairing (certificate, identifier, state `active`),
   mints the caller credential, prints it once to the operator and stores only its SHA-256.

**Why consent is on the device.** Decision 01, F1 change 2: "no remote method to write policy,
approve or pair". The device has no listener and the link has no message that creates a pairing,
so a gateway cannot begin one. The code flows gateway → owner → device, which lets the gateway
check that the device enrolling is the one its operator meant; the fingerprint flows the same way
and lets the owner check that the gateway answering is the one they meant.

**Why enrolment is without a client certificate.** The gateway cannot require a certificate it
has not yet been given (observed, R4: an empty trust store cannot build a client verifier). The
enrolment message carries the certificate; possession of its key is proved on every later
connection. Enrolling a certificate one does not hold the key of gains nothing: it can never
connect.

**What is stored.** Device: `device-key.pem`, `device-cert.pem`, `pairing.json` (gateway address,
gateway certificate, device identifier, pairing identifier). Gateway: `gateway-key.pem`,
`gateway-cert.pem`, `pairings.json` (per pairing: identifier, device identifier, device
certificate, SHA-256 of the caller credential, allow-list or none, state).

**Retiring.** At the gateway: the operator's `retire <pairing>`; the record becomes `retired`,
the live link is told and closed, the certificate leaves the trust store, the credential stops
resolving. On the device: `sammy-remote-device unpair` deletes the three files; a running
connector checks that the pairing record exists before each request and before each reconnection.

**Limits, said plainly.** The typed confirmation is read from the command's standard input. The
prototype does not require a terminal, so that tests can drive it, and so does not show that only
a person can consent: any process of the owner's account can run the command and type the line
(decision 01, TM-L, the same limit as the product's key file). The offer travels in a file; the
prototype does not protect it in transit. A production pairing needs the owner's real interface
(#56) and a protected channel for the offer.

**Rejected.** *The device shows a code that is typed at the gateway*: the gateway side would then
complete the pairing, and consent would rest on what the gateway operator types. *Pairing over
the product's owner console*: a product change. *A terminal check that tests bypass with a hidden
option*: an option that turns off the check is exactly what the product's `owner` command
refuses to have.

## R6. Routing and identity: the credential selects the device; the device learns no caller

**Decision.** The gateway mints one random caller credential per pairing (256 bits, shown once).
A remote client sends it as `Authorization: Bearer`. The gateway hashes it and looks up the one
active pairing with that hash; that pairing's live link is the only place the request can go. An
unknown or retired credential is answered `401` before any MCP handling. The link carries no
caller identity.

**Reasoning.** "Bind identity and target device to the authenticated connection" and decision 03
§13 "never pick a device from model input": the device is a function of the credential on the
connection and of nothing in the body. Issue #8's done-condition allows two outcomes; this is the
second: "keeps the shared profile". MCP forbids passing the caller's token on (documented, 01 §9),
so the credential stops at the gateway.

**Consequences.** Two clients holding one credential are indistinguishable to everyone after the
gateway. A client holding two credentials reaches two devices, one per request, never both. The
gateway's statement "this request is for you, device D" is checked by the device against its own
identifier (R7); the statement "this request comes from an authorized caller" is not checkable by
the device at all and is the first item of remaining trust (R11).

**Rejected.** *A device name in the URL path or a header*: caller-supplied text selecting a
device. *One credential for all devices and a `device` argument*: model input selecting a device.
*A per-caller proof the device checks*: #8; nothing read supplies one.

## R7. The request model

**Decision.** [contracts/link-protocol.md](./contracts/link-protocol.md) §4 to §7. In short:

| Element | Rule |
| --- | --- |
| Connection value | 128 random bits, made by the gateway for each link and sent once in `welcome`. Never reused |
| Request identifier | 128 random bits, made by the gateway per request. Unique on the link |
| Target device | the paired device's identifier, repeated in every request and compared by the device with its own |
| Time to live | milliseconds, 1 to 600 000. The device starts its own monotonic timer on receipt. The gateway keeps its own deadline of the same length |
| Typed request | `list`, or `call` with one tool name and one arguments object. The connector writes the MCP message itself, with fixed client metadata and its own message identifier |
| Reply | `result` carrying the service's `result` or `error` member unchanged, or `refused` with a reason code |
| Cancel | `cancel` with the request identifier. The device kills the bridge process of that request and sends nothing more for it |
| Link loss | the device kills every bridge process of that link. The gateway fails every request in flight on it |
| Reconnection | by the device, with a bounded back-off; a new handshake, a new `welcome`, a new connection value. Nothing from the old link is resumed |
| Repeat | a request identifier seen on the link is refused `replayed`. A request with another link's connection value is refused `wrong_connection` |
| Concurrency | at most 4 requests in flight per link; the fifth is refused `busy` |
| Gateway | sends each request once; no retry, no queue, no cache, no second device |

**Why a time to live and not an absolute expiry.** Decision 01 asks for an "expiry checked by the
device". An absolute time needs the two clocks to agree. A duration measured on the device's
monotonic clock needs no agreement and cannot be confused by a clock change.

**What freshness does and does not protect against, said plainly.** TLS already stops a third
party from replaying or altering traffic. The gateway itself needs no replay: it can send a new
request whenever it likes, within what the remote instance's policy allows. So the connection
value, the identifier and the time to live do not constrain a hostile gateway. They exist so that
a **correct** gateway, a restart, a reconnection or a bug cannot cause a stale or repeated
execution, and so that tests can show it. A hostile gateway is constrained only by the device's
policy and the owner's approval (R11).

**"Duplicate read".** Two POSTs from a client are two calls: each gets its own request
identifier, its own decision, its own audit record, and for a read its own approval. What must
not happen is one client request producing two provider calls. The gateway therefore never
resends, and the device refuses a repeated identifier. A repeated `mail.read` cannot reuse an
approval: the product binds one approval to one waiting request.

**How a call is stopped.** Each request has its own `sammy bridge` child. Killing it closes that
connection to the service; the product closes a waiting request whose caller has gone and serves
it to nobody (documented, spec 006 FR-026). A provider read already in progress finishes inside
the service and its result has nowhere to go. After the bridge has answered, the connector checks
once more that the request is not cancelled, has time left, is on the link it arrived on, and
that the pairing record still exists, and only then sends the result.

**Rejected.** *One long-lived bridge per link*: one slow call would block the others and a cancel
could not be delivered by closing a connection. *Connecting to the socket directly*: works on
Unix, but `sammy bridge` is the supported entry and reports "unsupported" itself where there is
no served path. *Carrying the raw MCP message over the link* (03 §12 sketches this): the gateway
would choose the method, identifiers and client metadata; a typed request gives it less to choose
and is what the prompt asks ("route a typed request"). The reply is carried verbatim, which is
what parity needs.

## R8. Supported commands and OS permissions

**Decision.** The **device description** is: device identifier, platform (`<os>-<arch>` from the
compiler's constants), the tool names its service lists at that moment, the MCP revision, and
`os_permission`. It is shown to the owner before consent (R5), sent in `hello` on every
connection, and shown to the gateway operator by `list`. `os_permission` is `not_reported`.

**Reasoning.** The supported commands are whatever the service's `tools/list` returns: asking the
service is the only source that follows the owner's current policy. For the OS permission there
is no source: `HostState::os_permission` is supplied by the host inside the service
(`src/service.rs`, `src/provider.rs` set `Granted`), nothing exposes it, and for the native
providers a missing permission is only discovered at dispatch (#69, #83). Reporting `granted`
would be a guess; the constitution forbids it. A call that meets a missing permission still
returns the product's `permission_required`, unchanged, through the link.

**Follow-up.** An issue: give the owner (and a paired link) a way to read the supported
operations and the current OS permission from the service.

## R9. The caller's hop: Streamable HTTP on loopback, a bearer credential, the SDK's server

**Decision.** The gateway serves MCP with `rmcp`'s Streamable HTTP service behind `axum`, bound
to a loopback address, at revision 2026-07-28 (stateless). A layer in front of it answers `401`
unless the request carries an active pairing's credential. `tools/list` and `tools/call` are
forwarded; `server/discover` is answered by the gateway itself, naming itself. The address given
on the command line must be a loopback address or the gateway refuses to start.

**Reasoning.** "Model a cloud MCP client calling a gateway over Streamable HTTP." The SDK's
transport is the established library and is the one decision 03 measured. Stateless serving fits:
there is no session to bind, each request carries its credential. The SDK validates `Host`
against loopback names by default (documented in its source).

**Gateway-originated failures** are JSON-RPC errors with their own codes and fixed messages, so
that a client can tell them from a device's decision, which always arrives as the service wrote
it: `-32001` device unavailable, `-32002` deadline exceeded, `-32003` device refused (with the
reason code as data). A tool the gateway's allow-list hides is answered exactly as the product
answers an unknown tool (`-32602`, "Unknown tool"), so listing and calling agree.

**Not built, and blockers.** TLS on this hop; an authorization server; audience-bound tokens;
rate limiting; `Origin` policy for browsers. A bearer secret over plain HTTP is acceptable only
because both ends are processes of one test on one machine.

**Known SDK behaviour to watch.** Decision 03 observed that the SDK repeats caller input in some
protocol errors (#26) and logs through `tracing` (#32). In the gateway that text returns to the
caller who sent it; the gateway installs no log subscriber, and RS02 scans its standard error.

## R10. Parity

**Decision.** One service instance on `fixtures/mail/store.json` and `fixtures/mail/bodies.json`.
Every case of `fixtures/mail/cases.json` and `fixtures/mail/read-cases.json`, plus the tool list
and the unknown-tool and direct `mail.send` calls, is made (a) by a local client through
`sammy bridge` and (b) by an `rmcp` Streamable HTTP client through the gateway, the link and the
connector. Compared, as parsed JSON: for a call, `structuredContent`, `isError` and the `content`
text; for a protocol error, `code` and `message`; for the list, each tool's `name`,
`description`, `inputSchema` and `outputSchema`.

**Not compared, and why.** The JSON-RPC `id` (each client chooses its own). `server/discover`
(the gateway answers for itself). Byte order of members (the remote reply passes through the
SDK's types). Message identifiers minted per process, if the fixture's are not stable: the cases
use the fixture's fixed identifiers, so they are compared.

**If the SDK's types drop or change a member**, that is a finding: it is recorded with the member
named, the comparison is not loosened to hide it, and an issue is filed.

## R11. Who can see what; remaining trust in the gateway

Full tables: [contracts/visibility-and-trust.md](./contracts/visibility-and-trust.md). Summary:
the gateway terminates both hops, so it reads every argument, every result, the tool list (which
reveals what the owner granted), the caller credential, and the timing of everything. The device
never sees the caller's credential or name. The remote client's model provider sees whatever the
client gives it. The device's service, the owner console and the audit log are unchanged; the
audit log holds no arguments or results.

Remaining trust in the gateway: that a request was caused by a caller holding the credential;
that it relays replies unaltered and to that caller only; that it honours its own narrowing; that
it retires when asked; that it does not keep or disclose what it reads. None of these is
checkable by the device. What the device does not have to trust: the gateway cannot obtain
anything the remote instance's policy denies, cannot approve, cannot change policy, cannot pair,
and cannot reach the local profile.

## R12. The release-check suite and the readiness record

**Decision.** No check of `tests/release_claims.rs` changes. In `docs/verification/readiness.md`
and `specs/010-release-verification/contracts/` only wording changes, listed in
[contracts/verification-record.md](./contracts/verification-record.md) §5:

| Place | Now | After |
| --- | --- | --- |
| readiness §4 | "Spec 009 (paired remote device): **not built**" | "prototype in `experiments/remote/`, outside the product (`docs/verification/remote.md`); **not built** in the product" |
| readiness §7, Federation | "Not built. VF01 observed that the program has no command for it." | the same two sentences, then: "A prototype outside the product exists (spec 009); its tests are not evidence about the product" |
| VF02 to VF07, note column | "next test: SP-009" | "**not built** in the product; observed in the prototype only: `docs/verification/remote.md`, row <ids>" |
| VF08 | "not built … #8, #35" | unchanged; note adds "the prototype keeps the shared profile" |
| G10 | "federation: not built … SP-009" | "federation: not built in the product; prototype observed (spec 009); next: the maintainer's ruling on F1" |
| verdict-rules §3, FED | Implementation "none" | "none in the product; a prototype outside it (spec 009) that these rules do not count" |
| readiness §26 | — | one new deviation: these wording changes, with the reason |

Outcomes, classes, counts and the cited run do not change: the product's tree is the same, which
the plan shows by comparing it with `main`. The federation verdict stays **`revise`** under rule
3 ("the area has no implementation"), because the area's implementation is the product's.

**Why not move VF rows to `pass`.** `pass` needs "a row of this suite, run against the compiled
release build". The prototype is neither in the suite nor in the release build. Counting it would
make the readiness record say something about the product that was observed about an experiment.

**Why not add the experiment to `readiness.sh`.** The script's output is the record's cited run;
adding a third workspace changes the evidence format (`environment.txt`, `counts.txt`) of spec
010 for a path that is not a release claim. The prototype has its own record and CI steps.

## R13. CI

**Decision.** `.github/workflows/ci.yml` gains, beside each `experiments/mcp` line, the same line
for `experiments/remote`: a cache workspace entry in `lint` and `test`, `cargo fmt … --check` and
`cargo clippy …` in `lint`, `cargo clippy …` and `cargo test …` in `test`. `.github/dependabot.yml`
gains a `cargo` block for `/experiments/remote` copied from the one for `/experiments/mcp`. The
exact lines are in [contracts/ci-and-layout.md](./contracts/ci-and-layout.md). The `msrv` job is
unchanged: it covers the root workspace, and the experiment declares its own `rust-version`.

**Windows.** The served path does not exist there (#48), and the standard library cannot restrict
a key file to the owner there without `unsafe` (the same finding as spec 005 R3). So both
programs answer `unsupported on this platform`, status 69, on targets that are not Unix, and
their network, TLS and MCP dependencies are declared under `[target.'cfg(unix)'.dependencies]`.
On the Windows legs CI compiles and lints the unsupported stubs and the platform-neutral frame
codec, runs the codec's tests, and runs one test per program that observes the unsupported
answer. This also means the Windows legs do not build the TLS library's native code, which
removes an unverified build risk; that is a side effect, not the reason.

**First run is a measurement.** macOS legs build `aws-lc-sys` from source for the first time in
this repository. Pre-authorized corrections, in order, each recorded: (1) fix a lint of the newer
clippy; (2) if a hosted leg refuses a loopback listener, record the leg and the rows as not
observed; (3) if `aws-lc-sys` does not build on a macOS leg, switch that workspace to the `ring`
provider with one `#[expect(deprecated)]` carrying the reason, and file an issue.

## R14. Diagnostics and privacy

Each program writes fixed lines to standard error from a closed set (as `src/diag.rs` does): link
up, link down, a request's outcome class, pairing made, pairing retired, stopped with counts. No
line holds an argument, a result, a tool's arguments, a credential, a code, a key or a path the
operator passed. The caller credential and the offer are written once to the gateway's standard
output, which is the operator's channel, like the owner's display in the product. No type that
can hold an argument, a result, a credential or a key derives `Debug` with its contents. A test
scans the captured standard error of both programs for the fixture's subjects, search texts and
every secret of the run.

## R15. Blockers to production

Recorded in full in the verification record (section 15). Filed during implementation: #89 (a
waiting request is not closed when its caller goes), #90 (3, 12), #91 (OS permission), #92 (5),
#93 (4), #94 (9), #95 (6), #96 (1), #97 (the `stopped` line).

1. No verdict to build it: F1 and the remote path are `revise` (maintainer).
2. The device cannot verify the remote caller (#8).
3. No remote profile or paired origin in the core; the remote grant is a second process (new issue).
4. Pairing consent is a typed line, not the owner's interface; no pairing or link status there (#56; new issue).
5. The caller's hop has no TLS and no authorization server; credentials are static bearer secrets (new issue).
6. The gateway reads everything; no end-to-end protection of results (new issue, with #8).
7. Windows has no served path (#48).
8. The device identifier is the owner's word; nothing ties the pairing's identifier to the service's (#43).
9. Keys are plain files; no rotation, no hardware or keychain storage, no expiry (new issue).
10. No rate limit, quota or abuse control at the gateway (#36); idle connections (#53).
11. The ContextForge recheck was not done (#35).
12. The audit log does not distinguish a remote call (follows from 3).
13. Never run with a real MCP client (#51, #34) or on a real network.

## R16. Toolchain and dependencies

`rust-version = "1.89"` for the experiment, as `experiments/mcp` has (`rmcp` 3.17.0 declares
1.88). Edition 2024. `unsafe_code = "forbid"`, `clippy::unwrap_used = "warn"`, as the other
workspaces. Direct dependencies, all from crates.io, all in the experiment's own lock file:

| Crate | Version resolved in the spike | For |
| --- | --- | --- |
| `rmcp` | `=3.17.0` (pinned exactly, as `experiments/mcp`) | Streamable HTTP server (gateway); Streamable HTTP client (tests only) |
| `axum` | 0.8.9 | the HTTP listener and the credential layer |
| `tokio` | 1.55.0 | runtime, TCP, child processes, timers |
| `tokio-rustls`, `rustls` | 0.26.6, 0.23.49 (`aws-lc-rs`) | TLS 1.3 on the link; the provider's random source for codes and credentials |
| `rcgen` | 0.14.12 | key pairs and self-signed certificates |
| `sha2` | 0.10.9 | fingerprints and credential hashes |
| `serde_json` | 1 | frames |

The spike's lock file held 198 packages, most of them from the SDK's HTTP client used by the
tests. They are in the experiment's lock file only.

## Decisions made on the owner's behalf

1. The prerequisite is "partly met" and a prototype is what may be built (R1).
2. The prototype lives in `experiments/remote/`; the product is untouched (R2).
3. A second service instance stands in for the remote profile (R3).
4. TLS with exchanged self-signed certificates is the link's identity; no certificate authority (R4).
5. Consent is a typed confirmation on the device; it is not shown to be the owner's alone (R5).
6. One credential per pairing selects the device; the shared remote profile is kept (#8) (R6).
7. A relative time to live, a connection value and a request identifier are the freshness rules (R7).
8. The OS permission is shown as "not reported" (R8).
9. The caller's hop is plain HTTP on loopback with a bearer secret (R9).
10. The release record changes in wording only and the federation verdict stays `revise` (R12).
11. CI gains the experiment's lint and test steps; both programs are unsupported off Unix (R13).
12. ContextForge is not rechecked (#35).

## Open questions for the owner

These are architecture-level and are not settled by a prototype:

1. Does the evidence, once observed, move F1 and the remote recommendation from `revise` to `proceed`, and if so, is federation built into the product or kept as a separate program?
2. Is a gateway that reads every argument and result acceptable (decision 01's `stop` condition), or is end-to-end protection between caller and device required first (#8)?
3. Should the core gain a paired origin and a remote profile, or should "a separate service instance per pairing" become the product's model?
4. Who operates a gateway: the owner, or a third party? The trust table differs.
5. Own a broker, or extend an existing gateway (#35)?
