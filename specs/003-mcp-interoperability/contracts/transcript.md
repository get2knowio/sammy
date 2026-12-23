# Contract: The Transcript

**Feature**: `specs/003-mcp-interoperability` | **Date**: 2026-12-23

The committed transcript is the evidence for local interoperability (FR-027 to FR-031). This
contract fixes its format, the exchanges it must contain, what the probe checks on each, and what
"repeatable" means. Reply shapes are those of [mcp-mapping.md](./mcp-mapping.md); entity names
are those of [../data-model.md](../data-model.md), part B.

## 1. File and format

`experiments/mcp/transcripts/local-stdio.txt`, UTF-8, LF line endings, written by the probe.

```text
# sammy MCP interoperability transcript, format 1
== launch A grant=personal
-- A01 discover
> <the request line exactly as sent>
< <the reply in canonical form>
-- A11 not-json
> <the line exactly as sent>
< no reply
== stderr
! <each line the server wrote to standard error during this launch, in order>
== exit 0
```

- `>` lines are the bytes the probe wrote, without the trailing newline. They are fixed text in the probe; nothing in them is computed from the environment.
- `<` lines are the reply parsed as JSON and serialized again with object members in sorted order and no insignificant whitespace (the canonical form). This is a change of spelling only; no value is altered, removed or masked. Before canonicalizing, the probe checks that the raw line is exactly one JSON object and contains no line break.
- `< no reply` is written only when the next line the server produced is the reply to the following request (matched by `id`). It is established by ordering, never by waiting for a time.
- `== stderr` lists the launch's diagnostics after the launch has ended.
- `== exit N` is the server's exit status after the probe closed its standard input.
- Request IDs are the fixed integers in §2.

`experiments/mcp/transcripts/sdk-echo.txt` has the same format, one launch of `sdk_echo`, one
exchange.

## 2. Required exchanges

Every request except A08, A11, A14 and D01 carries `RequestMeta` with revision `2026-07-28` and
`clientCapabilities: {}`. "Search S" is `mail.search` with
`{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}`, the request of the
recorded case `five-personal-receipts`. The marker is the fixed synthetic string
`synthetic-marker-7f3a`.

### Launch A — grant `personal` — exit 0

| Label | id | Request | Required reply | Shows |
| --- | --- | --- | --- | --- |
| A01 discover | 1 | `server/discover` | mapping §1 | FR-026 |
| A02 list-tools | 2 | `tools/list` | one tool, `mail.search`, with the schemas of mapping §2 and §3 verbatim | FR-013, FR-020 |
| A03 valid-search | 3 | Search S | `isError: false`; IDs equal the `expect.ids` of `five-personal-receipts` in `cases.json`, in order; each message has exactly four fields; text block equals the structured content | FR-014 |
| A04 unknown-tool | 4 | `tools/call` `mail.send` with S's arguments | `-32602`, `Unknown tool`, no `data` | FR-015, FR-021 |
| A05 malformed-limit | 5 | S with `"limit": "5"` (recorded case `limit-string`) | `isError: true`, `invalid_request`, field `limit` | FR-017 |
| A06 forbidden-mailbox | 6 | S with `"mailbox": "work-inbox"` | `isError: true`, `denied`, nothing else | FR-021(b), FR-022 |
| A07 forbidden-unbound-alias | 6 | S with `"mailbox": "finance-inbox"` | byte-identical to A06's reply | FR-022 |
| A08 missing-metadata | 8 | `tools/list` with no `_meta` | `-32602`, `Invalid params`, no `data` | FR-010 |
| A09 arguments-not-an-object | 9 | `tools/call` `mail.search` with `"arguments": "<marker>"` | `-32602`, `Invalid params`, no `data`; the marker absent | FR-016, CR-1 |
| A10 unknown-method | 10 | method `mail/<marker>` | `-32601`, `Method not found`; the marker absent | FR-016 |
| A11 not-json | — | the line `<marker> is not json` | no reply | Edge case |
| A12 repeated-key | 12 | S's arguments written as raw text with `"limit":9,"limit":1` | `isError: false`, exactly the one ID of recorded case `limit-one` | FR-018, CR-3 |
| A13 repeated-key-reversed | 13 | the same with `"limit":1,"limit":9` | `invalid_request`, field `limit` | FR-018 |
| A14 other-revision | 14 | `tools/list` with revision `1900-01-01` | `-32022`, `data.requested` `1900-01-01`, `data.supported` `["2026-07-28"]` | FR-009 |

