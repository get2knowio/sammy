# Data Model: Test MCP Interoperability Before Choosing the Transport

**Feature**: `specs/003-mcp-interoperability` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

Three groups: (A) values that appear on the wire, (B) entities of the prototype, (C) the
vocabulary of the decision document. Values of the mail contract itself (`MailboxAlias`,
`SubjectNeedle`, `Limit`, `MessageSummary`, `MailError`, the fixture files) are defined in
`specs/002-mail-contract/data-model.md` and `docs/decisions/02-mail.md` and are not repeated.
Source and finding IDs (P, K, G, PD, KD, O, R) are those of [research.md](./research.md).

## A. Wire values

### ProtocolRevision

- `value`: exactly `2026-07-28`. The only revision the mock serves and the only one the probe sends as its own.

### RequestMeta

Carried in `params._meta` of every request the probe sends (PD2).

- `io.modelcontextprotocol/protocolVersion`: required; a `ProtocolRevision`.
- `io.modelcontextprotocol/clientCapabilities`: required; an object; the probe sends `{}`.
- `io.modelcontextprotocol/clientInfo`: optional; `{name, version}`; self-reported; never used for a decision.

### ToolName

- `value`: exactly `mail.search`. The only tool the mock implements.

### ToolDefinition

- `name`: `ToolName`.
- `description`: fixed text; says the tool is a mock over synthetic fixtures.
- `inputSchema`: the fixed schema of `contracts/mcp-mapping.md` §2; required keys exactly `mailbox`, `subject_contains`, `limit`; `additionalProperties: false`.
- `outputSchema`: the fixed schema of §3; `oneOf` a `SearchSuccess` or a `ToolError`.

### SearchSuccess

- `messages`: array of 0 to 5 message summaries, each exactly `{id, sender: {name, address}, subject, received_at}` (decision 02).

### ToolError

- `error.code`: required; one of `ToolErrorCode`.
- `error.field`: present if and only if `code` is `invalid_request`; one of `mailbox`, `subject_contains`, `limit`, `unknown_field`.
- No other member.

### ToolErrorCode

Closed set for the mock: `invalid_request`, `unknown_mailbox`, `denied`.

- `denied` is provisional (SP-004 decides the final report of a denial).
- Decision 02's other codes (`unsupported`, `permission_required`, `unavailable`, `provider_failure`, `unknown_message`) cannot be produced by a fixture store and are not in the mock's output schema; the mapping gives the rule they would follow.

### ToolResult

- `content`: exactly one text block whose text is the JSON serialization of `structuredContent`.
- `structuredContent`: a `SearchSuccess` or a `ToolError`.
- `isError`: `false` with a `SearchSuccess`, `true` with a `ToolError`. Never a `SearchSuccess` together with `isError: true`, never messages together with an error.
- `resultType`: `complete`.

### ProtocolError

- `code`: one of `ProtocolErrorCode`.
- `message`: the fixed text for that code and cause (table in `contracts/mcp-mapping.md` §5). Never contains anything the caller sent.
- `data`: absent, except for `-32022`, where it is `{requested, supported}` as the specification requires (PD4).

### ProtocolErrorCode

Closed set the mock can emit: `-32602` (`Unknown tool`, or `Invalid params`), `-32601` (`Method not found`), `-32600` (`Invalid request`), `-32022` (`Unsupported protocol version`), `-32603` (`Internal error`; not expected, listed so the scrubber has a text for it).

## B. Prototype entities

### Grant

A built-in stand-in. Closed set.

| `name` | `mail.search` listed and callable | Aliases allowed |
| --- | --- | --- |
| `none` | no | none |
| `personal` | yes | exactly `personal-inbox` |
| `all` | yes | any syntactically valid alias |

- Chosen by the launch argument; default `none`.
- Constant for the life of the server process. Not affected by any request.

### CallOutcome

What one `tools/call` resolved to; the value the diagnostics and the spy tests use. Closed set:
`unknown_tool`, `invalid_request`, `denied`, `unknown_mailbox`, `served`.

- The provider is reached only for `unknown_mailbox` (alias lookup) and `served`.

### DiagnosticLine

