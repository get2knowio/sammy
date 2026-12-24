# Research: Validate the Trust Boundary

**Feature**: `specs/001-trust-boundary` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

This file records what was read while planning, what each source documents, and what was only
inferred. It feeds `docs/decisions/01-trust.md`; it is not that document and reaches no verdict.

**Corrected 2026-12-23.** After planning, review against the sources found two errors here: the
newest MCP revision (R2, M10) and the independence of OpenClaw's node approvals (I7, with O7,
I8 and R6). The original wording is kept, and each correction is marked "Correction
(2026-12-23)" beside it. Source IDs S8 to S19 in the corrections are those of section 3 of the
decision document. N4 and N5 record what planning had not fetched; the security best practices,
exec approvals and trust-model pages were fetched later (S14, S16, S17, S18).

## How to read the labels

| Label | Meaning |
| --- | --- |
| **Observed** | Seen directly in this run. Only facts about this repository and about the retrieval itself qualify. |
| **Documented** | A retrieved source states it. Quoted or closely paraphrased, with the source ID. |
| **Inferred** | A conclusion drawn here. No source states it. |
| **Untested** | Nobody observed it in this run, and no retrieved source states it. |
| **Not retrieved** | The source could not be opened. Nothing is attributed to it. |

No vendor product was installed, run or signed in to. Nothing below about MCP clients, Grok Bot
or OpenClaw is "observed" behaviour.

## Source register

### Retrieved in this run

Retrieval was on 2026-12-23. The published documentation sites named in `README.md`
(`modelcontextprotocol.io`, `docs.openclaw.ai`) were **not reachable** from this session
(DNS/proxy refusal). The text was instead fetched from the public source repositories below, by
`raw.githubusercontent.com`.

**Caveat (inferred, not verified):** that these repositories are the sources from which the
published pages are built, and that the published pages currently say the same thing, is an
assumption. The rendered pages were not compared. For OpenClaw in particular, the relationship
between `github.com/openclaw/openclaw` and `docs.openclaw.ai` rests on the repository's own
internal links and has not been confirmed against the site.

| ID | Source | Retrieved from | Pin | Published URL (not opened) |
| --- | --- | --- | --- | --- |
| S1 | MCP specification, revision 2025-11-25, "Authorization" | <https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/docs/specification/2025-11-25/basic/authorization.mdx> | repo HEAD `fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad`; file SHA-256 begins `8361d0dd9d7072d9` | <https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization> |
| S2 | MCP specification, revision 2025-11-25, "Transports" | <https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/docs/specification/2025-11-25/basic/transports.mdx> | same HEAD; SHA-256 begins `a247fdbb3cc25c80` | <https://modelcontextprotocol.io/specification/2025-11-25/basic/transports> |
| S3 | MCP specification, revision 2025-06-18, "Authorization" (previous revision, for comparison) | <https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/docs/specification/2025-06-18/basic/authorization.mdx> | same HEAD; SHA-256 begins `1cc695ec866e2f56` | <https://modelcontextprotocol.io/specification/2025-06-18/basic/authorization> |
| S4 | OpenClaw, "Gateway protocol handshake" | <https://raw.githubusercontent.com/openclaw/openclaw/main/docs/gateway/protocol/handshake.md> | repo HEAD `65598302da7d7ac0341967b9999c58236dfb9ffa`; SHA-256 begins `982bf60da0e2121f` | <https://docs.openclaw.ai/gateway/protocol/handshake> |
| S5 | OpenClaw, "Gateway protocol auth" | <https://raw.githubusercontent.com/openclaw/openclaw/65598302da7d7ac0341967b9999c58236dfb9ffa/docs/gateway/protocol/auth.md> | same HEAD | <https://docs.openclaw.ai/gateway/protocol/auth> |
| S6 | OpenClaw, "Run a node host" | <https://raw.githubusercontent.com/openclaw/openclaw/main/docs/nodes/node-host.md> | same HEAD; SHA-256 begins `a619f1d224d5fe52` | <https://docs.openclaw.ai/nodes/node-host> |
| S7 | OpenClaw, "Node pairing" | <https://raw.githubusercontent.com/openclaw/openclaw/main/docs/gateway/pairing.md> | same HEAD; SHA-256 begins `d177292fa3d69fa2` | <https://docs.openclaw.ai/gateway/pairing> |

