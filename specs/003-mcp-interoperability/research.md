# Research: Test MCP Interoperability Before Choosing the Transport

**Feature**: `specs/003-mcp-interoperability` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

This file records what was read while planning, what each source documents, what was run in a
throwaway directory outside the repository and what it showed, what was only inferred, and the
planning decisions that follow. It feeds `docs/decisions/03-mcp.md`; it is not that document and
reaches no verdict. **Nothing here is a pass.** The observations below were made once, on one
Linux host, with throwaway code that is not in the repository. Implementation repeats every one of
them with the committed prototype before any of it is reported as a result.

## How to read the labels

| Label | Meaning |
| --- | --- |
| **documented** | A source listed under "Retrieved in this run" says it. Cited by source ID. |
| **observed in planning** | Seen in the output of a command run on 2026-12-23 on the planning host (Linux x86_64, rustc and cargo 1.97.0, Node 22.24.0, npm 10.9.9), against throwaway code outside the repository. The command or check is given. It is evidence for the plan, not a result of the feature. |
| **inferred** | Reasoned from documented or observed facts. Not stated by a source and not seen. |
| **untested** | Neither documented in what was read nor observed. |

A statement that a source "does not mention" something means only that it was not found in the
pages listed as read. It is never a claim about what the specification as a whole says.

## Prerequisites: decisions 01 and 02

