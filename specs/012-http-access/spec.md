# Feature Specification: HTTP Access

**Feature Branch**: `012-http-access`

**Created**: 2026-12-28

**Status**: Draft, waiting for the maintainer's decisions ([decisions-for-maintainer.md](./decisions-for-maintainer.md))

**Input**: The maintainer's direction of 2026-12-27, recorded in issue #102: "Local MCP clients keep using stdio through `sammy bridge`; that stays the default. Beyond that, Sammy should also be reachable over HTTP, so that an agent that is not a child process of a local client can be pointed at a URL and use the resources of the owner's computer through Sammy. Reaching the laptop from outside its local network is expected to come from a private network such as Tailscale, not from a relay that Sammy defines."

## Overview

Sammy today has one way in. An agent's MCP client starts `sammy bridge`, which copies bytes to a
service the owner started (`sammy serve`) over a socket only the owner's account can open. An
agent that cannot start a program on the owner's computer has no way in at all.

This feature adds a second, **opt-in** way in: an **HTTP access point** on the owner's computer.
The owner starts it, gives one agent an address and a credential, and that agent can then use
the same two tools, `mail.search` and `mail.read`, under rules the owner writes for remote
callers. The service on the device still decides every call, and the owner still approves a read
at the device.

Sammy defines no relay. An agent on another of the owner's devices reaches the access point
through a private network that the owner already runs. The relay prototype of spec 009
(`experiments/remote/`, its "gateway") is parked and is not part of this feature. The access
point is never called a gateway.

**This specification is not ready for planning.** The direction leaves sixteen choices open.
They are laid out, with options, costs and a recommendation each, in
[decisions-for-maintainer.md](./decisions-for-maintainer.md) (D1 to D16). Every requirement
below that depends on one carries a `[NEEDS CLARIFICATION: …]` marker naming it. The markers are
deliberate: the maintainer answers them; this document does not.

What the feature delivers, in any answer to those choices:

1. **A way in over HTTP that is off unless the owner turns it on**, speaking MCP's Streamable
   HTTP transport, and never listening on every network interface.
2. **A credential for each client**, which the owner issues, lists and revokes at the owner's
   interface. No credential, no answer.
3. **Rules for remote callers that are separate from the local rules** and deny everything until
   the owner writes otherwise, and an audit log that tells remote calls from local ones.
4. **Approval at the device only**, and a waiting request that closes when its remote caller
   gives up.
5. **A refusal of browser-borne requests**, as the MCP transport requires.
6. **Limits** so that a remote caller cannot bury the owner's console or shut local clients out.
7. **Honest claims.** SECURITY.md's "makes no network connection" and "stores no credentials"
   are replaced by statements that are true afterwards, and the release verification is changed
   so that it can fail on them.
8. **An honest statement of who is not served.** An agent that runs in a vendor's data centre is
   not on the owner's private network and cannot reach an access point that is only reachable
   there (research R-T).

**What can and cannot be shown.** Everything required here is shown with the synthetic mail
store, on loopback addresses, on Linux in this project's environment and on macOS through CI.
Nothing about a real agent product, a real private network or a second device can be observed
in this project's environment. Those stay **not observed**, with exact steps for a person to
run.