The `main` URLs above were fetched when `main` was at the pinned commit. The decision document
should cite the commit-pinned form of each URL.

### Not retrieved in this run

| ID | Source | URL | Reason | Consequence |
| --- | --- | --- | --- | --- |
| N1 | Grok Bot, "Approvals and auto-review", section "Local execution" (required primary source) | <https://docs.grok.com/grok-bot/security/approvals-and-auto-review#local-execution> | Host refused by this session's network policy (proxy 403 on CONNECT; DNS not resolved by the fetch tool). No source repository for these docs is known. | Nothing is attributed to it. Retrieval is task T004. A federated or local claim that needs it stays inferred or untested. |
| N2 | Grok Bot, "Mobile capabilities" (secondary) | <https://docs.grok.com/grok-bot/mobile> | Same host. | Same. |
| N3 | The published pages for S1–S7 | see table above | Hosts refused. | Equivalence with the repository text is assumed, not checked (task T003). |
| N4 | MCP "Security Best Practices" page, which S1 links for token passthrough, session hijacking and the confused-deputy problem | <https://modelcontextprotocol.io/specification/2025-11-25/basic/security_best_practices> | Not fetched in this run (not attempted from the repository). | Only what S1 itself says about those topics is used. Retrieval is part of T002. |
| N5 | OpenClaw exec approvals, command policy, operator scopes, gateway authentication pages linked from S4–S7 | e.g. <https://docs.openclaw.ai/tools/exec-approvals> | Not fetched. | Only what S4–S7 themselves say is used. |

**Secondary lead, not evidence.** A web search for N1 returned no result from `docs.grok.com`.
Its summary described similarly titled pages on other hosts and a per-desktop setting with the
values ask every time, always allow and never allow. That summary is a search engine's
paraphrase of pages that were not opened, on hosts other than the one the prompt names. It is
recorded only so the implementer knows where to look. It supports no claim here.

## What the retrieved sources document

### MCP (S1, S2, S3)

| # | Documented | Source |
| --- | --- | --- |
| M1 | "Authorization is **OPTIONAL** for MCP implementations." Implementations using an HTTP-based transport SHOULD conform. | S1, "Protocol Requirements" |
| M2 | "Implementations using an STDIO transport **SHOULD NOT** follow this specification, and instead retrieve credentials from the environment." The same sentence is in the previous revision. | S1; S3 lines 20–21 |
| M3 | In the stdio transport, "The client launches the MCP server as a subprocess." The server reads from stdin and writes to stdout. The client terminates the subprocess. | S2, "stdio" |
| M4 | The MCP server is an OAuth 2.1 resource server. The MCP client is an OAuth 2.1 client "making protected resource requests on behalf of a resource owner". The authorization server interacts with the user and issues tokens; its implementation is out of the specification's scope. | S1, "Roles" |
| M5 | MCP servers "**MUST** validate that access tokens were issued specifically for them as the intended audience", "**MUST** only accept tokens that are valid for use with their own resources", and "**MUST NOT** accept or transit any other tokens". A server that calls an upstream API "**MUST NOT** pass through the token it received from the MCP client". | S1, "Token Handling", "Access Token Privilege Restriction" |
| M6 | "authorization **MUST** be included in every HTTP request from client to server, even if they are part of the same logical session." | S1, "Token Requirements" |
| M7 | Invalid or expired tokens MUST receive 401. Invalid scopes or insufficient permissions use 403. | S1, "Token Handling", "Error Handling" |
| M8 | "Client ID Metadata Documents cannot prevent `localhost` URL impersonation by themselves. An attacker can claim to be any client", by presenting the legitimate client's metadata URL and a localhost redirect. Authorization servers "MAY require additional attestation mechanisms". | S1, "Localhost Redirect URI Risks" |
| M9 | For Streamable HTTP, servers MUST validate the `Origin` header, SHOULD bind only to localhost when running locally, and "SHOULD implement proper authentication for all connections". | S2, "Security Warning" |
| M10 | A server "MAY terminate the session at any time", after which it MUST answer requests carrying that session ID with 404. **Correction (2026-12-23):** true of 2025-11-25 only. Revision 2026-07-28 removes protocol-level sessions (S12, S15). | S2, "Session Management" |