One line on standard error. Closed set of forms, all fixed text plus at most one `Grant.name`
or one `CallOutcome`:

- `mock: grant=<Grant.name>`
- `mock: call outcome=<CallOutcome>`
- `mock: bad launch argument`
- `mock: stopped before serving`
- `mock: stopped`

### Launch

- `grant`: a `Grant.name`.
- `label`: `A`, `B`, `C` or `D` in the committed transcript.
- A launch is one server process, started by the probe and ended by closing its standard input.
- `exit`: the exit status the probe requires (`0`, or `2` for the refused handshake).

### Exchange

- `label`: launch label plus a two-digit number, then a slug, e.g. `A03 valid-search`.
- `request`: the exact line sent (text; it may be deliberately malformed).
- `reply`: the canonical form of the reply line, or the marker `no reply`.
- `expectation`: what the probe checks (in `contracts/transcript.md`).

### Transcript

- `path`: `experiments/mcp/transcripts/local-stdio.txt` (and `sdk-echo.txt` for the failing example).
- `launches`: ordered list of `Launch`, each with its ordered `Exchange`s.
- Invariants: byte-identical on every capture; contains none of the `ForbiddenValue`s.

### ForbiddenValue

A value the transcript and the captured diagnostics must not contain:

- any `id`, `subject`, `sender.name` or `sender.address` of a message of the work account in `fixtures/mail/store.json`, and the work account's address;
- an absolute path, a drive letter followed by a path separator, the user's home directory, the server executable's path;
- a process number, a clock reading other than the fixtures' `received_at` values, a host or user name.

### SdkRecord

- `name`, `version`, `registry_url`, `repository_commit`, `licence`, `rust_version`, `features_enabled`, `revisions_implemented`, `package_count`, `unsafe_locations`; each with a `Claim.label`.

### ContractRevision

- `id`: `CR-1` …
- `what`: the change or addition to decision 02's contract.
- `example`: the exchange (transcript label) that shows why.
- `affects`: the later specs that depend on it.

### CrossCheck

- `client`, `version`, `command`, `result`, `date`, `host`; always labelled observed once; never part of `InteropResult`.

## C. Vocabulary of the decision document

### Claim.label

`observed` (seen in this work with the committed prototype; names the command or CI run),
`documented` (a retrieved source says it; cites the source ID), `inferred`, `untested`.
A planning observation from research.md is not `observed` until repeated with the committed
prototype.

### Source.status

`retrieved` (with pin and the part read), `not-retrieved` (with URL and reason).

### Platform.id

`linux-x86_64`, `linux-aarch64`, `macos-aarch64`, `macos-x86_64`, `windows-x86_64`, `windows-aarch64`.

### CheckObservation

- `platform`: a `Platform.id`. `status`: `observed-pass`, `observed-fail`, `not-observed`. `evidence`: the local command or the CI run URL; empty only with `not-observed`.

### InteropResult

`pass` (a repeatable transcript was produced and every required exchange shows the required
outcome, on at least one platform, with every platform's `CheckObservation` stated) or
`does-not-pass` (with the exchange that failed).

### Responsibility.name

`pairing`, `routing`, `authentication`, `timeout`, `revocation`.

### Responsibility

- `name`; `hop` (for authentication: `caller-gateway`, `gateway-device`, `caller-device`); `mcp_supplies` (text with source ID, or `nothing found in the pages read`); `sammy_must` (text); `label`.

### BuildOption

`extend-existing-gateway` (with the named candidate) or `own-small-broker`.

### Recommendation

- `path`: `local` or `remote`. `verdict`: `go`, `revise` or `stop` (decision 01's scale). `evidence_that_would_change_it`: text. Exactly one verdict per path.

## Relationships

- A `Launch` has one `Grant` and many `Exchange`s; a `Transcript` has many `Launch`es.
- Every `ToolResult` in an `Exchange` validates against `ToolDefinition.outputSchema`.
- Every `CallOutcome` maps to exactly one reply shape (mapping §4 and §5).
- Every `ContractRevision` cites one `Exchange`.
- Every `Claim` with label `documented` cites a `Source` whose status is `retrieved`.