Not in this feature: the relay of spec 009 (#95, #96); a public address or any relay that Sammy
defines; serving on Windows (#48); any new tool; send, delete, attachment, shell or script
tools; a cloud fallback; approval by any route but the owner's interface.

Its readers are the maintainer, who has to answer the decisions and accept what each leaves
open, and an owner who wants to know what turning this on exposes.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Give one agent an address and a credential (Priority: P1)

The owner runs an agent that cannot start a local program. The owner turns HTTP access on,
registers the agent as a client, and gives it the address and the credential. The agent lists
the tools it may use and searches the mail.

**Why this priority**: it is the feature. Without it nothing else here matters.

**Independent Test**: start the service with the synthetic store and a policy that allows remote
search; turn HTTP access on at a loopback address; register a client at the owner's interface;
send MCP requests over HTTP with that credential; compare the answers with those the same
requests get through `sammy bridge` under equivalent rules.

**Acceptance Scenarios**:

1. **Given** HTTP access is on and a client is registered, **When** the client asks which tools exist, **Then** it is told exactly the tools its rules permit, and no other.
2. **Given** a policy that allows remote search of the synthetic inbox, **When** the client searches, **Then** it receives the same permitted fields, in the same form, as a local client receives for the same search under the same rule.
3. **Given** every committed search and read case of the synthetic store, **When** each is sent over stdio and over HTTP under equivalent rules, **Then** the two answers are the same in every case.
4. **Given** HTTP access has not been turned on, **When** anything tries to connect to any network address of the computer for Sammy, **Then** nothing is listening.
5. **Given** HTTP access is on, **When** a local client uses `sammy bridge`, **Then** it works exactly as before.

---

### User Story 2 - Nobody else gets in (Priority: P1)

A request without a credential, with a wrong one, with a revoked one, or from a web page in the
owner's browser must be refused before anything of the owner's is touched.

**Why this priority**: a network listener that guards mail is only acceptable if the refusals
hold. Each is an access-control requirement and needs its own test.

**Independent Test**: with HTTP access on and one registered client, send requests with no
credential, a malformed one, an unknown one, a revoked one, a credential in the address instead
of the header, and requests that carry a browser's `Origin` header or a foreign `Host`; read the
mail provider's own call count and the audit file afterwards.

**Acceptance Scenarios**:

1. **Given** a request with no credential, an unknown one or a revoked one, **When** it arrives, **Then** it is refused in the same way in all three cases, nothing is asked of the mail provider, and nothing in the answer says which case it was.
2. **Given** a request whose credential is in the address and not in the header, **When** it arrives, **Then** it is refused.
3. **Given** a request that a web page caused a browser to send, **When** it arrives, even with a valid credential, **Then** it is refused as forbidden.
4. **Given** a request whose named host is not one the access point serves, **When** it arrives, **Then** it is refused.
5. **Given** a valid client, **When** it names another client, the local profile or the owner in a header, an argument or its self-description, **Then** its rules do not change.
6. **Given** any refused request, **When** the audit file and the diagnostics are read, **Then** they hold no credential, no header value, no search text and no message content.
7. **Given** an attempt to turn HTTP access on at an address that means "every interface", **When** the access point starts, **Then** it refuses to start and says why.

---

### User Story 3 - A remote agent gets less, and the log says so (Priority: P1)

The owner wants a remote agent to have fewer rights than a local one, and wants to see
afterwards which calls came over HTTP and from which client.

**Why this priority**: it is the owner's control over the new way in (#90). Without it, turning
HTTP on would hand a remote agent everything a local one has.

**Independent Test**: load a policy with local rules and remote rules that differ; make the same
calls locally and over HTTP; compare decisions; read the audit file.

**Acceptance Scenarios**:

1. **Given** a policy with no rule for remote callers, **When** a registered client calls any tool, **Then** the call is denied and no provider is asked.
2. **Given** a policy that allows a search locally and denies it remotely, **When** the search is made both ways, **Then** it is served locally and denied over HTTP.
3. **Given** calls made locally and over HTTP, **When** the audit file is read, **Then** every record of an HTTP call is marked as remote and names its client, and no record of a local call is.
4. **Given** a policy whose remote rules grant more than this feature permits a remote caller, **When** it is loaded, **Then** it is refused with a reason, and the policy in force does not change.
5. **Given** a remote rule and a local rule, **When** the owner revokes, **Then** neither path is served, as today.

---

### User Story 4 - The owner approves at the device; a caller that gives up is forgotten (Priority: P2)

A remote agent asks to read a message. The owner is asked at the device, as for a local agent.
If the agent gives up before the owner answers, the request disappears.

**Why this priority**: it carries spec 011's rule ("work must not outlive whoever asked for it")
to the new way in, and it is the only path by which a body can leave the device remotely.

**Independent Test**: with an attached owner's interface and a policy that asks for remote
reads, send a read over HTTP; approve it and observe the body; repeat and close the client's
connection before answering; observe the owner's interface, the answer to `approve`, the
provider's call count and the audit file.

**Acceptance Scenarios**:

1. **Given** a remote read that the policy asks about, **When** the owner approves it at the owner's interface, **Then** the client receives the body once, and the record says it was served to that remote client.
2. **Given** a remote read waiting for the owner, **When** the client ends its request, **Then** the request leaves the owner's list within a stated bound, `approve` answers `not_pending`, nothing is read, and the record says `caller_gone` and `abandoned`.
3. **Given** a remote read waiting for the owner, **When** the waiting time ends, **Then** it is closed as a local one is, and the client is told it was denied.
4. **Given** any HTTP request, **When** it carries anything that claims to be an approval, **Then** nothing is approved.
5. **Given** no owner's interface is attached, **When** a remote read needs approval, **Then** it is denied, as locally.
6. **Given** the owner's approval and the client's departure at the same moment, **When** the trial is repeated many times, **Then** no message is read in any repetition in which the departure was noticed before the last check.

---

### User Story 5 - Take a client's access away (Priority: P2)

The owner no longer wants one agent to have access. The owner revokes that client. Other clients
and local use carry on.

**Why this priority**: issuing without revoking is not control.

**Independent Test**: register two clients; revoke one while it has a request waiting; make calls
with both credentials; list clients.

**Acceptance Scenarios**:

1. **Given** two registered clients, **When** the owner revokes one, **Then** the next request with its credential is refused and the other client's requests are served.
2. **Given** a revoked client with a request waiting for the owner, **When** it is revoked, **Then** that request closes and cannot be approved.
3. **Given** registered clients, **When** the owner lists them, **Then** each is shown by name, with nothing from which its credential could be recovered.
4. **Given** a client being registered, **When** its credential is shown, **Then** it is shown once, to the owner's interface only, and is written to no log.
5. **Given** a name already in use, or a name outside the permitted characters, **When** the owner registers it, **Then** it is refused.

---

### User Story 6 - A noisy or hostile caller is contained (Priority: P2)

A remote caller, with or without a valid credential, sends too much, too fast, or nothing at all.

**Why this priority**: issues #36, #53 and #107 describe these gaps for local callers; a network
listener must not make them reachable from further away.

**Independent Test**: open more connections than the limit and send nothing; send an oversized
request; send calls faster than the limit; send reads that need approval faster than the limit;
send many wrong credentials; meanwhile use `sammy bridge`.

**Acceptance Scenarios**:

1. **Given** connections that send nothing, **When** they outnumber the access point's limit or outlast its time limit, **Then** they are closed, and local clients are served throughout.
2. **Given** a request larger than the stated size, **When** it arrives, **Then** it is refused without being read in full.
3. **Given** a client calling faster than its limit, **When** the limit is passed, **Then** further calls are refused with an answer that says "too many", no provider is asked, and the log holds a count, not one record for each.
4. **Given** a client sending reads that need approval, **When** they exceed the limit on requests put before the owner, **Then** the owner's list does not grow past that limit.
5. **Given** repeated wrong credentials, **When** they continue, **Then** answers slow down or stop for that source, and valid clients are still served.

---

### User Story 7 - The claims and the release checks stay true (Priority: P2)

A reader of SECURITY.md and the README must find what Sammy listens on, what it connects to and
what it stores, as it is after this feature. The release verification must fail if that stops
being true.

**Why this priority**: evidence over claims. Two absolute sentences in SECURITY.md stop being
true the moment this is built.

**Independent Test**: read SECURITY.md, the README and the readiness record; run the release
verification; break each new check on purpose in a scratch copy and see it fail.

**Acceptance Scenarios**:

1. **Given** SECURITY.md after this feature, **When** it is read, **Then** it says where Sammy can listen, that nothing in Sammy connects to another machine, what secret Sammy keeps and in what form, and who is and is not protected against over HTTP.
2. **Given** the release verification, **When** it runs with HTTP access off, **Then** it shows that nothing listens on a network address.
3. **Given** the release verification, **When** it runs with HTTP access on, **Then** it shows one listener at the address given and no connection made outward to a network address.
4. **Given** each new check, **When** the property it guards is broken in a scratch copy, **Then** the check fails, and the breakage is reverted and recorded.
5. **Given** the README, **When** it is read, **Then** it says plainly that an agent hosted in a vendor's data centre cannot reach an access point that is reachable only on the owner's machine or private network.

---

### User Story 8 - Reach the access point from a second device (Priority: P3)

A person with two of their own devices on a private network can follow written steps and observe
a remote agent on one device using Sammy on the other.

**Why this priority**: it is the maintainer's stated purpose, and nothing in this project's
environment can observe it.

**Independent Test**: the verification record has a numbered checklist; each step has a command,
what to record, and "not observed".

**Acceptance Scenarios**:

1. **Given** the checklist, **When** it is read, **Then** it has steps for: reaching the access point from the second device; a refused request without a credential from there; a search; a read approved at the first device; a read abandoned from the second device, recording how long the request stays listed; and revoking the client.
2. **Given** those steps, **When** none has been run, **Then** each is marked "not observed", and no document says the remote path works across devices.
3. **Given** the checklist, **When** it is followed, **Then** only the synthetic mail store is used.

### Edge Cases

- The access point is on and the service is not running, or stops: every request is answered as unavailable; nothing is cached or answered from memory; local use is unaffected when the service returns.
- The access point stops or crashes: the service, the owner's interface and local clients carry on; requests that were waiting for the owner through it close as `caller_gone`.
- A request names a method this revision does not have, an older protocol revision, or the older opening handshake: it is answered as the MCP transport says, and nothing is served.
- A request's headers and body disagree about the method or the tool: refused, as the transport requires.
- A request uses any HTTP method but the one the transport defines: refused.
- A request carries two credentials, or one in an unexpected form: refused as if it had none.
- A client sends a second request on a connection while its first waits for the owner: the rule for what "gone" means on a reused connection must be stated and tested. [NEEDS CLARIFICATION: D10 and D12 — whether connections are reused at all]
- A client is revoked and a new client is registered under the same name: the old credential stays refused; the audit log can tell the two apart or says that it cannot.
- A forwarder stands between the remote caller and the access point and keeps its connection open after the caller left: the departure is not seen; the waiting time is the bound. This is a stated limit.
- A caller leaves after the last check that follows an approval: the message is read once and recorded as served, as spec 011 documents for local callers.
- The file that holds client records cannot be read or written: no client is accepted, and the owner is told; nothing falls back to "allow".
- The audit file cannot be written: calls are denied, as today, on both paths.
- Sixteen local clients hold every local place: HTTP clients are unaffected, and the reverse.
- The owner asks for an address the computer does not have: the access point refuses to start.
- Windows and other targets without the local socket: the access point reports unsupported, as `serve` and `bridge` do.

## Requirements *(mandatory)*

### Functional Requirements

#### Scope and invariants

- **FR-001**: The feature MUST add a way to reach Sammy's existing tools over MCP's Streamable HTTP transport. It MUST NOT add a tool, and MUST NOT expose a shell, generic script, send, delete or attachment tool.
- **FR-002**: The stdio path through `sammy bridge` MUST remain the default and MUST behave exactly as before, whether HTTP access is on, off, or has failed.
- **FR-003**: HTTP access MUST be off unless the owner turns it on with an explicit action at start. No default, environment or policy content MUST turn it on.
- **FR-004**: The service on the device MUST make the final decision on every HTTP call, by the same policy engine as for local calls. A call the policy does not permit MUST NOT reach a provider; tests MUST show this by the provider's own count.
- **FR-005**: The policy core MUST stay free of any dependency and of any knowledge of HTTP, MCP or an operating system. No `unsafe` code is added.
- **FR-006**: Nothing received over HTTP MUST be able to approve a request, revoke, reload the policy, register or revoke a client, or change any setting.
- **FR-007**: Sammy MUST NOT make any connection to another machine, and MUST NOT define, start or require a relay. No cloud fallback is added.
- **FR-008**: Platform-specific code MUST stay behind target configuration, every supported platform MUST keep building, and on a platform without the served path the access point MUST report unsupported.
- **FR-009**: The first version serves these callers: [NEEDS CLARIFICATION: D1 — agents on the owner's own machines and private network only (recommended), or also hosted agent products, which need a public address]. What the first version contains and what is deferred: [NEEDS CLARIFICATION: D16 — the recommended slice, or the maintainer's changes to it]

#### Where it listens

- **FR-010**: The access point MUST listen only at an address and port the owner gives when turning it on. It MUST refuse to start at an address that means every interface.
- **FR-011**: Which addresses are accepted: [NEEDS CLARIFICATION: D4 — loopback only (recommended for the first version); or any named address, with a second explicit switch for a non-loopback one]
- **FR-012**: The access point MUST say, at start, the address it listens on, in a line the owner can see.
- **FR-013**: Who protects the connection in transit: [NEEDS CLARIFICATION: D5 — plain HTTP, with the private network providing encryption between devices (recommended); or TLS ended by Sammy with a certificate the owner supplies]

#### Who may connect

- **FR-014**: Every HTTP request MUST carry a credential that identifies one client the owner registered. A request without one, with an unknown, malformed or revoked one, or with more than one, MUST be refused before the policy is consulted and before any provider is asked, and all these cases MUST be answered alike.
- **FR-015**: The form of the credential: [NEEDS CLARIFICATION: D2 — a token per client issued at the owner's interface (recommended); OAuth as the MCP authorization specification describes; the private network's identity; or a combination. Whether a credential expires by itself]
- **FR-016**: A credential MUST be accepted only from the request's authorization header, never from the address or the body.
- **FR-017**: The owner MUST be able to register a client, list clients and revoke a client at the owner's interface, and nowhere else. A revocation MUST take effect for the next request and MUST close that client's waiting requests.
- **FR-018**: A new credential MUST be shown once, to the owner's interface only. Where and in what form Sammy keeps what it needs to recognize it: [NEEDS CLARIFICATION: D3 — in memory only; or in a file only the owner's account can read, as a one-way hash, never the credential itself (recommended)]
- **FR-019**: A client's name MUST be chosen by the owner from a restricted set of characters, MUST be unique among registered clients, and MUST be the only thing about a client that appears in a list or a log.
- **FR-020**: The identity of an HTTP caller MUST come only from its verified credential. Nothing in a header, an argument, a tool description or a client's self-description MUST select a client, a profile or a privilege. A peer's address MUST NOT count as identity or as trust.
- **FR-021**: Comparing a presented credential with a stored one MUST NOT reveal, through how long it takes, how much of it was right.

#### Browser-borne requests

- **FR-022**: The access point MUST examine the `Origin` header of every request and MUST answer a request whose `Origin` is present and not permitted as forbidden, as the MCP transport requires. Which origins are permitted: [NEEDS CLARIFICATION: D6 — none, so every request carrying the header is refused (recommended); or a list the owner writes]
- **FR-023**: The access point MUST refuse a request whose named host is not the address it listens on or a name the owner listed for it.
- **FR-024**: The access point MUST NOT answer a browser's permission probe in a way that lets a web page send it a request.

#### Rules for remote callers, and the audit log

- **FR-025**: Calls over HTTP MUST be decided by rules that are separate from the rules for local callers. With no rule for remote callers, every HTTP call MUST be denied. A policy document that says nothing about remote callers MUST load and behave as it does today.
- **FR-026**: How remote rules are grouped: [NEEDS CLARIFICATION: D7 — one remote profile shared by all HTTP clients (recommended); or a profile per client]
- **FR-027**: What a remote rule may grant: [NEEDS CLARIFICATION: D8 — search may be allowed and a read may only be "ask" or "deny" (recommended); or no ceiling]. A policy that grants more than the answer permits MUST be refused when loaded, with a reason of its own.
- **FR-028**: The tool list an HTTP client is given MUST be exactly what its rules permit, and a call to a tool that was not listed MUST be decided by the same rules as any other.
- **FR-029**: An explicit deny MUST take precedence over any allow, and the owner's revocation MUST stop both paths, as today.
- **FR-030**: Every audit record of an HTTP call MUST say that the call was remote and name its client, and no record of a local call MUST. The form: [NEEDS CLARIFICATION: D9 — the existing caller member with a new form, record shape and version unchanged (recommended); or new members and a new format version]
- **FR-031**: Registering a client, revoking a client and refusing a credential MUST be recorded. Refused credentials MUST be recorded as a count per period, not one record each.
- **FR-032**: No audit record, diagnostic line or error MUST contain a credential or any part of one, a header value a caller chose, an address a caller chose, search text, raw arguments or message content.
- **FR-033**: If the audit record of an HTTP call cannot be written, the call MUST be denied, as for local calls.

#### Approvals, departure and deadlines

- **FR-034**: A remote call that the policy asks about MUST be put before the owner at the owner's interface exactly as a local one is, MUST show the owner that it is remote and which client asked, and MUST be answerable only there.
- **FR-035**: A remote caller MUST be treated as gone by this signal: [NEEDS CLARIFICATION: D10 — the connection that carried the request has closed or failed (recommended), which is the transport's own cancellation]. Nothing a caller sends MUST be able to make another caller's request close.
- **FR-036**: A waiting request whose remote caller has gone MUST close as spec 011 requires for a local one: it leaves the owner's list, a later `approve` or `deny` answers `not_pending`, nothing is read, and the record says `caller_gone` and `abandoned`. The departure MUST be looked for before the owner is asked, while the request waits, and once after an approval before the read.
- **FR-037**: A departure MUST be noticed within a stated bound that does not depend on the owner answering.
- **FR-038**: How long a remote request may wait for the owner: [NEEDS CLARIFICATION: D10 — the service's existing waiting time (recommended); or a separate one for remote requests]. When it ends, the request MUST close and the caller MUST be answered as denied.
- **FR-039**: The documentation MUST state what is not noticed: a caller that leaves after the last check; and a caller whose departure an intermediary hides by keeping its own connection open.
- **FR-040**: An approval MUST NOT outlive the request it was given for. No answer MUST invite the caller to collect a result later.

#### Limits

- **FR-041**: The access point MUST bound: the connections it serves at once; how long a caller may take to send a request; the size of a request; the calls one client may make in a period; the requests one client may have waiting for the owner at once and may put before the owner in a period; and repeated refused credentials. How the bounds are set: [NEEDS CLARIFICATION: D14 — fixed and compiled in (recommended); or set by the owner per client]
- **FR-042**: Each bound and its value MUST be stated in the documentation, and each MUST have a test that passes it.
- **FR-043**: Reaching any bound of the access point MUST NOT reduce what local clients can do, and the local clients' sixteen places MUST NOT be used up by HTTP callers.
- **FR-044**: A call refused by a bound MUST be answered in a way a client can tell from a denial by policy, MUST ask no provider, and MUST be counted in the audit log, not recorded one by one.

#### Protocol

- **FR-045**: Over HTTP the access point MUST answer the same methods, with the same results, errors and strictness, as the stdio path does for the same input, including the refusal of a repeated argument key.
- **FR-046**: The access point MUST meet what the Streamable HTTP transport of the served revision requires of a server: one path; the defined method only; the required request headers present and equal to the body, else refused; the defined status codes for an unknown method and an unsupported revision.
- **FR-047**: Which revisions are served: [NEEDS CLARIFICATION: D15 — 2026-07-28 only, as on the stdio path (recommended); or also an older revision that has a handshake and sessions]
- **FR-048**: The access point MUST keep no state between requests that a caller could rely on or exploit, beyond what the limits need.

#### Shape of the program and its claims

- **FR-049**: Where the listening code runs: [NEEDS CLARIFICATION: D11 — a separate command that connects to the service's local socket, so that the service holds no network code (recommended); or inside the service]
- **FR-050**: What the access point is built from: [NEEDS CLARIFICATION: D12 — no new dependency, a small strict hand-written server (recommended, with a stated fallback); one HTTP library; or the MCP SDK and a web framework]. Whatever is chosen, every new package MUST be named in the release verification's list of locked packages, with its reason.
- **FR-051**: The part of the program that holds the policy and asks the mail provider MUST decide for itself which caller and profile a call belongs to. Whatever stands between it and the network MUST NOT be able to select the local profile for an HTTP call.
- **FR-052**: SECURITY.md, the README and AGENTS.md MUST be reworded so that every statement about listening, connecting and stored secrets is true after this feature. The wording: [NEEDS CLARIFICATION: D13 — a claim per program (recommended); or one claim for the whole program]
- **FR-053**: The release verification MUST be changed with the claim: its source scan MUST allow network names only where the answer to D11 puts them and MUST still fail anywhere else, and on any name that connects outward or resolves a host name; its runtime checks MUST show no network socket with HTTP access off, exactly one listener at the given address with it on, and no outward connection to a network address in either case. Issue #101's trace MUST be defined to the same assertions.
- **FR-054**: The documentation MUST say which callers the feature serves and which it does not, including that an agent hosted in a vendor's data centre is not served by an access point reachable only on the owner's machine or private network.
- **FR-055**: If any answer makes the constitution's sentence about a public listening port read wrongly, the constitution MUST be amended in the same pull request, by the maintainer's approval, and not left contradicted.

#### Tests and evidence

- **FR-056**: Every requirement FR-004, FR-006, FR-014 to FR-036 and FR-041 to FR-044 MUST have an automated test, including each refusal. That nothing was read MUST be shown by the provider's own count.
- **FR-057**: All tests MUST use synthetic data and loopback addresses only. No test MUST need a real agent, a private network, a second machine or a credential that exists outside the test.
- **FR-058**: A test MUST send every committed search and read case over both paths and compare the answers (parity), reusing the fixtures of the stdio path.
- **FR-059**: A hand-written hostile client MUST be part of the tests: malformed requests, oversized and never-ending requests, headers that disagree with the body, forged identity headers, browser headers, and attempts to approve, revoke or register.
- **FR-060**: It MUST be shown that the new checks can fail: for the credential check, the browser check, the remote default-deny, the departure check and each release-verification row, removing it in a scratch copy makes a named test fail. Each breakage is observed, reverted and recorded.
- **FR-061**: No existing test MUST be skipped, disabled or weakened. A test that asserts a sentence this feature makes untrue MUST be changed to assert the new one, and the change recorded.
- **FR-062**: Results MUST be reported as observed, documented or untested, per platform. Nothing about a real agent product or a real private network MUST be reported as observed. The verification record MUST carry the numbered manual steps of User Story 8, each marked "not observed".
- **FR-063**: Work left out MUST be a tracked issue, never a note in the code. Issues #102, #90, #9, #36, #53, #106, #107 and #101 MUST be told what this feature settles and what it leaves. `CHANGELOG.md` MUST NOT be edited.

### Key Entities

- **HTTP access point**: the opt-in way in over HTTP on the owner's device. It is not a gateway and relays to no other machine.
- **Client**: one agent, or program acting for one, that the owner registered. It has a name the owner chose and a credential.
- **Credential**: what a client presents on every request to be recognized. Its form is decision D2.
- **Client record**: what Sammy keeps to recognize a credential and to list clients: the name, when it was registered, and a form of the credential from which the credential cannot be recovered (D3).
- **Remote caller**: a caller verified by its credential at the access point. It is a different origin from a local caller and is never given the local profile.
- **Remote profile**: the rules that apply to remote callers. Empty means deny (D7, D8).
- **Remote audit record**: an audit record that says the call was remote and names its client (D9).
- **Waiting request**: as in spec 011; for a remote caller, its presence is that of the HTTP request that asked (D10).
- **Limit**: a bound of the access point, with a stated value, separate from the local clients' bounds (D14).
- **Forwarder**: a feature of a private network product that passes connections from the owner's other devices to a loopback port. It is not part of Sammy.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner can go from a running service to a remote client's first successful search in at most three actions at the device: turn HTTP access on, register the client, and give the agent the address and credential.
- **SC-002**: For every committed search and read case of the synthetic store (spec 009's record counts 23 search cases and 15 read cases), the answer over HTTP equals the answer over stdio under equivalent rules: 100 % of cases.
- **SC-003**: Of the refused kinds of request in User Story 2 (no credential, unknown, malformed, revoked, in the address, doubled, browser-borne, foreign host), every one is refused and the mail provider's call count stays at zero: 100 %, each by its own test.
- **SC-004**: With no rule for remote callers, 100 % of HTTP calls are denied and none reaches a provider.
- **SC-005**: A remote caller's departure closes its waiting request within 1 second without any action by the owner, and in at least 200 repetitions of approval raced with departure no message is read in any repetition where the departure was noticed before the last check.
- **SC-006**: A revoked client's next request is refused, and its waiting requests close, within 1 second of the revocation.
- **SC-007**: While the access point is held at each of its limits by a hostile client, a local client's search through `sammy bridge` still succeeds, in every trial.
- **SC-008**: A caller that asks and leaves repeatedly over HTTP cannot put more than the stated number of requests per minute before the owner; the number is stated and a test holds it.
- **SC-009**: With HTTP access off, the release verification observes no network socket in any of Sammy's processes; with it on, exactly one listener at the address given and no outward network connection.
- **SC-010**: Every deliberate breakage of FR-060 makes its named test fail.
- **SC-011**: A search of the audit file, diagnostics and test output after the whole suite finds no credential, no part of one, and none of the seeded synthetic secrets.
- **SC-012**: Every sentence in SECURITY.md, the README and AGENTS.md about listening, connecting and stored secrets is backed by a named check, or is marked as documented or unverified.
- **SC-013**: No document says that a real agent product, a real private network or a second device was observed to work; the manual checklist has every step marked "not observed" until a person records otherwise.
- **SC-014**: The whole gate passes on every supported platform: format, lint, tests, the check on the minimum toolchain, and the release verification on the commit that holds the change.

## Assumptions

- The maintainer's direction in issue #102 stands: stdio stays the default; HTTP is opt-in; no relay that Sammy defines; a private network such as Tailscale is how another device reaches the laptop; Unix first.
- The sixteen decisions D1 to D16 are the maintainer's. Where a requirement above states a recommended answer inside its marker, that is a recommendation and not a decision. No plan is written until they are answered.
- The served MCP revision is 2026-07-28 unless D15 says otherwise. In that revision each HTTP request stands alone, with no session, and closing the response is the cancellation (research R-M3, R-M6).
- No real MCP client has been run against Sammy (#51). Which agents speak the served revision, accept a fixed credential, send browser headers or reuse connections is unverified. The maintainer's intended agent should be tried against a stand-in before the plan is final; a finding there can reopen D2, D12 and D15.
- An agent hosted in a vendor's data centre is not on the owner's private network (inferred; research R-T). Serving it is outside the recommended first version and would be a later specification.
- A private network product's forwarder, where the owner uses one, runs on the owner's device under the owner's control and is trusted as the host is. What it does with disconnects and headers is unverified.
- Other processes of the owner's account can already do everything Sammy guards (SECURITY.md, "An agent with its own access"). This feature does not change that and does not claim to.
- Spec 011's behaviour for a departed caller, and its stated residual window, are the baseline and are unchanged for local callers.
- The mail providers are unchanged. Apple Mail and classic Outlook stay unverified natively; nothing here observes them.
- Windows serving stays parked (#48). The access point reports unsupported there.
- No Mac, second device, private network or real agent is available to this project's environment. CI on macOS is the only observation off Linux, on loopback.
- `CHANGELOG.md` is written by release-please from the pull request's title and is not edited.

## Out of Scope

- The relay ("gateway") design of spec 009 and its open questions (#8, #92, #95, #96). They stay parked.
- A public address, a tunnel or a relay provided by Sammy; discovery of the access point by other machines.
- Hosted agent products, unless D1 is answered B, in which case a further specification is needed first.
- OAuth, TLS ended by Sammy, a non-loopback listening address, a profile per client, the private network's identity as a condition, older MCP revisions, change notifications over a long-lived stream, and credential expiry: each is a deferred option named in the decisions document, to be tracked as an issue if not chosen.
- Applying the new limits to local clients (#36, #53, #107 for the local path) and cancelling a waiting request over stdio (#106).
- Any new tool or operation; send, delete and attachment tools; a shell or script tool.
- Serving on Windows (#48); native verification of Apple Mail or Outlook.
- Rotating, signing or otherwise hardening the audit log (#57 and related).