### OpenClaw (S4–S7)

| # | Documented | Source |
| --- | --- | --- |
| O1 | The gateway sends a `connect.challenge` event carrying a `nonce` and a timestamp first. The client replies with `connect`, including a `device` block with `id`, `publicKey`, `signature`, `signedAt` and `nonce`. | S4, "Handshake" |
| O2 | The client is to "Derive a stable `device.id` from the fingerprint of the client's key pair" and "Sign the `connect.challenge` nonce on every connection." Listed rejections include a missing nonce, a stale or wrong nonce, an invalid signature, a signed timestamp "outside allowed skew", and a `device.id` that "does not match public key fingerprint". | S5, "Device identity and pairing", "Device auth migration diagnostics" |
| O3 | A new device needs approval unless local auto-approval applies. "A connection through the host's own tailnet or LAN address counts as remote." | S5 |
| O4 | A node declares `caps` (categories), `commands` (what the gateway may invoke) and `permissions` (OS permission states) when it connects. "Capabilities do not grant permission." "The Gateway still applies its own allowlists and node pairing approval." | S4, "Client capabilities", "Caps/commands/permissions (node)" |
| O5 | "A node needs two approvals before agents can use it": device pairing, then command approval. "Until you approve them, none of its commands run." | S7 |
| O6 | "A command runs only if the node declares it, you approved it, and Gateway policy … permits it. The node's own exec approvals and OS permissions also apply." | S7, "How capability approval works" |
| O7 | The gateway "forwards `exec` calls to the node". "The node enforces its own exec approvals", stored on the node. "An approval covers one exact command, working directory, and session." **Correction (2026-12-23):** enforced on the node, but not set only there; see I7. | S6, "Remote node host" |
| O8 | Node-local exec approvals "default to `full` with `ask: \"off\"`", with a warning to change them first if that is too broad. | S6; S7 warning |
| O9 | Connections from the gateway host itself are approved without a prompt, "because anyone with SSH access to the host can already read its token". This can be turned off. | S7, "Silent local pairing" |
| O10 | Device tokens are rotated and revoked with `device.token.rotate` and `device.token.revoke`, which need named operator scopes. "A token never gets a role that pairing did not approve." Nodes "whose token you revoked, still need approval". | S5, "Device tokens"; S7 |
| O11 | "Commands sent before approval are dropped, not queued." "After you remove and pair a node again, its older queued messages do not run." What a node publishes "disappear[s] when the node disconnects", and a call to a tool needing a client capability "fails when the current client … has disconnected". | S7; S4 |
| O12 | A node host is started with `openclaw node run --host <gateway-host> --port …`, and a pairing section says "When a new node connects". A node can reach a loopback-bound gateway by opening an SSH tunnel to it. | S6 |
| O13 | "Work started by a node gets fewer tools than work you start." | S7 |

## What the sources do not say (inferred from silence)

Silence was established only for the pages listed as retrieved. A different page may say more.

