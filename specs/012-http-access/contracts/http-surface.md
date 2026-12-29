# Contract: what `sammy-http` answers

**Feature**: `specs/012-http-access` | **Spec**: FR-010 to FR-013, FR-022 to FR-024, FR-041 to FR-048, FR-064 to FR-071 | **Research**: R-V2 to R-V4

## 1. Starting

```text
sammy-http --listen <ip>:<port> --service <path> [--host <name[:port]>]...
```

| Given | Result |
| --- | --- |
| a loopback address (`127.0.0.0/8`, `::1`) and a port | listens there; prints `listening on http://<ip>:<port>/mcp` on stderr (FR-012); port 0 prints the port it got |
| `0.0.0.0`, `::`, a name, or any other address | exit 64, a line saying only loopback is accepted and why (FR-010, FR-011) |
| the service's socket is missing, or it or its directory is not of the account this program runs under | exit 73; the other end's account is checked again at each connection, before the token is sent, and another account's gets nothing (503) |
| Windows | exit 69, unsupported, nothing created |
| no arguments, unknown arguments | exit 64 and the usage line |

No environment variable, file or default turns anything on. Plain HTTP only; no certificate
option exists (FR-013). The program reads no clients file and no policy.

## 2. The gate, in order

Every refusal is a constant answer. `kind` is the word counted in the program's own counters.

| # | Check | Status | Body | kind |
| --- | --- | --- | --- | --- |
| G1 | verb is `POST` | 405, `Allow: POST` | none | `verb` |
| G2 | path is exactly `/mcp`, no query | 404 | none | `path` |
| G3 | no `Origin` header, whatever its value | 403 | none | `origin` |
| G4 | one `Host` header, equal (ignoring case) to the listen address with its port, `localhost` with that port, or a `--host` entry; and the same for the authority of a target in absolute form | 403 | none | `host` |
| G5 | exactly one `Authorization` header, `Bearer sammy1-<64 hex>` | 401, `WWW-Authenticate: Bearer` | none | `credential` |
| G6 | `Content-Type: application/json`; `Accept` names `application/json` and `text/event-stream` | 415 / 406 | none | `media` |
| G7 | no `Mcp-Session-Id`; no repeated `MCP-Protocol-Version`, `Mcp-Method`, `Mcp-Name` | 400 | E-request | `header` |
| G8 | the body arrives within 5 s and is at most 1,048,576 bytes | 408 / 413 | none for 408; E-request without id for 413, which is parity row P1 | `slow`, `size` |
| G9 | `sammy::mcp::preflight(body)`: Sammy's strict reading | by the table of §3 | by the table | `strict` |
| G10 | `MCP-Protocol-Version` equals the body's revision; `Mcp-Method` equals the method; for `tools/call`, `Mcp-Name` equals the name | 400 | E-request | `mismatch` |
| G11 | the `id` is a string, or an integer written without fraction or exponent within ±(2⁶³−1) | 400 | E-request, no id | `id` |

G3 covers `OPTIONS` too: a browser's permission probe carries `Origin` and gets 403 with no
`Access-Control-*` header (FR-024). No answer of any kind carries such a header.

A credential anywhere but the header is never read: G2 refuses a query, and the body is only
ever read as MCP (FR-016).

## 3. Answers to what the strict reading finds

| Finding | Stdio | HTTP status | HTTP body |
| --- | --- | --- | --- |
| unreadable (P2), empty | nothing | 400 | `-32700` "Parse error", no id (D1) |
| a notification or a response (P13) | nothing | 202 | none (D2) |
| `-32600` "Invalid request" | the same | 400 | the same, the same id rule |
| `-32601` "Method not found" | the same | 404 | the same |
| `-32602` "Invalid params" on the envelope | the same | 400 | the same |
| `-32022` "Unsupported protocol version" with `requested` and `supported` | the same | 400 | the same |
| passes | — | — | to the SDK, then the service |

After the service: its reply, status 200, for results and for tool-level errors (`Unknown tool`,
`Invalid params`, a denial). `credential` → 401 as G5. `limit` → 429, `busy` → 503, both with
`-32010` "Limit reached" and the request's id. `silent` after a passed preflight cannot happen;
if it does it is answered as E-request and counted as `net`.

E-request is `{"jsonrpc":"2.0","error":{"code":-32600,"message":"Invalid request"}}`, with the
id where stdio gives it.

## 4. The safety net

A passed request whose answer did not come from Sammy's handler is replaced by E-request and
counted as `net`. In the whole test suite the count is zero.

## 5. Listed differences from stdio

D1 to D6 of plan.md, "Listed differences". The parity test holds the list as data: a case that
differs is on it by number, or the test fails. Six entries.

## 6. Limits

The table of plan.md, "Limits". Each value is a named constant; `tests/limits.rs` holds each.

## 7. State

None between requests. One request per connection. No session, no cookie, no cache, no stored
result. The counters of §2 are numbers by kind; they are printed on exit, without any caller
text.

## 8. Diagnostics

stderr only: the listening line, a line when the service cannot be reached, the counters on
exit. No request line, header, address, token, method, name or body is ever printed. No
`tracing` subscriber is installed.

## 9. The SDK's settings

`legacy_session_mode = false`; `json_response = true`; no keep-alive stream;
`enforce_origin_validation()`; `with_allowed_hosts` from §1;
`with_stateless_protocol_metadata_required(true)`; body bound 1 MiB and 1 KiB, because the gate's
own request can be a few bytes longer than the caller's. These repeat the gate. No
property of this contract is shown by them alone (FR-071).