A14 is last because what the server does afterwards has not been observed. The implementation
records what it sees (it keeps serving, or it ends and with which status) and sets the launch's
`== exit` line accordingly.

### Launch B — grant `none` — exit 0

| Label | id | Request | Required reply | Shows |
| --- | --- | --- | --- | --- |
| B01 list-tools-empty | 2 | `tools/list` | `tools: []` | FR-020 |
| B02 call-hidden-tool | 4 | Search S | byte-identical to A04's reply | FR-021(a), SC-004 |

### Launch C — grant `personal` — exit 0

| Label | id | Request | Required reply | Shows |
| --- | --- | --- | --- | --- |
| C01 cold-call | 3 | Search S, as the first and only message | byte-identical to A03's reply | FR-010 |

### Launch D — grant `personal` — exit 2

| Label | id | Request | Required reply | Shows |
| --- | --- | --- | --- | --- |
| D01 older-handshake | 1 | `initialize` with `protocolVersion: "2025-11-25"` | `-32022` naming `2026-07-28` as supported; then the server ends | FR-009 |

Eighteen exchanges. The grant `all` never appears in a transcript, because under it a search can
return work-account fixtures.

## 3. What the probe checks, beyond the table

- Each reply's `id` equals the request's (except where the mapping says the reply has none).
- Every result has `resultType: "complete"`.
- Every `structuredContent` received validates against the `outputSchema` received in A02, using the probe's own small validator for the keywords the schema uses (`type`, `properties`, `required`, `additionalProperties`, `enum`, `items`, `maxItems`, `oneOf`).
- The `inputSchema` and `outputSchema` received equal the probe's own copy of mapping §2 and §3 (the probe carries its own copy; it does not import the mock's).
- The expected IDs for A03 and A12 are read from `fixtures/mail/cases.json` by the test and passed to the probe; they are not written into the probe.
- A failed check stops the capture with a message naming the exchange label and the check. The message is built from fixed text and the label.

## 4. Repeatability and hygiene (test `transcript.rs`)

| # | Check | Requirement |
| --- | --- | --- |
| T1 | A fresh capture equals the committed `local-stdio.txt` byte for byte. | FR-030, SC-001 |
| T2 | A second fresh capture, against newly started servers, equals the first. | FR-030, SC-002 |
| T3 | The captured text contains no `ForbiddenValue`: no work-account value read from `store.json`, no path of the temporary or home directory, no path of the server executable, no process number of a launched server. | FR-028, FR-029 |
| T4 | Every raw line read from the server's standard output during the capture was one JSON object; nothing else was read. | FR-011, SC-006 |
| T5 | Every `!` line matches one of the `DiagnosticLine` forms. | FR-011 |
| T6 | Every `>` line except A08, A11, A14 and D01 contains both required `RequestMeta` members with revision `2026-07-28`; the first `>` line of launch A is `server/discover`. | FR-010, FR-026, SC-007 |

Regeneration is one command (in `contracts/prototype.md` §5). The check can fail: quickstart §3
changes an expectation, a fixture time and a rule in turn and requires a failure each time.

## 5. What a pass means

`InteropResult` is `pass` when T1 to T6 and every row of §2 hold in a run that was actually
observed. It says the SDK and the probe interoperate over stdio for these exchanges with
synthetic data. It says nothing about a real MCP host application, about any transport other
than stdio, about a platform that was not observed, or about enforcement of an owner's policy.