| # | Inferred | Basis |
| --- | --- | --- |
| I1 | The MCP pages read define no identity for an *agent* separate from the client. The parties are resource owner, client, authorization server and resource server (M4). | S1, S2 read in full; no such role appears. |
| I2 | The MCP pages read define no way for a stdio server to authenticate the process that launched it. The only guidance is to take credentials from the environment (M2). | S1, S2. |
| I3 | Under stdio the launcher supplies the server's arguments and environment (follows from M3). A credential delivered that way is known to the launcher, so it cannot prove to the server that the caller is anyone other than "whoever launched me". | Reasoning from M2 and M3; ordinary process semantics, not checked on any OS in this run. |
| I4 | A stdio server launched by a client therefore has, at most, one enforceable caller identity per process: its launcher. Two agents behind that client are indistinguishable to it. | I1–I3. |
| I5 | Client identity in the OAuth sense is weak for a local client: M8 says a client's metadata document does not stop another local program presenting itself as that client. | M8. The step from "authorization server cannot tell" to "Sammy's gateway cannot tell" is inference. |
| I6 | OpenClaw's handshake proves possession of a device key and freshness (O1, O2). It identifies the *device*, not the agent whose request the gateway forwards. | S4, S5 describe no agent field that the node verifies. |
| I7 | OpenClaw documents a layered rule close to the one Sammy wants: the gateway can restrict, and the node's own approvals still apply (O6, O7). The pages read do not say whether a gateway could cause a node to run something the node's local approvals deny. O8 shows the local layer can be configured wide open by default. **Correction (2026-12-23):** the node's approvals are not an independent local layer. The exec approvals page documents setting them from the gateway side (`openclaw approvals set --node`, and the Control UI) and says a stricter host document does not win in a full-permission gateway session (S17). S6 lists `system.execApprovals.get/set` among the commands a node exposes. The trust-model page says "The Gateway and its nodes are one trust domain" (S18). OpenClaw is therefore not a precedent for a device denial that a gateway cannot override. | O6–O8; S6, S17, S18. |
| I8 | The OpenClaw pages read do not say what happens to a call already in progress when a token is revoked, or whether revocation closes an open connection. **Correction (2026-12-23):** narrower than stated. S7 says removing a node disconnects it, and S18 says a request already running may finish when access is removed. Whether revoking a device token closes an open connection is still not stated. | S4–S7; S18. |
| I9 | The OpenClaw pages read describe the node as the party that connects (O12) but do not state, in so many words, that the node needs no listening port. | S6. |

## Untested in this run

- Whether an operating system lets a service restrict a local IPC endpoint to the owner and
  learn the connecting process's identity in a way that process cannot forge, on Linux, macOS
  and Windows. No source on this was retrieved and nothing was run.
- Whether any real MCP client lets an agent, as opposed to the user, edit the launch arguments
  or environment of a server it starts.
- Whether any real MCP client connects to a server it did not launch through a stdio shim.
- Everything about Grok Bot (N1, N2).

These are the main inputs to the "evidence that would change the verdict" column, and to the
issues that tasks T034 and T035 file.

## Planning decisions

### R1. Form of the deliverable

- **Decision**: One Markdown file, `docs/decisions/01-trust.md`, with the section layout in
  [contracts/decision-document.md](./contracts/decision-document.md). Flows are Mermaid
  `sequenceDiagram` blocks, each followed by a table that carries the same information.
- **Rationale**: The constitution places design decisions in `docs/decisions/`. A table beside
  each diagram keeps the content readable where a diagram does not render.
- **Alternatives considered**: Image files (cannot be reviewed as text). Tables only (the
  prompt says "draw").
- **Status**: That the repository host renders Mermaid was not checked in this run; the paired
  table makes the document independent of it.

### R2. Which MCP revision is the authority

- **Decision**: Revision `2025-11-25`, the newest dated revision directory present in the
  specification repository at the pinned commit (observed). `2025-06-18` is read for comparison.
