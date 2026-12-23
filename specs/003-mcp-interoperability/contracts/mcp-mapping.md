# Contract: `mail.search` on MCP (revision 2026-07-28, stdio)

**Feature**: `specs/003-mcp-interoperability` | **Date**: 2026-12-23

This is the mapping the mock implements, the probe checks and section 6 of the decision document
publishes. Values are defined in [../data-model.md](../data-model.md), part A. Source and finding
IDs are those of [../research.md](../research.md). Where a line rests on a planning observation
it says so; the implementation must observe it again before the document labels it observed.

## 1. Requests the mock answers

| Method | Answer |
| --- | --- |
| `server/discover` | `supportedVersions: ["2026-07-28"]`; `capabilities: {"tools": {}}`; server name `sammy-mcp-mock` and its version under `_meta`; no `instructions`; `ttlMs: 0`; `cacheScope: "private"`; `resultType: "complete"`. |
| `tools/list` | `tools`: `[]` under grant `none`, otherwise exactly one `ToolDefinition`; `ttlMs: 0`; `cacheScope: "private"`; `resultType: "complete"`. Identical for every caller and every request while the process lives. |
| `tools/call` | A `ToolResult` or a `ProtocolError`, by §4 and §5. |
| anything else | `ProtocolError` `-32601`. |

Every request must carry `RequestMeta` with both required members; otherwise §5. No request
depends on an earlier one.

Observed during implementation, and not as planned: before the first request that opens the
service, the SDK answers `ping` itself with `{"result":{}}`, without `resultType`; and only the
`server/discover` result carries the server name under `_meta`.

## 2. Input schema (verbatim)

```json
{
  "type": "object",
  "properties": {
    "mailbox": { "type": "string", "minLength": 1, "maxLength": 32, "pattern": "^[a-z0-9]([a-z0-9-]*[a-z0-9])?$" },
    "subject_contains": { "type": "string", "minLength": 1, "maxLength": 256 },
    "limit": { "type": "integer", "minimum": 1, "maximum": 5 }
  },
  "required": ["mailbox", "subject_contains", "limit"],
  "additionalProperties": false
}
```

The schema states the shape for clients. It is not the enforcement: the handler validates every
call itself by decision 02's rules (the SDK does not validate, research O6), including the rule
on control characters that the schema does not express. The handler must not accept anything the
schema rejects.

## 3. Output schema (verbatim)

```json
{
  "type": "object",
  "oneOf": [
    {
      "properties": {
        "messages": {
          "type": "array",
          "maxItems": 5,
          "items": {
            "type": "object",
            "properties": {
              "id": { "type": "string" },
              "sender": {
                "type": "object",
                "properties": { "name": { "type": ["string", "null"] }, "address": { "type": ["string", "null"] } },
                "required": ["name", "address"],
                "additionalProperties": false
              },
              "subject": { "type": "string" },
              "received_at": { "type": "string" }
            },
            "required": ["id", "sender", "subject", "received_at"],
            "additionalProperties": false
          }
        }
      },
      "required": ["messages"],
      "additionalProperties": false
    },
    {
      "properties": {
        "error": {
          "type": "object",
          "properties": {
            "code": { "enum": ["invalid_request", "unknown_mailbox", "denied"] },
            "field": { "enum": ["mailbox", "subject_contains", "limit", "unknown_field"] }
          },
          "required": ["code"],
          "additionalProperties": false
        }
      },
      "required": ["error"],
      "additionalProperties": false
    }
  ]
}
```

Corrected during implementation: `sender.name` and `sender.address` were typed `"string"` alone,
which rejects the result of the recorded case `fewer-than-limit` (decision 02 returns `null` when
a message has no name or address). Shown by `mock/tests/conformance.rs` against the first
version of the schema.

Why `oneOf`: a validating client checks error results against the output schema too (planning
observation O17; the specification text read does not settle it, PD17).

## 4. Order of checks for `tools/call`, and tool-level results

The first row that applies is the outcome. Nothing later runs.

| # | Check | `CallOutcome` | Reply |
| --- | --- | --- | --- |
| 1 | `name` is not `mail.search`, or the grant in force does not list it | `unknown_tool` | `ProtocolError` `-32602`, `Unknown tool` (§5). Identical in both cases. |
| 2 | Arguments fail decision 02's validation, in its order: unknown argument, `mailbox`, `subject_contains`, `limit` | `invalid_request` | `ToolResult`, `isError: true`, `{"error":{"code":"invalid_request","field":"<field>"}}` |
| 3 | `mailbox` is not an alias the grant allows | `denied` | `ToolResult`, `isError: true`, `{"error":{"code":"denied"}}` |
| 4 | The alias is not bound in the fixture store | `unknown_mailbox` | `ToolResult`, `isError: true`, `{"error":{"code":"unknown_mailbox"}}` |
| 5 | Otherwise | `served` | `ToolResult`, `isError: false`, `{"messages":[…]}` by decision 02's matching, ordering and limit |

