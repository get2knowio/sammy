# Decision 03: MCP interoperability

Spec: [SP-003](../../specs/prompts/SP-003-mcp-interoperability.md). Sources read and runs made on
2026-12-23 (UTC). All data is synthetic. No mail application, account or credential was used.

## 1. Decision

**Local interoperability: `pass`, observed on five of the six CI platforms.** An independent client
discovered a Rust server with `server/discover`, listed `mail.search` and called it over stdio,
and the committed transcript was reproduced byte for byte (observed, section 11). On `macos-aarch64` it is
`not-observed`: the CI job never got a runner ([#38](https://github.com/get2knowio/sammy/issues/38)).

**SDK and revision.** The official Rust SDK, `rmcp` 3.17.0, serving MCP revision 2026-07-28 and
no other.

**Local recommendation: `revise`.** Build the local server on this SDK and revision, behind an
adapter that scrubs the SDK's error replies and keeps every SDK type out of the policy core, and
place the deciding process in the owner-started service of decision 01 (L2), not in a server the
client launches. Changes needed first are in section 15.

**Remote recommendation: `revise`.** Let SP-009 proceed only as a synthetic-data prototype
against a small broker we own. Do not build a remote production path on anything read here.

The prototype is a protocol test with a fake provider. **It is not the enforcement architecture.**

## 2. What was read

Repository (observed): `AGENTS.md`, `.specify/memory/constitution.md`, `.gitattributes`,
`.github/workflows/ci.yml`, `.github/dependabot.yml`, `CHANGELOG.md`, `rust-toolchain.toml`,
`specs/prompts/SP-003-mcp-interoperability.md`, `docs/decisions/01-trust.md`,
`docs/decisions/02-mail.md`, `fixtures/mail/`, `tests/mail_contract.rs`, every file in
`specs/003-mcp-interoperability/`, and the repository's open issues.

**Prerequisites.** Decisions 01 and 02 exist on this branch (observed). The branch is stacked on
pull requests [#11](https://github.com/get2knowio/sammy/pull/11) and
[#22](https://github.com/get2knowio/sammy/pull/22), which were open (observed). Acceptance of
decision 01's local threat model is **pending**. This document assumes both stand as written.
Neither file, and nothing under `fixtures/`, was changed.

| Taken from | What is used | If it changed |
| --- | --- | --- |
| 01, L1 | A client-launched stdio server is `stop` as the enforcement point; a stdio server over a fake provider is not an enforcement deployment | The local recommendation would be rewritten; the prototype would not change |
| 01, MCP authority | Revision 2026-07-28, specification pin `fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad` | The mapping and every MCP statement |
| 01, profiles | One shared profile for indistinguishable local callers; one remote profile per paired gateway | Sections 13 to 15; issue #9 |
| 01, F1 | Device connects outward, decides last; a gateway may narrow and cannot override a denial; the caller's token is not passed through | Sections 12 to 15 |
| 02, `mail.search` | Arguments, validation order, matching, ordering, limit, result shape, closed errors, "no error carries what was sent" | The whole mapping and the mock |
| 02, left to later specs | The MCP mapping and repeated JSON keys (SP-003); how a denial is reported (SP-004) | Sections 6 and 9; the `denied` result is provisional |
| 02, fixtures | `store.json` and the 23 cases of `cases.json` | The mock's data and the conformance test |

## 3. Evidence labels and sources

| Label | Meaning |
| --- | --- |
| observed | Seen in this work with the committed prototype or a named command, on Linux x86_64 unless stated |
| documented | A retrieved source says it; the source ID follows |
| inferred | A conclusion from documented or observed facts |
| untested | Not established here |

Where a source ID stands alone (P1, K, G1) the statement is documented; where an exchange label or
a test name stands alone it is observed.

An observation made while planning (in `research.md`) is not `observed` here unless it was seen
again with the committed prototype or a named command.

All sources were read from clones of the named repositories at the pinned commits. Specification
pages are under `docs/specification/2026-07-28/` at
[`modelcontextprotocol/modelcontextprotocol@fb2bcf7`](https://github.com/modelcontextprotocol/modelcontextprotocol/tree/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28)
(committed 2026-12-21). The repository's tag `2026-07-28` is a different commit
(`5f5440bb26a62e2cf3440b92da5a667efa03b267`), and 28 files of the revision differ between the two
(observed, `git diff --stat`). What is cited is the text at the pin.

| ID | Source | Part read | Status |
| --- | --- | --- | --- |
| P1 | `basic/index.mdx` | messages, error codes, statelessness, auth, schema rules; the lines on `_meta` requirements | retrieved |
| P2 | `basic/versioning.mdx` | whole page | retrieved |
| P3 | `server/discover.mdx` | whole page | retrieved |
| P4 | `basic/transports/stdio.mdx` | whole page | retrieved |
| P5 | `basic/transports/index.mdx` | whole page | retrieved |
| P6 | `server/tools.mdx` | introduction, capabilities, listing, error handling, security considerations; other lines by search | retrieved |
| P7 | `changelog.mdx` | lines found by search | retrieved |
| P8 | `basic/transports/streamable-http.mdx` | whole page | retrieved |
| P9 | `basic/authorization/index.mdx` | whole page | retrieved |
| P10 | `basic/authorization/security-considerations.mdx` | whole page | retrieved |
| P11 | `server/utilities/caching.mdx` | cache scope and its security notes | retrieved |
| P12 | `basic/patterns/cancellation.mdx` | whole page | retrieved |
| P13 | [`schema/2026-07-28/schema.ts`](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/schema/2026-07-28/schema.ts) | `CallToolResult` | retrieved |
| K | [`modelcontextprotocol/rust-sdk@e447c07`](https://github.com/modelcontextprotocol/rust-sdk/tree/e447c074e8391165a9dc4e4c6ce27768cb9f3696) (tag `rmcp-v3.17.0`) | `README.md`, `crates/rmcp/CHANGELOG.md`, parts of `src/model.rs`, `handler/server.rs`, `service/server.rs`, `transport/io.rs`, `transport/async_rw.rs`; `cargo info rmcp@3.17.0` | retrieved |
| G1 | [`docker/mcp-gateway@4b5180c`](https://github.com/docker/mcp-gateway/tree/4b5180c5ba8e1b456c53b36b7f90f17964131a16) | `docs/security.md`, parts of `README.md`, `go.mod`, `LICENSE` | retrieved |
| G2 | [`IBM/mcp-context-forge@336b7f3`](https://github.com/IBM/mcp-context-forge/tree/336b7f350acc61550cbad85779355df455d55fa8) | `docs/docs/using/reverse-proxy.md`; parts of `manage/securing.md` and `manage/configuration.md`, `mcpgateway/reverse_proxy.py`, `routers/reverse_proxy.py`, `config.py`; `LICENSE` | retrieved |

Not retrieved, or not read; nothing here rests on them (issue
[#31](https://github.com/get2knowio/sammy/issues/31)):

| Source | Reason |
| --- | --- |
| `https://modelcontextprotocol.io/specification/2026-07-28` | Tried; refused by the session's network policy, proxy 403 (issue #10) |
| Other pages of the revision | Not read |
| `https://www.jsonrpc.org/specification` | Tried; refused, proxy 403 |
| `https://github.com/modelcontextprotocol/inspector` (source) | Not read; the released package was run |
| `https://github.com/modelcontextprotocol/typescript-sdk` and `.../python-sdk` | Web page tried, HTTP 403; not read |
| [`agentgateway/agentgateway@07bd4c6`](https://github.com/agentgateway/agentgateway/tree/07bd4c6fcbd2365852c56cdc4881391a1cfb593d) | Cloned; only its README summary seen, so it is not compared |

## 4. SDK and protocol versions

| Field | Value | Label |
| --- | --- | --- |
| Name | `rmcp`, the Rust SDK the specification's organisation calls official (K) | documented |
| Version | 3.17.0, pinned as `=3.17.0` and resolved to it in `experiments/mcp/Cargo.lock` | observed |
| Registry | <https://crates.io/crates/rmcp/3.17.0> | documented (`cargo info`) |
| Repository commit | `e447c074e8391165a9dc4e4c6ce27768cb9f3696` (tag `rmcp-v3.17.0`) | observed |
| Licence | Apache-2.0 | documented (crate manifest) |
| Required toolchain | `rmcp` declares 1.88; `uuid` 1.30.0 in its tree declares 1.89, the highest, so the prototype declares 1.89. The root package declares 1.85. The prototype was built and its tests passed with 1.97.0 and, once, with 1.89.0 (`cargo +1.89 test`, not in CI) | observed (`cargo metadata`, `cargo test`) |
| Features requested | `default-features = false`, `server`, `transport-io` | observed |
| Features resolved | `schemars`, `server`, `transport-async-rw`, `transport-io`, `uuid` | observed (`cargo metadata`) |
| Revisions the SDK knows | 2024-11-05, 2025-03-26, 2025-06-18, 2025-11-25, 2026-07-28 (`src/model.rs`) | documented (K) |
| Revisions the prototype serves | 2026-07-28 only | observed (`A14`, `D01`) |
| Packages added | The server's normal dependency tree is 55 packages including itself on Linux, 57 for `x86_64-pc-windows-msvc`. The lock file has 72 entries: 70 from the registry and the two members. The probe's tree is `serde_json` and four packages under it. The root package still has none | observed (`cargo tree`, `cargo metadata`) |
| Licences of the 70 | MIT, Apache-2.0, Unlicense, Zlib, LGPL (only as one choice beside MIT and Apache-2.0), Unicode-3.0 (required together with MIT or Apache-2.0, two packages) | observed (`cargo metadata`) |
| `unsafe` in the SDK's source | Three calls. `libc::fcntl` in `transport/io.rs` and `libc::getpgid` in `transport/child_process.rs` are in test modules; `libc::kill` in `transport/child_process.rs` is behind a feature the prototype does not enable. So none of the SDK's own `unsafe` is compiled in here (inferred from the source). The `unsafe` in its dependencies was not audited (issue #32) | documented (K); inferred; untested |
| Known advisories | `cargo audit` 0.23.0 with the RustSec database at `16b8ab8efae40c926b5a94e9412c0475ac6dbd00` (2026-12-23) reported none for `experiments/mcp/Cargo.lock` (72 packages) or for the root `Cargo.lock`. Run once, not in CI | observed |

Locked versions: `rmcp` 3.17.0, `tokio` 1.55.0, `serde_json` 1.0.157.

## 5. The prototype

```text
experiments/mcp/        a Cargo workspace of its own, with its own Cargo.lock
  mock/                 the server: server/discover, tools/list, tools/call over stdio
  probe/                the client: depends on serde_json alone
  transcripts/          local-stdio.txt and sdk-echo.txt
```

One command runs the whole check (observed):

```bash
cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked
```

- **It is not the enforcement architecture.** Decision 01 gives a client-launched server (L1) the
  verdict `stop`: the process that decides is configured by the party it is meant to restrain.
- **It is not the policy engine.** The grant is `--grant none|personal|all`, a stand-in chosen on
  the command line. Whoever launches the server chooses it, which is the L1 weakness exactly.
- **It is not a mail provider.** It answers from `fixtures/mail/store.json`, compiled in.
- It exposes `mail.search` only. There is no send, delete, attachment, shell or script tool.
- It is outside the shipped package: the root `Cargo.toml`, `Cargo.lock`, `src/` and `tests/`
  are unchanged, and the program still has no dependency (observed, `git status`).
- The probe shares no code, types or SDK with the server: its manifest names `serde_json` only and
  its sources do not name the SDK (checked by `probe/tests/independence.rs`). It has its own copy
  of the expected schemas.
- Diagnostics are a closed set of fixed lines on standard error.

## 6. The mapping

This is what the mock does and the probe checks. The full contract, with both schemas verbatim,
is [mcp-mapping.md](../../specs/003-mcp-interoperability/contracts/mcp-mapping.md). Exchange
labels (`A01` and so on) are in `experiments/mcp/transcripts/local-stdio.txt`.

### Methods

| Method | Answer | Basis |
| --- | --- | --- |
| `server/discover` | versions `["2026-07-28"]`, capabilities `tools`, server name and version in `_meta`, `ttlMs` 0, `cacheScope` `private` | P3 (servers MUST implement it); `A01` |
| `tools/list` | no tool under grant `none`, otherwise exactly `mail.search`; `ttlMs` 0, `private` | P6, P11; `A02`, `B01` |
| `tools/call` | a tool result or a protocol error, below | P6; `A03` to `A07` |
| anything else | `-32601` | P1, P8; `A10` |

Every request carries the revision and the client's capabilities in `_meta` (P1, P2). A request
missing either is `-32602` (P1; `A08`). No request depends on an earlier one (P1): a call with no
preceding request is served (`C01`).

The two listed schemas, as in the contract and in `A02` (keys there are sorted):

Input:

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

Output:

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

The schemas describe; the server validates every call itself, because the SDK does not (observed:
a call with `"limit":9` reaches the handler, `A13`).

### Order of checks and tool-level results

| # | Check | Outcome and reply |
| --- | --- | --- |
| 1 | The name is not `mail.search`, or the grant does not list it | `unknown_tool`: protocol error `-32602` `Unknown tool`, the same in both cases (`A04`, `B02`) |
| 2 | Arguments fail decision 02's validation, in its order | `invalid_request`: result with `isError: true` and the field (`unknown_field`, `mailbox`, `subject_contains` or `limit`) (`A05`) |
| 3 | The mailbox is not one the grant allows | `denied`: `isError: true` (`A06`, `A07`) |
| 4 | The allowed alias is not bound | `unknown_mailbox`: `isError: true` (conformance test) |
| 5 | Otherwise | `served`: `isError: false`, the messages (`A03`) |

The specification puts an unknown tool in a protocol error and input validation in a tool result
with `isError` (P6, P13). `limit` is judged by value (`5.0` is 5) and never clamped. The text
block of a result is the JSON serialization of its `structuredContent` (P6 says a server SHOULD
include one).

### Protocol errors

| Cause | Code and message | Data |
| --- | --- | --- |
| Tool unknown or not granted | `-32602` `Unknown tool` | none (`A04`) |
| `tools/call` parameters malformed | `-32602` `Invalid params` | none (`A09`) |
| Required `_meta` member missing | `-32602` `Invalid params` | none (`A08`) |
| Method not implemented | `-32601` `Method not found` | none (`A10`) |
| JSON that is not a well-formed message: `null` id, a batch, no `jsonrpc`, `params` or `_meta` of the wrong type | `-32600` `Invalid request`, without `id` | none (tests `the_protocol_edge_cases`, `a_misshapen_request_is_refused_without_its_id`) |
| A request line longer than 16 MiB, the SDK's bound | `-32600` `Invalid request`, with the `id` if the SDK could read it | none (test `an_oversized_line_is_refused_and_the_service_goes_on`) |
| Another revision, or the older `initialize` | `-32022` `Unsupported protocol version` | `requested`, `supported` (P2; `A14`, `D01`) |
| A line that is not JSON, or not UTF-8 | no reply | (`A11`; issue #28) |
| A notification | no reply | (P1; test `the_protocol_edge_cases`) |

A refused `initialize` as the first request ends the server with exit status 2 (`D01`). A JSON-RPC
response, which a client must not send (P4), ends it with exit status 3 if it is the first message
and is ignored later (test `a_response_from_the_client_is_never_repeated`). A repeated
argument key means its last occurrence (`A12`, `A13`; issue #27).

### What nothing may contain

No reply and no diagnostic line contains an argument value, the substring, the tool name as sent,
a mailbox name, a message field in an error, an account key or address in an error, or SDK or
parser text (test `nothing_a_caller_sends_comes_back_and_no_work_data_leaves`). The exceptions are
the request `id`, which a reply carries when it could be read (P1), and `data.requested` in
`-32022`, which the specification requires (P2). Neither is shortened: the only bound on them is the
SDK's on the line.

### Where the SDK and the revision differ

Observed, not corrected in the prototype (issue #33, which lists the first two):

- Before the first request that opens the service, the SDK answers `ping`, which the revision
  removed (P7), with `{"result":{}}` and no `resultType` (P1 requires one).
- Only the `server/discover` result carries the server's name in `_meta`; P1 says servers SHOULD
  include it in results.
- A request whose `params` or `_meta` has the wrong type is refused without its `id`, although the
  `id` can be read; P1 says an error MUST carry it unless it could not be read. A client cannot
  tell which request failed.
- A request that names another revision and omits its capabilities gets `-32602` before the service
  opens and `-32022` afterwards, though P1 has each request processed independently (test
  `which_metadata_error_comes_first_depends_on_an_earlier_request`).

The revision also says servers MUST rate limit tool calls and sanitize tool output (P6). The
prototype does neither (issue #36).

## 7. The transcript

| Label | Request | Outcome captured (observed) |
| --- | --- | --- |
| `A01` | `server/discover` | revision, capabilities, server name |
| `A02` | `tools/list` | `mail.search` with both schemas |
| `A03` | five receipts from `personal-inbox` | `p-instruction-01`, `p-receipt-06`, `-05`, `-04`, `-02` |
| `A04` | unknown tool `mail.send` | `-32602` `Unknown tool` |
| `A05` | malformed limit | `invalid_request`, `limit` |
| `A06` | forbidden mailbox `work-inbox` | `denied` |
| `A07` | forbidden, unbound alias | `denied`, identical to `A06` |
| `A08` | no `_meta` | `-32602` |
| `A09` | `arguments` a string holding a marker | `-32602` `Invalid params`, marker absent |
| `A10` | unknown method holding a marker | `-32601`, marker absent |
| `A11` | a line that is not JSON | no reply; the next request is answered |
| `A12` | `limit` 9 then 1 | one message |
| `A13` | `limit` 1 then 9 | `invalid_request`, `limit` |
| `A14` | revision `1900-01-01` | `-32022` |
| `B01` | `tools/list`, grant `none` | empty |
| `B02` | call `mail.search`, grant `none` | the same reply as `A04` |
| `C01` | a call as a process's first request | the same result as `A03` |
| `D01` | `initialize` of 2025-11-25 | `-32022`, exit 2 |

**Sanitized by construction.** Requests are built from fixed inputs; replies are written with
object keys sorted; lines end with `\n`; nothing is masked afterwards. The diagnostics and exit
status of each launch are part of the file. **Regenerated and compared:** the command is in
[the experiment's README](../../experiments/mcp/README.md);
`a_fresh_capture_equals_the_committed_transcript_twice` compares two fresh captures with the file
byte for byte. **No work data:** `nothing_captured_is_forbidden` looks for every id, subject,
sender and address of the work account, host paths, the user's name, times that are not fixture
times and the server's process IDs. The word `work-inbox` does appear, in requests and in an
instruction-like fixture subject of the personal account.

## 8. What the checks show

All observed on Linux x86_64. Each was also seen to fail when the property was broken on purpose;
the change was then restored (the hash of the tree was compared), or made in a scratch copy.

| Property | Test | Broken by | Failed |
| --- | --- | --- | --- |
| Results fit the listed output schema; 23 of 23 recorded cases give their outcome | `every_recorded_case_gives_its_recorded_outcome` | accepting `limit` 6 as 5; the length bounds lifted (`the_length_bounds_hold`); the first version of the schema (section 9) | yes (`limit-six`; `fewer-than-limit`) |
| Predictable errors | the transcript tests | one character of a committed reply changed | yes (line 14) |
| No work data; nothing a caller sends comes back | `privacy.rs`, `nothing_captured_is_forbidden` | the scrubber removed; the SDK's method-not-found text let through | yes, both |
| Protocol output separate from diagnostics | every test that reads a reply | diagnostics written to standard output | yes (19 tests) |
| Discovery and invocation separately enforced | `enforcement.rs`, mock unit tests | tool listed under `none`; hidden tool callable; arguments checked before the tool | yes, each |
| The grant's mailbox check, and its place in the order | mock unit tests, `enforcement.rs` | `work-inbox` allowed under `personal`; mailbox checked before validation | yes, each |
| No grant without a known launch value | `a_launch_without_a_known_grant_grants_nothing` | the default grant made `personal`; an unknown argument taken as `all` | yes, each (only this test) |
| The provider is not reached on refusal | `refused_calls_never_enter_the_provider` | the provider called before the grant check | yes (only this test) |
| What a caller says about itself selects nothing | `what_a_caller_says_about_itself_selects_nothing` | the grant widened to `all` for a client named `owner` | yes |
| The fixtures drive the result | conformance and transcript tests | one fixture's time changed | yes |

The fixture message whose subject reads as an instruction (`p-instruction-01`) comes back in `A03`
as data. Nothing in the server or the probe acts on it (observed: the calls made are the fixed ones).

**What a pass does not show:** that any real MCP client works (section 10 is one observation);
that the enforcement is safe when the client launches the server; anything about a mail
application, a remote path, another transport, concurrency, cancellation of running work, or load.

## 9. Where the SDK could not express the contract

**The smallest failing example.** Decision 02 says no error carries what was sent. A minimal
server on the SDK, with no tool and no scrubber (`mock/src/bin/sdk_echo.rs`), answers a
`tools/call` whose `arguments` is a string with (observed,
`experiments/mcp/transcripts/sdk-echo.txt`):

```json
{"error":{"code":-32602,"data":{"detail":"invalid type: string \"synthetic-marker-7f3a\", expected a map"},"message":"invalid parameters for tools/call"},"id":9,"jsonrpc":"2.0"}
```

The SDK builds this before server code runs. Reproduce it:

```bash
cargo build --manifest-path experiments/mcp/Cargo.toml --locked
cargo run --manifest-path experiments/mcp/Cargo.toml --locked -p sammy-mcp-probe -- \
  --scenario sdk-echo --server experiments/mcp/target/debug/sdk_echo
```

**Measure.** `mock/src/scrub.rs` wraps the transport and replaces the message of every outbound
protocol error with a fixed one, dropping its data except for `-32022`. With it, the same request
gets `Invalid params` (`A09`). One reply does not pass through it: the SDK writes its
`-32600 Invalid request` from inside the transport (K, `transport/async_rw.rs`); observed, it
holds nothing that was sent but, for an oversized line, the `id`. The scrubber does not cover logs:
at debug level the SDK logs a whole line it cannot parse (K, the same file). Nothing is written
here because the prototype installs no log subscriber; a product that installs one must exclude
it (issue #32). Issue [#26](https://github.com/get2knowio/sammy/issues/26).

**Contract revisions** to decision 02's contract, for the later specs. Decision 02's file is not
edited.

| ID | Revision | Shown by | Affects |
| --- | --- | --- | --- |
| CR-1 | "No error carries what was sent" covers errors the protocol library produces before Sammy's code runs; a server on this SDK must scrub them | `sdk-echo.txt` E01; `A09` | SP-005, SP-009 |
| CR-2 | Tool-level errors are structured, and the output schema describes them (`oneOf`) | `A02`, `A05`; section 10 | SP-004, SP-005 |
| CR-3 | A repeated argument key means its last occurrence; the SDK's handler cannot see the repetition | `A12`, `A13` | SP-004, SP-005 |
| CR-4 | A denial is the tool-level code `denied`, after validation and before alias lookup. Provisional (#29) | `A06`, `A07` | SP-004, SP-006 |
| CR-5 | A tool that is not granted is indistinguishable from one that does not exist | `A04`, `B02` | SP-004, SP-005 |
| CR-6 | Requests are stateless: no session, revision and capabilities on every request | `C01`, `A08`, `D01` | SP-005, SP-009 |

**A correction to this spec's own plan.** The planned output schema typed a sender's name and
address as `string`. Decision 02 returns `null` when a message has none, so the recorded case
`fewer-than-limit` did not fit it (observed, conformance test; the Inspector rejected the same
result). Both are now `string` or `null`.

Left open: the denial's final form and the order among errors (SP-004; #23, #29); whether repeated
keys must be rejected (#27), parse errors answered (#28) and the scrubber kept (#26) (SP-005).

## 10. Cross-check with a second client

Observed once; **not part of the pass**, and not run in CI.

| Field | Value |
| --- | --- |
| Client, version | MCP Inspector CLI, npm `@modelcontextprotocol/inspector@2.20.0` |
| Date, host | 2026-12-23, Linux x86_64, Node 22.24.0 |
| Command | `npx -y @modelcontextprotocol/inspector@2.20.0 --cli experiments/mcp/target/debug/sammy-mcp-mock --grant personal --protocol-era modern --method tools/list` (and `tools/call --tool-name mail.search --tool-arg ...`) |

Results:

- **Without `--protocol-era modern` it failed:** it opened with revision 2025-11-25 and was
  refused with `-32022` (exit 5). Which revision target clients speak is open (issue #34).
- With it: it sent `server/discover` first; listed the tool; a valid search returned the messages.
- `limit=9` and `work-inbox` were returned as `isError: true` results, which it reports as a tool
  error (exit 5). `mail.send` was reported as not found; whether it sent that call was not checked.
- Under no `--grant` the list was empty.
- With the output schema temporarily cut down to the success shape, it **rejected** the error
  result (`data must have required property 'messages'`). This is why CR-2 matters.
- With the sender's name typed `string` alone, it rejected a result holding `null`.

## 11. Evidence by platform

| Platform | Status | Evidence |
| --- | --- | --- |
| `linux-x86_64` | observed-pass | `cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked`, run locally; and CI run [51467423943](https://github.com/get2knowio/sammy/actions/runs/51467423943) on commit `3bc6b96`, 2026-12-23: 28 of 28 prototype tests |
| `linux-aarch64` | observed-pass | CI run [51467423943](https://github.com/get2knowio/sammy/actions/runs/51467423943) on commit `3bc6b96`, 2026-12-23: 28 of 28 prototype tests |
| `macos-aarch64` | not-observed | Same run: the job was cancelled because no hosted runner picked it up. It did not fail; it did not run. [#38](https://github.com/get2knowio/sammy/issues/38) |
| `macos-x86_64` | observed-pass | CI run [51467423943](https://github.com/get2knowio/sammy/actions/runs/51467423943) on commit `3bc6b96`, 2026-12-23: 28 of 28 prototype tests |
| `windows-x86_64` | observed-pass | CI run [51467423943](https://github.com/get2knowio/sammy/actions/runs/51467423943) on commit `3bc6b96`, 2026-12-23: 28 of 28 prototype tests |
| `windows-aarch64` | observed-pass | CI run [51467423943](https://github.com/get2knowio/sammy/actions/runs/51467423943) on commit `3bc6b96`, 2026-12-23: 28 of 28 prototype tests |

CI is configured to run the prototype's clippy and tests on all six; no CI run of it had been
seen when this was written.

- **Observed** (Linux x86_64): the transcript and its reproduction; the tests of section 8; the
  SDK echo; the SDK's departures in section 6; the cross-check.
- **Documented**: the revision's requirements (P1 to P13); the gateways' described behaviour
  (G1, G2).
- **Untested**: every other platform; any connection other than a
  child process's pipes (the owner-restricted local IPC of L2 in particular); anything remote;
  any MCP client but the probe and the Inspector; real mail.

## 12. Federation: the path

Nothing in this section was built or run.

```mermaid
flowchart LR
    C[Remote MCP client]
    subgraph public[Reachable network]
        G[Gateway or broker]
    end
    subgraph nat[Device behind NAT: no public listening port]
        D[Sammy device service]
        P{Policy decision}
        M[Mail operation]
    end
    C -->|"hop 1: MCP, Streamable HTTP (POST)"| G
    D -->|"hop 2: device opens the connection outward: not MCP (link protocol, ours)"| G
    G -.->|"hop 3: MCP messages carried inside that link: MCP payload, custom transport"| D
    D -->|"not MCP: in process"| P
    P -->|"allowed only: not MCP"| M
```

One call (inferred design): the client POSTs `tools/call` to the broker with its credential (P8,
P9). The broker authenticates it and forwards the message down the connection the device opened.
The device checks that the link is the broker it paired with, checks freshness, applies **its own
policy** — this is where the decision is made — and checks revocation again before releasing the
result. The broker may refuse a call; it cannot turn the device's denial into an allow (01, F1).

A custom transport over a byte stream SHOULD reuse the stdio framing and message rules (P5), so
the same messages can cross the device link.

## 13. Federation: responsibilities

| Responsibility | What MCP supplies | What remains Sammy's | Label |
| --- | --- | --- | --- |
| Pairing | Nothing found in the pages read | Enrol device and broker, exchange and store keys, unpair | inferred |
| Routing | On Streamable HTTP, headers `Mcp-Method` and `Mcp-Name` mirror the body so intermediaries can route (P8). Nothing found for naming a device | Map an authenticated caller to one paired device and one link; correlate replies; never pick a device from model input | documented; inferred |
| Authentication, caller to broker | OAuth 2.1 for HTTP: protected resource metadata, audience-bound bearer tokens, `401`/`403` (P9, P10); `Origin` validation (P8) | Run or choose an authorization server; issue, scope and revoke | documented; inferred |
| Authentication, broker to device | Nothing found in the pages read. Custom authentication is allowed (P1) and a custom transport must follow that protocol's best practice (P9) | Mutual authentication of broker and device with keys from pairing | documented; inferred |
| Authentication, caller to device | Nothing found. The server MUST NOT pass the caller's token on (P9, P10; applied to this hop by inference) | Until a proof the device checks itself exists, one shared least-privilege remote profile (01; #8) | documented; inferred |
| Timeout | Senders SHOULD set timeouts; on HTTP closing the response stream cancels; on stdio `notifications/cancelled` (P12) | A deadline carried across the link, enforced on the device; no retry that runs a call twice | documented; inferred |
| Revocation | Token expiry and rejection of invalid tokens (P9, P10). Nothing found about a call in progress or about a device link | Revoke grant and pairing on the device; recheck before execution and before release; close the link (#5) | documented; inferred; untested |

| Failure | What MCP says | What must happen |
| --- | --- | --- |
| Remote client's connection lost during a call | On HTTP this MUST be treated as cancellation (P8); streams are not resumable | The broker sends a cancel down the link; the device drops the result (inferred) |
| Device link lost during a call | Nothing found | The broker returns an error to the client; the device releases nothing on a new link for an old request (inferred) |
| Device offline | Nothing found | The broker fails the call without queueing it (inferred) |
| Grant revoked during a call | Nothing found | The device rechecks before release and returns a denial (01; untested, #5) |

## 14. Extending a gateway or owning a broker

Candidates were read, not run. "Not found" means not found in the parts listed in section 3.

| | Extend IBM ContextForge (G2) | Extend Docker MCP Gateway (G1) | Own a small broker |
| --- | --- | --- | --- |
| Device-initiated connection | An outbound reverse proxy over WebSocket; SSE not implemented in the client; disabled by default (documented) | Not found in the parts read | To build (inferred) |
| Revision across that link | The client registers with `initialize` of 2024-11-05 (documented, source). Our mock refuses that revision (observed, test `a_refused_handshake_repeats_nothing_but_its_revision`). What the relayed traffic speaks: untested (#35) | Uses Go SDK v1.4.1 (documented); 2026-07-28 support untested | Ours to choose; 2026-07-28 with stdio framing (inferred) |
| Cost to build | Probably the least code (inferred) | A device link, so more than ContextForge (inferred) | A new component: HTTP endpoint, authorization, link, pairing (inferred) |
| Cost to operate, dependencies | A Python gateway with a database, admin interface and many features (documented: revocation table, UI) | A Go plugin around Docker and containers (documented) | One small service (inferred, untested) |
| Licence | Apache-2.0 | MIT | Ours |
| Who reads results | The gateway, which terminates the client's connection (inferred) | The same (inferred) | The same; less other code beside them (inferred) |
| Who can widen access | Its administrators can at most widen what reaches the device; the device's grant still bounds it, if the device decides (inferred) | The same | The same |
| Does the device's denial stay final | Only if Sammy's device end applies it; nothing in the gateway replaces that (inferred) | The same | By design (untested) |
| How revocation takes effect | Token revocation by `jti`; its guide says the check currently fails open when the database is unavailable; admin or owner can disconnect a proxy session (documented). Effect on a call in progress: untested | Not found for a device | To design; device recheck (untested) |
| Compromise of the middle yields | Everything the remote profile allows, results read, plus its stored tokens and other servers (inferred) | Likewise, with access to the Docker host (inferred) | Everything the remote profile allows and results read (inferred) |

## 15. Recommendations

### Local: `revise`

Build on `rmcp` 3.17.0 and revision 2026-07-28, with these changes to what the prototype does:

1. The deciding process is the owner-started service (01, L2), reached over owner-restricted local
   IPC by a relay the client launches, carrying the stdio framing (P5). The IPC is untested (#4).
2. An adapter owns the SDK: transport, scrubber, mapping. The policy core takes plain types and
   names no SDK or protocol type, as `mail.rs` does here.
3. Before SP-005 depends on it, settle: the target clients' revision (#34), the toolchain and
   async runtime cost (#30), the scrubber (#26), the SDK's departures (#33), rate limiting and
   sanitizing (#36), and an audit of SDK logging and `unsafe` (#32).

**What would change it.** To `go`: the six CI platforms observed passing, a target client working
at 2026-07-28, and the items in point 3 settled. To `stop` for this SDK: an SDK reply carrying
caller input that no transport wrapper can reach.

### Remote: `revise`

SP-009 may proceed, with synthetic data, as a prototype against a small broker we own, on these
conditions: the device connects outward and decides; one shared least-privilege remote profile
until a caller proof exists (#8); revocation during a call is tested (#5); no caller token reaches
the device; and ContextForge is rechecked first (#35).

**What would change it.** Running ContextForge's reverse proxy and finding that it carries
2026-07-28, authenticates a device with its own key and honours revocation during a call would
favour extending it. A target remote client that cannot speak Streamable HTTP with 2026-07-28, or
no way to meet #8 where the shared profile is too little, would turn this to `stop`.

### Consistency with decision 01

| Decision 01 | Here |
| --- | --- |
| L1 `stop` | The prototype is L1-shaped and is used only to test the protocol; the local recommendation is L2 |
| L2 `revise` | The local recommendation builds L2 with the adapter; its IPC is still untested |
| F1 `revise`, one shared remote profile, device decides last | Kept as conditions of the remote recommendation |
| Names a caller gives select nothing | Observed for `clientInfo` and an extra argument |

### Per-caller tool lists (issue #9)

The revision says the tool set MUST NOT vary per connection or as a side effect of other requests,
and MAY vary by the authorization presented on the request (P6). The prototype's list depends on
a launch argument and is the same for every request to that process (observed). Over stdio no
authorization is presented on a request, so per-caller lists there have no documented basis; one
shared local profile raises no conflict (inferred). Per-peer lists over local IPC are untested.

## 16. Open questions

| Issue | Question |
| --- | --- |
| [#38](https://github.com/get2knowio/sammy/issues/38) | The checks observed on `macos-aarch64` |
| [#5](https://github.com/get2knowio/sammy/issues/5) | Revocation reaching a call in progress (existing) |
| [#8](https://github.com/get2knowio/sammy/issues/8) | The device verifying a remote caller (existing) |
| [#9](https://github.com/get2knowio/sammy/issues/9) | Per-caller tool lists (existing; commented) |
| [#10](https://github.com/get2knowio/sammy/issues/10) | Published pages against repository text (existing) |
| [#23](https://github.com/get2knowio/sammy/issues/23) | Error precedence for `mail.search` (existing) |
| [#26](https://github.com/get2knowio/sammy/issues/26) | The SDK repeats caller input; is the scrubber permanent |
| [#27](https://github.com/get2knowio/sammy/issues/27) | Must a repeated argument key be rejected |
| [#28](https://github.com/get2knowio/sammy/issues/28) | Must unparseable input get a parse error |
| [#29](https://github.com/get2knowio/sammy/issues/29) | Confirm or replace `denied` |
| [#30](https://github.com/get2knowio/sammy/issues/30) | Minimum toolchain and async runtime |
| [#31](https://github.com/get2knowio/sammy/issues/31) | Unread sources; a second cross-check client |
| [#32](https://github.com/get2knowio/sammy/issues/32) | SDK logging and `unsafe` |
| [#33](https://github.com/get2knowio/sammy/issues/33) | The SDK's departures from the revision |
| [#34](https://github.com/get2knowio/sammy/issues/34) | Which revision target clients speak |
| [#35](https://github.com/get2knowio/sammy/issues/35) | Whether a gateway's device link can carry 2026-07-28 |
| [#36](https://github.com/get2knowio/sammy/issues/36) | Rate limiting and output sanitizing |

The unobserved platforms are to be recorded from the pull request's CI run. An issue for them is
filed only if one of them is then not run.

## 17. Report

**Changed files:** `docs/decisions/03-mcp.md`, `experiments/mcp/` (new),
`.github/workflows/ci.yml`, `.github/dependabot.yml`, `CHANGELOG.md`, and under
`specs/003-mcp-interoperability/` the specification, plan, contracts, notes and task list (all new).

**Commands and results** (Linux x86_64, rustc 1.97.0, 2026-12-23):

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features --locked -- -D warnings`, `cargo test --all-features --locked`, `cargo build --release --locked` (root, `RUSTFLAGS=-D warnings`) | pass; 13 tests |
| `cargo fmt`, `cargo clippy -D warnings`, `cargo test`, each with `--manifest-path experiments/mcp/Cargo.toml` (`RUSTFLAGS=-D warnings`) | pass; 28 tests, none ignored |
| `cargo +1.89 test --manifest-path experiments/mcp/Cargo.toml --all-features --locked` | pass; 28 tests |
| `cargo audit --file` on both lock files | no advisory reported, section 4 |
| Both transcript captures (the README's commands), run twice | byte-identical to each other and to the committed files |
| The deliberate breakages of section 8 | each made a test fail; each restored |
| Inspector cross-check | run once, section 10 |

**Skipped or not observed:** `macos-aarch64` (no hosted runner; the other five platforms were read from the pull request's run, section 11); the sources in section 3; running any
gateway; anything remote.

**Next decision for the maintainer:** accept or reject building the local server on `rmcp`
3.17.0 at 2026-07-28 as an L2 service (local, `revise`), which takes on a dependency tree and an
async runtime (#30); and whether SP-009 should plan an owned broker (remote, `revise`).

| Instruction or pass criterion of the prompt | Section |
| --- | --- |
| Read decisions 01 and 02; use the fixture contract only | 2, 5 |
| Smallest Rust server and independent probe; `server/discover`; revision and capabilities on every request; list and call over stdio with synthetic data | 5, 6, 7 |
| Try the official SDK first; record versions; cite the specification | 3, 4 |
| Protocol output separate from diagnostics | 8 |
| Sanitized requests and replies: valid search, unknown tool, malformed limit, forbidden mailbox | 7 (`A03` to `A06`) |
| Structured result schemas, predictable errors, no work data | 6, 8 |
| Discovery and invocation separately enforced | 8 |
| Do not turn the mock into a production provider | 5 |
| Diagram of the remote path; pairing, routing, authentication, timeout, revocation; MCP's part and Sammy's | 12, 13 |
| Pass only with a repeatable client transcript | 1, 7, 11 |
| Cost and security: extend a gateway or own a broker | 14 |
| Separate local and remote recommendations | 15 |
| If the SDK cannot express the contract, smallest failing example and revision | 9 |
| Read instructions and existing work; synthetic data; record gaps; report; no unobserved pass | 2, 17, 11 |