- **Rationale**: Clarification 2 in the spec. The stdio sentence (M2) is identical in both.
- **Correction (2026-12-23)**: The decision above was wrong. The same pinned commit holds
  `docs/specification/2026-07-28/`, a released revision: the repository's versioning page (S19) names
  it the current protocol version, and the repository has a `2026-07-28` tag as well as an
  earlier `2026-07-28-RC` one; `draft` is a separate directory (observed at retrieval). Under
  Clarification 2 the authority is `2026-07-28`, and `2025-11-25` is the previous revision, read
  for comparison. What changes for this feature: client name and version are self-reported and
  should not be relied on for security decisions (S12); protocol sessions are removed (S12,
  S15); and the tool list must not vary per connection, though it may vary by the authorization
  presented on the request (S13). M1 to M7 and M9 hold in both
  revisions, though some passages moved or were shortened. For M8, 2026-07-28 keeps the first
  sentence and drops the description of the attack.
- **Alternatives considered**: The unversioned `/specification/` URL in `README.md` (not
  stable, and not reachable here).

### R3. How sources are obtained

- **Decision**: Fetch from the public source repositories and pin by commit. Record the
  published URL beside each. Retry the published sites during implementation (T003, T004).
- **Rationale**: The sites were refused by the session's network policy. The repositories were
  reachable.
- **Alternatives considered**: Citing from memory (forbidden by the repository rules). Third
  party mirrors (unknown provenance; spec FR-014 treats them as secondary).

### R4. Claim labels

- **Decision**: The labels at the top of this file, used verbatim in the decision document.
  **Correction (2026-12-23):** that is four claim labels; "not retrieved" is a source status, as
  in `data-model.md`. Each documented claim carries a source ID that resolves to a URL in its source
  register.
- **Rationale**: FR-013, FR-014, and constitution principle VI.

### R5. The three deployments

- **Decision**: L1, a local server launched by the client over stdio. L2, a local owner-managed
  service reached through restricted local IPC, with the client's stdio process reduced to a
  relay. F1, a remote client through a gateway to a device over a connection the device opens.
- **Rationale**: Clarification 5; these are the arrangements the prompt and `README.md` name.

### R6. Hypotheses to test, not verdicts

These are starting positions for the implementer to confirm or overturn. They are **inferred**
and none is a verdict.

| Deployment | Hypothesis | Rests on | What the document must establish |
| --- | --- | --- | --- |
| L1 | The only enforceable identity is the launcher. If the policy location or contents come from launch arguments or environment the client controls, the policy is not owner-controlled. | I2–I4 | Whether any arrangement of L1 keeps the policy out of the client's control, and against which adversary. |
| L2 | An owner-managed service can hold the policy and the approval channel outside the client's reach, and can attribute a connection to a local peer. | Untested OS behaviour | What the service can verify about its peer on each OS, and that a hostile same-user process is a separate, stated limit. |
| F1 | A signed challenge can identify the device and reject stale requests; the device can keep the final say (**correction 2026-12-23:** O6 and O7 do not support this part; see I7). Caller and agent identity at the device depend on what the gateway asserts. | O1, O2, O6, O7, I6–I8 | What the device itself verifies, as opposed to trusting the gateway, and how revocation reaches an open connection. |

### R7. What is not applicable to this feature

- **Decision**: No Rust code, tests, fixtures or dependencies. `data-model.md` describes the
  information model of the document (entities and the allowed values of their fields), not
  program types. `contracts/` holds one contract: the required structure of the document.
  `quickstart.md` is a validation guide for a reviewer.
- **Rationale**: The prompt says "No code or live accounts required", and the constitution's
  workflow keeps decisions in `docs/decisions/`.

## Open questions carried into tasks

| Question | Why it is open | Task |
| --- | --- | --- |
| What does the Grok Bot documentation say about local execution, per-desktop approval and the wire protocol? | N1 not retrieved. | T004; if still blocked, T034 files an issue. |
| Do the published pages match the repository text? | N3. | T003. |
| Can restricted local IPC identify a peer unforgeably on each OS? | Untested. | T035 files an issue for the specs that build it. |
| How does revocation reach a call in progress over a device link? | I8. | T028, T035. |