- `limit` is judged by value: `5.0` is 5; `2.5`, `"5"`, `0`, `6` and a missing limit are `invalid_request` with field `limit`. Never clamped.
- Row 3 comes before row 4 so that `denied` does not depend on whether the alias exists. Under grant `personal`, `work-inbox` (bound) and `finance-inbox` (not bound) give byte-identical replies.
- The provider function is entered only at rows 4 and 5.
- The text block of every `ToolResult` is the JSON serialization of its `structuredContent`.
- Decision 02's remaining codes would follow row 4's shape with their own code if a provider could produce them. The mock cannot, and its schema does not list them.
- `denied` is provisional: decision 02 leaves the reporting of a denial to SP-004.

## 5. Protocol-level errors

All have a fixed `message` and no `data` (except `-32022`). All pass through the scrubber except
the `-32600` reply, which the SDK writes from inside its own transport; observed, it holds nothing
the caller sent, except the `id` for an oversized line.

| Cause | `code` | `message` | `data` |
| --- | --- | --- | --- |
| Tool unknown or not granted (§4 row 1) | `-32602` | `Unknown tool` | none |
| `tools/call` params malformed (`arguments` not an object, `name` missing or not a string) | `-32602` | `Invalid params` | none |
| A required `RequestMeta` member missing or malformed | `-32602` | `Invalid params` | none |
| Method not implemented | `-32601` | `Method not found` | none |
| Not a well-formed message (null `id`, batch, no `jsonrpc`, `params` or `_meta` of the wrong type) | `-32600` | `Invalid request` | none; the reply has no `id`, even where one could be read (observed in review) |
| A line longer than 16 MiB | `-32600` | `Invalid request` | none; the reply has the `id` if the SDK could read it (observed in review) |
| Another revision requested, or the older `initialize` handshake | `-32022` | `Unsupported protocol version` | `{"requested": <as sent>, "supported": ["2026-07-28"]}` — required by the specification (PD4); the one place a caller-supplied value comes back |
| Anything else from the SDK | `-32603` | `Internal error` | none |
| A line that is not one JSON value | — | no reply (observed, `A11`); the next request is answered normally | — |
| A notification | — | no reply | — |

When a refused `initialize` is the first request, the server process ends (observed, `D01`). A
JSON-RPC response sent as the first message also ends it, with exit status 3 (observed in review).

## 6. A repeated argument key

The last occurrence is the value (observed, `A12`, `A13`). Validation, the grant and the
provider all receive that one value. The mock cannot detect or reject the repetition (research
I3). This answers the question decision 02 left to SP-003, as an observed property of the SDK's
parser and not as a design choice; whether the production server must reject repetition is an
issue to file (NI-2).

## 7. What nothing may contain

No reply, of either kind, and no diagnostic line contains: an argument value; the substring; the
tool name as sent; a mailbox name; any message field in an error; an account key or address in an
error; SDK or parser diagnostic text. Listed exception: `data.requested` in §5.

## 8. Contract revisions this mapping makes to decision 02

| ID | Revision | Shown by |
| --- | --- | --- |
| CR-1 | Errors produced by the protocol library before Sammy's code runs are within "no error carries what was sent"; a server built on the SDK must scrub outbound protocol errors. | `sdk-echo.txt`; transcript `A09` |
| CR-2 | Tool-level errors are structured, and the tool's output schema must describe them (`oneOf`). | transcript `A02`, `A05`; cross-check |
| CR-3 | A repeated argument key means its last occurrence; rejection is not available through the SDK. | transcript `A12` |
| CR-4 | A denial is reported as the tool-level code `denied`, decided after validation and before alias lookup. Provisional for SP-004. | transcript `A06`, `A07` |
| CR-5 | An ungranted tool is indistinguishable from a nonexistent one: `-32602`, `Unknown tool`, no name. | transcript `A04`, `B02` |
| CR-6 | Requests are stateless; the mail contract gains no session, and every request carries the revision and the client capabilities. | transcript `C01`, `A08`, `D01` |
