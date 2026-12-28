# Research: Hosted Agents over a Public Address

**Feature**: `specs/014-hosted-agents` | **Spec**: [spec.md](./spec.md) | **Decisions**: [decisions-for-maintainer.md](./decisions-for-maintainer.md) | **Issue**: #111 | **Date**: 2026-12-28

Everything here was produced in a Linux container. **No build and no test was run for this
document. No program was started, no listener was opened, no tunnel, private network, identity
provider or agent product was used.** The repository was read at commit `b9bd27c` (branch
`014-hosted-agents`, which holds spec 012 with the maintainer's answers). This document supports
a specification draft and a list of open decisions. It chooses no design.

Spec 012 (`specs/012-http-access/`) is **specified and not built**. Every statement below about
"the HTTP access point" or "the HTTP program" describes what spec 012 requires, not a program
that exists.

## How to read the labels

| Label | Meaning |
| --- | --- |
| read | Read in this repository at `b9bd27c`, at the cited file and line. |
| retrieved | Fetched on 2026-12-28 with `curl` from `raw.githubusercontent.com` at a pinned commit (or, for one fact, from the crates.io API), and read. File and lines are cited. |
| read in SDK source | Read in the source of `rmcp` 3.17.0 as unpacked in this machine's Cargo registry (`~/.cargo/registry/src/…/rmcp-3.17.0/`). Read only; **not run**. |
| observed earlier | Recorded as observed in an issue or verification record of this repository. Not repeated here. |
| inferred | Reasoned from sources that are read or retrieved. Not stated by any of them. |
| unverified, from familiarity | Recalled from general familiarity. **No source was retrieved for it.** A hypothesis, not a fact. |

**Not retrieved, and not worked around:** `modelcontextprotocol.io`, `datatracker.ietf.org` and
`www.rfc-editor.org` were each tried once and refused by this environment's network policy. So
**no RFC and no OAuth draft was read**: RFC 9728 (protected resource metadata), RFC 8707
(resource indicators), RFC 8414, RFC 7591, RFC 9207, RFC 6750, RFC 7523 and the OAuth 2.1 draft.
Everything said about them here is what the MCP pages say about them, or is marked unverified.
No vendor documentation site was fetched.

**About named products.** Nothing is known here about what any specific hosted agent product
requires: which sign-in it supports, which MCP revision it speaks, whether it accepts a fixed
token, how it registers itself with an authorization server, which addresses it calls from. No
product's own repository was retrieved for that. This document makes no claim about any named
agent product. Where a decision depends on such a fact, it says so.

## What was read

- Issue #111 through the GitHub API on 2026-12-28 (no comments). Issues #92, #95, #96, #102, #107, #112, #115 the same way (none has comments).
- `AGENTS.md`, `README.md`, `SECURITY.md`, `.specify/memory/constitution.md`, `docs/decisions/01-trust.md` (source table), `docs/verification/remote.md` (sections 1 to 3, 6, 7, 15).
- `specs/012-http-access/spec.md`, `research.md`, `decisions-for-maintainer.md`, `checklists/requirements.md`, in full.
- `experiments/remote/gateway/Cargo.toml`.
- The MCP, Tailscale, `cloudflared`, authorization-extension and SDK sources listed under each section.

## R-A. What the MCP specification requires for sign-in over HTTP

All four pages were retrieved on 2026-12-28 from
`https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/basic/authorization/`,
the commit that decision 01 pins. Spec 012's research had retrieved the first two and said the
other two were not retrieved. **They are retrieved now.**

| File | Short name | Lines |
| --- | --- | --- |
| `index.mdx` | AUTH | 444 |
| `security-considerations.mdx` | AUTHSEC | 131 |
| `authorization-server-discovery.mdx` | ASD | 144 (new) |
| `client-registration.mdx` | REG | 208 (new) |

Words used: an **authorization server** is the service that signs a person in and hands out
tokens. A **resource server** is the service that accepts those tokens; here that would be
Sammy's HTTP access point. An **access token** is the short-lived secret the client sends with
each request.

### R-A1. The roles, and that it is optional

| # | Statement | Where | Label |
| --- | --- | --- | --- |
| A1.1 | "Authorization is **OPTIONAL** for MCP implementations." When supported, HTTP implementations "**SHOULD** conform to this specification". | AUTH 18-24 | retrieved |
| A1.2 | A protected MCP server "acts as an OAuth 2.1 resource server". The MCP client is the OAuth client. The authorization server "may be hosted with the resource server or a separate entity"; its implementation is "beyond the scope of this specification". | AUTH 49-58 | retrieved |
| A1.3 | Authorization servers MUST implement OAuth 2.1 "for both confidential and public clients". | AUTH 62-63 | retrieved |

### R-A2. What the MCP server (the resource server) must do

| # | Requirement | Where | Label |
| --- | --- | --- | --- |
| A2.1 | "MCP servers **MUST** implement OAuth 2.0 Protected Resource Metadata (RFC9728)". The metadata document "**MUST** include the `authorization_servers` field containing at least one authorization server." | AUTH 73-74; ASD 13-15 | retrieved |
| A2.2 | The server MUST make the metadata findable in one of two ways: a `resource_metadata` address in the `WWW-Authenticate` header of a `401` answer, or a well-known address (`/.well-known/oauth-protected-resource`, at the root or with the MCP path appended). Clients MUST support both and try the header first. | ASD 39-47 | retrieved |
| A2.3 | The server SHOULD name the needed scopes in the `WWW-Authenticate` header. | AUTH 99-103 | retrieved |
| A2.4 | The token is sent as `Authorization: Bearer <token>` on **every** request and MUST NOT be in the address. | AUTH 262-271 | retrieved |
| A2.5 | The server MUST validate tokens "as described in OAuth 2.1 Section 5.2" and "MUST validate that access tokens were issued specifically for them as the intended audience". Invalid or expired tokens MUST get `401`. | AUTH 303-310 | retrieved |
| A2.6 | The server "MUST only accept tokens that are valid for use with their own resources" and "MUST NOT accept or transit any other tokens". It MUST "reject tokens that do not include them in the audience claim or otherwise verify that they are the intended recipient". | AUTH 314-317; AUTHSEC 118-124 | retrieved |
| A2.7 | Status codes: `401` for missing or invalid token, `403` for insufficient scope, `400` for a malformed authorization request. A `403` for scope SHOULD carry `error="insufficient_scope"`, the scopes and the metadata address. | AUTH 337-343, 355-362 | retrieved |
| A2.8 | The server identifies itself by a "canonical URI", for example `https://mcp.example.com/mcp`. Every example is `https`. The client MUST send that URI as the `resource` parameter when it asks for a token. | AUTH 217-252 | retrieved |
| A2.9 | The server SHOULD NOT ask for the `offline_access` scope. | AUTH 331-333 | retrieved |

**How a token is actually checked** (signature against the authorization server's public key, or
a question put to the authorization server for each token) is in OAuth 2.1 Section 5.2, which
was **not retrieved**. From familiarity, both forms exist: a self-contained signed token (a JWT)
checked locally with the issuer's public key, and "introspection", a call to the authorization
server. **Unverified, from familiarity.** Which form a given authorization server issues is that
server's choice.

### R-A3. What the authorization server must do, whoever runs it

| # | Requirement | Where | Label |
| --- | --- | --- | --- |
| A3.1 | "All authorization server endpoints **MUST** be served over HTTPS. All redirect URIs **MUST** be either `localhost` or use HTTPS." | AUTHSEC 38-43 | retrieved |
| A3.2 | It MUST publish its own metadata in at least one of two standard forms; clients MUST try both, at fixed well-known addresses. The `issuer` in the document MUST equal the address it was fetched from. | AUTH 76-80; ASD 57-94 | retrieved |
| A3.3 | It SHOULD issue short-lived access tokens. For public clients it MUST rotate refresh tokens. | AUTHSEC 33-34 | retrieved |
| A3.4 | It MUST validate redirect addresses exactly against registered ones. | AUTHSEC 71-73 | retrieved |
| A3.5 | Audience binding gives its benefit "**when the Authorization Server supports the capability**". The client MUST send the `resource` parameter "regardless of whether authorization servers support it". | AUTHSEC 16-20; AUTH 252 | retrieved |
| A3.6 | It SHOULD include an `iss` value in its answers so the client can detect a swapped server; a future revision is expected to make that a MUST. | AUTH 194, 209 | retrieved |

### R-A4. How the client gets known to the authorization server

| # | Statement | Where | Label |
| --- | --- | --- | --- |
| A4.1 | Before the flow, the client MUST have a client ID, by one of three ways: a **Client ID Metadata Document**, **pre-registration**, or **Dynamic Client Registration**. | AUTH 92-95; REG 7-11 | retrieved |
| A4.2 | Priority for a client that supports all: pre-registered information first; then a metadata document if the authorization server says it supports them; then dynamic registration; then ask the user. | REG 13-18 | retrieved |
| A4.3 | Client ID Metadata Documents: the client's ID is an `https` address where the client hosts a small JSON document. Clients and authorization servers SHOULD support this. The authorization server **fetches that address** and validates it. It SHOULD consider request-forgery risks when it fetches. It advertises support with `client_id_metadata_document_supported`. | REG 22-51, 116-122; AUTHSEC 90-91 | retrieved |
| A4.4 | Pre-registration: the client ships with an ID for that authorization server, or the user types one in after registering by hand. Clients SHOULD support this. | REG 130-136 | retrieved |
| A4.5 | Dynamic Client Registration is "**deprecated** as of protocol version `2026-07-28`" and stays for at least twelve months for backwards compatibility. | REG 140-151 | retrieved |
| A4.6 | Client credentials belong to one authorization server and MUST NOT be reused at another. | REG 189-197; ASD 27-35 | retrieved |

### R-A5. Optional extensions that bear on a hosted agent

Retrieved on 2026-12-28 from
`https://raw.githubusercontent.com/modelcontextprotocol/ext-auth/7b5b697afaf985f029c25b70147c9689d75e0ab6/`
(the head of that repository that day; AUTH 437-444 points to it).

| # | Statement | Where | Label |
| --- | --- | --- | --- |
| A5.1 | Two extensions are listed as stable: "Enterprise-Managed Authorization" and "OAuth Client Credentials". Two are experimental. All are optional. | `README.md` 5-26 | retrieved |
| A5.2 | The client-credentials extension is for "machine-to-machine authentication without user interaction". It "requires pre-registered client credentials, which are typically established out-of-band through administrative channels". The client proves itself with a signed assertion (recommended) or a client secret. An authorization server is still required. | `specification/stable/oauth-client-credentials/2026-07-28/oauth-client-credentials.mdx` 13-16, 46-61 | retrieved |

### R-A6. What follows for Sammy (inferred)

1. **Sammy can be a resource server without being an authorization server.** The specification
   separates the two (A1.2). Being a resource server means: answer `401` with a pointer, serve
   one small metadata document, and check each token's issuer, audience, expiry and validity
   (A2.1 to A2.7). That part is bounded and can be tested on loopback against a stand-in.
2. **The access point must know its own public address.** The canonical URI is an `https`
   address (A2.8), the metadata document names it, and the audience check compares against it.
   Spec 012's listener is on loopback and speaks plain HTTP. So the owner must tell Sammy the
   public name, and Sammy must refuse a token made for any other.
3. **The metadata document and the `401` are answered to anyone.** That is how discovery works
   (A2.2). So with OAuth, some of the access point answers callers who have proved nothing. Spec
   012 refuses everything without a credential.
4. **The specification's flow assumes a person signs in through a browser** (AUTH 143-188). A
   hosted agent that runs with nobody present would need either a token obtained earlier and
   refreshed by the product, or the client-credentials extension (A5.2). Which a given product
   does is unknown here.
5. **How the hosted product registers itself is the authorization server's problem, not the
   resource server's** (A4.1 to A4.5). If Sammy ran the authorization server, it would have to
   fetch a document from an address the caller names (A4.3), or accept the deprecated dynamic
   registration (A4.5), or have the owner type a client ID in (A4.4). The first is an outward
   connection chosen by a stranger. Spec 012 requires that no program of Sammy connects to
   another machine (its FR-007).
6. **A fixed token (spec 012) is permitted** (A1.1) and is not what the specification says HTTP
   servers should do. Whether a given hosted product can send a fixed token is unknown here.
7. **Checking a token may need the authorization server's public key.** If Sammy fetches it,
   that is an outward connection. If the owner copies it into a file, it is not, and the owner
   must replace it when the authorization server changes its key. (The fetch-or-file distinction
   is inferred; the key formats are unverified, from familiarity.)

## R-K. What the SDK offers for server-side authorization

The version is the one pinned in `experiments/remote/gateway/Cargo.toml:12`: `rmcp` `=3.17.0`
(read). Its source was present in this machine's Cargo registry and was read there. **Nothing was
built or run.**

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| K1 | 3.17.0 is the newest stable release on crates.io on 2026-12-28 (published 2026-12-22). This closes spec 012's open item R-S1.4. | crates.io API, `crates/rmcp` | retrieved |
| K2 | The crate has three authorization features: `auth` (pulls in `oauth2`, an HTTP client and `url`), `auth-client-credentials-jwt` (adds `jsonwebtoken`), and `auth-enterprise-managed`. Its README describes `auth` as "OAuth 2.0 authentication support". | `Cargo.toml` `[features]`; `README.md` 27-28 | read in SDK source |
| K3 | **The `auth` feature is the client's side of OAuth.** The module (`src/transport/auth.rs`, about 14,800 lines with its tests) imports an HTTP client and builds authorization requests, discovers metadata, stores and refreshes credentials (`AuthClient`, `AuthorizationManager`, `CredentialStore`, `AuthorizedHttpClient`). The only uses of the feature outside that module are in the Streamable HTTP **client**. | `src/transport/auth.rs` 1-30 and its public items; `src/transport.rs` 132-137; `src/transport/streamable_http_client.rs` 271, 299 | read in SDK source |
| K4 | **No server-side authorization was found.** A search of the server transport, the server-side HTTP helpers, the handlers and the server service for `Authorization`, `WWW-Authenticate`, `401`, `well-known` and `bearer` found nothing. There is no token validation, no protected-resource-metadata endpoint and no `401` challenge in the server path. | search of `src/transport/streamable_http_server/`, `src/transport/common/server_side_http.rs`, `src/handler/`, `src/service/server.rs` | read in SDK source (absence by search; not proven exhaustive) |
| K5 | The server transport hands the HTTP request's head (headers and extensions, not the body) to the tool handler. So a layer placed in front can check a credential and pass its finding along. Spec 009's prototype did exactly that for its fixed secret. | `src/transport/streamable_http_server/tower.rs` 1454-1511; this repository's `experiments/remote/gateway/src/mcp.rs:64-97` (spec 012 R-S3.4) | read in SDK source; read |
| K6 | `Host` check: by default the server accepts only `localhost`, `127.0.0.1` and `::1`. The list can be replaced with the deployment's own names. | `tower.rs` 245-254, 347, 358-363 | read in SDK source |
| K7 | `Origin` check: **off by default** ("Defaults to an empty list, which disables Origin validation for backward compatibility"). It can be turned on with an empty list, which rejects every request that carries an `Origin`. | `tower.rs` 255-275, 348-349, 377-381 | read in SDK source |
| K8 | Request body: 4 MiB by default, enforced while reading, answered `413`; settable. | `tower.rs` 54-55, 299-304, 413-416 | read in SDK source |
| K9 | The SDK's source has three `unsafe` calls, in the stdio and child-process transports, not in the HTTP server path. Its dependencies were not examined. | `src/transport/io.rs:252`; `src/transport/child_process.rs:106`, `:688` | read in SDK source |

**What follows (inferred).**

- Choosing the SDK (spec 012, D12) gives **nothing** towards being an OAuth resource server.
  Token checking, the metadata document and the `401` challenge would be Sammy's own code, or a
  further outside package for signed tokens. `jsonwebtoken` is the one the SDK's client side
  uses (K2); whether it suits a server was not examined.
- K6, K7 and K8 answer three of spec 012's "unverified" rows (R-S4.1, R-S4.2, R-S4.5) **as read
  in source, not as observed**. Spec 012's FR-071 still applies: the SDK's defaults are not
  evidence; each property needs a test of Sammy's own.
- With a public name in front, the `Host` list must hold that name (K6), and `Origin` checking
  must be switched on deliberately (K7).

## R-N. Ways a laptop gets an address the public internet can reach

Words used: **NAT** (network address translation) is what a home router does: many devices share
one public address, and nothing outside can start a connection to a laptop behind it. **TLS** is
the encryption behind `https://`; whoever **terminates** (ends) TLS holds the key and sees the
requests and results in plain text.

Four routes are compared. For each: what is known, and where it comes from.

### R-N1. A private network product's public-forwarding feature (one example read: Tailscale Funnel)

Retrieved on 2026-12-28 from
`https://raw.githubusercontent.com/tailscale/tailscale/b3c6c81757947c70eb17104a2c5403dfbf3580a5/`,
the same commit spec 012's research used. Four files were read in part. **Nothing was run. The
product's documentation was not fetched. No other product of this kind was looked at.**

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| N1.1 | Funnel publishes a local server "publicly, open to the entire internet". It is off by default. | `cmd/tailscale/cli/funnel.go` 34-37, 49-50 | retrieved (also spec 012 R-T2) |
| N1.2 | A Funnel connection reaches the device as "a TCP connection initiated by the ingressPeer proxied to the local node over the PeerAPI". The ingress peer is a machine of the vendor's network. | `ipn/ipnlocal/serve.go` 463-471 | retrieved |
| N1.3 | **For an HTTPS handler, TLS is ended on the device.** The local program builds an HTTP server whose TLS configuration takes its certificate from the device's own store, and serves the incoming connection with it. A code comment speaks of Funnel connections for port 443 being "terminated by this LocalBackend's Serve TLS stack". | `ipn/ipnlocal/serve.go` 677-690, 1678-1686 | retrieved |
| N1.4 | It can be turned on only when the node has HTTPS enabled and the "funnel" attribute, and only on ports the vendor's control plane allows. | `ipn/serve.go` 668-686 | retrieved |
| N1.5 | The forwarder passes the caller's `Host` header on to the local server unchanged (unless the target is a Unix socket). It adds `X-Forwarded-Host`, `X-Forwarded-Proto` and `X-Forwarded-For`. | `ipn/ipnlocal/serve.go` 1069-1074, 1215-1225 | retrieved |
| N1.6 | For a request that came through Funnel it sets **no identity header**, only `Tailscale-Funnel-Request: ?1`, after removing any such header the caller sent. | `ipn/ipnlocal/serve.go` 1229-1247 | retrieved (also spec 012 R-T3) |

**What follows (inferred, and limits of what was read).**

- On this reading, the vendor's ingress machines carry **encrypted** bytes and the device ends
  the encryption. This answers the question spec 012 left open ("where TLS ends in that mode …
  was not read"). It was read in source at one commit; it was **not observed**.
- The certificate is for a name under the vendor's domain. Who controls a name can, in general,
  obtain a certificate for it. So the vendor is trusted **not to impersonate the device**, even
  though it does not need to read the traffic to carry it. (Inferred; how the certificate is
  issued was not read beyond the function names.)
- The forwarder on the device sees everything in plain text, as spec 012 already accepts for
  `tailscale serve`: it runs on the owner's machine under the owner's control.
- N1.5 means the `Host` that reaches Sammy is the public name. It closes spec 012's open
  question on which `Host` a forwarder passes, **for this product, as read**.
- N1.6 means the hop asserts **no identity at all** for a public caller. `X-Forwarded-For` is
  the caller's internet address as the forwarder saw it; any other local program can forge that
  header on the loopback port, so it is not identity (constitution, principle II).
- Whether the forwarder closes its connection to Sammy when the remote caller leaves is still
  **unverified** (spec 012 R-T). If it does not, a waiting request is closed only by the approval
  wait.
- Cost and plan limits: **unverified**; not retrieved.

### R-N2. A tunnelling service run by a third party

One example's README was retrieved on 2026-12-28 from
`https://raw.githubusercontent.com/cloudflare/cloudflared/bd99fa85bd794273c8806e4ae6f2e665b8abd690/README.md`.

| # | Fact | Where | Label |
| --- | --- | --- | --- |
| N2.1 | The program is "a tunneling daemon that proxies traffic from the Cloudflare network to your origins"; the vendor's network "attracts client requests and sends them to you via this daemon, without requiring you to poke holes on your firewall". | `README.md` 3-5 | retrieved |
| N2.2 | Where TLS ends in such a service is not stated in that README. From familiarity: in the usual arrangement the service's edge ends the caller's TLS, reads the HTTP request (it must, to route and filter it), and sends it down the tunnel to the device. **The service can then read every request and every result.** | none | **unverified, from familiarity** |
| N2.3 | Some such services can also pass raw TCP without ending TLS, or can require a sign-in of their own before a request is passed on. | none | **unverified, from familiarity** |

**What follows (inferred).** If N2.2 holds for a service, that service is in the position spec
009's relay was in (#95): it reads every argument and every result, and it is run by a third
party. The device still decides every call. What the hop asserts about the caller is whatever
the service is configured to assert; Sammy could not verify it and must not treat it as identity.

### R-N3. A relay the owner runs on a small server of their own

Nothing was retrieved. This is reasoning from what is in the repository.

- The device dials out to the owner's server and keeps a connection open; the server has the
  public address and passes connections down. That is the shape of spec 009's prototype (read:
  `docs/verification/remote.md` §5 to §7; AGENTS.md "it starts `sammy bridge` and binds loopback
  only").
- Two forms differ in who can read. If the server **ends** TLS, the owner's server reads
  everything, and whoever breaks into that server does too. If the server **passes the
  encrypted connection through** and TLS ends on the device, the server reads only addresses and
  sizes. (Inferred. The second form needs something on the device to end TLS and hold a
  certificate: either a forwarder program the owner runs there, or Sammy itself, which is #112.)
- Cost: a small rented server and its upkeep (patching, a certificate, monitoring), for as long
  as the feature is used. Amounts: **unverified**.
- A private network product can also be used for the device-to-server leg, with the owner's
  server running an ordinary reverse proxy. Same two forms, same question.

### R-N4. The owner's own router: port forwarding and a certificate

Nothing was retrieved. **All of this is unverified, from familiarity.**

- The router sends one public port to the laptop. A program on the laptop must listen on an
  address the router can reach, so **not loopback**; it must hold a certificate; the home
  address must have a name that follows it when it changes.
- Nobody is in the middle: no third party carries or reads the traffic.
- It fails outright where the internet provider gives no public address of the owner's own
  (shared addresses), or blocks incoming connections.
- It exposes the home network's address and puts a listening port of the laptop on the public
  internet, directly.

### R-N5. The comparison

| | Who ends TLS and can read requests and results | What the hop says about the caller | Cost | When the laptop sleeps |
| --- | --- | --- | --- | --- |
| **N1. Private network's public forwarding** | The forwarder on the device (retrieved, one product). The vendor carries encrypted bytes; it controls the name (inferred). | Nothing (retrieved, one product). | Unverified. | Nothing answers. What the caller sees is unverified. |
| **N2. Third-party tunnel** | Usually the service's edge (unverified). If so, the service reads everything. | Whatever the service is set to assert; not verifiable by Sammy. | Unverified. | The service answers with an error of its own (unverified). |
| **N3. Owner-run relay** | The owner's server if it ends TLS; the device if the server passes TLS through (inferred). | Nothing unless the owner builds it. | A server and its upkeep. | The relay answers with an error, or the connection fails. |
| **N4. Router port forward** | A program on the laptop. Nobody else. | Nothing. | None in money; needs a public address and a name (unverified). | The connection times out. |

In every row: **the hosted agent product itself, and the model provider behind it, read every
result Sammy returns.** That is what being the caller means. It is not a property of the route.

In every row: **when the laptop is asleep or off, no call is served.** Nothing queues calls for
later, and nothing should: a stored request would be a request Sammy answers after its caller
has gone (spec 011), and a stored result would be the owner's mail on someone else's machine.

### R-N6. How each route sits with the constitution

The constitution says: "Federation is opt-in. Local mode MUST keep working when a gateway is
down, and the device MUST NOT need a public listening port" (`.specify/memory/constitution.md`
97-98, read). And: "A gateway or remote party MAY narrow access. It MUST NOT be able to override
a local denial" (principle I).

| Route | Does a program on the device listen on a public address? | Reading against "MUST NOT need a public listening port" |
| --- | --- | --- |
| N1 | No. The device's forwarder receives connections over the private network; the public port is on the vendor's machines. Sammy stays on loopback. | The letter holds. The device is nonetheless reachable by anyone on the internet, through someone else's port. |
| N2 | No. The device dials out. | As N1. |
| N3 | No. The device dials out to the owner's server. | As N1. This is also the route spec 009 prototyped and the maintainer parked. |
| N4 | **Yes**: a port of the laptop is published by the router, and a program must listen beyond loopback. | Hardest to square. It is opt-in, so the device does not *need* it, but it is exactly a public listening port. It also contradicts spec 012's FR-011 (loopback only). |

In all four the feature is opt-in and local use does not depend on it, so "need" is not violated
in the strict sense. But the sentence was written when no route to the device from the internet
existed. Whether it should now say more is the maintainer's decision (decisions, D8).

"MUST NOT override a local denial" is kept in every route as long as the device's policy engine
decides each call, which spec 012 already requires (its FR-004, FR-069). An authorization server
or a tunnel can only stop a request from arriving.

## R-Z. Who the authorization server could be

| Candidate | What it would take | What it puts at risk | Label |
| --- | --- | --- | --- |
| **Z1. Sammy runs one, on the device** | A sign-in and consent page, token signing, key storage, a token endpoint, refresh-token rotation (A3.3), metadata (A3.2), and a way for clients to be known (A4). All of it served over HTTPS at a public address (A3.1). | Everything it serves is reachable by strangers before any sign-in. With client metadata documents it must fetch addresses that strangers name (A4.3). It is a second security product inside Sammy. It cannot be shown to work with a real client on loopback. | inferred from R-A |
| **Z2. One the owner already has or rents** (an identity provider) | The owner sets it up: registers Sammy's public address as a resource, arranges how the hosted product's client is known to it (A4), and gives Sammy the issuer's name and signing key. Sammy only checks tokens. | The provider can issue a token for Sammy to anyone it chooses; it is trusted for *who gets in*. The device's policy still decides *what they may do*. Whether a given provider binds tokens to a resource (A3.5), and supports a registration way the hosted product supports, is unknown per provider. | inferred; nothing retrieved about any provider |
| **Z3. The hosted product's own connector flow, with a fixed token** | Nothing new for sign-in: the product is given spec 012's token and sends it on each request. No authorization server exists. | Works only if the product lets its user supply a fixed token or header. **Unknown for every product.** A fixed token that does not expire, held on a vendor's servers, facing the public internet. | inferred; nothing retrieved about any product |
| **Z4. The hosted product's flow, as an OAuth client** | The product runs the flow of R-A against whatever authorization server Sammy's metadata names. That server is still Z1 or Z2. | As Z1 or Z2. | inferred |

**Stated plainly:** which of these a particular hosted agent product can use is not known here.
It is the first thing to find out, and only the product's own public documentation or a trial by
the maintainer can answer it.

**What does not depend on the answer (inferred).** Z1 and Z2 both need Sammy to be a resource
server: the `401`, the metadata document, the token check, the mapping from a checked token to a
client the owner registered. That part is common, bounded and testable with a stand-in. Z3 needs
none of it.

## R-X. What changes in the threat model once anyone on the internet can reach the listener

Spec 012 was written for callers on the owner's machines and private network. Its decisions were
taken with that in mind. Each row says what a public address changes.

| # | Topic | Under spec 012 (private) | With a public address | Label |
| --- | --- | --- | --- | --- |
| X1 | **Who can send bytes at all** | Programs on the device; devices on the owner's private network. | Anyone. Scanners find public names within hours (unverified, from familiarity). | inferred |
| X2 | **Code that runs before any credential is checked** | The HTTP parsing of the SDK's stack (`hyper`, `axum`, the runtime), reached only by the owner's own devices. Their `unsafe` and their error paths are unaudited (#32; spec 012 FR-050). | The same code, now reached by strangers. With OAuth, more: the metadata document and the `401` are served to anyone (R-A6.3), and a token-parsing library reads whatever a stranger sends as a token. If Sammy ran an authorization server (Z1): its whole surface too. | inferred |
| X3 | **Guessing and floods** | Fixed limits per client; "repeated refused credentials" slowed "for that source" (spec 012 FR-041, US6). | Behind a forwarder every request comes from loopback, so **there is no trustworthy "source"** to slow or lock (N1.6). A limit on refused requests is then global: either it does nothing, or it lets a stranger shut the owner's own agent out. MCP says servers MUST rate limit tool invocations (spec 012 R-M7). | inferred |
| X4 | **A stolen token** | A fixed token that never expires (D2), usable only from inside the private network. | With a fixed token (Z3): usable from anywhere, for ever, until revoked; and it is stored on the vendor's servers. With OAuth: an access token is short-lived (A3.3) and bound to Sammy's address (A2.5), but a refresh token on the vendor's side keeps the access alive, and the authorization server (not the owner at the device) decides how long. | inferred |
| X5 | **The "allow" rule (spec 012 D8)** | The owner may write a remote rule that serves message bodies without asking. Spec 012 records the consequence: whoever holds the token reads every covered message, with nothing shown at the device. | The same rule, if it applied to public callers, would hand that to whoever steals a token **from anywhere on the internet**, or to an authorization server that issues a token to the wrong party. Spec 012 has one `remote` profile for all HTTP clients (D7). So an "allow" written for a private-network agent would apply to a hosted one too, unless public callers get rules of their own. | inferred from spec 012 FR-026, FR-027 |
| X6 | **Burying the owner in prompts (#107)** | Bounded per client (spec 012 FR-041). The caller is one of the owner's own agents. | A hosted agent runs unattended and may loop. A stolen credential lets a stranger put prompts before the owner up to the bound, at any hour. Each prompt is a chance of a mistaken approval. | inferred; #107 observed earlier for local callers |
| X7 | **The owner is away** | The owner is usually at the device their agent is on, or nearby. | A hosted agent is used from anywhere. An "ask" rule then means: denied when the wait ends (spec 012 FR-038, 45 to 600 seconds). Approval through MCP is forbidden (constitution, principle I). | inferred |
| X8 | **Audit** | Names the remote client (D9). | Should also let the owner tell a public caller from a private one, and which issuer vouched for it, with no token text. The log is not rotated and not tamper-evident (SECURITY.md); a public flood grows it faster. | inferred |
| X9 | **Revocation** | Revoking a client at the owner console takes effect on the next request (spec 012 FR-017). | Must stay instant and on the device, whatever the token's remaining life: the device decides last. The authorization server's own revocation is outside Sammy and may be slow. | inferred |
| X10 | **Browser-borne requests** | Any `Origin` refused (D6). | Unchanged. The SDK does not do this by default (K7). An authorization server's sign-in page is a browser surface by nature (only under Z1). | inferred; K7 read in SDK source |
| X11 | **Who reads the traffic** | The private network's forwarder on the device. | Depends on the route (R-N5). Plus, always, the hosted product and its model provider. | inferred |
| X12 | **Mail content as a channel** | A message subject is untrusted data (constitution, principle V). | A hosted agent that reads a hostile message may be steered to search for and read more. With "ask" the owner sees each read. With "allow" nobody does. | inferred |
| X13 | **Who wrote and checked the code** | The repository's records say they were written by AI coding agents and that no person ran anything (`docs/verification/remote.md` §1; SECURITY.md "Most of it is design-level reasoning"). | The same, now facing the public internet. | read |

**What does not change.** The device's policy decides every call. A disallowed call never reaches
a mail provider. Nothing received over HTTP can approve, revoke or change a setting. There are
two tools, search and read; nothing can send, delete or run anything. An attacker who gets
through everything can read what the owner's rules for that caller allow, and no more.

## R-G. What the parked relay prototype (spec 009) still teaches

The prototype is parked (#95, #96). The maintainer's words in #102: reach "is expected to come
from a private network such as Tailscale, not from a relay that Sammy defines". Nothing here
reopens that. In this document "gateway" means only that prototype.

| # | Finding in spec 009's record | Relevance here | Label |
| --- | --- | --- | --- |
| G1 | **The device dials out and listens on nothing** (row RS01, `remote.md` §7). | Routes N1, N2 and N3 all have this shape. It is the property that keeps the constitution's sentence true in the letter. | observed earlier |
| G2 | **The gateway reads every argument and every result**, and "can do, at any time and without any caller, everything the remote instance's policy allows without approval" (`remote.md` §6, §7; #95). | Any hop that ends TLS is in the same position: a third-party tunnel that ends TLS (N2), or an owner-run relay that ends TLS (N3). A hop that carries only encrypted bytes (N1 as read; N3 with pass-through) is not, if nobody else holds a certificate for the name. **This is the question to ask of every route: where does TLS end?** | observed earlier; inferred |
| G3 | **The device cannot verify the remote caller**; it relies on the gateway's word (#8; `remote.md` §7, first row). | With a token checked on the device (spec 012), or an OAuth token whose signature and audience the device checks, the device verifies something itself. It still trusts the authorization server for who was given a token. | observed earlier; inferred |
| G4 | The caller's hop had no TLS, no authorization server, static secrets (#92). | #92 and #111 describe the same missing piece from two directions. If #111 is done, #92's content is answered for the no-relay design; #92 itself stays tied to the relay. | read |
| G5 | Local denials were never overridden; nothing arriving remotely approved, revoked, reloaded or paired (rows RG01 to RG04, RP09). | The property to keep, tested the same way with a hand-written hostile client. | observed earlier |
| G6 | One input was decided differently on the two paths because the SDK's parser dropped a repeated key (#27). | Already carried into spec 012's parity requirements. An OAuth layer adds a third parser (of tokens); its leniency needs the same suspicion. | observed earlier; inferred |

**A third-party tunnel compared with the parked relay (inferred).** Alike: the device dials out;
a middle party sits on the path; if it ends TLS it reads everything. Different: the relay was
Sammy's own design and code, paired with the device by keys, and the owner would run it; a
tunnel is someone else's program and service, with no pairing that Sammy can check. Different
again: with the relay the device trusted the relay's word about the caller; with a tunnel plus a
token checked on the device, the device trusts the tunnel for nothing about identity. The relay
was parked because it reads everything. A tunnel that ends TLS has that same property with a
third party as the reader.

## R-V. What can and cannot be shown with synthetic data on loopback

| Can be shown, on loopback, with synthetic data | How |
| --- | --- |
| The `401` challenge and the metadata document have the required content (A2.1 to A2.3). | A test client reads them. |
| A token from the configured issuer, for this resource, unexpired, is accepted; and each of: no token, wrong signature, unsigned, expired, not yet valid, wrong issuer, wrong audience, a token for another resource, a token in the address, two tokens, is refused the same way with the provider's call count at zero. | A **stand-in authorization server**: a test helper that holds a test key and signs tokens. It needs no network; it can run on loopback or just mint tokens in the test. |
| A valid token whose subject the owner has not registered gets nothing. Revoking the registration refuses the next request, whatever the token's remaining life. | Stand-in tokens. |
| Public callers are decided under their own rules; a private "allow" does not serve them. | Policy fixtures. |
| Limits, the global refusal budget, and that local clients and private-network clients are unaffected when it trips. | A hostile test client. |
| The full sign-in flow of R-A, end to end, against the stand-in (redirect, code, token), if the stand-in implements it. | Possible; it tests the stand-in as much as Sammy. Of limited value. |
| That the HTTP program makes no outward connection while checking tokens (if keys come from a file). | Spec 012's runtime socket check (its FR-053). |

| Cannot be shown here | Why |
| --- | --- |
| That any real hosted agent product can connect, sign in and call. | No product can be run here; none may be claimed (constitution, principle VI). |
| That a real identity provider issues tokens Sammy accepts, bound to Sammy's address. | Needs a real account; live credentials are forbidden here. |
| A real public name, a real certificate, a real tunnel or forwarder. | Needs a public address and third-party services. The stand-in runs on plain HTTP on loopback, which the specification forbids for a real authorization server (A3.1). |
| Where TLS really ends on a given route. | Read in one product's source (N1.3); never observed. |
| What a forwarder does when the remote caller disconnects, or when the laptop sleeps. | Unverified in spec 012 too. |
| Behaviour under real internet scanning. | Needs exposure. |
| Anything on macOS beyond CI on loopback; anything on Windows. | As in spec 012. |

Each "cannot" becomes a numbered manual step in the verification record, marked "not observed"
until a person runs it, with synthetic mail only.

## Things that make #111 harder than its title

1. **The deciding fact is missing.** What the maintainer's hosted agent requires is unknown
   (sign-in style, registration, MCP revision, fixed token or not). The cheapest route (Z3) and
   the standard route (Z1/Z2) differ by an order of magnitude in work.
2. **The SDK gives no server-side authorization** (K4). Being a resource server is new code or a
   new package, in front of strangers.
3. **OAuth needs an authorization server, and somebody must run it** (R-Z). Sammy running one is
   a second product, with outward connections and a browser surface.
4. **Spec 012's "connects nowhere" (FR-007) collides with fetching keys or asking an
   authorization server about a token** (R-A6.7).
5. **Spec 012's one `remote` profile and its permitted "allow" (D7, D8) were decided for a
   private network.** On a public address they need deciding again (X5).
6. **"Slow that source down" has no source behind a forwarder** (X3).
7. **Approval at the device meets a caller that is used when the owner is elsewhere** (X7).
8. **Only the newest MCP revision is served** (spec 012 D15). Whether a hosted product speaks it
   is unknown.
9. **Almost none of the public part can be observed here** (R-V). A release could not honestly
   say "works with hosted agents" on this project's own evidence.
10. **Spec 012 is not built.** Everything here stands on a program that does not exist yet.

## What is unverified

- Everything about any hosted agent product.
- Everything about any identity provider.
- Every RFC and the OAuth 2.1 draft: not retrieved. In particular how a resource server validates
  a token (OAuth 2.1 §5.2), and the exact content of protected resource metadata (RFC 9728).
- Tailscale Funnel beyond the six source facts of R-N1: cost, limits, how certificates are
  issued, disconnect behaviour, what a caller sees when the device is asleep. Other private
  network products: not looked at.
- Third-party tunnels beyond one README sentence; owner-run relays; router port forwarding: from
  familiarity only.
- The SDK facts K2 to K9 were read in source and **not run**. The absence in K4 was established
  by search.
- Nothing in this document was run. Every "would" is a design statement.
