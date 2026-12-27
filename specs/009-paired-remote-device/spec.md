# Feature Specification: Prototype a Paired Remote Device

**Feature Branch**: `009-paired-remote-device`

**Created**: 2026-12-26

**Status**: Draft

**Input**: Spec prompt SP-009, "Prototype a paired remote device" (`specs/prompts/SP-009-paired-remote-device.md`): "Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime. Prerequisites: Requires viable federation findings in 01 and 03 and a passing 06. Use only fake mail and a private test network. Deliverable: Opt-in gateway and device prototype, protocol diagram and integration tests. Work: Model a cloud MCP client calling a gateway over Streamable HTTP. Have the Sammy device initiate an outbound authenticated connection to the gateway. Use established transport and identity libraries. Keep the gateway and device as separate processes. Document which parties can see arguments and results. Do not expose a public listener or use live credentials. Pair a device with explicit owner consent, show the supported commands and current OS permissions, and route a typed request to that device. A trusted gateway may narrow access. Every request still passes the device's current policy and local approval flow. Bind identity and target device to the authenticated connection. Define request IDs, deadlines, cancellation and disconnection behavior. Test the same fixture query locally and remotely. Simulate a second device, retired pairing, repeated request, revoked local grant, offline device and reconnection. Verify no cross-device results, stale execution or duplicate reads. Keep local mode usable while the gateway is down. Pass if the two paths return identical permitted fields and the gateway cannot override a local denial. Document any remaining trust in gateway identity assertions and the blockers to production deployment. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Sammy today is local: an agent's MCP client launches `sammy bridge`, which copies bytes to a
service the owner started (`sammy serve`), and that service decides every call. Decisions 01 and
03 also describe a second way in, F1: a remote MCP client calls a gateway, and the device, which
has no public listening port, opens an authenticated connection outward to that gateway and still
makes every decision itself. Nothing of F1 has been built or run. This feature builds a
**prototype** of it, on synthetic mail and loopback addresses only, so that the open questions of
decisions 01 and 03 can be answered by observation.

### The prerequisite, stated plainly

The prompt requires "viable federation findings in 01 and 03 and a passing 06".

