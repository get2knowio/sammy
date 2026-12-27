# Contract: who can see what, and what trust in the gateway remains

**Feature**: `specs/009-paired-remote-device` | **Spec**: [../spec.md](../spec.md) FR-032, FR-039 | **Research**: R6, R11, R15

Every cell is **design** until the verification record marks it observed. "Sees" means the
plaintext is available to that party's process; whether it keeps it is a separate question.

## 1. Parties

| Party | What it is in the prototype | Who runs it |
| --- | --- | --- |
| Remote client | an MCP client speaking Streamable HTTP; in the tests, the SDK's client | the test, standing in for a cloud agent |
| Model provider | whoever the remote client sends tool results to | not present in the tests |
| Gateway | `sammy-remote-gateway` | the gateway operator |
| Connector | `sammy-remote-device run` | the owner, on the device |
| Device service | `sammy serve`, unchanged, started for the pairing | the owner |
| Owner console | `sammy owner` or the owner's protocol | the owner |
| Other local processes | anything running as the owner's account | (decision 01, TM-L) |

## 2. Who sees what of one call

| Item | Remote client | Model provider | Gateway | Connector | Device service | Owner console | Audit log |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Caller credential | yes (holds it) | only if the client leaks it | yes (hashes it; plaintext passes through its memory) | **no** | **no** | no | no |
| Tool name | yes | yes, if the model chose it | yes | yes | yes | yes, for a waiting request | as `tool` |
| Arguments (mailbox alias, search text, limit, message id) | yes | yes, if the model wrote them | **yes** | **yes** (copies them; does not parse them) | yes | yes, for a waiting request | **no** |
| Tool list (which reveals what the owner granted) | yes, after the gateway's narrowing | if the client passes it on | **yes**, before narrowing | yes | yes | — | no |
| Result: permitted fields (sender, subject, time, opaque id; an approved body) | yes | **very likely**: a tool result is what a client gives its model | **yes** | **yes** (copies it) | yes | the preview of a read it is asked to approve | **no** |
| A denial and its code | yes | likely | yes | yes | yes | — | decision and reason code |
| Which device answered | the one its credential is bound to; it is not told the identifier | no | yes | its own | its own | its own | — |
| Device description (platform, tool names, OS permission state) | no | no | **yes** | makes it | — | shown at pairing | no |
| Device key | no | no | **no** (only the certificate) | yes (file `0600`) | no | no | no |
| Gateway key | no | no | yes | no (only the certificate) | no | no | no |
| Policy document, owner's key, audit log, mail store | no | no | **no** | **no** (given no path to them) | yes | key only | — |
| That a call happened, when, and how long it took | yes | — | **yes** | yes | yes | for waiting requests | yes |

Other local processes of the owner's account can read everything on the device (decision 01).
That is unchanged by this feature and is not repeated per row.

## 3. What each hop protects

| Hop | Protected against a third party on the path | Not protected |
| --- | --- | --- |
| 1, client to gateway | **nothing** in the prototype: plain HTTP on loopback | everything, on any network that is not one machine. Blocker |
| 2, device to gateway | reading and altering (TLS 1.3); impersonating either end without its key (certificates exchanged at pairing) | the gateway itself, which is an endpoint of the hop |
| On the device, connector to service | other accounts (the product's owner-only socket) | other processes of the owner's account |

There is **no end-to-end protection** between the remote client and the device: the gateway is
in the middle of both hops by design.

## 4. Trust that remains in the gateway's assertions

The device accepts these from the gateway and cannot check them:

| The gateway asserts | The device can check | So the device relies on |
| --- | --- | --- |
| "A caller holding this pairing's credential sent this request" | **nothing** | the gateway's authentication of callers (#8) |
| "This is one request, sent once" | that the identifier is new on this link | the gateway not minting new requests of its own. It can, at will |
| "This request is still wanted" | its own timer; a `cancel` if one comes | the gateway sending `cancel` when its caller leaves |
| "This request is for you" | that `device` is its own identifier | nothing more is needed: a misaddressed request is refused |
| "This link is the pairing you made" | **yes**: the gateway's key, by TLS | — |
| "I return your reply unaltered, to that caller only" | nothing | the gateway |
| "I apply my narrowing" | nothing | the gateway; narrowing is the gateway's own promise to its operator |
| "I retired the pairing when asked" | nothing | the gateway; the owner's own remedy is `unpair` and revoking on the device, which need no cooperation |
| "I do not keep or disclose what passes through" | nothing | the gateway |

**In one sentence:** a paired gateway can do, at any time and without any caller, everything the
remote instance's policy allows without approval, can read all of it, and can show it to anyone.

## 5. What the device does not have to trust the gateway for

Each of these is a row of the scenario matrix:

| Property | Why it holds (design) | Rows |
| --- | --- | --- |
| The gateway cannot obtain what the policy denies | every request becomes one MCP call to the real service, which denies by default | RG01, RG02, RQ03 |
| It cannot approve, deny for the owner, revoke, reload or pair | the link has no such frame; the connector has no path to the owner's endpoint | RP09, RG03, RG04, RS05 |
| It cannot widen by its own rules | its rules are applied before forwarding and only remove | RN01, RN02, RS04 |
| It cannot reach the local profile | the connector is given one endpoint, the remote instance's | RL04 |
| It cannot use a device after the owner unpairs or revokes | the connector checks the pairing record per request; the service checks policy per call | RD04, RV01, RV02 |
| It cannot make the device listen | the device opens the connection | RS01 |
| It cannot make one device answer for another | routing is by credential and certificate; the device checks its own identifier | RD01, RD02, RD03, RG05 |

## 6. Blockers to production

The list of research R15, in the record with the issue number of each. The first is not
technical: decisions 01 and 03 say `revise`, and the maintainer has not ruled.
