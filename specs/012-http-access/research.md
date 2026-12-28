# Research: HTTP Access

**Feature**: `specs/012-http-access` | **Spec**: [spec.md](./spec.md) | **Decisions**: [decisions-for-maintainer.md](./decisions-for-maintainer.md) | **Date**: 2026-12-28

Everything here was produced in a Linux container. **No build and no test was run for this
document, and nothing was run on macOS or Windows.** No program was started, no listener was
opened, no real MCP client and no private network product was used. The code was read at commit
`2aa2c09` (branch `012-http-access`). This document supports a specification and a list of open
decisions; it chooses no design.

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
- Nothing in this document was run. Every "would" is a design statement.