| Prerequisite | What the record says | Met? |
| --- | --- | --- |
| Decision 01, F1 | Verdict `revise`, not `proceed`: the approach stays with seven named changes. It lists a prototype on synthetic data as the evidence that would move it to `proceed` | **Partly.** Viable as a design to prototype; not accepted as a design to ship. The maintainer has not ruled on it |
| Decision 03, remote | Verdict `revise`: "Let SP-009 proceed only as a synthetic-data prototype against a small broker we own. Do not build a remote production path on anything read here." Conditions: the device connects outward and decides; one shared remote profile (#8); revocation during a call is tested (#5); no caller token reaches the device; ContextForge is rechecked first (#35) | **Partly.** The prototype is expressly allowed. The ContextForge recheck (#35) was not done and is not done here: it needs running a third-party gateway, and the choice it informs (extend a gateway or own a broker) is answered here only for the prototype |
| Spec 006 | Built and merged; its local checks pass on Linux and macOS in CI (`docs/verification/approvals.md`, `docs/verification/readiness.md`). The served path is unsupported on Windows (#48) | **Yes**, on Linux and macOS. Not on Windows |

**Conclusion: partly met.** Both decisions permit a prototype and forbid more. This feature is
therefore scoped to exactly that:

- an **opt-in prototype** that lives outside the product, changes nothing in the default local
  path, and adds no network code and no dependency to the `sammy` program;
- every claim about it limited to what its own tests observe, on synthetic data and loopback;
- the federation verdict of the release record stays **`revise`**, and the product's status stays
  **"federation: not built"**. The prototype is recorded beside it as "prototype, not a supported
  path";
- decisions 01 and 03 are **not edited**. The prototype produces the evidence they name; whether
  that moves F1 or the remote recommendation to `proceed` is the maintainer's decision.

### What the prototype establishes, and what it does not

If its tests pass, the prototype shows that, with this repository's own gateway and connector on
one machine: a remote call reaches the same decision and the same permitted fields as a local
one; nothing the gateway sends can turn the device's denial into data; a replayed, expired,
misaddressed or post-retirement request reads nothing; two paired devices never see each other's
calls; and the local path is unaffected by the gateway's state.

It does **not** establish: that any real MCP client or cloud service can use it; that it is safe
on a real network or against a hostile machine on that network; that the device can tell which
remote caller sent a request (it cannot: #8); that the remote profile is a product feature (the
policy core knows one profile, `local`); anything about Windows, where the served path does not
exist (#48); anything about Apple Mail or Outlook; or that the gateway is trustworthy. The
gateway reads every argument and every result that passes through it.

## Clarifications

### Session 2026-12-26

The owner was not available. Each question was answered with the most defensible option, and the
reasoning is in [research.md](./research.md) under the decision named.

- Q: Is the prerequisite met, and what may be built? → A: Partly met (table above). Build an opt-in prototype only; change no verdict; do not edit decisions 01 and 03 (R1).
- Q: Where does the code live: in the product, or beside it? → A: In a nested experiment workspace, `experiments/remote/`, with its own lock file, like `experiments/mcp/`. The `sammy` program gains no code, no option and no dependency; the gateway and the device-side connector drive the real `sammy` executable through `sammy bridge`, so the policy, the approval flow and the audit log are the product's own (R2).
- Q: With no product change, how do remote calls get a profile separate from the local one (decision 01, F1 change 1)? → A: The owner starts a second `sammy serve` for the pairing, with its own endpoint, policy document, owner's endpoint and audit file. The connector is given that endpoint and no other. That service is the "remote profile". Its policy document still says `"profile": "local"`, because the core accepts nothing else; a remote profile inside the core is a production blocker and a tracked issue (R3).
- Q: What carries the device link, and what identifies each end? → A: TLS 1.3 with certificates on both sides over a TCP connection the device opens to a loopback address, then one JSON object per line. Each end has a key pair made on its own machine and a self-signed certificate; pairing gives each end the other's certificate, and each accepts that certificate alone. No certificate authority, no identity provider, no hand-written cryptography (R4).
- Q: Where is the owner's consent to pairing given? → A: On the device, by the owner running the connector's `pair` command with an offer the gateway printed, reading what is shown (the gateway's fingerprint, the device identifier, the commands the device's service lists, the OS permission state, and that the gateway will read arguments and results) and typing a confirmation taken from that display. The gateway cannot start, complete or renew a pairing: the device listens on nothing and the link has no message for it (R5).
- Q: How does a remote caller choose a device? → A: It does not. The gateway mints one caller credential per pairing; the credential on the HTTP request selects the one device it was minted for. No tool argument, header or other caller text names a device (R6).
- Q: Does the device learn who the remote caller is? → A: No. The link carries no caller identity or token. Every call through one pairing is the same caller to the device (#8 stays open) (R6).
- Q: What makes a request fresh, and what happens to a repeat? → A: Each link has a random connection value the gateway sends once; each request carries that value, the device's identifier, a request identifier unique on that link and a time to live the device measures on its own clock. The device refuses a request with a wrong value, a wrong device, a seen identifier or no time left, before anything is asked of its service. The gateway never sends a request twice and never queues one (R7).
- Q: When the same client request is sent twice, is that a duplicate read? → A: No: two requests from a client are two calls, each decided, each audited. "Duplicate read" means one client request causing more than one provider call, which must never happen (R7).
- Q: How are the supported commands and the OS permissions shown, given that the service exposes no query for the permission? → A: The commands are the tools the device's service lists at that moment. The OS permission is shown as "not reported": the product has no interface for it (#69, #83). That gap becomes a tracked issue; the prototype does not guess (R8).
- Q: Is the caller's hop (client to gateway) encrypted and authenticated? → A: Authenticated by a random bearer credential minted by the gateway for this run, over plain HTTP on a loopback address. TLS and a real authorization server on that hop are production blockers, recorded as such, not built (R9).
- Q: Does the release record change? → A: Only in wording: "Spec 009: not built" becomes "prototype in `experiments/remote/`; not part of the product"; rows VF02 to VF07 stay `not built` for the product and gain a pointer to the prototype's record; the federation verdict stays `revise` under the same rule (R12).

## User Scenarios & Testing *(mandatory)*

Roles: the **owner** (of the device and its mail), the **gateway operator** (who runs the
gateway; in the tests, the test), the **remote client** (an MCP client that reaches only the
gateway), and the **maintainer** (who reads the record and decides what happens to F1).

### User Story 1 - The same question, asked locally and remotely, gets the same permitted answer (Priority: P1)

A paired device is connected to the gateway. A remote client lists the tools and calls
`mail.search` and `mail.read` with the fixture cases. The same calls are made locally through
`sammy bridge`. The two sets of answers are compared.

**Why this priority**: it is the prompt's first pass condition, and nothing else can be tested
until a request can be routed end to end.

**Independent Test**: start one service on the synthetic store, pair, connect, run every fixture
case both ways and compare the parsed results.

**Acceptance Scenarios**:

1. **Given** a paired, connected device, **When** a remote client lists the tools, **Then** it sees the tools the device's service lists, with the same names, descriptions and schemas, and no other.
2. **Given** the fixture search cases, **When** each is called locally and remotely, **Then** the structured result, the error flag and the text content are equal, case by case, including the denied, invalid and unknown-tool cases.
3. **Given** a read that the owner approves at the device's owner console, **When** it is made remotely, **Then** the body returned equals the one a local approved read returns, and it was released once.
4. **Given** a read and no owner console attached, **When** it is made remotely, **Then** it is `denied`, as it is locally, and no message was read.

---

### User Story 2 - The device's denial is final, whatever the gateway sends (Priority: P1)

The gateway is treated as able to send anything on the link. A test stands in for a gateway that
misbehaves: it asks for tools the policy denies, for a mailbox outside the binding, for tools it
was told do not exist, with malformed, oversized, repeated, expired or misaddressed requests, and
with messages that pretend to approve, pair or change policy.

**Why this priority**: it is the prompt's second pass condition and constitution principle I.

**Independent Test**: connect a hand-written gateway to a real connector and service, send each
hostile request, and count what the provider was asked.

**Acceptance Scenarios**:

1. **Given** a policy that denies an operation, **When** the gateway requests it in any form the link allows, **Then** the answer is the device's denial and the provider was asked nothing (counted, not inferred).
2. **Given** a gateway whose own rules allow a tool the device does not list, **When** a client calls it, **Then** the device answers as for an unknown tool or `denied`: the gateway's rule added nothing.
3. **Given** a gateway whose rules remove a tool the device allows, **When** a client lists or calls it, **Then** it is absent from the list, the call is answered as for an unknown tool, and the device was not contacted.
4. **Given** a waiting approval, **When** the gateway sends anything, **Then** the request is not approved: no link message reaches the owner's endpoint.
5. **Given** a request with a wrong connection value, a wrong device identifier, a seen request identifier, or no time left, **When** it arrives, **Then** it is refused with a reason code and the service was asked nothing.

---

### User Story 3 - Pair with the owner's explicit consent, and retire a pairing (Priority: P1)

The gateway operator prints a one-time pairing offer. The owner, on the device, runs the pairing
command with it, sees what is being paired and what the gateway will be able to do, and confirms
or declines. Later either side retires the pairing.

**Why this priority**: without consent there is no authority for a link, and a retired pairing
that still works is a disclosure.

**Independent Test**: run the pairing command with and without the confirmation and inspect what
was stored and what the gateway saw; retire on each side and call again.

**Acceptance Scenarios**:

1. **Given** an offer, **When** the owner confirms, **Then** the device stores its own new key and the gateway's certificate in owner-only files, the gateway stores the device's certificate, and the display listed the gateway's fingerprint, the device identifier, the tools the service lists, the OS permission state and the statement that the gateway reads arguments and results.
2. **Given** an offer, **When** the confirmation is absent or wrong, **Then** nothing is stored, no key is made and no connection to the gateway was opened.
3. **Given** a used or expired pairing code, **When** it is presented again, **Then** it is refused and no pairing exists.
4. **Given** an offer whose fingerprint does not match the gateway that answers, **When** the device connects to pair, **Then** it stops before sending the code.
5. **Given** a pairing retired at the gateway, **When** a client calls with its credential, **Then** the call is refused as unauthenticated, the live link is closed, the device cannot connect again, and a call in flight returns nothing to the client.
6. **Given** a pairing retired on the device, **When** the gateway sends a request, **Then** the connector refuses it and closes the link, and its stored key is gone.
7. **Given** a device that never paired, **When** it connects with its own key, **Then** the connection is refused.

---

### User Story 4 - Two devices never see each other's calls (Priority: P1)

Two devices, each with its own synthetic store, pair with one gateway. Clients hold one
credential each.

**Why this priority**: a result delivered to the wrong device's caller is the worst routing
failure there is.

**Independent Test**: call with each credential and compare against each device's own local
answers; try to name the other device from the caller's side.

**Acceptance Scenarios**:

1. **Given** two connected devices, **When** each credential is used, **Then** each answer equals that device's local answer and contains nothing of the other store.
2. **Given** credential A, **When** the caller adds any argument or header naming device B, **Then** the request is still routed to A or refused; device B's service was asked nothing.
3. **Given** device A offline and B connected, **When** credential A is used, **Then** the call fails as unavailable: it is never retried on B.

---

### User Story 5 - Deadlines, cancellation, loss of the link, and reconnection never cause a stale or repeated read (Priority: P2)

Calls are interrupted in every way the path allows: the device is offline, the link drops during
a call, the client goes away, the deadline passes while the owner has not answered, the device
reconnects.

**Why this priority**: these are the cases decisions 01 and 03 mark "inferred, untested".

**Independent Test**: drive each interruption with a call waiting for the owner's approval (which
holds a call open without a timer), then count provider calls and read the audit log.

**Acceptance Scenarios**:

1. **Given** no link, **When** a client calls, **Then** it is told at once that the device is unavailable; nothing is queued, and when the device connects later nothing is executed for that call.
2. **Given** a call waiting for approval, **When** the link drops, **Then** the client gets a failure, the waiting request is closed on the device, an approval given afterwards releases nothing, and no result for that call is ever sent on a later link.
3. **Given** a call waiting for approval, **When** the client's HTTP request ends, **Then** the gateway cancels it on the link and the waiting request is closed.
4. **Given** a call waiting for approval, **When** its time runs out, **Then** the client is told the deadline passed and the device stops the call; the owner's late answer finds nothing waiting.
5. **Given** a dropped link, **When** the device reconnects, **Then** the link has a new connection value, new calls succeed, and requests carrying the old value are refused.
6. **Given** any one client request, **When** the path is interrupted at any point, **Then** the provider was asked at most once for it, and the gateway sent its request at most once.

---

### User Story 6 - The owner's revocation on the device reaches remote calls (Priority: P2)

The owner revokes, or installs a narrower policy, at the device's owner console while remote
calls are made and while one is waiting.

**Why this priority**: issue #5's remote half; "revoked local grant" in the prompt.

**Independent Test**: revoke on the device and call remotely; revoke while a remote read waits.

**Acceptance Scenarios**:

1. **Given** a remote search that was allowed, **When** the owner revokes and the client calls again, **Then** the call is `denied` and the provider was asked nothing more.
2. **Given** a remote read waiting for approval, **When** the owner revokes, **Then** the client receives `denied` and no message was read.
3. **Given** a policy reloaded to a narrower one, **When** the client lists and calls, **Then** the list and the answers follow the policy now in force.

---

### User Story 7 - Local mode never depends on the gateway (Priority: P1)

**Why this priority**: constitution, "Federation is opt-in. Local mode MUST keep working when a
gateway is down."

**Independent Test**: run the local fixture cases with no gateway, with the gateway stopped in
the middle, and with the connector killed.

**Acceptance Scenarios**:

1. **Given** a service with no gateway and no connector ever started, **When** local calls are made, **Then** they are answered as before.
2. **Given** a connected device, **When** the gateway process is killed, **Then** local calls made during and after are answered, and the service's own diagnostics show no failure.
3. **Given** the product's release-claims suite, **When** it is run on the finished tree, **Then** it passes unchanged: the program has no new command, no networking name and no new locked package.

---

### User Story 8 - Trust the record (Priority: P3)

The maintainer reads one record and learns what was observed, on which platform, what was not,
who can see what, what trust in the gateway remains, and what blocks production.

**Independent Test**: the record has every section its contract lists; every "observed" names a
test and a run.

**Acceptance Scenarios**:

1. **Given** the record, **When** it is read, **Then** it has the protocol diagram, the visibility table, the remaining-trust list, the production blockers, the prerequisite finding, the per-platform table and the next decision.
2. **Given** the README, AGENTS.md, SECURITY.md and the readiness record, **When** they are read, **Then** each says federation is not built in the product and that a prototype exists outside it; none says federation is supported.

### Edge Cases

- The connector is started before the service, or the service stops while the link is up: each request is answered "service unavailable" by the connector; nothing is retried or cached.
- The gateway restarts: its identity and pairings persist, so the device reconnects without pairing again; requests in flight at the restart are lost, not replayed.
- A link frame longer than the bound, not JSON, or of an unknown type: the link is closed.
- More requests in flight than the connector's bound: the extra one is refused `busy`, not queued.
- The same device certificate connects twice: the newer link replaces the older, which is closed; requests in flight on the older fail.
- A listening address that is not a loopback address is given to the gateway: it refuses to start.
- The service's reply to the connector is larger than the bound or is not one line of JSON: the connector answers "service failure" and sends none of it.
- On Windows, where `sammy serve` and `sammy bridge` are unsupported: every command of both programs reports unsupported and opens nothing.
- An argument or a result contains instructions: it is data on every hop; nothing on the path interprets it.

## Requirements *(mandatory)*

### Functional Requirements

**Scope and placement**

- **FR-001**: The prototype MUST live outside the product: the `sammy` program, its four library crates, their manifests and the root lock file MUST gain no code, option, command or dependency. The only changes outside the experiment are: excluding it from the root workspace, the test that checks that exclusion, the CI and dependency-update entries that cover it, and documentation.
- **FR-002**: The prototype MUST be opt-in: nothing starts, connects or listens unless a person runs the gateway or the connector. No default location, environment variable or configuration file is read.
- **FR-003**: The gateway and the device-side connector MUST be separate programs that run as separate processes and share only the link's protocol definition: neither depends on the other's code.
- **FR-004**: All data MUST be synthetic, all addresses loopback, all keys and credentials generated at run time. No listener may bind a non-loopback address, and a non-loopback listening address given by the operator MUST be refused. No external host is contacted.
- **FR-005**: The prototype MUST use established libraries for HTTP, MCP, TLS, certificates, hashing and randomness. It MUST contain no `unsafe` code and MUST expose no tool beyond those the device's service lists.

**The device decides**

- **FR-006**: Every remote request MUST be decided by the device's own `sammy serve`, reached by the connector through `sammy bridge` exactly as a local client reaches it, so that the current policy, the approval flow, revocation and the audit log are the product's and are applied at the time of the call.
- **FR-007**: The connector MUST be given the service's MCP endpoint and MUST NOT be given, read or connect to the owner's endpoint or its key. No message of the link may approve, deny, pair, change policy or revoke.
- **FR-008**: The gateway MAY narrow: it MAY hide tools and refuse calls for a pairing. It MUST NOT be able to widen: a gateway rule MUST NOT cause the device to return anything its service would not return to a local caller of the same endpoint. A narrowed call MUST NOT be sent to the device.
- **FR-009**: Remote calls MUST use a service instance, policy document, owner's endpoint and audit file that the owner started for the pairing, separate from any service used locally, so that what is granted remotely is granted separately and is empty until the owner writes it.
- **FR-010**: The device's reply to a decided call MUST reach the remote client with its structured result, error flag and text content unchanged. A failure that originates at the gateway or on the link MUST be distinguishable from a decision of the device.

**Pairing**

- **FR-011**: A pairing MUST be created only by a command the owner runs on the device, with an offer from the gateway, after a display and a typed confirmation. The display MUST show the gateway's address and certificate fingerprint, the device identifier, the tools the device's service lists at that moment, the OS permission state, and a statement that the gateway will be able to read the arguments and results of every remote call.
- **FR-012**: Without the exact confirmation, nothing MUST be stored, no key MUST be made and no connection MUST be opened.
- **FR-013**: The pairing code MUST be single-use and expire. The device MUST accept only the gateway certificate the offer carries, whose fingerprint the owner was shown, and MUST establish that before sending the code.
- **FR-014**: The device's private key MUST be created on the device and never leave it. Keys and pairing records MUST be stored in files only the owner's account can read, in a directory only that account can enter.
- **FR-015**: Either side MUST be able to retire a pairing. After retirement at the gateway: its caller credential is refused, its live link is closed, its certificate no longer connects, and no result for a call in flight is returned. After retirement on the device: the connector refuses requests, closes the link and has no stored key.
- **FR-016**: The connector MUST tell the gateway, on each connection, the device identifier, the platform, the tools its service lists and the OS permission state; the gateway MUST show the operator that description. Where the service gives no way to learn the OS permission, the state MUST be "not reported", never a guess.

**Identity and routing**

- **FR-017**: The link MUST be opened by the device, outward. The device MUST listen on no network address.
- **FR-018**: Each end of the link MUST authenticate the other by the key exchanged at pairing, before any request is sent. A device whose certificate is not that of an active pairing MUST be refused.
- **FR-019**: The target device of a request MUST be selected only by the caller credential presented on the HTTP request, which the gateway minted for one pairing. No tool argument, header or other caller-supplied text may select or change the device.
- **FR-020**: A request for one device MUST never be sent to, retried on, or answered from another device.
- **FR-021**: The link MUST carry no caller identity and no caller token. All calls through one pairing are one caller to the device.

**Requests**

- **FR-022**: Each request on the link MUST carry: a request identifier unique on that link, the link's connection value, the target device identifier and a time to live. The device MUST refuse, before asking its service anything, a request whose connection value is not this link's, whose device identifier is not its own, or whose identifier it has seen on this link; a request whose time to live is zero or above the bound is malformed and MUST close the link.
- **FR-023**: The request MUST be typed: a tool listing, or a call of one named tool with one arguments object. The connector MUST build the MCP message for its service itself; the gateway MUST NOT be able to choose the method, the message identifier or the client metadata.
- **FR-024**: The device MUST stop a call when its time runs out, when the gateway cancels it, when the link ends or when the pairing is retired, and MUST NOT send its result afterwards, on that link or any later one.
- **FR-025**: The gateway MUST send each request at most once, MUST NOT queue a request for an absent device, MUST NOT answer from a cache, and MUST answer the client with a failure when the device is absent, the link is lost, or the deadline passes.
- **FR-026**: When the remote client's HTTP request ends before the answer, the gateway MUST cancel the request on the link.
- **FR-027**: One client request MUST cause at most one provider call.
- **FR-028**: The connector MUST bound the number of requests in flight and refuse, not queue, one more.
- **FR-029**: Frames on the link and replies from the service MUST be bounded in size; an oversized, malformed or unknown frame MUST close the link.

**Local mode**

- **FR-030**: A service MUST answer local callers the same whether the gateway and the connector are absent, running, stopped or killed.

**Privacy**

- **FR-031**: Diagnostics of the gateway and the connector MUST be fixed text and closed values. They MUST NOT contain arguments, results, tool arguments, credentials, pairing codes or keys.
- **FR-032**: The record MUST state, per party (remote client, its model provider, gateway, device connector, device service, owner), what of a request and a result it can see.

**Tests**

- **FR-033**: Every requirement FR-006 to FR-030 MUST have an automated test, including each refused case, and each "nothing was read" MUST be shown by a count taken from the device's service (its provider-call count and its audit records), not from the reply alone.
- **FR-034**: The same fixture cases MUST be run locally and remotely and compared (FR-010).
- **FR-035**: Tests MUST simulate: a second device, a pairing retired on each side, a repeated request, a replayed request, a revoked local grant, an offline device, a dropped link and a reconnection.
- **FR-036**: A test that needs the served path MUST be compiled only for targets where that path exists; on other targets a test MUST observe that both programs report unsupported. No test is skipped at run time, and no test waits a fixed time for another process.
- **FR-037**: CI MUST lint and test the prototype on every leg on which it lints and tests the existing experiment.

**Records**

- **FR-038**: A protocol diagram of the pairing and of one request, with every failure branch, MUST be committed.
- **FR-039**: A verification record MUST report observed, documented and untested results separately and per platform; list the remaining trust in the gateway; list the blockers to production; state the prerequisite finding; and give the next decision.
- **FR-040**: The README, AGENTS.md, SECURITY.md and the readiness record MUST say that federation is not built in the product and that the prototype is not a supported path. The federation verdict MUST remain `revise`.
- **FR-041**: Every open point MUST become a tracked issue or a comment on an existing one (#5, #8, #35, #43, #48 at least). No inline deferral marker is left.

### Key Entities

- **Gateway**: a process that serves MCP over Streamable HTTP on a loopback address, accepts device links on another, and keeps a registry of pairings. It has a key pair and a certificate.
- **Device connector**: a process on the device that holds the device's key, opens the link, and turns each accepted request into one exchange with the device's service through `sammy bridge`.
- **Device service**: `sammy serve`, unchanged, started by the owner for the pairing.
- **Pairing**: the gateway's record of one device (its certificate, its identifier, a caller credential's hash, narrowing rules, active or retired) and the device's record of one gateway (its address and certificate) with the device's key.
- **Pairing offer**: the gateway's link address, its certificate (with its fingerprint) and a one-time code.
- **Link**: one authenticated connection from a device to the gateway, with a connection value.
- **Request**: a typed listing or call on a link, with its identifier, connection value, device identifier and time to live.
- **Device description**: the device identifier, platform, listed tools and OS permission state the connector reports.
- **Caller credential**: a random secret the gateway mints for one pairing and a remote client presents.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For every fixture case (searches and reads), the remote answer and the local answer are equal in structured result, error flag and text content: zero differences.
- **SC-002**: Across every hostile-gateway case, the provider-call count of a denying service is zero and the audit log holds no served record.
- **SC-003**: Across every interruption case, no client request causes more than one provider call, and no result is delivered after its call was stopped: zero occurrences.
- **SC-004**: With two devices, zero answers contain a message of the other device's store.
- **SC-005**: Local fixture cases give the same answers with the gateway absent, running and killed: zero differences.
- **SC-006**: The product's release-claims suite passes on the finished tree with no change to its checks, and the root lock file is byte-identical to `main`'s.
- **SC-007**: Without the owner's confirmation, zero files are created and zero connections reach the gateway.
- **SC-008**: Every row of the scenario matrix is recorded as observed (with the test and the run), not observed (with the reason), or unsupported (with the observation), per platform. No row is recorded as passing without an observation.

## Assumptions

- The maintainer accepts a prototype under `experiments/` as what "opt-in gateway and device prototype" means while decisions 01 and 03 say `revise`. If the maintainer wants it inside the product, that is a later spec with its own release-check amendments.
- A second `sammy serve` instance is an acceptable stand-in for the remote profile in a prototype. The owner starts and stops it; nothing starts it for them.
- The gateway operator and the owner are the same test in the tests. In reality they may be different parties; the record says what the gateway operator can then see and do.
- "Private test network" means loopback addresses on one machine. No test uses a second machine, a container network or a public address.
- "Explicit owner consent" in a prototype is a typed confirmation on the device command's standard input. It is not shown that only the owner can supply it: any process of the owner's account can, as it can read the owner's key file today (decision 01, TM-L).
- The fixture cases are those of `fixtures/mail/cases.json` and `fixtures/mail/read-cases.json`; a second synthetic store for the second device is added under the experiment.
- Hosted CI runners allow loopback TCP listeners on ephemeral ports. If a leg does not, that is recorded as not observed for that leg.
- CI's macOS legs can build the TLS library's native code. This is unverified; the plan names the corrections allowed if they cannot. The Windows legs do not build it: both programs are unsupported there and their network dependencies are declared for Unix only.
