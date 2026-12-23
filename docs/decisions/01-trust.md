# Decision 01: the trust boundary

Spec: [SP-001](../../specs/prompts/SP-001-trust-boundary.md). Sources read on 2026-12-23 (UTC).
Nothing described here has been built or tested.

## 1. Decision

**By design, Sammy can apply one owner policy to everything that reaches it from the local
account, provided an owner-started service makes the decision. It cannot tell one local client from
another, or one agent from another.**

**The local result is `pass` only for an agent that cannot run code, write the owner's files or
drive the owner's desktop.** An agent with shell, file or desktop access under the owner's
account can bypass Sammy (section 11), and most agents with a terminal or file tool have such
access (inferred), so the pass does not cover them. The pass rests on inference: nothing was
observed, and it applies to L2 only with the changes in section 13.

The entries in the next two tables are inferred conclusions; sections 6 to 13 give the evidence and labels.

| Identity | Can Sammy enforce it? | Where, and on what proof |
| --- | --- | --- |
| Owner | Yes, within the threat model | L2: the owner is whoever writes the policy store and operates the approval interface, protected by OS account ownership (inferred, untested). L1: no, the client that starts the deciding process can influence it. F1: the same device-side controls as L2; nothing arriving from the gateway acts as the owner. |
| Client | No | L1: the server knows only that the other end of its pipes is whoever launched it. L2: any process of the owner's account can connect. F1: the device has only the gateway's assertion. A client name is never proof. |
| Device | Yes, in F1 (design) | F1: the device signs a gateway challenge with its own key, and checks the gateway's pinned certificate. L1 and L2: not needed, Sammy runs on the device. |
| Agent | No | No deployment receives anything that separates two agents behind one client. |

| Deployment | Verdict | In one line |
| --- | --- | --- |
| L1: server launched by the client | `stop` | The process that decides is configured by the party it is meant to restrain. |
| L2: owner-managed service over restricted local IPC | `revise` | Build it with the changes in section 13. |
| F1: gateway with a device-initiated connection | `revise` | One shared remote profile per gateway, device-only policy, per-request freshness. |
| **Overall (local design)** | `pass` | Design-level and untested, for L2 as revised. Holds only if the agent cannot run code, write the owner's files or drive the desktop (section 5). |

## 2. What was read

Repository (observed): `AGENTS.md`, `README.md`, `SECURITY.md`, `CONTRIBUTING.md`,
`CHANGELOG.md`, `.specify/memory/constitution.md`, `specs/prompts/README.md`,
`specs/prompts/SP-001-trust-boundary.md`, and in `specs/001-trust-boundary/`: `spec.md`,
`plan.md`, `research.md`, `data-model.md`, `quickstart.md`, `tasks.md`,
`contracts/decision-document.md`, `checklists/requirements.md`.

No earlier decision or verification record existed (observed: there was no `docs/` directory).

## 3. Evidence labels and sources

| Label | Meaning |
| --- | --- |
| observed | Seen directly in this run. Used only for facts about this repository and about retrieval. |
| documented | A retrieved source states it. The source ID follows the label. |
| inferred | A conclusion drawn here. No source states it. |
| untested | Nobody observed it, and no retrieved source states it. |

Sentences saying what Sammy "must" do are design requirements of this decision, not claims
about existing behaviour.

