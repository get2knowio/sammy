# Research: HTTP Access

**Feature**: `specs/012-http-access` | **Spec**: [spec.md](./spec.md) | **Decisions**: [decisions-for-maintainer.md](./decisions-for-maintainer.md) | **Date**: 2026-12-28

Everything here was produced in a Linux container. **No build and no test was run for this
document, and nothing was run on macOS or Windows.** No program was started, no listener was
opened, no real MCP client and no private network product was used. The code was read at commit
`2aa2c09` (branch `012-http-access`). This document supports a specification and a list of open
decisions; it chooses no design.

**Update, 2026-12-28, later the same day.** The maintainer answered the decisions (spec.md,
"Clarifications"). Section R-S was added for the answer to D12 (the official MCP SDK). Nothing
was built or run for it either; it was written from files of this repository at `2aa2c09`. The
other sections are unchanged and still describe the options as they stood before the answers.

## How to read the labels

| Label | Meaning |
| --- | --- |
| read | Read in this repository's code or documents at `2aa2c09`, at the cited file and line. |
| retrieved | Fetched on 2026-12-28 with `curl` from `raw.githubusercontent.com` at a pinned commit, and read. The file and lines are cited. |
| observed earlier | Recorded as observed in an issue or a verification record of this repository, with its date. Not repeated here. |
| inferred | Reasoned from sources that are read or retrieved. Not stated by any of them. |
| unverified, from familiarity | Recalled from general familiarity. **No source was retrieved for it.** A hypothesis for a test or a manual step, not a fact. |

`modelcontextprotocol.io`, vendor documentation sites and other hosts that the environment's
network policy does not allow were **not fetched and not worked around**. No statement in this
document about what any named agent product requires is verified; where one would be needed, it
is marked.

## What was read

- Issue #102 through the GitHub API on 2026-12-28. It has no comments. Issues #8, #9, #36, #48, #53, #90, #92, #95, #96, #101, #106, #107, the same way.
- `AGENTS.md`, `README.md`, `SECURITY.md`, `.specify/memory/constitution.md`.
- `docs/decisions/01-trust.md` and `03-mcp.md` (source tables and the sections on the remote path).
- `crates/sammy-core/src/caller.rs`, `policy.rs` (the profile check); `src/endpoint/mod.rs`, `src/endpoint/unix.rs`, `src/service.rs`, `src/approvals.rs`, `src/mcp/mod.rs`, `src/bridge.rs`, `src/cli.rs`, `src/audit.rs`, `src/control.rs`; `Cargo.toml`, `Cargo.lock`; the test names of `tests/independence.rs` and the VC05 comment in `tests/release_claims.rs`.
- `experiments/remote/gateway/Cargo.toml`, `src/mcp.rs`, `src/cli.rs`; `experiments/remote/Cargo.toml` and lock file (package count only).
- `docs/verification/remote.md` (sections 3, 6, 7, 15), `docs/verification/readiness.md` (rows C25, VC05, VC09, G12, D1), `specs/009-paired-remote-device/research.md` (R9, dependencies), `specs/011-no-orphaned-work/spec.md`.
- The MCP sources and the Tailscale sources listed under R-M and R-T.

