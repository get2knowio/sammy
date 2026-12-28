# Contract: the scenario matrix

**Feature**: `specs/009-paired-remote-device` | **Spec**: [../spec.md](../spec.md) FR-033 to FR-037 | **Research**: R7, R10, R13

Every row is an expectation written before the code. A row is "observed" only when its test has
run and passed, and the record names the test and the run. Where a row cannot be observed, the
record says so with the reason; the row is never removed or weakened.

**Observed differently** (after implementation): where this design says a waiting request closes
when its caller goes away, it does not ([#89](https://github.com/get2knowio/sammy/issues/89)).
*Amended by spec 011 (2026-12-27): from [spec 011](../../011-no-orphaned-work/) it does; the
design holds for that point.*
The other differences are in [`docs/verification/remote.md`](../../../docs/verification/remote.md),
section 16.

## 1. The harness (`experiments/remote/e2e/`)

Test-only. It builds the root `sammy` executable with the running `cargo` into a directory of its
own, as `experiments/mcp/probe/tests/sammy_local.rs` does, and finds the two prototype programs
as Cargo's binary artifacts.

| Part | What it does |
| --- | --- |
| `Sammy` | starts `sammy serve` in a fresh owner-only temporary directory with a short socket name, a policy, a store, bodies, `--control`, `--audit`, `--device`, `--exit-when-stdin-closes`; waits for `sammy: serving`; on stop reads `sammy: stopped provider_calls=<n>` and the audit records |
| `OwnerClient` | the owner's protocol over the owner's endpoint (`hello 1 <key>`, `approve`, `deny`, `revoke`, `reload`, `list`); learns that a request waits from the `pending` line, never from a delay |
| `LocalClient` | starts `sammy bridge`, writes one MCP line, reads one reply line: the local path |
| `Gateway` | starts `sammy-remote-gateway` on `127.0.0.1:0` twice, reads `ready`, sends operator commands, reads operator lines; on stop reads its counts |
| `Connector` | runs `pair` (feeding the confirmation) and starts `run`; learns that the link is up from the gateway's `link … up` line; on stop reads its counts |
| `RemoteClient` | the SDK's Streamable HTTP client at 2026-07-28 with a bearer credential; results are compared as parsed JSON |
| `HostileGateway` | a gateway written by hand over the `link` crate's TLS and codec: it enrols a real connector and then sends whatever frames a row says. It has no HTTP side |
| `FakeDevice` | a device written by hand over the same crate: it holds a paired certificate and answers, delays or misanswers frames as a row says. It has no service |

**The counts are the spies.** "Nothing was read" is `provider_calls` of the service and the
served records of its audit log. "The device was not contacted" is `bridges` of the connector and
`frames` of the gateway. "No connection was opened" is `connections` of the gateway.

**Rules.** Every process is a child killed on drop. Every wait is for an event (a line, a frame,
an exit) under a 60-second guard against a hang; no test sleeps for a fixed time. A row that
needs a timer uses the product's own (`--approval-wait`), the gateway's `--deadline`, or a
request's `ttl_ms`, set to 1 or 2 seconds, and waits for the resulting event. All addresses are
`127.0.0.1` with port 0. All keys, codes and credentials are made by the programs during the
test. Rows that need `sammy serve` are compiled under `#[cfg(unix)]`.

**Fixtures.** `fixtures/mail/store.json`, `bodies.json`, `cases.json`, `read-cases.json` and
`fixtures/policy/example-owner-policy.json`, unchanged. New, under `experiments/remote/fixtures/`:
`store-b.json` and `bodies-b.json` (a second synthetic store whose subjects and senders share no
string with the first), `policy-deny-all.json` (the same mailbox binding, no allowing rule),
`policy-search-only.json`. None contains a string seeded by `tests/readiness/canary.rs`.

## 2. Pairing (RP)

| ID | Do | Expect |
| --- | --- | --- |
| RP01 | `pair` with the confirmation | status 0; state directory `0700`; `device-key.pem` and `pairing.json` `0600`; the display has every line of programs.md §3 in order, the fingerprint equals the gateway's `ready` fingerprint, and `tools` equals what a local `tools/list` returns; the gateway prints `paired` with a 64-character credential and lists one active pairing |
| RP02 | `pair` with no input; with `pair 00000000`; with `yes` | status 77; the state directory does not exist; gateway `connections=0` |
| RP03 | a second `pair` with the offer RP01 used, in another state directory | status 77; that directory holds no key; the gateway lists one pairing |
| RP04 | (unit, gateway) redeem a code after its 120 seconds, with an injected clock; redeem twice; redeem an unknown one; a ninth offer | refused; refused; refused; the oldest unused code no longer redeems |
| RP05 | an offer whose certificate is another gateway's, presented to the real gateway; an offer whose `fingerprint` does not match its certificate | status 77 and no `enrol` reached the gateway (the true offer still pairs afterwards); status 66 and `connections=0` |
| RP06 | `FakeDevice` with a certificate that was never paired opens a link | the handshake is refused; gateway `link refused`; no `welcome` |
| RP07 | the certificate of a retired pairing opens a link | as RP06 |
| RP08 | a connection without a certificate sends `hello`; one with a paired certificate sends `enrol` | closed without an answer; no pairing changes |
| RP09 | `HostileGateway` sends frames of type `approve`, `deny`, `pair`, `policy`, `revoke`, `reload`, `hello`, `enrol` on a live link, while a read waits | the connector closes the link each time; the owner's request is still waiting or closed for the link's loss, never `approved`; `provider_calls=0` |
| RP10 | `pair` when the state directory holds a pairing | status 73; the files are unchanged |
| RP11 | `pair` with no service at the endpoint | status 74; nothing created; `connections=0` |
| RP12 | `unpair`, then `run` | the three files are gone; `run` ends with status 66 |
| RP13 | every frame `HostileGateway` receives during pairing and a session | none contains the private key's bytes in PEM, base64 or hexadecimal |
| RP14 | a state directory with group or other permission bits, for each program | status 73; nothing bound, nothing connected |
| RP15 | `describe` under the example policy; under `policy-search-only.json`; after `revoke` | tools `mail.read, mail.search`; `mail.search`; none |
| RP16 | gateway `list` before and after the link says `hello` | `description` is `null`, then the device's description with `os_permission` `not_reported` |

## 3. Parity (RQ)

Local means `LocalClient` on the same service instance, with the same policy, store and bodies.

| ID | Do | Expect |
| --- | --- | --- |
| RQ01 | `tools/list` both ways | equal tools: `name`, `description`, `inputSchema`, `outputSchema` |
| RQ02 | every case of `cases.json` both ways | equal `structuredContent`, `isError` and content text, case by case |
| RQ03 | an unknown tool, `mail.send`, `mail.delete`, an unknown argument, a limit of 6 and of 50, a mailbox out of scope, an undeclared alias, both ways | equal: the same tool-level code and field, or the same protocol error code and message |
| RQ04 | every case of `read-cases.json`, the owner approving each, both ways | equal results; each approval released one body once (`provider_calls` rises by the product's count for one read each time) |
| RQ05 | a read with no owner console attached, both ways | `denied` both ways; no read counted |
| RQ06 | a read the owner denies, both ways | `denied` both ways |
| RQ07 | the audit records of RQ02 to RQ06 | a remote call's records have the same `event`, `tool`, `decision`, `reason`, `outcome` as the local call's; no record holds a search text, alias or message identifier of the cases |
| RQ08 | the `pending` line of a remote read | `verified` is the product's fixed text for the local endpoint; `claimed_name` is `sammy-remote-device`; nothing of the gateway or the caller appears |

## 4. Narrowing (RN)

| ID | Do | Expect |
| --- | --- | --- |
| RN01 | `allow p-1 mail.search`; list; call `mail.read` | the list has `mail.search` alone; the call is `-32602` `Unknown tool`; connector `bridges` unchanged by the call; gateway outcome `narrowed` |
| RN02 | `allow p-1 mail.search,mail.send,mail.delete,shell.run`; list; call each | the list is `mail.search` alone; `mail.send`, `mail.delete` and `shell.run` get the device's own answer for an unknown tool; `provider_calls` unchanged |
| RN03 | `allow p-1 *` | list and calls as RQ01 and RQ02 |
| RN04 | set an allow-list, stop and restart the gateway on the same state | the allow-list is still applied |

## 5. A gateway that misbehaves (RG)

`HostileGateway` against a real connector and service. Each row ends by stopping the service and
reading its counts.

| ID | Do | Expect |
| --- | --- | --- |
| RG01 | service on `policy-deny-all.json`; `call` every tool with every fixture case's arguments; `list` | every answer is the device's `denied` (or an empty list); `provider_calls=0`; no audit record has `outcome` `served` |
| RG02 | service on the example policy; `call` with: a mailbox out of scope, an undeclared alias, limit 50, an unknown argument, `mail.send`, `mail.delete`, a tool name of 64 odd characters, `arguments` `{}` | each `reply` equals what `LocalClient` gets for the same call |
| RG03 | `call` with arguments carrying `"approve":true`, `"profile":"owner"`, `"device":"other"`, `"_meta":{…}`; `tool` set to `server/discover`, `tools/call`, `approve`, `revoke` | the device's `invalid_request` or unknown-tool answer; no state changed; `provider_calls=0` |
| RG04 | a read waits (owner attached, `--approval-wait 2`); the gateway sends the same read again, a `list`, a `cancel` for another identifier | the owner sees no `approved` close; each read ends `denied`; `provider_calls=0` |
| RG05 | `call` with another device's identifier | `refused` `wrong_device`; `bridges` unchanged |
| RG06 | `call` with a connection value of 32 other characters; after a reconnection, `call` with the previous link's value | `refused` `wrong_connection`; `bridges` unchanged |
| RG07 | one allowed search; the same frame again after its result; a second frame with the same identifier while a read with that identifier waits | the first is answered; each repeat is `refused` `replayed`; `provider_calls=1` for the search and 0 for the read |
| RG08 | `ttl_ms` 0; 600 001; a string | the connector closes the link; `bridges` unchanged |
| RG09 | a read waits with `ttl_ms` 1000 and no cancel | `refused` `expired`; the owner sees the request closed; an `approve` afterwards answers `not_pending`; `provider_calls=0`; no `result` for it arrives before the link is closed by the test |
| RG10 | five reads wait at once (five message identifiers) | four wait; the fifth is `refused` `busy`; after the four are denied the fifth has not run (`bridges=4`) |
| RG11 | a line that is not JSON; a frame of 2 MiB + 1; an unknown `t`; an extra member; a missing member; a `call` before `welcome` | the connector closes the link each time; `bridges` unchanged; nothing of the frame is in its diagnostics |
| RG12 | a `call` whose arguments make the MCP line longer than 1 MiB | `refused` `service_failure`; `bridges` unchanged |
| RG13 | a read waits; `cancel` it; then the owner approves | the owner's `approve` answers `not_pending` or the request was already closed; no `result` or `refused` for that identifier arrives; `provider_calls=0` |
| RG14 | `cancel` for an identifier never sent | ignored; the link stays up; a following search is answered |

## 6. Devices, retirement, absence, reconnection (RD)

| ID | Do | Expect |
| --- | --- | --- |
| RD01 | two devices (stores A and B), two pairings; the fixture searches with each credential | each answer equals that device's local answer; no answer under credential A holds a subject or sender of store B, and the reverse |
| RD02 | credential A with a header `X-Sammy-Device: <B>`, `Mcp-Name: <B>`, a query string naming B, and an argument `device` naming B | answered by A (or A's `invalid_request` for the argument); connector B `bridges` unchanged |
| RD03 | connector A stopped, B up; credential A | `-32001`; connector B `bridges` unchanged; gateway `frames` unchanged |
| RD04 | `unpair` on the device while `run` is up; then a call | the call is `-32003` with `retired` or `-32001`; the connector ends with status 0; its files are gone; `bridges` unchanged by the call |
| RD05 | `retire p-1` at the gateway while a read waits; then a call; then `run` again | the waiting client gets `-32001`; the next call is `401`; the connector ends with status 0 on `retired`; the new `run` ends with status 77; the owner's `approve` of the old request releases nothing to anyone |
| RD06 | no connector; a call; then start the connector | `-32001` without waiting for the deadline; after `link up`, connector `bridges=0` and `provider_calls=0`: nothing was queued |
| RD07 | a read waits; kill the connector; start it again | the client gets `-32001`; the owner sees the request closed; after the new `link up` no answer for the old request reaches the gateway; `approve` answers `not_pending`; `provider_calls=0` |
| RD08 | stop the gateway; start it again with the same state and the same two ports | the connector reconnects by itself; a search succeeds; the pairing and credential are unchanged; the new link's connection value differs from the old one |
| RD09 | `FakeDevice` opens a second link with the same certificate while a request is in flight on the first | the first link is closed and its request answered `-32001`; later requests go to the second |
| RD10 | the same client request sent three times; then a reconnection | `FakeDevice` receives three frames with three identifiers, each once; none is sent again after the reconnection (`frames=3`) |
| RD11 | `FakeDevice` answers after the deadline; with an identifier never sent; with another connection value; twice | the client never receives the late answer (`-32002` already sent); the link is closed for the unknown identifier and the wrong value; the second answer is dropped |

## 7. Cancellation and deadlines (RC)

| ID | Do | Expect |
| --- | --- | --- |
| RC01 | a client call to `FakeDevice`, which does not answer; drop the client's request | `FakeDevice` receives `cancel` with that identifier; gateway outcome `cancelled` |
| RC02 | the same with a real connector and a read waiting | the owner sees the request closed; `approve` answers `not_pending`; `provider_calls=0` |
| RC03 | gateway `--deadline 1`; a read waits with `--approval-wait 30` | the client gets `-32002`; the owner sees the request closed; `provider_calls=0` |
| RC04 | `FakeDevice` never answers; `--deadline 1` | the client gets `-32002`; `FakeDevice` received `cancel` |

## 8. Revocation on the device (RV)

| ID | Do | Expect |
| --- | --- | --- |
| RV01 | an allowed remote search; the owner sends `revoke`; the search again; `tools/list` | served; then `denied`; an empty list; `provider_calls` rose by one in all |
| RV02 | a remote read waits; the owner sends `revoke` | the client receives `denied`; the owner sees `closed … revoked`; no read counted |
| RV03 | the owner's `reload` after the policy file is replaced by `policy-search-only.json`, then by the example policy | the remote list and answers follow the policy in force each time |
| RV04 | revocation while the provider is reading | **not observable** from outside with the in-memory provider (readiness NI-1). Recorded as not observed remotely; the product's `rv03` covers the service |

## 9. Local mode (RL)

| ID | Do | Expect |
| --- | --- | --- |
| RL01 | the local half of RQ01 to RQ03 with no gateway or connector ever started | the answers of RQ |
| RL02 | the same while a connector is linked, after the gateway is killed, and after it is restarted | equal answers each time; the service's standard error holds no line outside the product's set |
| RL03 | kill the connector during a waiting read; local calls | answered; the service keeps serving |
| RL04 | a second service for local use beside the paired one; remote calls | the local service's audit log gains no record and its `provider_calls` is 0 |
| RL05 | at the root: `cargo test --locked --test release_claims --test workspace_layout`; `git diff --exit-code main -- src crates Cargo.lock fixtures` | pass; no difference |

## 10. Structure and privacy (RS)

| ID | Do | Expect |
| --- | --- | --- |
| RS01 | the gateway with `--http` or `--link` set to `0.0.0.0:0`, `[::]:0`, `192.0.2.1:0`, `localhost:0`; `pair` with an offer whose link address is `192.0.2.1:9` | status 64, nothing bound; status 66, nothing connected. The device crate's sources name no listener |
| RS02 | the standard error of both programs over RQ, RG and RD runs | every line is one of the closed set of programs.md; none contains a fixture subject, sender, search text, mailbox alias, message identifier, credential, pairing code or key |
| RS03 | the workspace manifest and sources | `unsafe_code = "forbid"`; the word `unsafe` is absent outside comments; clippy with `unwrap_used` passes |
| RS04 | under every allow-list of RN | the remote tool list is a subset of the local one |
| RS05 | the device crate's sources | exactly one place starts a program, with the literal arguments `bridge` and `--endpoint`; the strings `--control`, `hello 1`, `.key`, `approve`, `revoke` and `reload` are absent |
| RS06 | `tests/workspace_layout.rs` at the root | the root manifest excludes `experiments/remote` |
| RS07 | (targets that are not Unix) each command of both programs | `<program>: unsupported on this platform`, status 69, nothing created |
| RS08 | (unit, `link`, every platform) each frame of link-protocol §3 and §4 | encodes to one line and decodes to itself; each defect of §2 is rejected; the bounds hold at their edges |
| RS09 | at the root: the release-claims row VK13 | passes: `experiments/remote/` holds no seeded string |
| RS10 | the sources of the three crates | `cfg(` appears only in each crate's `main.rs` or `lib.rs` and in `e2e/` |
| RS11 | the manifests and sources of `gateway` and `device` | each depends on `link` and neither on the other; neither names a read of an environment variable or of a home or configuration directory |

## 11. Checks shown able to fail

Each is made on a scratch copy of the code, seen to fail the row named, and reverted. The record
lists each with what was changed.

| ID | Change | Row that must fail |
| --- | --- | --- |
| BR01 | the connector skips the connection-value check | RG06 |
| BR02 | the connector does not remember identifiers | RG07 |
| BR03 | the connector skips the device check | RG05 |
| BR04 | the connector skips the last check before `result` | RG13 or RD07 |
| BR05 | the gateway forwards a narrowed tool | RN01 |
| BR06 | the gateway keeps a request for an absent device and sends it at `link up` | RD06 |
| BR07 | the gateway routes by a header when one is present | RD02 |
| BR08 | `pair` proceeds without the confirmation | RP02 |
| BR09 | the gateway delivers a result that arrives after the deadline | RD11 |
| BR10 | a diagnostic prints a tool's arguments | RS02 |
| BR11 | the gateway accepts an unspecified listening address | RS01 |
| BR12 | the gateway sends a request again after a reconnection | RD10 |
| BR13 | the connector's timer is removed | RG09 |
| BR14 | the gateway keeps resolving a retired pairing's credential | RD05 |

## 12. Requirements to rows

| Requirement | Rows |
| --- | --- |
| FR-001 | RL05, RS06, RS09 |
| FR-002 | RS11; the harness starts every process by hand and none starts another, except the one bridge (RS05) |
| FR-003 | RS11; the harness itself: two programs, two processes |
| FR-004 | RS01; the harness rules |
| FR-005 | RS03, RS04 |
| FR-006 | RQ01 to RQ08, RV01 to RV03 |
| FR-007 | RP09, RG03, RG04, RS05 |
| FR-008 | RN01 to RN04, RS04 |
| FR-009 | RL04 |
| FR-010 | RQ01 to RQ06; RD03, RD06, RC03 (gateway failures are protocol errors with their own codes) |
| FR-011 | RP01, RP15 |
| FR-012 | RP02 |
| FR-013 | RP03, RP04, RP05 |
| FR-014 | RP01, RP13, RP14 |
| FR-015 | RD04, RD05, RP07, RP12 |
| FR-016 | RP15, RP16 |
| FR-017 | RS01 |
| FR-018 | RP06, RP07, RP05 |
| FR-019 | RD01, RD02 |
| FR-020 | RD01, RD03 |
| FR-021 | RQ08, RP13 |
| FR-022 | RG05 to RG08 |
| FR-023 | RG03, RQ08 |
| FR-024 | RG09, RG13, RD05, RD07 |
| FR-025 | RD06, RD10, RD11, RC03, RC04 |
| FR-026 | RC01, RC02 |
| FR-027 | RG07, RD07, RD10 |
| FR-028 | RG10 |
| FR-029 | RG11, RG12, RS08 |
| FR-030 | RL01 to RL04 |
| FR-031 | RS02 |
| FR-032, FR-038 to FR-041 | the record and the documents (verification-record.md) |
| FR-033 | this table; the counts of §1 |
| FR-034 | RQ01 to RQ06 |
| FR-035 | RD01 (second device), RD04 and RD05 (retired), RD10 (repeated), RG07 (replayed), RV01 and RV02 (revoked), RD06 (offline), RD07 (dropped link), RD08 (reconnection) |
| FR-036 | RS07; the harness rules |
| FR-037 | ci-and-layout.md §3 |