S1 to S19 were read from the MCP and OpenClaw source repositories, not the published sites, so their status is
`retrieved-from-mirror`. The commit in the address is the pin. That the published pages say the
same is assumed, not checked: `modelcontextprotocol.io`, `docs.openclaw.ai` and
`docs.grok.com` were refused by this session's network policy (observed: proxy 403). The
refusal is by host, so trying one page of each MCP or OpenClaw site settled it for every page
there. No published page was read ([#10](https://github.com/get2knowio/sammy/issues/10)).

| ID | Title | URL read | Published URL (not retrieved in this run: host refused) | Status | Role |
| --- | --- | --- | --- | --- | --- |
| S1 | MCP 2025-11-25, Authorization | [docs/specification/2025-11-25/basic/authorization.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2025-11-25/basic/authorization.mdx) | https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization | retrieved-from-mirror | primary |
| S2 | MCP 2025-11-25, Transports | [docs/specification/2025-11-25/basic/transports.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2025-11-25/basic/transports.mdx) | https://modelcontextprotocol.io/specification/2025-11-25/basic/transports | retrieved-from-mirror | secondary |
| S3 | MCP 2025-06-18, Authorization | [docs/specification/2025-06-18/basic/authorization.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2025-06-18/basic/authorization.mdx) | https://modelcontextprotocol.io/specification/2025-06-18/basic/authorization | retrieved-from-mirror | secondary |
| S4 | OpenClaw, Gateway protocol handshake | [docs/gateway/protocol/handshake.md](https://raw.githubusercontent.com/openclaw/openclaw/65598302da7d7ac0341967b9999c58236dfb9ffa/docs/gateway/protocol/handshake.md) | https://docs.openclaw.ai/gateway/protocol/handshake | retrieved-from-mirror | primary |
| S5 | OpenClaw, Gateway protocol auth | [docs/gateway/protocol/auth.md](https://raw.githubusercontent.com/openclaw/openclaw/65598302da7d7ac0341967b9999c58236dfb9ffa/docs/gateway/protocol/auth.md) | https://docs.openclaw.ai/gateway/protocol/auth | retrieved-from-mirror | primary |
| S6 | OpenClaw, Run a node host | [docs/nodes/node-host.md](https://raw.githubusercontent.com/openclaw/openclaw/65598302da7d7ac0341967b9999c58236dfb9ffa/docs/nodes/node-host.md) | https://docs.openclaw.ai/nodes/node-host | retrieved-from-mirror | primary |
| S7 | OpenClaw, Node pairing | [docs/gateway/pairing.md](https://raw.githubusercontent.com/openclaw/openclaw/65598302da7d7ac0341967b9999c58236dfb9ffa/docs/gateway/pairing.md) | https://docs.openclaw.ai/gateway/pairing | retrieved-from-mirror | secondary |
| S8 | MCP 2026-07-28, Authorization | [docs/specification/2026-07-28/basic/authorization/index.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/basic/authorization/index.mdx) | https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization | retrieved-from-mirror | primary |
| S9 | MCP 2026-07-28, Authorization security considerations | [docs/specification/2026-07-28/basic/authorization/security-considerations.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/basic/authorization/security-considerations.mdx) | https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization/security-considerations | retrieved-from-mirror | primary |
| S10 | MCP 2026-07-28, stdio transport | [docs/specification/2026-07-28/basic/transports/stdio.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/basic/transports/stdio.mdx) | https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio | retrieved-from-mirror | secondary |
| S11 | MCP 2026-07-28, Streamable HTTP transport | [docs/specification/2026-07-28/basic/transports/streamable-http.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/basic/transports/streamable-http.mdx) | https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http | retrieved-from-mirror | secondary |
| S12 | MCP 2026-07-28, Base protocol | [docs/specification/2026-07-28/basic/index.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/basic/index.mdx) | https://modelcontextprotocol.io/specification/2026-07-28/basic | retrieved-from-mirror | secondary |
| S13 | MCP 2026-07-28, Tools | [docs/specification/2026-07-28/server/tools.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/server/tools.mdx) | https://modelcontextprotocol.io/specification/2026-07-28/server/tools | retrieved-from-mirror | secondary |
| S14 | MCP 2026-07-28, Security best practices | [docs/docs/2026-07-28/tutorials/security/security_best_practices.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/docs/2026-07-28/tutorials/security/security_best_practices.mdx) | https://modelcontextprotocol.io/docs/2026-07-28/tutorials/security/security_best_practices | retrieved-from-mirror | secondary |
| S15 | MCP 2026-07-28, Key changes | [docs/specification/2026-07-28/changelog.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/changelog.mdx) | https://modelcontextprotocol.io/specification/2026-07-28/changelog | retrieved-from-mirror | secondary |
| S16 | MCP 2025-11-25, Security best practices | [docs/docs/2025-11-25/tutorials/security/security_best_practices.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/docs/2025-11-25/tutorials/security/security_best_practices.mdx) | https://modelcontextprotocol.io/specification/2025-11-25/basic/security_best_practices | retrieved-from-mirror | secondary |
| S17 | OpenClaw, Exec approvals | [docs/tools/exec-approvals.md](https://raw.githubusercontent.com/openclaw/openclaw/65598302da7d7ac0341967b9999c58236dfb9ffa/docs/tools/exec-approvals.md) | https://docs.openclaw.ai/tools/exec-approvals | retrieved-from-mirror | secondary |
| S18 | OpenClaw, Security trust model | [docs/gateway/security/trust-model.md](https://raw.githubusercontent.com/openclaw/openclaw/65598302da7d7ac0341967b9999c58236dfb9ffa/docs/gateway/security/trust-model.md) | https://docs.openclaw.ai/gateway/security/trust-model | retrieved-from-mirror | secondary |
| S19 | MCP 2026-07-28, Versioning | [docs/docs/2026-07-28/learn/versioning.mdx](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/docs/2026-07-28/learn/versioning.mdx) | https://modelcontextprotocol.io/docs/2026-07-28/learn/versioning | retrieved-from-mirror | secondary |

| ID | Title | URL | Status | Reason | Role |
| --- | --- | --- | --- | --- | --- |
| N1 | Grok Bot, local execution | https://docs.grok.com/grok-bot/security/approvals-and-auto-review#local-execution | not-retrieved | Not retrieved in this run: host refused by the network policy (proxy 403). No source repository is known. | primary |
| N2 | Grok Bot, mobile capabilities | https://docs.grok.com/grok-bot/mobile | not-retrieved | Not retrieved in this run: same host, same refusal. | secondary |

**Nothing in this document is attributed to Grok Bot.** `README.md` summarises those pages; this
decision neither relies on nor confirms that summary
([#3](https://github.com/get2knowio/sammy/issues/3)).

**MCP revision.** The authority is 2026-07-28. It is a released revision, not a draft: the
versioning page calls it the current protocol version (documented S19), and the source
repository has a `2026-07-28` tag beside a `2026-07-28-RC` tag and keeps drafts in a separate
`draft` directory (observed at retrieval). Planning
(`research.md`, R2) first named 2025-11-25 as newest; that was wrong and is corrected there.
Differences from 2025-11-25 that matter here:

- Client name and version are self-reported, unverified, and should not be relied on for
  security decisions (documented S12).
- Protocol sessions are gone and requests are stateless (documented S12, S15). A server must
  not rely on earlier requests on the same connection to establish client identity (documented
  S12).
- The tool list must not vary per connection, but may vary by the authorization presented on a
  request (documented S13).
- The stdio launch model is unchanged (documented S2, S10), and so is the rule that stdio
  implementations should not follow the authorization specification (documented S1, S8).

The gaps and what depends on them: N1 and N2 could bear on the F1 evidence. No local
conclusion relies on them, though what they say about local use is unknown. The unread published pages affect every `documented` MCP and OpenClaw claim
equally, under the stated assumption.

## 4. Parties and deployments

| Party | Definition |
| --- | --- |
| Owner | The person who controls the device and sets policy. Their decision is final. |
| Client | The program that opens the MCP connection to Sammy. |
| Device | The owner's computer, where Sammy and the mail application run. |
| Agent | A model-driven actor working through a client. |

| Deployment | Arrangement |
| --- | --- |
| L1 | A local server that the MCP client launches and talks to over stdio. It decides. |
| L2 | A service the owner starts, which decides. The client launches a stdio relay that forwards messages to it over local IPC restricted to the owner's account. |
| F1 | A remote client calls a gateway. The device opens the connection to the gateway, and the device decides. |

## 5. Threat model and adversaries

| Adversary | What it can do |
| --- | --- |
| `untrusted-model` | Choose any tool call and argument, including hidden tool names and claimed identities, directly or because returned text misled it. It acts only through messages the client sends. |
| `same-user-process` | Run its own code as the owner's OS user: read and write that user's files, connect to local endpoints, start programs, and, where the OS allows, drive windows and applications (inferred). |
| `independent-access` | An agent that holds its own shell or desktop control beside Sammy. It can do what the user running that tool can do, without calling Sammy (inferred). |

An untrusted model can only ask. A hostile same-user process can act: it need not ask Sammy
at all, and it can try to change what Sammy believes. No control here separates a
same-user process from the owner (inferred; the OS mechanisms that might are untested,
[#6](https://github.com/get2knowio/sammy/issues/6)).

| Adversary | L1 | L2 | F1 |
| --- | --- | --- | --- |
| `untrusted-model` | in: every call is checked, but see the L1 verdict on launch control | in: every call is checked by a process the client did not start | in: every call is checked on the device |
| `same-user-process` | out: it can rewrite policy and reach the mail application itself | out: it can rewrite policy, connect as any client, imitate the approval interface or reach mail directly | out: on the device it can do the same as in L2, and can take the device key |
| `independent-access` | out: Sammy is not on its path | out: Sammy is not on its path | out: Sammy is not on its path |

**Local threat model (TM-L):** local Sammy defends the owner's policy against an untrusted
model, and a client acting for it, that can send any message, claim any name, and choose the
arguments and environment of the Sammy process it starts (the server in L1, the relay in L2),
but cannot by those or any other means run other code under the owner's account, write the owner's files or control the owner's
desktop.

An argument or environment value that makes that process load the client's code counts as running
other code, and is outside TM-L. Whether a given client's agent stays inside TM-L is untested
([#7](https://github.com/get2knowio/sammy/issues/7)). Most agents with a terminal or file tool
do not (inferred).

## 6. Local flow: client-launched server (L1)

```mermaid
sequenceDiagram
    autonumber
    participant C as MCP client and agent
    participant S as Sammy stdio server
    participant P as Policy store
    participant A as Approval interface
    participant D as Mail adapter
    participant M as Mail application
    C->>S: Launch subprocess with chosen arguments and environment
    C->>S: tools/list
    S->>P: Read policy
    S-->>C: Tools the local profile allows
    C->>S: tools/call mail.search (synthetic arguments)
    S->>P: Read policy
    alt Denied, unknown or invalid
        S-->>C: Denial
    else Allowed
        opt Approval required
            S->>A: Show the exact request
            A-->>S: Approve or refuse
        end
        S->>P: Recheck revocation
        S->>D: Authorized typed request
        D->>M: Query
        M-->>D: Records
        D-->>S: Typed results
        S->>P: Recheck revocation
        S-->>C: Permitted fields only
    end
```

The client launches the server and writes to its standard input (documented S10, S2).
Credentials for stdio come from the environment (documented S8, S1), which the launcher sets
(inferred). In all three flows, a refused approval or a failed recheck returns a denial instead
of results.

| Component | Owner | Client | Device | Agent | Policy store access |
| --- | --- | --- | --- | --- | --- |
| MCP client | no. Proof: none | yes, it is the client. Proof: none needed | yes, it runs on it. Proof: none | asserted-only: it runs the model. Proof: none | Can read and write it, as the same user (inferred) |
| Stdio server | asserted-only: whatever the policy file says. Proof: the file's location and ownership, which its launcher can affect | asserted-only: self-reported name. Proof: none. The pipe shows only "my launcher" | yes, it runs on it. Proof: none needed | no. Proof: none | Reads it; runs as the user, so can write it |
| Policy store | asserted-only: it holds what was written. Proof: file ownership | no. Proof: none | no. Proof: none | no. Proof: none | Readable and writable by the owner and every process of that user, the client included (inferred) |
| Approval interface | asserted-only: whoever answers. Proof: presence at the screen, not verified | asserted-only: the name shown to it. Proof: none | yes. Proof: none needed | no. Proof: none | No access required; started by the server, so inherits what the client set (inferred) |
| Mail adapter | no. Proof: none | no. Proof: none | yes. Proof: none needed | no. Proof: none | None |
| Mail application | yes, the signed-in user. Proof: its own account login and any OS consent (untested) | no. Proof: none | yes. Proof: none needed | no. Proof: none | None |

**Data leaving the device.** None is sent off the device by Sammy. At steps 4, 7 and 16 the
client receives the tool list, denials and permitted result fields (subjects, senders, dates,
opaque IDs). A client may send them to a remote model provider (inferred); once handed over,
Sammy does not control them. Mail synchronisation by the mail application is outside this flow.

## 7. Local flow: owner-managed service (L2)

```mermaid
sequenceDiagram
    autonumber
    participant C as MCP client and agent
    participant R as Stdio relay
    participant E as Local IPC endpoint
    participant S as Owner-managed service
    participant P as Policy store
    participant A as Approval interface
    participant D as Mail adapter
    participant M as Mail application
    S->>E: Owner-started service opens endpoint and checks its restriction
    C->>R: Launch relay
    R->>E: Connect
    C->>R: tools/list or tools/call (synthetic arguments)
    R->>S: Forward unchanged through the endpoint
    S->>P: Read policy
    alt Denied, unknown or invalid
        S-->>R: Denial
    else tools/list
        S-->>R: Tools the shared local profile allows
    else Allowed call
        opt Approval required
            S->>A: Show the exact request
            A-->>S: Approve or refuse
        end
        S->>P: Recheck revocation
        S->>D: Authorized typed request
        D->>M: Query
        M-->>D: Records
        D-->>S: Typed results
        S->>P: Recheck revocation
        S-->>R: Permitted fields only
    end
    R-->>C: Relay the response
```

Design requirements:

- The service takes no policy, profile, path or identity from the relay, its arguments or its
  environment.
- The relay decides nothing and never starts the service. A relay that started it would pass
  the client's environment on to it.
- Every connection to the endpoint gets the same **shared local profile**: only what the owner
  granted to all local clients, empty until the owner grants something.
- The endpoint offers MCP operations only: no method to change policy, approve a request or
  grant access.
- If the service cannot restrict the endpoint to the owner's account and check that it did,
  it reports unsupported and serves nothing.

| Component | Owner | Client | Device | Agent | Policy store access |
| --- | --- | --- | --- | --- | --- |
| MCP client | no. Proof: none | yes, it is the client. Proof: none needed | yes. Proof: none | asserted-only: it runs the model. Proof: none | None within TM-L; a same-user process has full access |
| Stdio relay | no. Proof: none | asserted-only: self-reported name. Proof: none | yes. Proof: none needed | no. Proof: none | None by design |
| Local IPC endpoint | yes, the account allowed to connect. Proof: OS access restriction (untested) | no. Proof: none | yes, it is local. Proof: OS local IPC (inferred) | no. Proof: none | None |
| Owner-managed service | yes, within TM-L. Proof: account ownership of its store and process (inferred) | no: all callers are one. Proof: none | yes. Proof: none needed | no. Proof: none | Reads it; started by the owner |
| Policy store | asserted-only: it holds what was written. Proof: file ownership | no. Proof: none | no. Proof: none | no. Proof: none | Readable and writable by the owner and same-user processes; not writable through Sammy |
| Approval interface | yes, within TM-L: whoever operates the local screen. Proof: owner-only local interface (untested) | asserted-only: name shown for information. Proof: none | yes. Proof: none needed | no. Proof: none | Edits grants and revocations on the owner's action |
| Mail adapter | no. Proof: none | no. Proof: none | yes. Proof: none needed | no. Proof: none | None |
| Mail application | yes, the signed-in user. Proof: its own login and any OS consent (untested) | no. Proof: none | yes. Proof: none needed | no. Proof: none | None |

**Data leaving the device.** None is sent off the device by Sammy. At step 18 the client
receives the tool list, denials or permitted result fields, and may send them to a remote model
provider (inferred).

## 8. Comparison of L1 and L2

| Question | L1 | L2 |
| --- | --- | --- |
| Who starts the deciding process? | The client (documented S10) | The owner |
| Who can change its arguments and environment? | The client (inferred from S10) | The owner and same-user processes, not the client within TM-L |
| Who can read the policy files? | The owner, the client and every same-user process (inferred) | The same OS principals; the client has no path to them within TM-L |
| Who can write them? | The same: the client included (inferred) | The owner and same-user processes; not the client within TM-L |
| How is the caller identified? | As "the launcher". Names are self-reported (documented S12) | Not at all beyond "can connect as the owner": one shared profile |
| How does an approval reach the owner? | A window or prompt started by a child of the client, which can affect it (inferred) | The service's own interface, separate from MCP and from the IPC endpoint |
| What survives a client restart? | Files only. The client is expected to end the server process, and the server to exit when its input closes (documented S10) | The service, policy, grants, revocations and audit record |
| Is the approval channel owner-only and separate from MCP? | Separate from MCP, but **not** shown owner-only: the client influences the process that opens it | Yes within TM-L (design, untested). Not against a same-user process |

One property favours L1. MCP advises local servers to use stdio "to limit access to just the
MCP client", as protection against other processes (documented S14, S16). L2 gives that up: any
process of the owner's account can connect. The advice is about who can reach the server, not
about whether the client can influence it (inferred), so it does not supply an owner-controlled
policy.

L2 is not a sandbox. Its gain is that the deciding process takes nothing from the party it
restrains, and outlives that party.

## 9. Federated flow (F1)

```mermaid
sequenceDiagram
    autonumber
    participant C as Remote client and agent
    participant G as Gateway
    participant S as Device service
    participant P as Policy store
    participant A as Approval interface
    participant D as Mail adapter
    participant M as Mail application
    S->>G: Open outbound connection, check pinned gateway certificate
    G-->>S: Challenge nonce
    S->>G: Device ID, public key, signature over the nonce
    S->>G: Tools this gateway's remote profile allows
    C->>G: tools/call with a credential the gateway checks
    G->>S: Forward request with connection value, request ID, expiry, claimed caller
    S->>P: Read policy
    alt Denied, stale, replayed, unknown or invalid
        S-->>G: Denial
    else Allowed
        opt Approval required
            S->>A: Show the exact request
            A-->>S: Approve or refuse
        end
        S->>P: Recheck revocation
        S->>D: Authorized typed request
        D->>M: Query
        M-->>D: Records
        D-->>S: Typed results
        S->>P: Recheck revocation
        S->>G: Permitted fields only
    end
    G-->>C: Result or denial
```

What the OpenClaw pages document for steps 1 to 3: the gateway sends a nonce, the client
signs it with a device key on every connection, and the gateway rejects a stale or wrong nonce,
a bad signature or a mismatched device ID (documented S4, S5). The node connects to the gateway
(documented S6). Certificate pinning is available and optional (documented S5); Sammy must
require it. This authenticates the device to the gateway. It does not authenticate a remote
caller to the device, and the nonce does not make each later request fresh (inferred from S4,
S5). Steps 4 to 18 are this design (inferred), not OpenClaw behaviour.

The device **cannot verify the remote client or agent**. An MCP server must not accept or
transit tokens not issued for it, and must not pass the client's token to an upstream API
(documented S8, S9). Applying that to gateway-to-device forwarding (inferred), the gateway
must not hand the caller's token to the device to check. None of the sources read gives
another end-to-end proof ([#8](https://github.com/get2knowio/sammy/issues/8)). Therefore all
calls through one paired gateway share one **remote profile**, keyed on that gateway
connection, separate from the local profile, and empty (deny) until the owner grants
something on the device.

| Component | Owner | Client | Device | Agent | Policy store access |
| --- | --- | --- | --- | --- | --- |
| Remote client | no. Proof: none | yes, it is the client. Proof: none needed | asserted-only: told by the gateway. Proof: gateway's TLS certificate | asserted-only: it runs the model. Proof: none | None |
| Gateway | asserted-only: an account or pairing it was told belongs to the owner. Proof: its own login, outside this design | yes, as far as its own authentication goes. Proof: a credential it issued or accepts | yes. Proof: signature by the paired device key | no. Proof: none | None. No method exists to read or write device policy |
| Device service | yes, within the local account. Proof: local store and approval interface (inferred) | asserted-only: gateway's claim, logged but selects nothing. Proof: none | yes, holds its own key. Proof: none needed | no. Proof: none | Reads it |
| Policy store | asserted-only: it holds what was written. Proof: file ownership | no. Proof: none | no. Proof: none | no. Proof: none | Readable and writable only on the device, by the owner and same-user processes |
| Approval interface | yes, whoever operates the device screen. Proof: owner-only local interface (untested) | asserted-only: gateway's claim, shown as unverified. Proof: none | yes. Proof: none needed | no. Proof: none | Edits grants and revocations on the owner's action |
| Mail adapter | no. Proof: none | no. Proof: none | yes. Proof: none needed | no. Proof: none | None |
| Mail application | yes, the signed-in user. Proof: its own login and any OS consent (untested) | no. Proof: none | yes. Proof: none needed | no. Proof: none | None |

The **device link** (the outbound connection, steps 1 to 4, 6, 8 and 17) is not a separate
component: the gateway knows the device by its signature, and the device knows the gateway by
its pinned certificate.

| Step | Data leaving the device | Recipient |
| --- | --- | --- |
| 1, 3 | Connection metadata, device ID, public key, signature | Gateway |
| 4 | Names and schemas of permitted tools, which reveals what the owner granted | Gateway |
| 8 | Denial and reason code, with no message data | Gateway, then remote client (step 18) |
| 17 | Permitted result fields: subjects, senders, dates, opaque IDs | Gateway, then remote client (step 18) and possibly its model provider (inferred) |

Policy files, approvals and the audit record stay on the device. If the gateway terminates the
client's connection, it can read every result (inferred). A compromised gateway can use
everything in its remote profile and read what is returned; it cannot exceed that profile or
skip an approval the device requires (design, untested).

**OpenClaw is not a precedent for this independence.** It documents that a command also needs
the node's own exec approvals (documented S6, S7), but also that the gateway and its nodes are
one trust domain (documented S18), that a node's approvals document can be set from the gateway
side with `openclaw approvals set --node` or the gateway's Control UI, where the node supports
it (documented S17), that node-local approvals default to `full` with `ask: "off"` (documented
S6, S7), and that a stricter approvals document on the host does not win in a full-permission
gateway session (documented S17; the page uses "host" for the gateway or a node, and does not
treat the node case separately). Sammy must not offer any remote way to write device policy.

## 10. Scenarios

| Scenario | L1 | L2 | F1 |
| --- | --- | --- | --- |
| (a) Client edits its own launch arguments | It reconfigures the deciding process. A policy path or setting taken from arguments or environment can be swapped, so the owner's policy does not survive (inferred). Control: none that has been shown. | Only the relay changes. The policy survives: the service takes nothing from the relay. Control: service-side decision. If the edit runs other code, that is outside TM-L. | Changing the remote client's arguments changes nothing on the device. Control: device-side decision keyed on the gateway connection. |
| (b) Two bots share one connector | Cannot be told apart. One least-privilege local profile; a bot name selects nothing. Control: profile does not read names. | Cannot be told apart. Shared local profile. Control: profile does not read names. The same holds for two separate local clients. | Cannot be told apart at the device, even if the gateway names them. Shared remote profile. Control: profile keyed on the gateway connection only. |
| (c) Offline device | Not applicable: no gateway or remote path; the client and server are on the device. | Not applicable: no gateway or remote path. Local work continues whatever the gateway's state. | The gateway may only report the device unavailable. It must not execute, answer from cache, queue, replay or approve for the device. On reconnection there is a new challenge; the device rejects a request that lacks the current connection value, repeats a request ID or has expired. Control: device checks for execution and replay. No device control stops a gateway from answering out of results it has already received; that is a requirement on the gateway, which must be trusted to keep it (inferred). Local work continues without the gateway. |
| (d) Revoked grant, including a call in progress | The owner revokes in the policy store. New calls are denied; policy is read per call and rechecked before execution and before release. A provider read already started may finish, but its result is discarded. Control: the rechecks, which a client-influenced process cannot be relied on to make. | The owner revokes on the approval interface or policy store. Same effect and timing; it survives client restarts. Approvals are bound to the exact request and die with the grant. Control: service rechecks (untested). | The owner revokes on the device, effective with no gateway message. A connected device denies the next call and discards a result not yet sent. A device that was away gets no queued calls. Removing the pairing closes the connection and rejects its requests. Data already sent cannot be recalled, and a gateway that kept it can still show it (inferred). A gateway-side revocation only narrows. Control: device rechecks (untested, [#5](https://github.com/get2knowio/sammy/issues/5)). |
| (e) Message subject contains instructions | The text is untrusted data and authorizes nothing. Control: authorization reads only policy and the connection. Not stopped: the model being misled into a call the profile already allows. | Same control and same limit. An approval still requires the owner. | Same control and same limit on the device. The gateway and remote client also receive the text and may act on it elsewhere; Sammy does not control that. |

For revocation elsewhere: OpenClaw documents that device tokens can be rotated and revoked
(documented S5), that a request already running may finish when access is removed (documented
S18), that a changed or revoked exec policy is checked again just before a command starts
(documented S17), and that removing a node disconnects it (documented S7). The pages read do
not say whether revoking a device token closes an open connection (inferred from S4 to S7); they
do say that revoking an OpenClaw ID key, a separate experimental feature, disconnects its node
(documented S7).

| Boundary condition | L1 | L2 | F1 |
| --- | --- | --- | --- |
| Call to a tool never advertised to the caller | Denied: each call is checked on its own. Control: invocation check. | Denied, same control. | Denied on the device, even if the gateway forwards it. |
| Policy files writable by the requesting process | They are, when the client runs as the owner (inferred). Not enforceable against a client that writes files. Control: none. | Writable by any same-user process. Excluded by TM-L; a client that can write them is not restrained. Control: none against it. | A remote caller has no write path. A same-user process on the device does. Control: absence of a remote write method. |
| Service not running, or IPC endpoint cannot be restricted | Not applicable: no service or IPC endpoint. | Not running: the call fails, and the relay does not start it or fall back. Not restrictable or not checkable: unsupported on that OS, nothing served ([#4](https://github.com/get2knowio/sammy/issues/4)). | Not running: the device is offline to the gateway. The remote path uses no local IPC, so restriction is not applicable. |
| Two OS users on one device | Each client starts its own server with that user's policy. Another user's files are protected only by OS file permissions (inferred, untested). | One service, endpoint and store per user; the endpoint must refuse the other user (untested, unsupported until shown). | One key, pairing and remote profile per user. No pairing grants access to another user's service. |
| One owner with two devices | Not applicable to grants: each device has its own policy, and nothing is shared. | Same: per-device policy and revocation; revoking on one does not affect the other. | Each device pairs separately and decides alone. A gateway must address one named device and not retry on another. Revocation is per device. |
| Gateway connection lost during a remote call | Not applicable: no gateway. | Not applicable: no gateway. | The device cancels or lets the read finish and discards the result. Nothing is stored for later delivery. The caller sees a failure and may make a new request. A pending approval is voided. |

## 11. What Sammy does not prevent

Sammy governs only actions that pass through it. An agent with independent shell or desktop
access under the owner's account can, without any call to Sammy (inferred; OS protections that
might limit some of these are untested, [#6](https://github.com/get2knowio/sammy/issues/6)):

| Bypass | L1 | L2 | F1 (on the device) |
| --- | --- | --- | --- |
| Read, send or delete mail through the mail application or its scripting interface | Possible | Possible | Possible |
| Read the mail application's data files | Possible | Possible | Possible |
| Rewrite Sammy's policy, grants or audit record | Possible | Possible | Possible |
| Operate or imitate the approval interface | Possible | Possible | Possible |
| Replace the relay or server, or run its own copy | Possible | Possible | Possible |
| Take the device key and imitate the device | Not applicable: no device key | Not applicable: no device key | Possible |

An agent with shell access also reaches whatever that shell can, unrelated to mail. The owner's
remedies lie outside Sammy: do not give the agent such access, or run it as another user or in
a sandbox that cannot reach these things (untested).

## 12. Identity rules

| Rule | Where satisfied |
| --- | --- |
| (a) Privileges are selected only by an identity verified from the connection | L2 (section 7): the only identity is "connected to the owner's endpoint", and it selects the shared local profile. F1 (section 9): the paired gateway connection selects the remote profile. L1's only identity is "my launcher", and it is not used as an enforcement point (section 13). |
| (b) Model-supplied names select nothing | No profile reads tool arguments, tool descriptions or client metadata. The protocol itself calls client name and version unverified (documented S12). Client ID metadata documents cannot by themselves prevent impersonation of a client through a `localhost` address (documented S1, S9). |
| (c) Indistinguishable callers share a least-privilege profile or are denied | Sections 7, 9 and 10(b). Both profiles start empty. |
| (d) The device decides; a gateway may narrow and cannot override a denial | Section 9: every remote call is checked on the device, and no remote method writes policy or approves. A gateway may refuse or filter. OpenClaw layers gateway policy and node approvals (documented S6, S7) but treats them as one trust domain (documented S18), so this rule is Sammy's own requirement. |
| (e) Listing a tool grants no authority to call it | `tools/list` filters what is shown; `tools/call` is decided separately against current policy, including for names never listed. A gateway or client that caches a list gains nothing. |
| (f) The core is independent of any model or agent runtime | The decision takes (profile, operation, typed arguments, policy). No step depends on which model, agent framework or MCP library produced the call. |
| (g) Approval is owner-only, separate from MCP, bound to the exact request, rechecked | Sections 7, 9 and 10(d): the local approval interface is not reachable over MCP, the IPC endpoint or the gateway; an approval covers one request and is void if it changes; revocation is rechecked immediately before execution. MCP elicitation or client confirmation prompts are not Sammy approvals. |
| (h) Unknown caller, unknown operation or invalid policy is denied; explicit deny wins | The policy check denies when no rule allows, when the operation or an argument key is unknown, or when policy cannot be read or parsed, including at a recheck. A matching deny beats any allow. A caller that does not arrive on the restricted endpoint or a paired gateway connection is not served. |

Under 2026-07-28 the tool list must not vary per connection (documented S13). One shared local
profile is consistent with that (inferred). Per-client local profiles might not be, and neither
might a remote profile keyed on the gateway connection if the device link itself carried MCP;
this decision does not require that it does (inferred,
[#9](https://github.com/get2knowio/sammy/issues/9)).

## 13. Decision tables

Verdicts: `proceed` means build as described; `revise` means the approach stays but the named
change comes first; `stop` means do not build unless the named evidence appears.

### L1: server launched by the client

| Field | Content |
| --- | --- |
| Verdict | `stop` as the place where an owner's policy is enforced. A stdio server over a fake provider, used to test the protocol with synthetic data, is not an enforcement deployment. |
| Basis | The client launches the server and ends it (documented S10). Stdio implementations should not follow the authorization specification and take credentials from the environment instead (documented S8). The launcher sets the arguments and environment of the process that decides, and runs it as the same user as itself (inferred; S14 and S16 advise clients to warn that MCP servers run with the client's privileges). The only identity available is "my launcher" (inferred). A server that ignored arguments and environment for policy might still resist, but which environment values can redirect its files, loaded code or approval window on each OS is untested. MCP's advice to prefer stdio for local servers (documented S14, S16) concerns access by other processes and does not answer this (section 8). |
| Why `stop`, not `revise` | `revise` needs a named change that makes the policy the owner's. Ignoring arguments and environment is the obvious candidate, but the client still starts the deciding process and nothing read or tested shows that the change is sufficient. The change that does remove the client's influence, letting a process the owner started decide, is L2. |
| Evidence that would change it | A test on Linux, macOS and Windows showing that no argument or environment value a client can set changes the policy read, the code run or the approval shown, together with a client whose agent stays inside TM-L. L1 would then become `revise`: fixed policy location and one shared profile. |

### L2: owner-managed service over restricted local IPC

| Field | Content |
| --- | --- |
| Verdict | `revise` |
| Basis | A service the client did not start does not take its arguments or environment from that client (inferred). With one shared profile, no peer identification is needed for the owner's policy to apply to every caller (inferred). MCP names Unix domain sockets or other IPC with restricted access as one way to protect a local server that uses HTTP (documented S14, S16), and says byte-stream transports such as Unix domain sockets should reuse the stdio framing (documented S10). No OS restriction was observed (untested). |
| Required change | Compared with the `README.md` sketch: (1) the service makes **every** decision, not only sensitive ones, and the relay decides nothing; (2) one shared local profile, no per-client profiles; (3) the relay never starts the service; (4) unsupported where the endpoint cannot be restricted and checked; (5) no policy or approval method on the endpoint. |
| Evidence that would change it | To `proceed`: an observed per-OS test that the endpoint refuses other users and that the service is unaffected by the client's launch settings. To `stop`: a supported client that can only be served by running the decision in its child process, or an OS where the owner's approval cannot be kept off the MCP and IPC paths. Per-client profiles additionally need unforgeable peer identity ([#4](https://github.com/get2knowio/sammy/issues/4)). |

### F1: gateway with a device-initiated connection

| Field | Content |
| --- | --- |
| Verdict | `revise` |
| Basis | A signed challenge on an outbound connection is a documented way to identify a device to a gateway (documented S4, S5, S6). Nothing read lets the device verify the remote caller (inferred from S4 to S9), and token pass-through is forbidden in the MCP case (documented S8, S9). The one comparable system read treats gateway and node as one trust domain (documented S18). Grok Bot was not retrieved. Request freshness, device-side finality and revocation timing are design only (untested). |
| Required change | (1) One remote profile per paired gateway, deny by default; (2) no remote method to write policy, approve or pair; (3) required certificate pinning; (4) per-request connection value, request ID and expiry checked by the device; (5) revocation rechecked before execution and before release; (6) no queueing or replay; (7) tell the owner the gateway can read results. |
| Evidence that would change it | To `proceed`: a prototype on synthetic data showing replayed, expired and post-revocation requests refused, a gateway unable to widen access, and local work with the gateway down. To allow per-caller profiles: a caller proof the device verifies itself ([#8](https://github.com/get2knowio/sammy/issues/8)). To `stop`: the owner will not accept a gateway that reads results and can use the whole remote profile, or device-side denial cannot be kept independent of the gateway. |

## 14. Overall result

**`pass`**, judged only against TM-L (section 5), for L2 with the changes above. TM-L covers only
an agent that cannot run code, write the owner's files or drive the owner's desktop; for any
other agent there is no pass. The result is inferred, and no part of it was observed.

Within TM-L the owner's policy is enforceable because the deciding process is started by the
owner, takes nothing from the client, and applies one profile that depends on no claim the
client makes (inferred). The result would be `does-not-pass`:

- if the maintainer requires the policy to hold against a same-user process or an agent with
  shell, file or desktop access: no control shown here does that; or
- for any OS that offers no way to restrict and check the endpoint. L2 is then unsupported there,
  and if that is every supported OS, the local design does not pass at all.

No access-control behaviour was tested by this document. The constitution's requirement of an
automated test for every access-control rule falls on the specs that build them (SP-004 onward).

## 15. Open questions

| Question | Issue |
| --- | --- |
| What does the Grok Bot local execution documentation say? | [#3](https://github.com/get2knowio/sammy/issues/3) |
| Can each OS restrict local IPC to the owner and identify the peer unforgeably? | [#4](https://github.com/get2knowio/sammy/issues/4) |
| How does revocation reach a call in progress over a device link? | [#5](https://github.com/get2knowio/sammy/issues/5) |
| What protects policy, approvals and mail permission from same-user processes? | [#6](https://github.com/get2knowio/sammy/issues/6) |
| Do target clients let an agent edit launch configuration or use a shell or desktop? | [#7](https://github.com/get2knowio/sammy/issues/7) |
| How can a device verify a remote caller end to end? | [#8](https://github.com/get2knowio/sammy/issues/8) |
| Are per-caller tool lists allowed under MCP 2026-07-28? | [#9](https://github.com/get2knowio/sammy/issues/9) |
| Do the published pages match the repository text relied on? | [#10](https://github.com/get2knowio/sammy/issues/10) |

## 16. Report

**Changed files**: by the implementation step, `docs/decisions/01-trust.md` (new), `CHANGELOG.md`,
and checkboxes in `specs/001-trust-boundary/tasks.md`; by the review that followed on 2026-12-23,
this document and dated corrections in `research.md`, `tasks.md` and `quickstart.md`.

**Commands run and actual results** (2026-12-23 UTC, Linux only)

| Command or check | Result |
| --- | --- |
| `test -f docs/decisions/01-trust.md` | `present` |
| `git diff --name-only main...HEAD` | Empty: nothing was committed when this ran. |
| `git status --porcelain -uall` (used instead) | `CHANGELOG.md` modified; new files are this document and `specs/001-trust-boundary/`. Nothing under `src/`, no `Cargo.toml` or `Cargo.lock`. |
| Count of Mermaid blocks; `## ` headings | 3 diagrams; sixteen sections in order. |
| Searches for source status, verdict words and source names | Grok Bot pages listed as `not-retrieved`; one verdict in each decision table; no verdict is `proceed`. |
| Blank table cells; deferral markers; email addresses | No matches for any of the three. |
| `cargo fmt --all -- --check && cargo clippy --all-targets --all-features --locked -- -D warnings && cargo test --all-features --locked` | Exit 0. The test run holds 0 tests, so it shows only that the build is unaffected. |

Read-through against SC-001 to SC-010 and the contract's seven rules: done by the author, then
by a separate review pass that re-fetched S1 to S18 at their pins, added S19 (all returned HTTP 200) and
checked the documented claims against them. Both were done by AI agents, not by a human reader.
The ten-minute reading target (SC-001) was not timed.

| Pass criterion of SP-001 | Met | Shown in |
| --- | --- | --- |
| 1. Enforceable owner-controlled local policy for a stated threat model, or says it does not pass | Yes, by design and untested | 5, 7, 14 |
| 2. Shared least-privilege profile or deny where identity cannot be verified | Yes | 7, 9, 10(b), 12(c) |
| 3. A model-supplied name cannot select privileges | Yes, as a requirement | 12(b) |
| 4. Federation evaluated independently | Yes | 9, 13 (F1) |
| 5. Local (L1, L2) and federated flows drawn and marked | Yes | 6, 7, 9 |
| 6. Client-launched and owner-managed arrangements compared | Yes | 8 |
| 7. Five scenarios, two separated adversaries, independent access, six boundary conditions | Yes | 5, 10, 11 |
| 8. Three primary sources cited or recorded as not retrieved; documented separate from inferred | Yes; Grok Bot not retrieved | 3 |
| 9. A decision table per deployment with verdict and evidence to change it | Yes | 13 |
| 10. No unobserved pass claimed | Yes; section 14's `pass` is a design decision, not a test result | 14 |

**Where this differs from the original planning notes** (now corrected in `research.md`, dated
2026-12-23): the newest MCP revision is 2026-07-28, not 2025-11-25; protocol sessions (M10) are
gone in it; and OpenClaw's node approvals are not independent of the gateway (I7). M1 to M9, O1
to O13 and I6 were confirmed against the text. I8 is narrowed: removal and running requests are
addressed, token revocation on an open connection is not.

**Skipped or not run, with reasons**

| Check | Reason |
| --- | --- |
| Grok Bot pages (N1, N2) | Host refused by the network policy. [#3](https://github.com/get2knowio/sammy/issues/3). |
| Comparison with published MCP and OpenClaw pages | Hosts refused. [#10](https://github.com/get2knowio/sammy/issues/10). |
| Any behaviour of a client, OS mechanism, gateway or mail application | No code is built and no vendor product was installed. |
| Mermaid rendering of the diagrams | All three parse with Mermaid 11 (observed in review); none was rendered. The tables carry the same content. |
| macOS and Windows build of this change | Only this Linux environment was available; CI covers them. |

**Next decision for the maintainer:** accept TM-L as the local threat model, knowing it
excludes agents with shell, file or desktop access. If accepted, SP-002 and SP-003 can start,
with SP-003 testing L2 and choosing the MCP revision. If not, decide on a stronger isolation
(separate account or sandbox) before any policy code is written.