## R-C. What the code gives today

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| R-C1 | The core knows one origin of a verified caller, `LocalEndpoint`. A `VerifiedCaller` cannot be built from text or from what a caller claims. | `crates/sammy-core/src/caller.rs:41-44`, `:46-56`; the `compile_fail` example at `:28-35` | read |
| R-C2 | There is one profile, `Local`. A policy document whose `profile` is not `"local"` is refused as `unknown_profile`. | `caller.rs:59-63`, `:67-72`; `crates/sammy-core/src/policy.rs:130-131`, `:492` | read |
| R-C3 | Exactly one place outside tests declares a caller verified: the connection loop of the owner-restricted local socket. A test holds that to one file. | `src/endpoint/mod.rs:177-180`; `tests/independence.rs:112` (`only_the_endpoint_declares_a_caller_verified`) | read |
| R-C4 | The service serves at most 16 connections, one thread each, with no read or write timeout. One past the bound is closed without a reply. | `src/endpoint/mod.rs:102-103`, `:144-173` | read; the missing timeout is also #53 |
| R-C5 | An audit record names its caller as `local-<n>` (the connection's ordinal), `owner` or `service`. A record has thirteen members and is at most 512 bytes. `caller_gone` is one of the reason words. | `src/audit.rs:176-195`, `:21`, `:135`, `:238-240` | read |
| R-C6 | The MCP layer is hand-written, answers one revision, `2026-07-28`, and one line per request. It answers `server/discover`, `tools/list`, `tools/call`. `initialize` is answered "unsupported version". A notification is read and ignored. A request line may be at most 1 MiB. | `src/mcp/mod.rs:42`, `:45`, `:162`, `:182-193`, `:219` | read |
| R-C7 | "Caller gone" is asked through one trait, `Presence::gone`, by whoever holds the connection. The socket's implementation looks, without blocking, for the end of the caller's input, up to 65,536 unread bytes. The wait for the owner asks it every 25 ms. | `src/service.rs:113-118`; `src/endpoint/mod.rs:203-206`, `:292-320`; `src/approvals.rs:30`, `:296-320` | read |
| R-C8 | The product has two outside dependencies, `serde` (no derive) and `serde_json`. Its lock file holds 16 packages, 5 of them its own. `unsafe` is forbidden workspace-wide. The declared minimum Rust is 1.85. | `Cargo.toml:21`, `:15`, `:41-46`; `Cargo.lock` (16 `name =` lines) | read |
| R-C9 | The product has no hash function and no dependency that provides one. Its one secret, the owner console's key, is 32 random bytes from `/dev/urandom`, new for each run, written in hexadecimal to a file beside the owner's socket. | `src/endpoint/mod.rs:66-98`; `src/endpoint/unix.rs:137-145`; `README.md:119-120` | read |
| R-C10 | `sammy bridge` connects to the service's socket and copies bytes both ways. It parses nothing and decides nothing; a test lists what its source may name. | `src/bridge.rs:1-7`, `:46-57`; `tests/independence.rs:124`, `:170` | read |
| R-C11 | The wait for the owner is 45 seconds unless `--approval-wait` is given, and at most 600. | `src/cli.rs:17-20` | read |
| R-C12 | The owner console's commands are `list`, `approve`, `deny`, `revoke`, `reload`, after a `hello 1 <key>` greeting. There is no command about clients. | `src/control.rs:78`, `:101-114` | read |
| R-C13 | The sources are held to "no networking name": every use of the word `net` is a finding except the full paths `std::os::unix::net` and `std::net::Shutdown`. A second test forbids runtime, network, process and environment names in the sources. | `tests/release_claims.rs:302-304`; `tests/independence.rs:78`; `docs/verification/readiness.md:277` (VC05), `:904` (D1) | read |
| R-C14 | The release record backs "makes no network connection" (claim C25) with VC05 (static), VC09 (five samples of the sockets of a running service and bridge, Linux only) and one trace made by hand; gap G12 and issue #101 ask for a system-call trace in CI. | `docs/verification/readiness.md:244`, `:281`, `:882`; issue #101 | read |
| R-C15 | SECURITY.md says: "Sammy stores no credentials. It holds no mail password, token or key, and makes no network connection"; it cannot tell clients apart; nothing limits a flood of requests. | `SECURITY.md:108-109`, `:85-86`, `:87-90` | read |
| R-C16 | The constitution says the device "MUST NOT need a public listening port", that identity comes only from a verified connection, and that callers who cannot be told apart share one least-privilege profile or are denied. | `.specify/memory/constitution.md:97-98`, `:21-25` | read |

**What follows for this feature (inferred).**

- A remote origin and a second profile are a change to `sammy-core` and to the policy document, as #90 says. Nothing in the core has to learn about HTTP: an origin and a profile are enough.
- `Presence` is already the seam through which a different kind of connection can say "my caller has gone" (R-C7). An HTTP request's connection can answer it without a change to the approval registry.
- A second edge process that connects to the service's socket has a precedent in the bridge (R-C10). But every connection on that socket is `local` (R-C3), so a front process cannot reuse it as it stands: the service must be able to tell a connection from the HTTP access point from a local client's. How is a plan matter (decision D11).
- A token needs a comparison that does not leak through timing, and, if stored as a hash, a hash function. Neither exists in the product (R-C9).
- The owner console needs new commands (R-C12). The rule that approval comes only from the owner's interface is untouched.
- VC05 and `tests/independence.rs` will fail the moment any source names a TCP listener (R-C13). That is the intended tripwire; the check must be reworded deliberately, as D1 of the readiness record was.

## R-M. What the MCP specification requires

All files were retrieved on 2026-12-28 from
`https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/`,
the commit that decisions 01 and 03 pin. Line numbers are of the retrieved files.

| File (under `docs/`) | Short name |
| --- | --- |
| `specification/2026-07-28/basic/transports/streamable-http.mdx` | HTTP |
| `specification/2026-07-28/basic/patterns/cancellation.mdx` | CANCEL |
| `specification/2026-07-28/basic/authorization/index.mdx` | AUTH |
| `specification/2026-07-28/basic/authorization/security-considerations.mdx` | AUTHSEC |
| `specification/2026-07-28/basic/index.mdx` | BASE |
| `specification/2026-07-28/changelog.mdx` | CHANGES |
| `specification/2026-07-28/server/tools.mdx` | TOOLS |
| `docs/2026-07-28/tutorials/security/security_best_practices.mdx` | BEST |
| `specification/2025-11-25/basic/transports.mdx` | HTTP-2025 |

Not retrieved: the client-registration and authorization-server-discovery pages that AUTH links
to; the OAuth documents and RFCs it cites; the schema. Anything said about those is from AUTH's
own summary of them.

| # | Requirement or statement | Where | Label |
| --- | --- | --- | --- |
| R-M1 | The server provides one HTTP endpoint that accepts `POST`. Every client message is its own `POST`. A request is answered either with one JSON object or with an event stream scoped to that request; the client must accept both. A notification is answered `202` with no body. | HTTP 27-49, 70-91 | retrieved |
| R-M2 | "Servers MUST validate the `Origin` header on all incoming connections to prevent DNS rebinding attacks. If the `Origin` header is present and invalid, servers MUST respond with HTTP 403 Forbidden." "When running locally, servers SHOULD bind only to localhost (127.0.0.1) rather than all network interfaces." "Servers SHOULD implement proper authentication for all connections." | HTTP 56-68 (the same three points in HTTP-2025 78-82) | retrieved |
| R-M3 | Over this transport there is no cancel message: "Closing the SSE response stream MUST be treated by the server as cancellation of that request"; "The server MUST treat a client disconnect as cancellation of that request. No `notifications/cancelled` message is required or expected." The core protocol defines no client-to-server notification over Streamable HTTP in this revision. Senders SHOULD set a timeout on every request and, over HTTP, cancel by closing the response. | HTTP 93-105, 233-240; CANCEL 35-43, 45-57 | retrieved |
| R-M4 | Authorization is OPTIONAL. "Implementations using an HTTP-based transport SHOULD conform to this specification." It is OAuth 2.1: the MCP server MUST publish protected-resource metadata; tokens go in `Authorization: Bearer` on every request and MUST NOT be in the URL; the server MUST check that a token was issued for it as audience, MUST answer `401` for an invalid or expired token, and MUST NOT accept or pass on any other token. `403` is for insufficient scope. | AUTH 16-24, 62-80, 254-271, 301-317, 335-343 | retrieved |
| R-M5 | "All authorization server endpoints MUST be served over HTTPS. All redirect URIs MUST be either `localhost` or use HTTPS." | AUTHSEC 36-43 | retrieved |
| R-M6 | The protocol is stateless in this revision: no `initialize`, no session, no `Mcp-Session-Id`, no `GET` stream, no resumable streams. Each request carries its revision and capabilities, and the same values in headers: `MCP-Protocol-Version`, `Mcp-Method`, and `Mcp-Name` for `tools/call`. A server that processes the body MUST reject a request whose headers are missing or differ from the body, with `400` and error `-32020`. An unknown method is `404` with `-32601`; an unsupported revision is `400`. A server of this revision only SHOULD answer `GET` and `DELETE` with `405` and ignore session headers. | CHANGES 12-30; BASE 182-210; HTTP 244-298, 586-636, 686-693 | retrieved |
| R-M7 | The tool list "MUST NOT vary per-connection … The set MAY vary by the authorization presented on the request". Servers MUST rate limit tool invocations and sanitize tool outputs. | TOOLS 65-67, 794-798 | retrieved |
| R-M8 | For a server meant to run locally: "Use the `stdio` transport to limit access to just the MCP client"; "Restrict access if using an HTTP transport, such as: require an authorization token; use unix domain sockets or other IPC mechanisms with restricted access." | BEST 649-657 | retrieved |
| R-M9 | Long-lived change notifications use a `subscriptions/listen` request whose response stream stays open; servers are encouraged to send comment lines as keep-alives on long streams. The server SHOULD send `X-Accel-Buffering: no` on an event stream. | HTTP 127-155 | retrieved |

**What follows (inferred).**

- The product's MCP layer already speaks the stateless revision (R-C6), so the HTTP form adds headers, status codes and the header-against-body check, not a session layer. An agent that speaks only an older revision sends `initialize` and is told "unsupported version". **Which real agents speak 2026-07-28 is unverified**; no real client has been run (#51).
- A static token per client is within "SHOULD implement proper authentication" (R-M2) and within the best-practice text for local servers (R-M8), and is **not** the OAuth flow that R-M4 says HTTP implementations SHOULD follow. A client that implements only that flow would, on a `401` without protected-resource metadata, have nowhere to go. Whether a given agent lets its user supply a fixed `Authorization` header is unverified for every product.
- Doing OAuth properly needs an authorization server served over HTTPS (R-M5). Sammy has none, and none can be reached from a loopback-only, plain-HTTP listener by a hosted client.
- With a credential on each request, a tool list that differs between HTTP clients has a documented basis (R-M7). Issue #9's doubt concerns lists that differ by local connection, where no authorization is presented.
- R-M3 maps directly onto spec 011's signal: the end of the connection that carried the request. It also means the case of #106 that cannot be handled over stdio today (a cancel message read while a call waits) does not arise over HTTP: there is no such message.
- A read that waits for the owner holds an HTTP response open for up to the approval wait (45 s to 600 s, R-C11). Whether intermediaries cut a silent response in that time is unverified, from familiarity; the specification's keep-alive note (R-M9) is written for exactly that.
- `subscriptions/listen` is not needed for `tools/list` and `tools/call`. The product does not implement it over stdio either (R-C6): it would be answered "method not found".

## R-T. What a private network product gives (one example, from its source)

Retrieved on 2026-12-28 from
`https://raw.githubusercontent.com/tailscale/tailscale/b3c6c81757947c70eb17104a2c5403dfbf3580a5/`
(the head of `main` that day). Only the files and lines cited were read. This is one product, read
from its command-line help text and one function; **nothing was run**, and its documentation site
was not fetched. Other private network products were not looked at.

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| R-T1 | `tailscale serve` shares "a local server securely within your tailnet". Its target can be a port on this machine, a `localhost` URL, or, on Unix-like systems, a Unix domain socket; serving a socket "requires root". | `cmd/tailscale/cli/serve_v2.go:141-157`, `:200-203`, `:549` | retrieved |
| R-T2 | `tailscale funnel` publishes such a server "publicly, open to the entire internet". | `cmd/tailscale/cli/funnel.go:36-37`, `:50`; `serve_v2.go:208-211` | retrieved |
| R-T3 | When it forwards a request from inside the private network, it first removes any incoming `Tailscale-User-Login`, `Tailscale-User-Name` and related headers, then sets them from its own knowledge of who connected. It sets none for a tagged node, and for a request that came through Funnel it sets only `Tailscale-Funnel-Request`. | `ipn/ipnlocal/serve.go:1229-1259` | retrieved |

**What follows (inferred).**

- A loopback-only listener is reachable from the owner's other devices through such a forwarder, with the product's own encryption underneath. Sammy would not bind any address another machine can reach.
- Behind a forwarder, **every** request reaches Sammy from this machine. The peer address says nothing about who called. A credential is needed on every request.
- The identity headers of R-T3 are trustworthy only on connections that really come from the forwarder. Any other program on the machine can connect to the same loopback port and write them. Used alone they are not a verified identity (constitution, R-C16).
- **A hosted agent that calls from a vendor's own machines is not on the owner's private network** and cannot reach a loopback or private-network address. This is a property of private networks, not of one product (inferred; unverified against any product's network arrangements). The product's public mode (R-T2) would make the access point reachable by such an agent, at a public address, through the vendor's infrastructure. Where TLS ends in that mode, and so who can read the traffic, was **not** read and is unverified.
- Whether a forwarder closes its connection to the local server promptly when the remote caller disconnects is unverified. If it does not, spec 011's signal is not seen and the approval wait is the only bound.
- Which `Host` header a forwarder passes to the local server is unverified. A `Host` check must therefore let the owner name the forwarder's host name.

## R-P. What spec 009's prototype learned that carries over

The prototype (`experiments/remote/`) is the parked relay design. It is not part of the program.
Its record is `docs/verification/remote.md`; everything there was observed on Linux x86_64 only,
on 2026-12-26 and 2026-12-27.

| # | Finding | Where | Carries over as |
| --- | --- | --- | --- |
| R-P1 | The device decided last in every row: a hand-written hostile peer did not get past a local denial; nothing arriving remotely could approve, revoke, reload or pair. | `remote.md` §3, §7 (rows RG01–RG04, RP09, RS05) | The same must hold with no relay in between: nothing in an HTTP request approves, revokes, reloads or issues a credential. Tested the same way, with a hand-written hostile client. |
| R-P2 | The same 23 search cases and 15 read cases returned the same fields locally and remotely. | `remote.md` §3 (RQ01–RQ06) | The parity fixtures are reusable: the same cases over stdio and over HTTP, compared. |
| R-P3 | One input was decided differently on the two paths: a repeated argument key, because the SDK's JSON parser keeps the last value (#27). | `remote.md` §3 item 2 | A second parser on the HTTP path can disagree with the product's own. An argument for one MCP implementation behind both paths. |
| R-P4 | The core has no remote profile, so the "remote profile" was a second service instance, and no audit record says a call was remote. | `remote.md` §15 rows 3, 12; #90 | Still true (R-C1, R-C2, R-C5). This feature is where #90 has to be settled. |
| R-P5 | Request identifiers were made unique per link and a replay was refused; each request had a deadline (60 s default, 600 s at most), after which the client got its own error code and the device was told to stop. | `specs/009-paired-remote-device/contracts/link-protocol.md:80-89`, `:156`; `experiments/remote/gateway/src/cli.rs:13-16`; `mcp.rs:34`, `:131-139` | Request identifiers and replay protection belonged to the relay's link; with no link there is nothing to replay between two of Sammy's own parts. The deadline idea carries over as the approval wait plus limits on how long a request may take to arrive. Whether a caller-visible "deadline exceeded" is distinct from a denial is a plan matter. |
| R-P6 | The caller's hop was plain HTTP on loopback with a static bearer secret, 64 hexadecimal characters, checked before anything else; a missing or wrong one got `401` with `WWW-Authenticate: Bearer`. The address had to be a loopback address or the program refused to start. | `experiments/remote/gateway/src/mcp.rs:64-97`; `cli.rs:48-53` | The same shape is the smallest option for this feature (decisions D2, D4). The record calls it acceptable "only because both ends are processes of one test on one machine" (`specs/009-…/research.md:363-365`); inside a private network's tunnel that reasoning has to be made again, not assumed. |
| R-P7 | The stack was `rmcp` `=3.17.0` (Streamable HTTP server feature) behind `axum` 0.8 on `tokio`, configured stateless with JSON answers. The SDK checks `Host` against loopback names by default (documented in its source, per the 009 research). The experiment's lock file holds 203 packages and needs Rust 1.89. The SDK repeats caller input in some protocol errors (#26) and logs through `tracing` (#32). | `experiments/remote/gateway/Cargo.toml:10-15`; `mcp.rs:50-53`; `experiments/remote/Cargo.toml:8`; `experiments/remote/Cargo.lock` (203 `name =` lines); `specs/009-…/research.md:344-368` | The cost of that option is known in outline (decision D12 C). The 203 includes the TLS link, certificate generation and a test client, so it overstates a server-only build; a server-only count was not made. |
| R-P8 | Not built in the prototype, and named as blockers: TLS on the caller's hop, an authorization server, audience-bound tokens, rate limiting, an `Origin` policy. | `specs/009-…/research.md:362-365`; `remote.md` §15 rows 5, 10 | Each is a decision here (D2, D5, D6, D14). |
| R-P9 | The relay read every argument and result (#95) and could make calls of its own. | `remote.md` §6, §7 | With a listener on the device and a private network underneath, Sammy defines no such party. A forwarder run by the private network product on the owner's own machine sees the plaintext HTTP on loopback; a public mode would add the vendor's infrastructure (R-T, unverified). |

## R-E. What spec 011 changed, and what "caller gone" could mean over HTTP

**What 011 changed (read; observed on Linux on 2026-12-27 per its record).** A request waiting
for the owner is closed when its caller's input ends or its connection fails. It leaves the
owner's list; `approve` or `deny` then answers `not_pending`; nothing is read; the audit record
says `caller_gone` and `abandoned`. The check is made before the owner is asked, every 25 ms
while the request waits, and once more after an approval and before the read (R-C7). A caller
that leaves after that last check still has the message read once and recorded as `served`
(`SECURITY.md:69-73`). A caller that stops waiting but stays connected is not noticed (#106).

**Candidates for "gone" over HTTP.**

| Signal | What the specification says | What it would cost | Label |
| --- | --- | --- | --- |
| The connection that carried the request closes or fails while the response is pending | This is the transport's own cancellation (R-M3) | Fits `Presence` as it is. With one request per connection, "the caller's input has ended" and "the client closed the request" are the same event. With connection reuse or a half-closed connection they are not, and the rule needs stating. | inferred |
| The event stream of the response is closed by the client | The same thing, when the answer is a stream (R-M3) | As above | retrieved, then inferred |
| A `notifications/cancelled` message | Not used on this transport (R-M3) | Nothing to build for HTTP. #106 remains for stdio. | retrieved |
| The client's own timeout | The client "SHOULD cancel", which over HTTP is closing the response (R-M3) | Seen as the first row | retrieved |
| A forwarder between client and Sammy keeps its connection open after the client left | Not covered | Not seen; the approval wait bounds it | unverified, from familiarity |
| The client's credential is revoked while its request waits | Not covered | A new closing reason, or reuse of `revoked`; a plan matter | inferred |

**Deadlines (inferred).** Three clocks would exist: how long a client may take to send a request
(new; #53 has none today), how long a request waits for the owner (existing, R-C11), and
whatever timeout the client keeps. The client's is unknown for every real client. If it is
shorter than the approval wait, the client closes the response and the request closes as
`caller_gone`, which is the intended behaviour.

## R-S. What choosing the SDK requires to be verified at plan time

The maintainer chose the official MCP SDK (`rmcp`, with `axum` and `tokio`) for the HTTP access
point, in a separate program (decisions D12 and D11). This section records what this repository
already shows about that SDK, and what it does not. **Nothing here was run on 2026-12-28. No
source of the SDK was retrieved or read for this section**: every statement about the SDK comes
from this repository's own files (the prototype's code, its tests, its verification record,
decision 03), and is labelled by what those files say.

### R-S1. Which version, and what it was built with

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| R-S1.1 | The prototype's HTTP side asks for `rmcp` `=3.17.0`, `default-features = false`, features `server` and `transport-streamable-http-server`; `axum` `0.8` with `default-features = false`, features `http1` and `tokio`; `tokio` `1` with `io-util`, `macros`, `net`, `rt-multi-thread`, `sync`, `time`; and `serde_json`. All under `cfg(unix)`. | `experiments/remote/gateway/Cargo.toml:10-15` | read |
| R-S1.2 | The lock file resolves `rmcp` 3.17.0, `axum` 0.8.9, `tokio` 1.55.0, `hyper` 1.13.1, `serde_json` 1.0.157, `tracing` 0.1.45. | `experiments/remote/Cargo.lock:91-92`, `:507-508`, `:1042-1043`, `:1238-1239`, `:1455-1456`, `:1562-1563` | read |
| R-S1.3 | Decision 03 used the same SDK version for a stdio prototype (`experiments/mcp`, features `server`, `transport-io`), and records its repository commit (`e447c07`, tag `rmcp-v3.17.0`), its licence (Apache-2.0) and that it "knows" five revisions: 2024-11-05, 2025-03-26, 2025-06-18, 2025-11-25, 2026-07-28. | `docs/decisions/03-mcp.md:104-121`; `experiments/mcp/mock/Cargo.toml:11` | observed earlier / documented there |
| R-S1.4 | Whether a newer `rmcp` exists on 2026-12-28, and what changed in it, was **not looked up**. | — | unverified |

### R-S2. Does that version speak 2026-07-28 over HTTP, and what does it do with the older handshake?

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| R-S2.1 | The prototype configured the SDK's Streamable HTTP service with `legacy_session_mode = false`, `json_response = true`, `sse_keep_alive = None`, declared `ProtocolVersion::V_2026_07_28` as its revision, and returned only that revision from `supported_protocol_versions`. It still had to hand the service a session manager object (`LocalSessionManager::default()`). | `experiments/remote/gateway/src/mcp.rs:29`, `:50-58`, `:178-189` | read |
| R-S2.2 | With that configuration, the SDK's own HTTP client at 2026-07-28 listed the tools and ran a search through the prototype, and the answers equalled the local ones. Raw requests carrying the headers `mcp-protocol-version: 2026-07-28`, `mcp-method` and `mcp-name` were answered too. | test `rq01_and_rq02_through_the_sdks_client` and `rq03_a_call_without_arguments`, `experiments/remote/e2e/tests/parity.rs:254-319`; `docs/verification/remote.md:331` (rows RQ01, RQ02: pass) | observed earlier (spec 009; that record's row shows pass "here" and on the CI Linux and macOS legs, not selected on Windows; not repeated) |
| R-S2.3 | **What the SDK's HTTP service answers to `initialize`, or to a request naming an older revision, was not observed in spec 009.** No test under `experiments/remote/e2e/tests/` and no file under `experiments/remote/gateway/src/` sends or mentions `initialize` (searched for the word; no match). The one "other revision" case there (`hostile_gateway.rs:170`) is sent on the relay's link to the device's service, not over HTTP to the SDK. | search of those directories on 2026-12-28 | read; the behaviour itself is **unverified** |
| R-S2.4 | On the **stdio** transport, with the same SDK version, decision 03's mock answered `initialize` of 2025-11-25 with `-32022` "Unsupported protocol version", and when that was the first request the server then ended with exit status 2. Before the first request it answered `ping`, which the revision removed. A request whose `params` or `_meta` had the wrong type lost its `id`. | `docs/decisions/03-mcp.md:266-270`, `:286-296`; issue #33 | observed earlier, on stdio only. Whether any of it holds over HTTP: **unverified** |
| R-S2.5 | What `legacy_session_mode = false` covers (whether it refuses `initialize`, `GET`, `DELETE` and session headers, or only stops creating sessions) is not recorded anywhere in this repository. | — | unverified |

**To verify at plan time, by running, over a loopback connection:** `initialize` at each older
revision; a `tools/call` naming an older revision in its header, in its body, and in both; a
request with a session header; `GET` and `DELETE`; `ping`. The required result for each is
FR-047 and FR-068 of the spec. Until then no document may say that the SDK refuses the older
handshake over HTTP.

### R-S3. Where argument parsing happens in the SDK path (the gap of #27)

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| R-S3.1 | Sammy's own layer reads a request into a tree that keeps every member of every object in order, so a repeat can be seen. A repeat inside a tool call's arguments is answered `invalid_request`; a repeat anywhere else makes the request invalid. | `src/mcp/wire.rs:18-29`, `:131-175`, `:202-217`; `src/mcp/mod.rs:240-266` | read |
| R-S3.2 | In the prototype, Sammy's code first sees a tool call inside the SDK's handler, as a value of the SDK's type `CallToolRequestParams`, whose `arguments` is an optional JSON object already parsed (the handler wraps it as `Value::Object(arguments)`). A parsed JSON object cannot hold a repeat. The handler is also given the request's HTTP head (it reads the pairing from `Parts`), and nothing in the prototype reads the request's body bytes there. | `experiments/remote/gateway/src/mcp.rs:105-112`, `:208-247` | read |
| R-S3.3 | The effect was observed: a search naming `mailbox` twice was `invalid_request` locally and was served through the prototype, decided on the last value. The same was observed on stdio with the SDK in decision 03. | test `rq03_a_repeated_argument_key_is_not_seen_by_the_device`, `experiments/remote/e2e/tests/parity.rs:321-347`; `docs/verification/remote.md:51-52`, `:333`, `:402`; `docs/decisions/03-mcp.md:272-273`; issue #27 | observed earlier |
| R-S3.4 | The one place in the prototype that sees a request before the SDK is the layer in front of it that checks the credential; it receives the whole HTTP request. | `experiments/remote/gateway/src/mcp.rs:64-97` | read |
| R-S3.5 | Whether the SDK offers its handler the bytes of the request body, or a way to replace its JSON parsing, is **not known**; no SDK source was read for it. | — | unverified |

**What follows (inferred).** By the time the SDK calls Sammy's handler, the repeat is gone. A
check that meets FR-066 therefore has to see the body before the SDK parses it, or the body as
sent has to travel to the service beside (or in place of) the SDK's parsed form. The same goes
for every row of the parity table that depends on what was literally written: repeats outside
the arguments (P7), the form of the `id` (P6), a number's spelling (A5: the stdio path judges
`5.0` as 5). Which of these the plan uses is a design choice; that one of them is needed is not.
Unknown argument names, wrong types and out-of-range values survive the SDK's parsing (the
prototype's fixture refusals matched locally and remotely, `remote.md:41`), so the service's own
check still catches those if the arguments reach it unchanged.

**To verify at plan time, by running:** each row of the table in FR-065, sent over HTTP to a
stand-in built on the chosen SDK version, recording for each whether the SDK answers it by itself
(and with what), passes it to the handler changed, or passes it unchanged.

### R-S4. Other SDK behaviour the spec relies on or guards against

| # | Property | What this repository shows | Label |
| --- | --- | --- | --- |
| R-S4.1 | `Host` check | Spec 009's research says the SDK "validates `Host` against loopback names by default (documented in its source)". No test of the prototype sends a foreign `Host`. With a forwarder in front, the `Host` that arrives may be the forwarder's name; whether the default check can be given the owner's list (FR-023) is not recorded. | documented in 009's research, `specs/009-paired-remote-device/research.md:351-352`; behaviour **unverified** |
| R-S4.2 | `Origin` check | Nothing in this repository says what the SDK or `axum` does with an `Origin` header. 009 lists an `Origin` policy as not built. | **unverified** |
| R-S4.3 | A caller that closes the connection | The prototype waited on the SDK's per-request cancellation signal (`context.ct.cancelled()`); a caller that left was seen and cancelled on the relay's link (row RC01: pass). How quickly, and whether it fires for every way a connection can end, was not measured. | `experiments/remote/gateway/src/mcp.rs:134-142`; `docs/verification/remote.md:369` — observed earlier for one case |
| R-S4.4 | Caller text in errors; logging | Decision 03 observed the SDK repeating caller input in some protocol errors (#26) and logging through `tracing` (#32). The prototype installed no log subscriber and scanned its standard error (RS02). Not re-examined for the HTTP transport's own error paths. | `docs/decisions/03-mcp.md:386`; `specs/009-…/research.md:366-368` — observed earlier on stdio; HTTP paths **unverified** |
| R-S4.5 | Size and time bounds | On stdio the SDK's line bound was 16 MiB (decision 03). What bounds the SDK or `axum` applies to an HTTP body, to headers, to slow senders and to concurrent connections by default is not recorded. | `docs/decisions/03-mcp.md:265`; otherwise **unverified** |
| R-S4.6 | Connection reuse, pipelining, HTTP/2 | The prototype enabled `axum`'s `http1` feature only. Whether connections are kept alive by default and how a second request on a held connection is treated was not observed. | `experiments/remote/gateway/Cargo.toml:12`; behaviour **unverified** |
| R-S4.7 | `unsafe` | Decision 03 read three `unsafe` calls in the SDK's source, none compiled into its stdio prototype (inferred there). The `transport-streamable-http-server` feature was not part of that reading. The `unsafe` in the SDK's dependencies "was not audited" (#32). | `docs/decisions/03-mcp.md:118` — documented there; for the HTTP feature and the dependency tree **unverified** |
| R-S4.8 | Outward connections | Nothing records whether the server features of the SDK, `axum` or `tokio` ever open an outward connection or resolve a name by themselves. The prototype's gateway was a relay and made no such claim. | **unverified**; FR-053 puts the proof on runtime observation |

### R-S5. Size of the dependency tree, and minimum Rust

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| R-S5.1 | The prototype's workspace locks **203** packages: 199 from the registry and its 4 own members. | `experiments/remote/Cargo.lock` (203 `name =` lines, 199 `source =` lines); `experiments/remote/Cargo.toml:4` | read (counted on 2026-12-28) |
| R-S5.2 | That count includes things this feature does not need: a TLS stack for the relay's link (`rustls` 0.23.49, `ring`, `aws-lc-rs`), and an HTTP client and the SDK's client features for the tests (`reqwest` `=0.13.5`, `rmcp` features `client`, `transport-streamable-http-client-reqwest`). | `experiments/remote/Cargo.lock:68`, `:1028`, `:1088-1089`; `experiments/remote/e2e/Cargo.toml:12`, `:17` | read |
| R-S5.3 | **The count for a server-only build (the SDK's HTTP server, `axum`, `tokio`, nothing else) has not been made.** For scale only: decision 03's stdio server on the same SDK version had a normal dependency tree of 55 packages on Linux and a lock file of 72; the HTTP transport adds `axum`, `hyper` and their trees to that. | `docs/decisions/03-mcp.md:116` | the 55 and 72 are observed earlier; the server-only HTTP count is **unverified**. "About 200" is an upper figure from a different build |
| R-S5.4 | The prototype's workspace declares Rust **1.89**; the product declares **1.85**. Decision 03 traced 1.89 for its stdio tree to `rmcp` declaring 1.88 and `uuid` 1.30.0 declaring 1.89, and built once with 1.89.0 outside CI. | `experiments/remote/Cargo.toml:8`; `Cargo.toml:15`; `docs/decisions/03-mcp.md:111` | read; observed earlier. Which package sets the minimum in the HTTP tree was **not re-derived** |
| R-S5.5 | CI checks the minimum Rust only for the product's workspace (`cargo +1.85 check --workspace --all-targets --locked`). The workflow's own comment says the two experiment workspaces "need a newer Rust and are outside this workspace, so they are not checked". They are linted and tested on the current stable toolchain. | `.github/workflows/ci.yml:41-49`, `:34-39`, `:79-84`; `rust-toolchain.toml` | read |
| R-S5.6 | The product's lock file holds 16 packages. If the HTTP program were a member of the product's workspace, that one lock file would also hold the HTTP program's packages, and the 1.85 job above would try to check it. | `Cargo.lock`; `Cargo.toml:6-7` | read; the consequence is inferred |

**What follows (inferred).** The packaging question that FR-049 leaves to the plan has two
measurable sides: a nested workspace keeps the product's lock file and its 1.85 check untouched
by construction, at the cost of a second lock file and separate CI steps (the pattern
`experiments/` already uses); a workspace member needs the 1.85 job to exclude it and a check
that the product's programs do not link its packages. Neither was tried.

### R-S6. What supply-chain checks exist in CI today

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| R-S6.1 | **No `cargo-deny`, `cargo-audit` or `cargo-vet` runs in any workflow, and there is no `deny.toml`.** The workflows are `ci.yml`, `codeql.yml`, `dependency-review.yml`, `pr-title.yml`, `release-please.yml`. | `.github/workflows/`; search of the repository for those names (one match, in decision 03's prose) | read |
| R-S6.2 | `cargo audit` 0.23.0 was run once, by hand, on 2026-12-23 against `experiments/mcp/Cargo.lock` and the root lock file, and reported no advisory. It is recorded as "Run once, not in CI". No record of it being run against `experiments/remote/Cargo.lock` was found. | `docs/decisions/03-mcp.md:119`; search of `docs/verification/remote.md` and 009's research for "audit" and "advisor" (no match) | observed earlier; for the 203-package lock file **unverified** |
| R-S6.3 | A dependency review runs on every pull request with `fail-on-severity: moderate` (GitHub's `dependency-review-action`, pinned by commit). It reports known vulnerabilities in dependencies a pull request changes. Whether it reads a lock file in a nested directory, and that it says nothing about licences here (no licence option is set), follows from the file. | `.github/workflows/dependency-review.yml` | read; its coverage of nested lock files is **unverified** |
| R-S6.4 | Dependabot proposes weekly Cargo updates, with a waiting period of 7 days (14 for major versions), for three directories: `/`, `/experiments/mcp`, `/experiments/remote`. A new directory is not covered until it is added there. | `.github/dependabot.yml` | read |
| R-S6.5 | CodeQL analyses `rust` and `actions` with `build-mode: none`. What it covers of dependency code was not examined. | `.github/workflows/codeql.yml:27-33` | read |
| R-S6.6 | Builds use `--locked`; GitHub Actions are pinned to commit SHAs; `unsafe_code = "forbid"` is set in each workspace for its own members. None of these says anything about a dependency's code. | `.github/workflows/ci.yml`; `Cargo.toml:21`; `experiments/remote/Cargo.toml:12-13` | read |

**What follows (inferred).** Moving from 16 locked packages to a program with a three-figure
count, with only a vulnerability review on pull requests and a one-off hand-run audit behind it,
is a change in what the project can say about its supply chain. FR-050 of the spec therefore
asks for the audit to be recorded as measured. Whether to add an advisory or licence check to CI
for the HTTP program is the plan's to propose and the maintainer's to accept; it is not decided
here.

### R-S7. The list to work through before the plan is final

1. The newest `rmcp` release and its changes since 3.17.0 (R-S1.4).
2. Over HTTP: `initialize`, older revisions, session headers, `GET`, `DELETE`, `ping` (R-S2).
3. Every row of the parity table against a stand-in, recording where the SDK answers by itself or changes the request (R-S3).
4. Whether the body as sent can be had before or beside the SDK's parsing (R-S3.5).
5. `Host` and `Origin` behaviour, and whether the `Host` list can be set (R-S4.1, R-S4.2).
6. How fast and how reliably a closed connection is reported (R-S4.3).
7. Error text and log output on the HTTP error paths (R-S4.4).
8. Default bounds on body, headers, slow senders and connections; connection reuse (R-S4.5, R-S4.6).
9. The server-only package count, licences, advisories, and the package that sets the minimum Rust (R-S5).
10. Whether any package in that tree connects outward or resolves names without being asked, by observing the running program (R-S4.8).

## Things that make the maintainer's direction harder than it reads

1. **Hosted agent products are not served by a private-network-only listener** (R-T, inferred). Issue #102 names them as an example. Serving them needs a public address and, most likely, OAuth (R-M4, R-M5); both are large and neither can be shown with synthetic data on loopback. Decision D1.
2. **A fixed token is not what the MCP specification recommends for HTTP** (R-M4). It is permitted (authorization is OPTIONAL) and it is what the best-practice text suggests for local servers (R-M8). Whether a given agent accepts one is unverified.
3. **Only the newest MCP revision is spoken** (R-C6, R-M6). Any agent still on the older handshake is refused. Decision D15.
4. **The product's two absolute sentences change**: "makes no network connection" and "stores no credentials" (R-C15). The release checks that back the first are built to fail on exactly this change (R-C13, R-C14). Decisions D3, D13.
5. **Loopback is not a trust boundary** once a forwarder or a browser is in the picture (R-T, R-M2). Decision D6, and the rule that a credential is always required.
6. **The dependency cost is real in either direction** (R-C8, R-P7): none and a hand-written HTTP parser, or a stack many times the size of today's lock file. Decision D12.
7. **The constitution's "MUST NOT need a public listening port"** (R-C16) is compatible with an opt-in loopback listener and reads awkwardly beside a listener on a named non-loopback address. Decisions D4, D13.

## What is unverified

- Everything about any real MCP client or agent product: the revision it speaks, whether it accepts a fixed token, whether it sends an `Origin` header, its timeouts, whether it sends chunked request bodies or reuses connections.
- Everything about a private network product beyond the three source facts of R-T: how its forwarder treats disconnects, the `Host` header it passes, where TLS ends in its public mode, how a hosted agent could or could not reach it.
- Whether other accounts on the machine can observe loopback traffic, and under which rights (from familiarity: elevated rights are needed).
- The package count of any HTTP stack built for a server only.
- Everything marked unverified in R-S: what the chosen SDK does over HTTP with the older handshake, `Origin`, `Host`, sizes, closed connections and errors, and whether the request body as sent can be had beside its parsing.
- Nothing in this document was run. Every "would" is a design statement.

---

# Plan-time findings (2026-12-28)

This part was added while planning. Unlike everything above it, **parts of it were run**. Each
finding carries one label:

- **observed**: run here, on Linux x86_64, on loopback, with synthetic mail, against the real
  `sammy serve` of this branch (commit `b9bd27c`) and a throwaway stand-in. The stand-in is not
  committed and is not the product; it shows what the SDK does and that a design can work.
- **read**: read in the source of the pinned package in the cargo registry; not run.
- **unverified**: neither.

Nothing here was run on macOS or Windows, against a real agent, or across two machines.

## R-V1. Versions, package count, minimum Rust (R-S1, R-S5)

| Finding | Label |
| --- | --- |
| `rmcp` 3.17.0 (published 2026-12-22) is the newest release; crates.io lists none newer on 2026-12-28 | observed (crates.io API) |
| A server-only manifest (`rmcp =3.17.0` with `server` and `transport-streamable-http-server`, `axum` 0.8 with `http1` and `tokio`, `tokio`, `serde_json`) locks **96 entries: 95 registry packages and the program**. It resolved `axum` 0.8.9, `hyper` 1.13.1, `hyper-util` 0.1.22, `tokio` 1.55.1, `tower` 0.5.3 | observed (`cargo generate-lockfile`) |
| Naming `hyper`, `hyper-util` and `serde` as direct dependencies adds no package (still 96) | observed |
| With a path dependency on this repository's `sammy` library the lock has **101 entries** (the 96 and `sammy`, `sammy-core`, `sammy-mail-memory`, `sammy-mail-apple`, `sammy-mail-outlook`), and it builds | observed (`cargo check`) |
| Packages actually compiled for one target, the program included: Linux x86_64 80, Linux aarch64 79, macOS aarch64 79, macOS x86_64 80, Windows x86_64 82 | observed (`cargo tree -e normal --target`) |
| Minimum Rust the tree **declares**: 1.89.0 (`uuid` 1.30.0), then 1.88 (`rmcp`); 12 packages declare none | observed (`cargo metadata`) |
| `cargo +1.85 check --locked` on that manifest is refused: "rmcp@3.17.0 requires rustc 1.88", "uuid@1.30.0 requires rustc 1.89.0" | observed |
| That the tree builds on exactly 1.89 | **unverified** (no 1.89 toolchain here; built on 1.101 only) |
| Licences in the lock: MIT OR Apache-2.0 (60 in both spellings), MIT 22, Unlicense OR MIT 4, Apache-2.0 3, and one each of five compound expressions that all include MIT or Apache-2.0 (with Unicode-3.0, BSD-3-Clause, Zlib, LLVM-exception, LGPL as an alternative). None is copyleft-only | observed (`cargo metadata`) |
| The word `unsafe` in the sources of the 79 registry packages compiled for Linux x86_64: **4,657 lines in 56 packages** (most: `tokio` 1,137, `libc` 812, `hashbrown` 490, `memchr` 340, `socket2` 251). This is a count of a word, comments included. **Not audited.** It is not a statement that the other 23 have none | observed (a `grep`) |
| Advisories against the tree | **unverified** (`cargo-audit` and `cargo-deny` are not installed here; the CI job of plan.md runs one) |

## R-V2. What the SDK does by itself over HTTP (R-S2, R-S3, R-S4)

The stand-in was first run **bare**: `StreamableHttpService` with `legacy_session_mode = false`,
`json_response = true`, the default host list, served by `axum::serve`, the handler rebuilding a
request from what the SDK had parsed. 100 cases, each sent over stdio to the service and over
HTTP. All **observed** unless marked.

| Parity row | What the bare SDK did | Same as stdio? |
| --- | --- | --- |
| discover, list, search (well-formed) | 200, the same values | yes |
| P1, 1.05 MiB body | **served** (its own bound is 4 MiB) | **no** |
| P2 not UTF-8, not JSON, two values, too deep, `1e400`; empty body | 400, `-32700`, the parser's own text with line and column | stdio is silent |
| P3 to P6 | 400, `-32600`, "Invalid request: unrecognized JSON-RPC message" | code yes, words no |
| `id` `2.0` | served, echoed as `2` | **no** (stdio echoes `2.0`) |
| `id` 18446744073709551615 | **refused** | **no** (stdio serves it) |
| P7 repeated `id` | 400, but echoes `id` 1 | **no** |
| P7 repeated `name`, repeated `arguments` member | 200, `-32602`, "invalid parameters for tools/call" | words no |
| P7 a repeat at depth | **served** | **no** |
| P8 `initialize`, any revision | reaches the handler; `-32022` with HTTP **200** | status no |
| P9 `ping` with no revision named, or with the header of 2025-11-25 | **answered by the SDK itself**: 200, `{"result":{}}` | **no** |
| P9 unknown method | 404, `-32601`, **the caller's method name as the message** | **no** (echo) |
| P10, P11 | 400 or 200 with the SDK's texts; some `-32600` where stdio says `-32602`; a `data.detail` that repeats the type of the caller's value | **no** |
| P12 `tools/list` with header 2025-11-25 and no `_meta` | **served**, in the older shape | **no** |
| P12 `tools/call` with no `_meta` and no header | **served** | **no** |
| P13 notification | 202 | stdio is silent |
| P13 a response | 400 | stdio is silent |
| A1 a repeated argument key (`mailbox` twice; `limit` twice) | **served** | **no**: issue #27 again |
| A2 to A7, T1 | the service's own refusal, unchanged | yes |
| `Mcp-Session-Id` sent | ignored, served | — |
| `Origin` present (a site, `null`, its own address) | **served** | — (default list is empty: validation off) |
| `Host` foreign | 403 | — |
| `Host: localhost` with another port | served | — |
| `GET`, `DELETE`, `PUT`, `OPTIONS`, `HEAD` | 405 | — |
| header against body (`MCP-Protocol-Version`, `Mcp-Method`, `Mcp-Name`) | 400, `-32020`, **both values echoed** | — (echo) |

What the two settings cover: **read** in `tower.rs`: `legacy_session_mode` "only applies to
legacy protocol versions"; requests naming 2026-07-28 are always served without a session.
`json_response = true` gives one JSON body and no event stream. Neither refuses an older
revision. `with_stateless_protocol_metadata_required(true)` and `enforce_origin_validation()`
exist and were then turned on (below). A batch is refused (P3) by the SDK's own parser.

**Conclusion (observed):** the SDK alone does not meet FR-064 to FR-070. It serves five kinds of
request the stdio path refuses (P1, depth repeats, A1, both older-revision forms), answers one
method by itself (`ping`), and echoes caller text in errors.

## R-V3. Can Sammy read the body as sent, before the SDK? (R-S3.5)

**Yes: observed.** `StreamableHttpService` is a tower service over a generic body. An axum
middleware in front of it buffered the body (`axum::body::to_bytes` with a 1 MiB bound), ran a
copy of Sammy's own strict reading (`src/mcp/wire.rs`) on the bytes, answered refusals itself,
and for the rest put the bytes into the request's extensions and passed an identical body on.
The handler read them back through `RequestContext.extensions` (the SDK stores the request's
`Parts` there) and forwarded **the bytes as sent** to the real service.

The same 100 cases with the gate on, Origin enforcement on, protocol metadata required, served by
the stand-in's own accept loop:

- **84 of 100 answers equal the stdio answer** (compared as JSON values), with the same number of
  audit records on both paths in every case that reached the service.
- Every parity row P1 to P13, T1 and A1 to A7 is in the 84. A1 is refused in the service's words
  (`invalid_request`), by the service, through the SDK.
- The 16 that differ: 13 are HTTP-only header cases with no stdio counterpart (Accept,
  Content-Type, missing or differing `MCP-Protocol-Version` / `Mcp-Method` / `Mcp-Name`,
  `Origin`, `Host`) that the stand-in's gate did not yet check, so the SDK answered in its own
  words; one is `PUT`; one is the header-only older revision; and **one is real**: `id`
  18446744073709551615 is refused by the SDK after the gate passed it.
- So the product's gate must check every header itself, and must refuse what the SDK cannot
  carry. plan.md, "Parity", lists the resulting differences.

Two things the comparison as values hides, **observed** in the bare run: the SDK writes `id`
`2.0` back as `2`, and writes members in its own order.

## R-V4. Origin, Host, limits, connections, a closed connection (R-S4)

| Finding | Label |
| --- | --- |
| With `enforce_origin_validation()`, every request with an `Origin` header (a site, `null`, the server's own address) is answered 403 "Forbidden: Origin header is not allowed" | observed |
| The host list can be set (`with_allowed_hosts`); the default is `localhost`, `127.0.0.1`, `::1`, and the port is not compared | read; the port, observed |
| The SDK's body bound defaults to 4 MiB and is enforced while reading (413) | read; 413 for a body over the gate's bound, observed |
| `axum::serve` sets no timer, so hyper's header-read timeout does not run: half a request line was still open after 8 s, and 200 idle connections were all still open after 3 s. It has no bound on connections | observed; the cause, read |
| An own accept loop with `hyper::server::conn::http1::Builder`, a timer, `header_read_timeout(2 s)` and `keep_alive(false)`: half a request line closed after 2.0 s; 200 idle connections all closed after 2.0 s; a request beside them was served | observed |
| **Neither** bounds a slow body: headers complete, 10 bytes of body, still open after 8 s | observed. The gate needs its own timeout around the body |
| With `keep_alive(false)` the answer carries `Connection: close` and a second request on the connection gets nothing; `axum::serve` serves it | observed |
| A header of 200 KiB was accepted by hyper | observed. The product sets hyper's buffer bound and tests it |
| A chunked body is accepted | observed |
| **A closed connection reaches the handler**: the request's cancellation token (`RequestContext.ct`) fired 298 to 302 ms after a client that closed at 300 ms, under both servers | observed |
| A half-close (the client shuts its sending side and keeps reading) is treated the same: the token fired at 299 ms and the client read end-of-file | observed |
| **A departure is not noticed when unread bytes follow the request on the connection**: a second request sent behind a waiting one, then a close: the token had not fired after 8 s | observed. hyper does not read past the request it is serving. plan.md bounds this by the waiting time and the per-client bounds, and lists it under what is not noticed (FR-039) |
| The stand-in printed nothing through `tracing` (no subscriber was installed): 0 lines on stderr that the stand-in did not write itself | observed. The SDK's `warn!` lines that carry header values are **read**, not seen |
| The running stand-in created one `AF_INET` socket (its listener) and 26 `AF_UNIX` sockets, called `connect` only with `AF_UNIX` and the service's path, and created no `AF_INET6`, `AF_NETLINK` or datagram socket, over the 100 cases | observed (`strace -f`, 307 lines) |
| What the same tree does on macOS, and whether a name is ever resolved there | **unverified** |

## R-V5. Supply-chain check in CI (R-S6)

`EmbarkStudios/cargo-deny-action` tag `v2.1.5` is an annotated tag whose commit is
`bb119f768ea239e765aeaef5769558d4f21213aa` (**observed**, `git ls-remote` with the peeled
reference; `v2.1.5` was the last `v2` tag listed). That the action passes on this tree is
**unverified**.

## R-V6. What stays unverified after planning

- Everything in "What is unverified" above about real agents and private networks.
- macOS and Windows behaviour of the HTTP stack; the tree on exactly Rust 1.89; advisories.
- How the SDK's own log lines look when a subscriber is installed (the product installs none).
- Whether any intermediary passes a caller's close through.