Both were read in full. Both are on unmerged branches (pull requests #11 and #22); their
acceptance by the maintainer is pending. This plan assumes they stand as written.

| Taken from | What | What would change here if it changed |
| --- | --- | --- |
| 01, L1 | A client-launched stdio server is `stop` as the enforcement point; "a stdio server over a fake provider, used to test the protocol with synthetic data, is not an enforcement deployment" | Nothing in the prototype. The local recommendation (R15) names the owner-started service (L2) as what to build on; if L1's verdict changed, that recommendation would be rewritten. |
| 01, MCP authority | Revision 2026-07-28; specification read from its source repository at commit `fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad` | R1 and every `PD` finding. |
| 01, profiles | Indistinguishable local callers share one profile; one remote profile per paired gateway; the tool list may not differ per connection (issue #9) | R8, R9 and the federation analysis. |
| 01, F1 | Federation is `revise`: device-initiated connection, device decides last, gateway may narrow and cannot override a denial, caller's token is not passed through | The federation analysis and R16. |
| 02, `mail.search` | The three arguments, validation order, matching, ordering, limit, result shape, the closed error set, "no error carries what was sent" | The whole mapping (R6 to R10) and the mock provider. |
| 02, left to SP-003 | "The mapping onto MCP messages"; "what a repeated JSON key means is left to the transport" | R6 and R10 answer them. |
| 02, left to SP-004 | "How a denial is reported" | R9 is provisional for that reason. |
| 02, fixtures | `fixtures/mail/store.json` (two accounts, aliases `personal-inbox` and `work-inbox`, ten messages) and `cases.json` (23 recorded cases) | The mock provider's data and the conformance run (R11). |

## Source register

### Retrieved in this run

All were read from a clone of the named repository on 2026-12-23. Raw URL form for a
specification page:
`https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/<path>`.

**MCP specification** — repository `modelcontextprotocol/modelcontextprotocol`, commit
`fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad` (committed 2026-12-21; the same pin as decisions 01
and 02). The repository's tag `2026-07-28` points at commit
`5f5440bb26a62e2cf3440b92da5a667efa03b267` (2026-07-28); between the tag and the pin, 28 files
under `docs/specification/2026-07-28/` and `schema/2026-07-28/` differ (`git diff --stat`). What
is cited below is the text at the pin.

| ID | Page (under `docs/specification/2026-07-28/` unless a full path is given) | Read |
| --- | --- | --- |
| P1 | `basic/index.mdx` | whole page |
| P2 | `basic/versioning.mdx` | whole page |
| P3 | `server/discover.mdx` | whole page |
| P4 | `basic/transports/stdio.mdx` | whole page |
| P5 | `basic/transports/index.mdx` | whole page |
| P6 | `server/tools.mdx` | whole page |
| P7 | `changelog.mdx` | whole page |
| P8 | `basic/transports/streamable-http.mdx` | lines 1–300 and 586–660 only |
| P9 | `basic/authorization/index.mdx` | lines 8–80 and 254–345 only |
| P10 | `basic/authorization/security-considerations.mdx` | headings and the sentences containing MUST only |
| P11 | `server/utilities/caching.mdx` | the parts on `ttlMs` and `cacheScope` only |
| P12 | `basic/patterns/cancellation.mdx` | the parts on cancellation and timeouts only |
| P13 | `schema/2026-07-28/schema.ts` (repository root path) | the definitions of `CallToolResult`, `DiscoverResult`, `CacheableResult`, `UnsupportedProtocolVersionError` and request `_meta` only |

**Official Rust SDK** — repository `modelcontextprotocol/rust-sdk`, tag `rmcp-v3.17.0`, commit
`e447c074e8391165a9dc4e4c6ce27768cb9f3696` (2026-12-22).
URL form: `https://github.com/modelcontextprotocol/rust-sdk/blob/e447c074e8391165a9dc4e4c6ce27768cb9f3696/<path>`.

| ID | File | Read |
| --- | --- | --- |
| K1 | `README.md` | the statement of supported revisions |
| K2 | `Cargo.toml` (workspace), `crates/rmcp/Cargo.toml` | version, edition, toolchain, licence, features, dependencies |
| K3 | `crates/rmcp/CHANGELOG.md` | entries 3.15.0 to 3.17.0 |
| K4 | `crates/rmcp/src/model.rs` | `ProtocolVersion::KNOWN_VERSIONS` and the types used by the experiment |
| K5 | `crates/rmcp/src/handler/server.rs` | the `ServerHandler` trait and its defaults |
| K6 | `crates/rmcp/src/service/server.rs` | `ServerInitializeError`, lines 585–700 of the serve loop |
| K7 | `crates/rmcp/src/transport/io.rs`, `transport/child_process.rs` | the stdio transport and the lines containing `unsafe` |
| K8 | crates.io record for `rmcp` 3.17.0, as printed by `cargo info rmcp` (`https://crates.io/crates/rmcp/3.17.0`) | version, licence, `rust-version` |

**Gateways** (for the federation comparison only).

| ID | Source | Pin | Read |
| --- | --- | --- | --- |
| G1 | `docker/mcp-gateway` | commit `4b5180c5ba8e1b456c53b36b7f90f17964131a16` (2026-11-19) | `README.md` lines 1–120 and the lines matching transport terms; `docs/security.md` lines 30–70; `go.mod` (Go version, SDK line); `LICENSE` heading |
| G2 | `IBM/mcp-context-forge` | commit `336b7f350acc61550cbad85779355df455d55fa8` (2026-12-22) | `docs/docs/using/reverse-proxy.md` lines 1–120 and 300–379; `docs/docs/manage/securing.md` lines 388–402; the lines of `docs/docs/manage/configuration.md` matching `PROTOCOL_VERSION`, `MCP_INBOUND_PROTOCOL_MODE` and `REVERSE_PROXY`; `LICENSE` heading |

### Not retrieved in this run

Nothing is attributed to any of these.

| ID | Source | URL | Reason |
| --- | --- | --- | --- |
| N1 | The published MCP specification site | `https://modelcontextprotocol.io/specification/2026-07-28` | Refused by the working environment's network policy. The same text was read from the source repository (P1 to P13); that the published pages equal the repository text at the pin is **untested** (issue #10 already tracks this comparison). |
| N2 | The unread parts of P8, P9, P10, P11, P12 and P13, and every specification page not listed above (among them resources, prompts, tasks, elicitation, the authorization extensions) | as the URL form above | Not read; outside what the prototype uses. The federation analysis must read P8, P9 and P10 in full before citing them (task in `tasks.md`). |
| N3 | The source and documentation of the MCP Inspector | `https://github.com/modelcontextprotocol/inspector` | Not read. The Inspector was only run (see O14 to O17). What it is documented to do is not stated here. |
| N4 | `agentgateway/agentgateway` | `https://github.com/agentgateway/agentgateway` | Cloned (commit `07bd4c6fcbd2365852c56cdc4881391a1cfb593d`) but no page read. |
| N5 | The TypeScript and Python MCP SDKs, as libraries for a probe | `https://www.npmjs.com/package/@modelcontextprotocol/sdk`, `https://pypi.org/project/mcp/` | Only the registries' version numbers were seen (npm `latest` 1.32.3; PyPI 2.4.1). Neither was read or run directly. |
| N6 | JSON-RPC 2.0 | `https://www.jsonrpc.org/specification` | Not opened. Where this file mentions what JSON-RPC expects (O9), that is from P1's list of error codes only. |

## What the specification documents (revision 2026-07-28 at the pin)

| ID | Finding | Source |
| --- | --- | --- |
| PD1 | The protocol is stateless. There is no `initialize` handshake and no session; each request is self-contained. | P1, P2, P7 |
| PD2 | Every request MUST carry `_meta["io.modelcontextprotocol/protocolVersion"]` and `_meta["io.modelcontextprotocol/clientCapabilities"]`. `clientInfo` SHOULD be sent; it is self-reported and is not for security decisions. A request missing a required field is rejected with `-32602`. | P1, P2 |
| PD3 | Servers MUST implement `server/discover`. A client MAY call it; on stdio it is RECOMMENDED as a probe. The result carries `supportedVersions`, `capabilities`, server information under `_meta`, optional `instructions`, and the required `ttlMs` and `cacheScope`. | P3, P13 |
| PD4 | A request for a revision the server does not support is answered with `-32022` (`UnsupportedProtocolVersionError`), whose `data` MUST contain `supported` and `requested`. | P2, P13 |
| PD5 | Error codes: `-32700`, `-32600` to `-32603` (JSON-RPC); `-32020` header mismatch, `-32021` missing required client capability, `-32022` unsupported version. `-32000` to `-32019` are legacy and not to be used. Application codes should lie outside `-32768` to `-32000`. | P1 |
| PD6 | Every result MUST carry `resultType` (`complete` or `input_required`). | P1, P13 |
| PD7 | stdio: the client launches the server as a subprocess; messages are newline-delimited JSON-RPC with no embedded newline; the server MUST NOT write anything to stdout that is not a valid MCP message; it MAY write UTF-8 logging to stderr; shutdown is by the client closing stdin, and the server SHOULD exit on end of input; the server MUST NOT send requests to the client. | P4 |
| PD8 | A custom transport over a byte stream (for example a Unix socket) SHOULD reuse the stdio framing. | P5 |
| PD9 | The set of tools returned by `tools/list` "MUST NOT vary per-connection or as a side effect of other requests on the connection"; it "MAY vary by the authorization presented on the request"; it MAY change over time; order SHOULD be deterministic. The result requires `ttlMs` and `cacheScope` (`public` or `private`); servers MUST NOT rely on `cacheScope` for access control. | P6, P11 |
| PD10 | Tool names SHOULD match `[A-Za-z0-9_.-]{1,128}`. `inputSchema` is JSON Schema (2020-12 by default). `outputSchema` is optional; if it is provided, servers MUST return structured results that conform to it and clients SHOULD validate them. Structured content SHOULD also be serialized in a text content block. | P6 |
| PD11 | Two kinds of error. **Protocol errors** (unknown tool, malformed `tools/call` request, server errors) are JSON-RPC errors; the page's example is `-32602` with the message `Unknown tool: invalid_tool_name`. **Tool execution errors** (input validation, business logic) are results with `isError: true`. | P6 |
| PD12 | Servers MUST validate all tool inputs and MUST implement access controls. | P6 |
| PD13 | Authorization: HTTP transports SHOULD follow the OAuth 2.1-based specification; stdio SHOULD NOT, and takes credentials from its environment. A bearer token accompanies every HTTP request. Servers MUST validate that a token was issued for them (audience, RFC 8707), MUST NOT accept or transit other tokens, and MUST NOT pass the token they received through to an upstream service. Responses 401, 403, 400. Protected resource metadata per RFC 9728. | P9 (parts read), P10 (MUST sentences) |
| PD14 | Streamable HTTP: one endpoint; each message is its own POST; the reply is JSON or a request-scoped event stream; no sessions, no standing GET stream, no resumption (a broken stream loses the request, which is re-issued with a new ID); headers `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` are required and MUST match the body (otherwise 400 and `-32020`); unknown method gives 404 and `-32601`; servers MUST validate `Origin` and SHOULD bind to localhost when local; closing the stream cancels the request. | P8 (parts read) |
| PD15 | Timeouts and cancellation: implementations SHOULD set a timeout per request and cancel on expiry; cancellation over stdio is `notifications/cancelled`. | P12 (parts read), P4 |
| PD16 | **No mention found**, in the pages listed as read, of: pairing a device, routing a request to a named device, a device behind NAT, a device-initiated connection, or revoking a grant during a call. A `grep` of `basic/` for "revoc" found only token-related text in the authorization pages, which were not read in full. | search of P1 to P12 |
| PD17 | `CallToolResult.structuredContent` is described as conforming to the tool's `outputSchema` if one is defined. The parts read do not say whether this applies to a result with `isError: true`. | P13, P6 |

## What the SDK's own sources document (rmcp 3.17.0)

| ID | Finding | Source |
| --- | --- | --- |
| KD1 | "This SDK implements the stable MCP `2026-07-28` specification while remaining fully compatible with the `2025-11-25` release and earlier." | K1 |
| KD2 | `ProtocolVersion::KNOWN_VERSIONS` lists 2024-11-05, 2025-03-26, 2025-06-18, 2025-11-25 and 2026-07-28. | K4 |
| KD3 | Version 3.17.0, edition 2024, `rust-version = "1.88"`, licence Apache-2.0. crates.io reports the same three values for 3.17.0. | K2, K8 |
| KD4 | Changelog: 3.15.0 "add missing resultType on 2026-07-28"; 3.16.0 "reject server-to-client requests on 2026-07-28"; 3.17.0 dated 2026-12-22. The 2026-07-28 support is recent and still being corrected. | K3 |
| KD5 | Default features: `base64`, `chrono`, `macros`, `server`, `skill-digest`. The `server` feature adds `schemars`, `pastey`, `uuid` and the async read/write transport; `transport-io` adds tokio's standard streams. | K2 |
| KD6 | `ServerHandler` has `get_info`, `supported_protocol_versions` (default: all known), `discover`, `list_tools`, `call_tool`, and `get_tool`, whose default returns nothing and so skips the SDK's own argument validation. A handler can be written by hand, without the macros. | K5 |
| KD7 | The serve loop does not return to the caller until an `initialize` request or the first valid non-discover request arrives. `server/discover` is answered inside that loop as a "bootstrap probe". If input ends first, `serve` returns `ServerInitializeError::ConnectionClosed`. `ServerInitializeError::ExpectedInitializeRequest` carries the received message and formats it with `{:?}`. | K6 |
| KD8 | The crate contains `unsafe` in three places: `libc::fcntl` in `transport/io.rs` (Linux only, in the test module; corrected in review) and `libc::kill` / `getpgid` in `transport/child_process.rs` (client side, behind a feature; `getpgid` in its test module). `stdio()` itself returns tokio's standard streams. | K7 |
| KD9 | The SDK logs through `tracing` (179 call sites found by `grep`). What each would print was not read. | K4 to K7, search |

## What was observed in planning

Three throwaway crates were built under a scratch directory outside the repository: `exp1`, a
hand-implemented `ServerHandler` over `rmcp = "=3.17.0"` with
`default-features = false, features = ["server", "transport-io"]`, tokio (`rt`, `macros`,
`io-std`) and `serde_json`, advertising only 2026-07-28, with a hand-written strict schema and
its own two-line data; `exp2`, the same with a wrapper around the transport's `send` (the
"scrubber"); `exp3`, `exp1` with a `oneOf` output schema. Requests were sent with a hand-written
Python script writing JSON lines to the server's standard input (`python3 -I probe.py`), and with
`npx -y @modelcontextprotocol/inspector@2.20.0 --cli <server> …`. None of this code is in the
repository and none of it used the fixture files.

| ID | Observation | Check |
| --- | --- | --- |
| O1 | `exp1` compiled on the first attempt in 24.5 s with rustc 1.97.0, with `unsafe_code = "forbid"` set for its own code. | `cargo build` |
| O2 | `server/discover` with the two required `_meta` fields returned `resultType: "complete"`, `supportedVersions: ["2026-07-28"]`, `capabilities: {"tools":{}}`, `ttlMs: 0`, `cacheScope: "private"` and the server information under `_meta`. | probe, request 1 |
| O3 | `tools/list` returned the tool with the hand-written `inputSchema` and `outputSchema` unchanged, object keys in alphabetical order, plus `resultType`, `ttlMs: 0`, `cacheScope: "private"`. | probe |
| O4 | `tools/call` returned `content` (text), `structuredContent` and `isError: false`. The same call sent as the first message to a fresh server, with no discovery, returned the same result. | probe, two launches |
| O5 | A handler returning `McpError::invalid_params("Unknown tool", None)` produced `{"error":{"code":-32602,"message":"Unknown tool"}}`. With the server started so that the tool was not listed, `tools/list` returned `tools: []` and `tools/call` by name reached the handler and was refused the same way. | probe; second launch with an argument |
| O6 | A string `limit` produced a result with `isError: true` and the handler's structured error. An argument outside the schema (`account`) was **not** rejected by the SDK; the handler received it. | probe |
| O7 | A request without `_meta` was answered `-32602` with a message naming the two missing keys; one without the capabilities, `-32602` naming that key. Protocol version `1900-01-01` was answered `-32022` with `data.requested` and `data.supported`. | probe |
| O8 | The older `initialize` request (2025-11-25) was answered `-32022`, after which the server process ended with a failure status and answered nothing further. | probe; `printf … \| server; echo $?` |
| O9 | A line that is not JSON, and a JSON object followed by other text, received **no reply**; the next request was answered normally. A request with `id: null` and a batch (array) each received `{"jsonrpc":"2.0","error":{"code":-32600,"message":"Invalid request"}}` with no `id`. A notification received no reply. | probe |
| O10 | An unknown method received `-32601` whose `message` was **the method string the caller sent**. | probe (`nope/nope`, `ping`) |
| O11 | **`"arguments": "secret-text-here"` received `-32602` with `data.detail: "invalid type: string \"secret-text-here\", expected a map"`** — the caller's value repeated in the error. A missing `name` received ``data.detail: "missing field `name`"``. The handler was not called in either case. | probe |
| O12 | An argument object with the key `limit` twice (`"limit":"x","limit":5`) succeeded; in the reverse order it failed validation. The last occurrence is used; the handler sees one value and cannot tell a key was repeated. | probe |
| O13 | With the scrubber (`exp2`): the replies of O10 and O11 became `-32601 "Method not found"` and `-32602 "Invalid params"` with no `data`; `-32600`, `-32022` and all results were unchanged. | same probe against `exp2` |
| O14 | Inspector 2.20.0 with its default protocol era failed against `exp1`: the server answered `-32022` (requested 2025-11-25). With `--protocol-era modern` and with `auto`, `--method tools/list` listed the tool and its schemas. | `npx … --cli` |
| O15 | Inspector, `--protocol-era modern --method tools/call --tool-name mail.search --tool-arg …`, returned the content and the structured content. | `npx … --cli` |
| O16 | Inspector refused `--tool-name mail.send` on the client side (`tool_not_found`) and sent nothing. | `npx … --cli` |
| O17 | **Inspector validated an error result against the output schema.** Against `exp1` (output schema describing only the success shape), a call with an out-of-range limit was reported as `data must have required property 'messages', data must NOT have additional properties`. Against `exp3` (output schema `oneOf` success or error) the same call was accepted and reported as `tool_is_error` with the structured error shown. | `npx … --cli … --tool-arg limit=9` against both |
| O18 | The server's standard output carried protocol lines only; the diagnostics written by the experiment went to standard error; nothing from the SDK appeared on either stream beyond its replies (no `tracing` subscriber was installed). | every run |
| O19 | A server that received only `server/discover` and then end of input answered the discovery and then `serve` returned `ConnectionClosed`; the experiment's `main` printed the error and exited with status 1. After matching that variant and returning success, the exit status was 0 for end of input after nothing, after discovery only, and after discovery and a list. | `printf … \| server; echo $?` |
| O20 | Resolved dependency set of `exp1`: 70 packages in the lock file; 63 distinct packages in `cargo tree -e normal` on Linux. Licences in `cargo metadata`: MIT, Apache-2.0, Unlicense, Zlib, Unicode-3.0 and combinations (one path package without a licence field: the experiment itself). Highest declared `rust-version`: 1.89 (`uuid` 1.30.0); `rmcp` 1.88; `tokio` 1.85. On Windows targets the tree adds `windows-sys` and `windows-link`. | `cargo metadata`, `cargo tree` |
| O21 | Layout check: a copy of the repository's root package with a nested `experiments/mcp/` directory holding its own `[workspace]` (members `mock` and `probe`) and its own lock file. At the root, `cargo fmt --all -- --check`, `cargo clippy … --locked` and `cargo test --locked` behaved as before and did not see the nested packages. In the nested workspace, `cargo clippy --all-targets --all-features --locked -- -D warnings` and `cargo test --all-features --locked` passed with `RUSTFLAGS=-D warnings`; an integration test in `mock` found the server through `CARGO_BIN_EXE_sammy-mcp-mock` and drove it through the `probe` library, a development dependency; `cargo tree -p sammy-mcp-probe -e normal` listed `serde_json` and its four dependencies and no `rmcp`. | scratch copy; commands as named |
| O22 | npm and PyPI were reachable. Node, npm and Python 3.13 are installed on the planning host. | `npm view`, `pip index` |

**Not observed**: anything on macOS or Windows; anything with the fixture files; anything over
HTTP; any behaviour of a real MCP host application; what the SDK logs when a `tracing` subscriber
is installed; what the server does after `-32022` on a non-`initialize` request (whether it keeps
serving).

## What is inferred

| ID | Inference | From |
| --- | --- | --- |
| I1 | The SDK can express the `mail.search` contract over stdio at 2026-07-28, provided the handler does all argument validation itself and the server's outbound errors pass through a scrubber. | O2 to O7, O11, O13 |
| I2 | Without the scrubber the SDK cannot meet decision 02's rule that no error repeats what was sent, because the errors of O10 and O11 are produced before any server code runs. | O10, O11, K6 |
| I3 | Rejecting a repeated argument key cannot be expressed through the SDK: the parser has already kept the last value. It would need the server to parse the raw line itself. | O12 |
| I4 | An output schema must describe error results as well as successes, or a validating client rejects every tool-level error. | O17, PD10, PD17 |
| I5 | A hand-written probe is necessary, not only preferable: a client library refuses to send the call that shows invocation is enforced. | O16 |
| I6 | With no authorization presented on stdio, PD9 leaves exactly one tool list per server at a time: per-caller lists are not available on a shared local connection, which matches decision 01's shared profile. The list may still differ between remote callers by "the authorization presented", which is the opening issue #9 asks about. | PD9, PD13 |
| I7 | An SDK error value must never be formatted into a diagnostic, since at least one variant contains the received message. | KD7 |
| I8 | Adopting the SDK in the product would raise the minimum toolchain from 1.85 to at least 1.89 and add an async runtime and about sixty packages. Keeping it out of the root package avoids deciding that here. | O20, KD3 |
| I9 | The SDK's own `unsafe` (KD8) is not compiled into the mock on any platform (corrected in review). | K7; not verified by a build audit |
| I10 | Neither gateway read supplies device-side enforcement or per-device revocation; whatever is extended, the device's own decision and the pairing record remain Sammy's. | GD1 to GD5, PD16 |

## What the gateways' sources document

| ID | Finding | Source |
| --- | --- | --- |
| GD1 | Docker MCP Gateway is a Docker CLI plugin (Go; licence MIT) that runs MCP servers as containers and exposes them through one gateway, over stdio by default or over `sse` or `streaming` HTTP with `--port`. | G1 README |
| GD2 | Its HTTP transports require a bearer token by default, read from an environment variable or generated; `Origin` is accepted from localhost only. | G1 `docs/security.md` |
| GD3 | In the parts read there is no mention of a server that connects outward to the gateway, of NAT, or of the 2026-07-28 revision; `go.mod` requires `modelcontextprotocol/go-sdk` v1.4.1. | G1, search of README and `docs/` |
| GD4 | ContextForge (Python; licence Apache-2.0) documents an "MCP Reverse Proxy": a client beside a local stdio server opens an outbound WebSocket or SSE connection to a remote gateway and "tunnels all MCP protocol messages through this persistent connection", for "firewall traversal" and "NAT bypass", authenticated by a bearer token, with reconnection and a keepalive. Its endpoints are disabled by default. | G2 `reverse-proxy.md`, `configuration.md` |
| GD5 | ContextForge's configuration documents a default `PROTOCOL_VERSION` of `2025-06-18` and an inbound mode `auto` that "accepts all supported protocol versions including `2026-07-28`". Which revision the reverse-proxy tunnel speaks to the local server is not stated in the parts read. | G2 `configuration.md` |

## Planning decisions

### R1. Revision 2026-07-28 only

The mock advertises and serves exactly one revision (`supported_protocol_versions` returns
`[2026-07-28]`). Any other revision, and the older handshake, get `-32022` (O7, O8). Rationale:
decision 01 names this revision; serving the older era would bring back the handshake state that
the stateless design removed. Alternative rejected: the SDK default (all five revisions), which
would accept `initialize`.

### R2. The official Rust SDK, pinned exactly, with the smallest feature set

`rmcp = { version = "=3.17.0", default-features = false, features = ["server", "transport-io"] }`.
The exact pin makes the transcript evidence about one version. No macros: the handler and the
schemas are written by hand, so the listed schema is the reviewed text and not generated output.
Alternatives rejected: default features (adds `base64`, `chrono`, the macros and skill support,
none used); a hand-written server without the SDK (the prompt says to try the SDK first, and it
worked).

### R3. Scrub the SDK's outbound errors

All outbound messages pass through a wrapper around the transport. For an error message it keeps
`code`, replaces `message` by the fixed text for that code unless it is already one of the fixed
texts, and removes `data`, except for `-32022`, whose `data` the specification requires (PD4).
This is the measure for the failing example O11 (and O10). It is the smallest thing that worked
(O13). The failing example itself is kept reproducible as a second, tiny binary without the
wrapper, with a test that asserts the echo still happens, so that a later SDK version that fixes
it is noticed. Alternative rejected: parsing every inbound line before the SDK (larger, and
duplicates the SDK).

### R4. Never print SDK values; install no log subscriber

Diagnostics on standard error come from a closed set of fixed lines carrying at most a grant
name, a method class and an outcome code (I7, KD9). No `tracing` subscriber is installed, so the
SDK logs nothing (O18).

### R5. Exit cleanly on end of input

`ServerInitializeError::ConnectionClosed` and a normal close are a successful exit (O19); a
refused handshake is a distinct non-zero status with a fixed diagnostic line. Any scenario that
may end the server is run against its own launch.

### R6. Mapping of outcomes (detail in `contracts/mcp-mapping.md`)

Mail-contract outcomes are tool-level results: success as `structuredContent` plus the same JSON
as text, `isError: false`; `invalid_request` (with `field`), `unknown_mailbox` and `denied` as
`structuredContent {"error":{"code":…}}`, the same JSON as text, `isError: true` (PD11: input
validation and business logic are tool execution errors). Tools that cannot be called are
protocol errors `-32602` with the fixed message `Unknown tool` (PD11), without the name the
page's example includes, because decision 02 and the constitution forbid repeating what was sent.

### R7. The output schema is `oneOf` success or error

From O17 and I4. The alternative — error only in the text block, no structured error — loses
machine-readable codes; the alternative of no output schema loses the check the prompt asks for
("verify structured result schemas").

### R8. Three built-in stand-in grants, chosen at launch

`none` (nothing granted; the default when no argument is given, so the mock denies by default),
`personal` (`mail.search` on `personal-inbox` only) and `all` (`mail.search` on any alias; used
only to run the 23 recorded cases, which include a search of the work alias and two unbound
aliases). Chosen by one launch argument. This satisfies PD9 (the list does not vary per
connection or by request) and matches I6. It is a stand-in, not the policy engine, and launch-time
selection is the L1 weakness decision 01 describes; the document says so.

### R9. Order: validation, grant, provider; `denied` before alias lookup

An alias outside the grant gives `denied` whether or not it is bound, so the reply does not
reveal which aliases exist. `unknown_mailbox` is reachable only for an alias the grant covers.
The shape of `denied` is provisional for SP-004 (decision 02 leaves it there); issue to file
below. Decision 02's own precedence question is issue #23.

### R10. A repeated argument key: the last occurrence is the value

Observed (O12), not chosen: the SDK's parser decides. The rule recorded is that validation, the
grant and the provider act on that one value, so a repeated key cannot make them disagree.
Rejecting repeated keys is not expressible through the SDK (I3); whether the production server
must reject them is an issue to file.

### R11. The mock provider reuses decision 02's rules and is checked by its recorded cases

The store is compiled in from `fixtures/mail/store.json` (no file is read at run time, so no path
appears anywhere). An automated test sends all 23 requests of `cases.json` through the protocol
under the grant `all` and compares each outcome with the recorded expectation. The evaluator in
`tests/mail_contract.rs` is a test oracle inside a test file of the root package and cannot be
imported; the mock provider is a second, independent implementation of the same written rules,
which is itself a check on the contract's wording.

### R12. The probe is a separate package that depends on `serde_json` only

It builds request lines and parses replies itself. It is a library plus a small binary; the
mock's integration tests use the library as a development dependency (O21). Independence is
checked structurally: a test asserts the probe's manifest lists exactly one dependency and that
no source file of the probe names `rmcp`. The Inspector is a one-off cross-check, recorded as
observed once (O14 to O17 are the planning run; implementation repeats it against the committed
mock).

### R13. The transcript is a committed text file compared byte for byte

Requests are recorded exactly as sent; replies are recorded in canonical form (parsed and
re-serialized with sorted keys) so that the file does not depend on the order in which a library
writes object members. Nothing is masked. Format in `contracts/transcript.md`. The repository's
`.gitattributes` (`* text=auto eol=lf`) keeps line endings identical on Windows checkouts.

### R14. A separate workspace under `experiments/mcp/`, run by CI on all six platforms

The root package stays without dependencies, at `rust-version` 1.85, and without an async
runtime or a protocol library (I8; constitution IV). The nested workspace has its own manifest and
lock file (O21). Because the root CI commands do not see it (O21), the CI workflow gains steps
that run format check, clippy and tests for it with `--manifest-path` and `--locked`, in the lint
job and in the six-platform test matrix; otherwise repeatability would be claimed and not
observed. Alternative rejected: adding the SDK to the root package as a development dependency
(pulls sixty packages and a higher toolchain into every root build). Alternative rejected: one
package with two binaries (the probe would share the server's dependency set, so independence
would rest on assertion).

### R15. Starting hypothesis for the local recommendation

`revise`, not `go`: build the local server on this SDK and revision, behind an adapter that owns
the scrubber and keeps every SDK type out of the policy core; carry the stdio framing over the
owner-started service's restricted local connection (PD8) with a client-launched relay, as L2 of
decision 01 describes. The prototype shows the protocol half only. The document decides; this is
the hypothesis the evidence is gathered against.

### R16. Starting hypothesis for the remote recommendation

MCP supplies the remote client's hop (PD13, PD14, PD15) and nothing behind it (PD16). Pairing,
the device link, routing to a named device, device authentication, deadlines across the link and
revocation are Sammy's under either option. Extending ContextForge's reverse proxy (GD4) costs
little code but puts a large service and its static bearer token on the path and leaves its
revision handling unclear (GD5); owning a small broker costs a new component but keeps the link
protocol, freshness and revocation in one place. Hypothesis: prototype against an owned minimal
broker in SP-009, conditional on issues #5 and #8. To be confirmed or overturned by the full
reading the tasks require.

## Issues to file during implementation

Existing issues are referenced, not duplicated: #5 (revocation during a call), #8 (end-to-end
verification of a remote caller), #9 (per-caller tool lists; this work records what the revision
says and leaves the issue for the maintainer to close), #10 (published pages versus repository
text), #23 (error precedence for `mail.search`).

| Key | Title (proposed) | Why |
| --- | --- | --- |
| NI-1 | The Rust MCP SDK repeats caller input in protocol errors; decide whether the scrubber is permanent | O10, O11, R3 |
| NI-2 | Decide whether Sammy's server must reject a repeated argument key | O12, R10 |
| NI-3 | Decide whether unparseable input must be answered with a parse error | O9 |
| NI-4 | Confirm or replace the provisional `denied` result when the policy engine is specified | R9 |
| NI-5 | Adopting the Rust MCP SDK raises the minimum toolchain and adds an async runtime: decide before SP-005 | I8, O20 |
| NI-6 | Observe the MCP transcript check on every supported platform | filed only if a platform was not observed |
| NI-7 | Retrieve the MCP sources SP-003 did not read, and repeat the cross-check with a second independent client | N2 to N5 |
| NI-8 | Audit what the Rust MCP SDK logs, and its `unsafe`, before it is linked into the product | KD8, KD9, I9 |
