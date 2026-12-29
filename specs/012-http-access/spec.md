# Feature Specification: HTTP Access

**Feature Branch**: `012-http-access`

**Created**: 2026-12-28

**Status**: Clarified on 2026-12-28; the maintainer answered decisions D1 to D16 ([decisions-for-maintainer.md](./decisions-for-maintainer.md)). Ready for planning. Nothing is built.

**Input**: The maintainer's direction of 2026-12-27, recorded in issue #102: "Local MCP clients keep using stdio through `sammy bridge`; that stays the default. Beyond that, Sammy should also be reachable over HTTP, so that an agent that is not a child process of a local client can be pointed at a URL and use the resources of the owner's computer through Sammy. Reaching the laptop from outside its local network is expected to come from a private network such as Tailscale, not from a relay that Sammy defines."

## Overview

Sammy today has one way in. An agent's MCP client starts `sammy bridge`, which copies bytes to a
service the owner started (`sammy serve`) over a socket only the owner's account can open. An
agent that cannot start a program on the owner's computer has no way in at all.

This feature adds a second, **opt-in** way in: an **HTTP access point** on the owner's computer.
The owner starts it, gives one agent an address and a credential, and that agent can then use
the same two tools, `mail.search` and `mail.read`, under rules the owner writes for remote
callers. The service on the device still decides every call. Until the owner writes a rule for
remote callers, every remote call is denied. A remote read is put before the owner at the device
when the owner's rule says "ask"; the owner may instead write a rule that allows it outright
(decision D8).

The HTTP access point is provided by **a separate program** (called "the HTTP program" in this
document; its name is chosen in the plan). It is built on the official MCP SDK. The service,
`sammy serve`, stays as it is: it opens no network socket and keeps its small list of
dependencies (decisions D11 and D12).

Sammy defines no relay. An agent on another of the owner's devices reaches the access point
through a private network that the owner already runs. The relay prototype of spec 009
(`experiments/remote/`, its "gateway") is parked and is not part of this feature. The access
point is never called a gateway.

The direction left sixteen choices open. They are laid out, with options and costs, in
[decisions-for-maintainer.md](./decisions-for-maintainer.md) (D1 to D16). The maintainer answered
them on 2026-12-28; the answers are recorded under [Clarifications](#clarifications) and folded
into the requirements below. Two answers differ from what the draft recommended: a remote read
may be allowed without asking if the owner writes that rule (D8), and the HTTP access point is
built on the official MCP SDK in a separate program (D12, D11). The second means that two MCP
implementations exist side by side, the hand-written one for stdio and the SDK for HTTP. The
section "Parity between the two paths" exists because of that.

What the feature delivers:

1. **A way in over HTTP that is off unless the owner turns it on**, speaking MCP's Streamable
   HTTP transport, and never listening on every network interface.
2. **A credential for each client**, which the owner issues, lists and revokes at the owner's
   interface. No credential, no answer.
3. **Rules for remote callers that are separate from the local rules** and deny everything until
   the owner writes otherwise, and an audit log that tells remote calls from local ones.
4. **Approval at the device only**, and a waiting request that closes when its remote caller
   gives up.
5. **The same answers on both paths.** What the stdio path serves, the HTTP path serves with the
   same permitted fields; what the stdio path refuses, the HTTP path refuses before any mail
   provider is asked.
6. **A refusal of browser-borne requests**, as the MCP transport requires.
7. **Limits** so that a remote caller cannot bury the owner's console or shut local clients out.
8. **Honest claims.** SECURITY.md's "makes no network connection" and "stores no credentials"
   are replaced by statements that are true afterwards, and the release verification is changed
   so that it can fail on them.
9. **An honest statement of who is not served.** An agent that runs in a vendor's data centre is
   not on the owner's private network and cannot reach an access point that is only reachable
   there (research R-T). The maintainer accepted this for the first version (D1).

**What can and cannot be shown.** Everything required here is shown with the synthetic mail
store, on loopback addresses, on Linux in this project's environment and on macOS through CI.
Nothing about a real agent product, a real private network or a second device can be observed
in this project's environment. Those stay **not observed**, with exact steps for a person to
run.

Not in this feature: the relay of spec 009 (#95, #96); hosted agent products; a public address
or any relay that Sammy defines; OAuth; TLS inside Sammy; a listening address other than
loopback; serving on Windows (#48); any new tool; send, delete, attachment, shell or script
tools; a cloud fallback; approval by any route but the owner's interface.

Its readers are the maintainer, who answered the decisions and accepts what each leaves open,
and an owner who wants to know what turning this on exposes.

## Clarifications

### Session 2026-12-28

The questions are those of [decisions-for-maintainer.md](./decisions-for-maintainer.md). Where
the maintainer gave words of their own they are quoted. "Package accepted" means the maintainer
accepted the recommended first version as a whole for that question, without separate words.

- Q (D1): Which agents is the first version for? → A: Option A. Agents on the owner's own machines and private network. Hosted agent products, which call from a vendor's cloud, are out of this version. Noted consequence: a cloud-hosted agent is not served directly.
- Q (D2): How does a caller prove who it is? → A: Option A, package accepted. A token per client, issued, listed and revoked through `sammy owner`. No expiry in the first version. The private network's identity alone is refused.
- Q (D3): Where are client tokens kept? → A: Option B, package accepted. A file only the owner's account can read, holding a one-way hash of each token and never the token.
- Q (D4): Where does it listen? → A: Option A, package accepted. Loopback only in the first version. A private network's own forwarder (for example `tailscale serve`) brings the owner's other devices in.
- Q (D5): Who encrypts the connection? → A: Option A, package accepted. Plain HTTP; the private network encrypts between devices.
- Q (D6): What about requests from a web browser? → A: Option A, package accepted. Every request that carries an `Origin` header is refused; the `Host` header is checked.
- Q (D7): What rules apply to HTTP clients? → A: Option A, package accepted. One `remote` profile shared by all HTTP clients, empty by default.
- Q (D8): May a remote read be allowed without asking? → A: **Not the recommended ceiling.** The maintainer's words: "we should allow a user to define access rules that would permit it, but not by default". So the engine has no ceiling for remote rules; the `remote` profile is empty by default; an owner may write a rule that allows a remote `mail.read` outright.
- Q (D9): How does the audit log mark these calls? → A: Option A, package accepted. The existing caller field names remote calls and their client; the format version stays 1.
- Q (D10): When has a remote caller gone, and how long may a request wait? → A: Option A, package accepted. A waiting request closes when its HTTP connection closes; the existing approval wait applies.
- Q (D11): One process or two? → A: Option C, as a consequence of D12. The HTTP access point is a separate program with its own dependencies, so that `sammy serve` and `crates/sammy-core` keep their small dependency list and `sammy serve` keeps "makes no network connection". How it is packaged is a plan question (see FR-049).
- Q (D12): How much new code from outside? → A: "library", and specifically the official MCP SDK (`rmcp`, with `axum` and `tokio`). The maintainer chose this over an HTTP library with Sammy's own MCP code after being told the costs: about 200 locked packages; Rust 1.89 against the product's 1.85; and two MCP implementations side by side, which spec 009's prototype showed can disagree (a repeated argument key refused over stdio but served through the SDK path, issue #27). This differs from the draft's recommendation (no new dependency).
- Q (D13): What does SECURITY.md say afterwards? → A: Option A, package accepted. A claim per program: `sammy serve` still makes no network connection; the HTTP program listens only where told and connects nowhere.
- Q (D14): What limits stop abuse? → A: Option A, package accepted. Fixed limits, compiled in, separate from the local clients' limits.
- Q (D15): Which MCP revisions? → A: "latest for now". Only 2026-07-28.
- Q (D16): What is in the first version? → A: The recommended slice with the changes above (D8, D11, D12). Unix only (macOS, Linux); off unless started; stdio untouched.

Consequences the answers have for one another, recorded so that the plan does not rediscover them:

- D8 with D2: a token does not expire, and a remote rule may allow a read without asking. Together they mean that whoever holds a copy of a token for a client can read every message such a rule covers, with nobody asked, until the owner revokes the client. This follows from the two answers and is not softened anywhere; FR-027a requires the documentation to say it.
- D12 with D15: the SDK knows older MCP revisions (decision 03 lists five). "Latest only" therefore has to be enforced and tested on the HTTP path; it does not follow from using the SDK (FR-047).
- D12 with D6, D10 and D14: the SDK and the web framework have behaviour of their own for `Host`, `Origin`, closed connections and request sizes. None of it was read or run for this specification. Every such requirement here is Sammy's to meet and to test, whatever the SDK does by default (FR-071).
- D12 with D13: a source scan of the HTTP program's own files says nothing about some 200 packages beneath it. "Connects nowhere" for the HTTP program rests on what the running program is observed to do (FR-053).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Give one agent an address and a credential (Priority: P1)

The owner runs an agent that cannot start a local program. The owner turns HTTP access on,
registers the agent as a client, and gives it the address and the credential. The agent lists
the tools it may use and searches the mail.

**Why this priority**: it is the feature. Without it nothing else here matters.

**Independent Test**: start the service with the synthetic store and a policy that allows remote
search; turn HTTP access on at a loopback address; register a client at the owner's interface;
send MCP requests over HTTP with that credential; compare the answers with those the same
requests get through `sammy bridge` under equivalent rules, including the requests that the
stdio path refuses.

**Acceptance Scenarios**:

1. **Given** HTTP access is on and a client is registered, **When** the client asks which tools exist, **Then** it is told exactly the tools its rules permit, and no other.
2. **Given** a policy that allows remote search of the synthetic inbox, **When** the client searches, **Then** it receives the same permitted fields, in the same form, as a local client receives for the same search under the same rule.
3. **Given** every committed search and read case of the synthetic store, **When** each is sent over stdio and over HTTP under equivalent rules, **Then** the two answers are the same in every case.
4. **Given** HTTP access has not been turned on, **When** anything tries to connect to any network address of the computer for Sammy, **Then** nothing is listening.
5. **Given** HTTP access is on, **When** a local client uses `sammy bridge`, **Then** it works exactly as before.
6. **Given** every kind of request that the stdio path refuses (the table under "Parity between the two paths"), **When** each is sent over HTTP with a valid credential under rules that would allow a well-formed call, **Then** each is refused, and the mail provider's own count shows it was not asked.
7. **Given** a search whose arguments name `mailbox` twice with different values, **When** it is sent over HTTP, **Then** it is answered `invalid_request` as over stdio, and neither value is used.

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
7. **Given** an attempt to turn HTTP access on at an address that means "every interface", or at any address that is not a loopback address, **When** the access point starts, **Then** it refuses to start and says why.

---

### User Story 3 - A remote agent gets less, and the log says so (Priority: P1)

The owner wants a remote agent to have fewer rights than a local one, and wants to see
afterwards which calls came over HTTP and from which client.

**Why this priority**: it is the owner's control over the new way in (#90). Without it, turning
HTTP on would hand a remote agent everything a local one has. The owner decides how much a remote
agent gets; the engine sets no ceiling of its own (D8), so the default (nothing) and the
separation of the two sets of rules carry the weight.

**Independent Test**: load a policy with local rules and remote rules that differ; make the same
calls locally and over HTTP; compare decisions; read the audit file.

**Acceptance Scenarios**:

1. **Given** a policy with no rule for remote callers, **When** a registered client calls any tool, **Then** the call is denied and no provider is asked.
2. **Given** a policy that allows a search locally and denies it remotely, **When** the search is made both ways, **Then** it is served locally and denied over HTTP.
3. **Given** calls made locally and over HTTP, **When** the audit file is read, **Then** every record of an HTTP call is marked as remote and names its client, and no record of a local call is.
4. **Given** a policy whose remote rules say "ask" for a read, **When** a registered client reads, **Then** the owner is asked at the device and nothing is read until the owner approves.
5. **Given** a policy whose remote rules allow a read outright, **When** it is loaded, **Then** it loads; **When** a registered client then reads a message the rule covers, **Then** the body is served without the owner being asked, and the record says it was served to that remote client.
6. **Given** a policy that allows a read locally and has no remote rule for it, **When** a registered client reads over HTTP, **Then** it is denied: a local rule never serves a remote caller, and a remote rule never serves a local one.
7. **Given** the documentation of the policy file and SECURITY.md, **When** they are read, **Then** they say in plain words what a remote rule that allows a read means: the message is sent to whoever holds that client's token, with nobody asked.
8. **Given** a remote rule and a local rule, **When** the owner revokes, **Then** neither path is served, as today.

---

### User Story 4 - The owner approves at the device; a caller that gives up is forgotten (Priority: P2)

A remote agent asks to read a message under a rule that says "ask". The owner is asked at the
device, as for a local agent. If the agent gives up before the owner answers, the request
disappears.

**Why this priority**: it carries spec 011's rule ("work must not outlive whoever asked for it")
to the new way in. Unless the owner has written a rule that allows remote reads outright, it is
the only path by which a body can leave the device remotely.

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

1. **Given** SECURITY.md after this feature, **When** it is read, **Then** it says, program by program, where Sammy can listen, that nothing in Sammy connects to another machine, what secret Sammy keeps and in what form, who is and is not protected against over HTTP, and that the HTTP program is built on outside packages that the service is not.
2. **Given** the release verification, **When** it runs with the HTTP program not started, **Then** it shows that nothing listens on a network address and that `sammy serve` and `sammy bridge` hold no network socket.
3. **Given** the release verification, **When** it runs with the HTTP program started, **Then** it shows one listener at the loopback address given, no connection made outward to a network address by any of Sammy's programs, and still no network socket in `sammy serve`.
4. **Given** each new check, **When** the property it guards is broken in a scratch copy, **Then** the check fails, and the breakage is reverted and recorded.
5. **Given** the README, **When** it is read, **Then** it says plainly that an agent hosted in a vendor's data centre cannot reach an access point that is reachable only on the owner's machine or private network.
6. **Given** the dependency lists, **When** they are read after this feature, **Then** `sammy serve`, `sammy bridge`, `sammy owner` and `crates/sammy-core` depend on nothing they did not depend on before, and a check fails if that changes.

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

- The HTTP program is running and the service is not, or the service stops: every request is answered as unavailable; nothing is cached or answered from memory, including the tool list; local use is unaffected when the service returns.
- The HTTP program stops or crashes: the service, the owner's interface and local clients carry on; requests that were waiting for the owner through it close as `caller_gone`.
- A request names a method this revision does not have, an older protocol revision, or the older opening handshake (`initialize`), even though the SDK knows those revisions: it is refused, and nothing is served.
- The SDK would answer something by itself that the stdio path refuses (decision 03 observed it answering `ping` over stdio): over HTTP it is refused as on the stdio path, or it is a listed difference under FR-067.
- A request body is valid JSON that the SDK's own parser would accept after silently keeping one of two repeated members: it is refused; the service never sees a repaired form.
- A program of the owner's account connects to the service the way the HTTP program does, without a valid client credential: it is served nothing as a remote caller.
- A request's headers and body disagree about the method or the tool: refused, as the transport requires.
- A request uses any HTTP method but the one the transport defines: refused.
- A request carries two credentials, or one in an unexpected form: refused as if it had none.
- A client reuses a connection, or sends a second request on it while its first waits for the owner: a request's caller is gone when the connection that carried that request closes or fails while its answer is pending (D10). A connection that stays open after an answer says nothing about any later request. Whether the HTTP program reuses connections at all is the plan's choice; if it does, a test covers this case, and if it does not, a test shows the connection is closed after each answer.
- A client is revoked and a new client is registered under the same name: the old credential stays refused; the audit log can tell the two apart or says that it cannot.
- A forwarder stands between the remote caller and the access point and keeps its connection open after the caller left: the departure is not seen; the waiting time is the bound. This is a stated limit.
- A caller leaves after the last check that follows an approval: the message is read once and recorded as served, as spec 011 documents for local callers.
- The file that holds client records cannot be read, or is readable by another account: no client is accepted, and the owner is told; nothing falls back to "allow". If it can be read but not written (amended 2026-12-29, maintainer: "keep clients working"): the clients already registered keep working, no new one is registered, and a revoked one is stopped at once.
- A remote rule allows a read outright and the client's token has been copied by someone else: the read is served, as the rule says. Sammy cannot tell the two holders apart. Revoking the client is the remedy; the documentation says so (FR-027a).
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
- **FR-005**: The policy core (`crates/sammy-core`) MUST stay free of any dependency and of any knowledge of HTTP, MCP, an operating system, or any model or agent runtime. Sammy's own code, in every program including the HTTP program, MUST contain no `unsafe`. The packages the HTTP program depends on are not Sammy's code and are not covered by that rule; what is known of their `unsafe` MUST be stated in the verification record and not claimed absent (see FR-050).
- **FR-006**: Nothing received over HTTP MUST be able to approve a request, revoke, reload the policy, register or revoke a client, or change any setting.
- **FR-007**: No program of Sammy MUST make any connection to another machine, and none MUST define, start or require a relay. The only connection the HTTP program makes MUST be to the service on the same device, over a channel only the owner's account can open. No cloud fallback is added.
- **FR-008**: Platform-specific code MUST stay behind target configuration, every supported platform MUST keep building, and on a platform without the served path the access point MUST report unsupported.
- **FR-009**: The first version serves agents that run on the owner's own computer, or on another of the owner's devices that reaches the computer through the owner's private network (D1). It does not serve a hosted agent product that calls from a vendor's machines. The first version is the recommended slice of decision D16 with the maintainer's changes (D8, D11, D12): macOS and Linux; off unless started; the stdio path untouched. Everything named under "Out of Scope" as deferred MUST be a tracked issue (FR-063).

#### Where it listens

- **FR-010**: The access point MUST listen only at an address and port the owner gives when turning it on. It MUST refuse to start at an address that means every interface.
- **FR-011**: The access point MUST accept only a loopback address (D4). Given any other address, including an address of the owner's private network, it MUST refuse to start and say why. The owner's other devices reach it through a forwarder that the owner's private network product provides and the owner runs; Sammy provides none.
- **FR-012**: The access point MUST say, at start, the address it listens on, in a line the owner can see.
- **FR-013**: The access point MUST speak plain HTTP and MUST NOT handle certificates or keys for encryption (D5). Encryption between the owner's devices is the private network's. The documentation MUST say that the credential and the mail fields travel unencrypted on the loopback interface of the device, and that Sammy relies on the private network for everything beyond it.

#### Who may connect

- **FR-014**: Every HTTP request MUST carry a credential that identifies one client the owner registered. A request without one, with an unknown, malformed or revoked one, or with more than one, MUST be refused before the policy is consulted and before any provider is asked, and all these cases MUST be answered alike.
- **FR-015**: The credential MUST be a token: a long random secret that Sammy generates, one per client, when the owner registers the client at the owner's interface (D2). A token MUST NOT expire by itself in the first version; it ends when the owner revokes the client. The identity a private network or a forwarder states for a connection MUST NOT be accepted in place of a token and MUST NOT be read at all. The documentation MUST say that this is not the OAuth-based authorization the MCP specification says HTTP servers should follow, and that an agent able to sign in only that way cannot connect.
- **FR-016**: A credential MUST be accepted only from the request's authorization header, never from the address or the body.
- **FR-017**: The owner MUST be able to register a client, list clients and revoke a client at the owner's interface, and nowhere else. A revocation MUST take effect for the next request and MUST close that client's waiting requests.
- **FR-018**: A new credential MUST be shown once, to the owner's interface only. Sammy MUST keep, in a file only the owner's account can read, each client's name, when it was registered, and a one-way hash of its token (D3). The token itself MUST NOT be written to any file, log or diagnostic by Sammy. Client records MUST survive a restart of the service. If the file cannot be read, or is open to another account, no client MUST be accepted. If it can be read but not written, the clients already registered MUST keep working, no new client MUST be registered, and a revoked client MUST be stopped at once (amended 2026-12-29, maintainer: "keep clients working").
- **FR-019**: A client's name MUST be chosen by the owner from a restricted set of characters, MUST be unique among registered clients, and MUST be the only thing about a client that appears in a list or a log.
- **FR-020**: The identity of an HTTP caller MUST come only from its verified credential. Nothing in a header, an argument, a tool description or a client's self-description MUST select a client, a profile or a privilege. A peer's address MUST NOT count as identity or as trust.
- **FR-021**: Comparing a presented credential with a stored one MUST NOT reveal, through how long it takes, how much of it was right.

#### Browser-borne requests

- **FR-022**: The access point MUST examine the `Origin` header of every request and MUST answer a request whose `Origin` is present and not permitted as forbidden, as the MCP transport requires. No origin is permitted in the first version: every request that carries an `Origin` header MUST be refused, whatever its value and whatever its credential (D6).
- **FR-023**: The access point MUST refuse a request whose named host is not the address it listens on or a name the owner listed for it.
- **FR-024**: The access point MUST NOT answer a browser's permission probe in a way that lets a web page send it a request.

#### Rules for remote callers, and the audit log

- **FR-025**: Calls over HTTP MUST be decided by rules that are separate from the rules for local callers. With no rule for remote callers, every HTTP call MUST be denied. A policy document that says nothing about remote callers MUST load and behave as it does today.
- **FR-026**: There MUST be exactly one set of remote rules, the `remote` profile, shared by every HTTP client (D7). It MUST be empty unless the owner writes rules into it. A rule of the `local` profile MUST NOT decide a remote call, and a rule of the `remote` profile MUST NOT decide a local one; each direction MUST have a test.
- **FR-027**: The engine MUST NOT limit what a rule of the `remote` profile may say beyond what it limits for the `local` profile (D8: "we should allow a user to define access rules that would permit it, but not by default"). In particular a remote rule MAY allow `mail.read` outright, and a policy that does so MUST load. A read under such a rule MUST be served without asking the owner and MUST be recorded as served to that remote client. Nothing but a rule the owner wrote in the `remote` profile MUST be able to produce that result: not a default, not a local rule, not an option at start, not anything a caller sends.
- **FR-027a**: (Documentation; no new confirmation step is added.) The documentation of the policy file, the README section on HTTP access and SECURITY.md MUST each say, in plain words: that the `remote` profile is empty and denies everything until the owner writes a rule; that "ask" keeps the owner in the decision for each read; that "allow" for `mail.read` in the `remote` profile sends message bodies to whoever presents that client's token, with nobody asked and nothing shown at the device; that a token does not expire (amended for issue #116: unless the owner asks when adding the client); and that revoking the client is how to stop it. Any example policy shipped with Sammy MUST use "ask" or "deny" for remote reads. Loading or reloading such a policy MUST behave as loading any other valid policy does today.
- **FR-028**: The tool list an HTTP client is given MUST be exactly what its rules permit, and a call to a tool that was not listed MUST be decided by the same rules as any other.
- **FR-029**: An explicit deny MUST take precedence over any allow, and the owner's revocation MUST stop both paths, as today.
- **FR-030**: Every audit record of an HTTP call MUST say that the call was remote and name its client, and no record of a local call MUST. The existing caller member MUST carry this, in a form that begins differently from a local caller's and contains the client's name; the record's members and its format version (1) MUST NOT change (D9). Because a client's name is restricted to characters the owner chose from a fixed set (FR-019), nothing a caller wrote enters the record.
- **FR-031**: Registering a client, revoking a client and refusing a credential MUST be recorded. Refused credentials MUST be recorded as a count per period, not one record each.
- **FR-032**: No audit record, diagnostic line or error MUST contain a credential or any part of one, a header value a caller chose, an address a caller chose, search text, raw arguments or message content.
- **FR-033**: If the audit record of an HTTP call cannot be written, the call MUST be denied, as for local calls.

#### Approvals, departure and deadlines

- **FR-034**: A remote call that the policy asks about MUST be put before the owner at the owner's interface exactly as a local one is, MUST show the owner that it is remote and which client asked, and MUST be answerable only there.
- **FR-035**: A remote caller MUST be treated as gone when the HTTP connection that carried its request has closed or failed while the answer is pending, which is the transport's own cancellation (D10). The signal MUST reach the service, not stop at the HTTP program: the service is what closes the waiting request. Nothing a caller sends MUST be able to make another caller's request close.
- **FR-036**: A waiting request whose remote caller has gone MUST close as spec 011 requires for a local one: it leaves the owner's list, a later `approve` or `deny` answers `not_pending`, nothing is read, and the record says `caller_gone` and `abandoned`. The departure MUST be looked for before the owner is asked, while the request waits, and once after an approval before the read.
- **FR-037**: A departure MUST be noticed within a stated bound that does not depend on the owner answering.
- **FR-038**: A remote request MUST wait for the owner no longer than the service's existing waiting time, the same one local requests have; there is no separate setting (D10). When it ends, the request MUST close and the caller MUST be answered as denied. The HTTP program MUST NOT end a waiting request earlier by a time limit of its own or of the SDK's, other than the limits of FR-041 on sending a request.
- **FR-039**: The documentation MUST state what is not noticed: a caller that leaves after the last check; and a caller whose departure an intermediary hides by keeping its own connection open.
- **FR-040**: An approval MUST NOT outlive the request it was given for. No answer MUST invite the caller to collect a result later.

#### Limits

- **FR-041**: The access point MUST bound: the connections it serves at once; how long a caller may take to send a request; the size of a request; the calls one client may make in a period; the requests one client may have waiting for the owner at once and may put before the owner in a period; and repeated refused credentials. The bounds MUST be fixed, compiled in, and the same for every client (D14); no option, policy content or request MUST change them. A remote rule that allows a call outright does not put it before the owner, so for such calls the bound on calls per client in a period is the only bound; the documentation MUST say so.
- **FR-042**: Each bound and its value MUST be stated in the documentation, and each MUST have a test that passes it.
- **FR-043**: Reaching any bound of the access point MUST NOT reduce what local clients can do, and the local clients' sixteen places MUST NOT be used up by HTTP callers.
- **FR-044**: A call refused by a bound MUST be answered in a way a client can tell from a denial by policy, MUST ask no provider, and MUST be counted in the audit log, not recorded one by one.

#### Protocol

- **FR-045**: Over HTTP the access point MUST answer the same methods as the stdio path (`server/discover`, `tools/list`, `tools/call`) and no other, with the same results and the same strictness for the same input. The details are the requirements FR-064 to FR-071 under "Parity between the two paths".
- **FR-046**: The access point MUST meet what the Streamable HTTP transport of the served revision requires of a server: one path; the defined method only; the required request headers present and equal to the body, else refused; the defined status codes for an unknown method and an unsupported revision.
- **FR-047**: Only MCP revision 2026-07-28 MUST be served, as on the stdio path (D15: "latest for now"). A request that names any other revision, and the older opening handshake (`initialize`), MUST be refused as an unsupported revision and nothing MUST be served, although the SDK knows older revisions. No session MUST be created and no session identifier issued or honoured. Each MUST have a test over HTTP.
- **FR-048**: The access point MUST keep no state between requests that a caller could rely on or exploit, beyond what the limits need.

#### Shape of the program and its claims

- **FR-049**: The HTTP access point MUST be a separate program from `sammy serve`, `sammy bridge` and `sammy owner`, with its own list of dependencies (D11, option C). No package it needs MUST become a dependency of those programs or of `crates/sammy-core`, and a check MUST fail if one does. Starting the HTTP program MUST be the owner's explicit action; nothing MUST start it for the owner. **Left to the plan, with these constraints:** whether it is a member of the product's workspace or a workspace of its own (as `experiments/remote` is); its name; how it is released and installed. Whatever is chosen: the product's programs MUST still build and pass their check on Rust 1.85 with their present lock file content; the HTTP program MUST declare its own minimum Rust (the prototype needed 1.89; to be measured again) and CI MUST build and test it on that version and on every supported platform; its lock file MUST be committed and its builds MUST use `--locked`; it MUST NOT live under `experiments/`, because it is part of the product once released.
- **FR-050**: The HTTP access point MUST be built on the official MCP SDK for Rust (`rmcp`) with the `axum` web framework and the `tokio` runtime (D12), each pinned to an exact version in the lock file, with only the features the server needs. The cost the maintainer accepted MUST be recorded as measured, not as estimated: the number of locked packages of the HTTP program's own build (the prototype's workspace locks 203, which includes parts this feature does not need; a server-only count has not been made); each direct dependency with its reason; every package's name, version and licence; the result of an advisory check on the lock file; and what is known about `unsafe` and about logging in the SDK and its dependencies, with what was not audited said to be not audited (#32). Automated dependency updates and the pull-request dependency review MUST cover the HTTP program's lock file.
- **FR-051**: The service, which holds the policy and asks the mail provider, MUST decide for itself which caller and profile a call belongs to. The requirements for how the HTTP program hands a request to the service are FR-072 to FR-076.
- **FR-052**: SECURITY.md, the README and AGENTS.md MUST be reworded so that every statement about listening, connecting and stored secrets is true after this feature. The claim MUST be made program by program (D13): `sammy serve`, `sammy bridge` and `sammy owner` open no network socket and make no network connection; the HTTP program runs only if the owner starts it, listens only at the loopback address and port given, and connects to nothing but the service on the same device; no part of Sammy connects to another machine. "Sammy stores no credentials" MUST be replaced by what is true: Sammy holds no password, token or key for any mail account; it keeps a one-way hash of each client token in a file only the owner's account can read. "Telling clients or agents apart" MUST say that local clients still share one profile and that HTTP clients are told apart by their tokens. The documents MUST also say that the HTTP program is built on outside packages (with their count) and that the service is not.
- **FR-053**: The release verification MUST be changed with the claim: its source scan MUST hold every source of `sammy serve`, `sammy bridge`, `sammy owner` and the crates they use to today's rule, unchanged; it MUST allow network names only in the HTTP program's own sources, and MUST still fail there on any name that connects outward or resolves a host name. Because the scan cannot see into the packages beneath the HTTP program, the claim about that program MUST rest on runtime checks: no network socket in any of Sammy's processes with the HTTP program not started; with it started, exactly one listening network socket, in the HTTP program, at the loopback address given, none in the service, and no outward connection to a network address by any process, observed while requests are served and refused. A new row MUST show that the HTTP program refuses to start at a non-loopback or wildcard address. A new row MUST fail if the product's programs gain a dependency (FR-049). Issue #101's trace MUST be defined to the same assertions.
- **FR-054**: The documentation MUST say which callers the feature serves and which it does not, including that an agent hosted in a vendor's data centre is not served by an access point reachable only on the owner's machine or private network.
- **FR-055**: The constitution's sentence "the device MUST NOT need a public listening port" stays true under the answers: the listener is opt-in, is on a loopback address only, and is not needed for local use. The pull request MUST say so, and MUST NOT amend the constitution. If the plan finds that any answer contradicts the constitution after all, the plan MUST stop and put the amendment to the maintainer; it MUST NOT leave the constitution contradicted.

#### Parity between the two paths

Two MCP implementations will exist: the hand-written one that answers the stdio path, and the SDK that answers HTTP. Spec 009's prototype showed that they can decide the same input differently (#27). These requirements keep the stdio path's strictness as the rule for both.

- **FR-064**: For every committed search and read case of the synthetic store, the answer over HTTP MUST carry the same permitted fields with the same values, in the same structured form, as the answer over stdio for the same request under equivalent rules, and the same error code where the answer is an error.
- **FR-065**: Every request that the stdio path refuses MUST be refused over HTTP, and MUST NOT reach a mail provider; the provider's own count MUST show it. This covers at least the kinds in the table below, which lists what Sammy's strict layer refuses today (read in `src/mcp/` and `crates/sammy-core/src/mail.rs` at commit `2aa2c09`). The table MUST be re-derived from the code when the plan is written, and a kind added to the stdio path later MUST be added to the HTTP tests in the same change.

  | # | Kind of request | What the stdio path does |
  | --- | --- | --- |
  | P1 | A request larger than the bound (1 MiB) | refused, "invalid request" |
  | P2 | Not UTF-8; not one JSON value; nested deeper than, or holding a number outside, what the parser reads | not read; nothing done |
  | P3 | Valid JSON that is not one object, including a batch (a list of requests) | refused, "invalid request" |
  | P4 | No `jsonrpc` member, or one that is not `"2.0"` | refused, "invalid request" |
  | P5 | No `method`, or one that is not a string | refused, "invalid request" |
  | P6 | An `id` that is null, a fraction, a boolean, a list, an object, or a number that cannot be written back exactly | refused, "invalid request" |
  | P7 | Any object in the message that repeats a member, outside the arguments of a tool call: a repeated `id`, `method`, `params`, `name`, `arguments` or `_meta`, or a repeat at any depth | refused, "invalid request" |
  | P8 | The older opening handshake, `initialize` | refused, "unsupported protocol version" (or "invalid params" if it names no revision) |
  | P9 | Any method but the three served, including `ping` and a notification's method sent with an `id` | refused, "method not found" |
  | P10 | `params` or `_meta` missing or not an object; the revision missing or not a string; the client's capabilities missing or not an object | refused, "invalid params" |
  | P11 | A tool call with no string `name`, or with `arguments` missing or not an object | refused, "invalid params" |
  | P12 | A revision other than 2026-07-28 | refused, "unsupported protocol version" |
  | P13 | A notification, a response sent by the client, an empty request | no result; nothing done |
  | T1 | A tool call for a name that does not exist, is not granted to the caller, is denied as a whole, or when no policy is in force | refused, "unknown tool" |
  | A1 | An argument given twice, with the same or different values | `invalid_request`, naming the repeated argument, or `unknown_field` if any argument name is unknown; neither value is used |
  | A2 | An argument the tool does not define | `invalid_request`, `unknown_field` |
  | A3 | `mailbox` missing, not a string, or not 1 to 32 characters of `a`-`z`, `0`-`9` and `-` with no `-` at either end | `invalid_request`, `mailbox` |
  | A4 | `subject_contains` missing, not a string, not 1 to 256 characters, or holding a control character | `invalid_request`, `subject_contains` |
  | A5 | `limit` missing, not a number, or not a whole number from 1 to 5 (judged by value: `5.0` is accepted as 5 on the stdio path and MUST be on the HTTP path) | `invalid_request`, `limit` |
  | A6 | For a read: `id` missing, not a string, or not 1 to 128 characters of letters, digits, `-` and `_` | `invalid_request`, `id` |
  | A7 | Any argument whose value would be valid only after trimming, changing case, converting a type or filling in a default | refused as above; nothing is corrected |

  Where a request fails more than one of these, the stdio path answers with the first in its fixed order; the HTTP path MUST give the same answer in the cases the tests cover, which MUST include one case with two failures for each tool.
- **FR-066**: The strict checks MUST be made on what the caller sent. No part of the HTTP path MUST repair a request before the check: it MUST NOT keep one of two repeated members, drop an unknown member, reorder members in a way that hides a repeat, convert a value's type, trim or fold text, or supply a default. If the SDK has parsed the request into its own types before Sammy's code sees it, the check MUST still be made on the bytes the caller sent, or on a form that is shown by test to preserve everything the checks of FR-065 look at.
- **FR-067**: Where the stdio path answers a refused request with an error, the HTTP path MUST answer with the same error code and the same fixed message, and the request's `id` wherever the stdio path gives it. A difference is permitted only if it is (a) required by the HTTP transport (a status code; an answer where stdio is silent, as for P2 and P13), or (b) listed, one by one, in a committed table in the verification record with the reason it could not be removed and a tracked issue. A test MUST compare the two paths for every row of FR-065 and MUST fail on any difference that is not in that table. A difference MUST never be one that serves what stdio refuses.
- **FR-068**: The HTTP path MUST NOT answer by itself any method that the stdio path refuses. If the SDK answers a method on its own (decision 03 observed it answering `ping` over stdio), that MUST be turned off, refused in front of it, or shown by test not to happen over HTTP.
- **FR-069**: The service MUST make the final decision on every request, whatever the SDK or the HTTP program accepted: the service's own strict reading and the policy engine decide a call that reaches it exactly as they decide a local one, and a request that the HTTP program passed on by mistake MUST still be refused there. The HTTP program MUST NOT decide that a call is permitted, MUST NOT answer a tool call or a tool list from anything but the service's answer to that request, and MUST NOT keep any answer for reuse.
- **FR-070**: No answer, error or diagnostic of the HTTP path MUST contain text that a caller sent, beyond what the stdio path returns (the request's `id`, and the revision asked for in an "unsupported protocol version" answer). The SDK is known to repeat caller input in some errors (#26) and to write log lines through its logging library (#32); both MUST be prevented or shown by test not to reach a caller, the audit file or the diagnostics.
- **FR-071**: A property this specification requires of the HTTP path (the `Origin` and `Host` checks, the header-against-body check, the limits, the refusal of sessions and older revisions, the treatment of a closed connection) MUST be shown by a test of Sammy's own, sent over a real loopback connection to the HTTP program. That the SDK or the web framework is documented to do something MUST NOT count as evidence.

#### How the HTTP program hands a request to the service

Today every connection on the service's local socket is a caller of origin `local`, the policy core refuses any profile but `local`, and one file is the only place that declares a caller verified (research R-C1 to R-C3). These requirements say what must be true afterwards. They choose no mechanism.

- **FR-072**: The policy core MUST gain a second origin of a verified caller, for remote callers, and a second profile, `remote`. It MUST gain nothing else for this feature: no dependency, and no knowledge of HTTP, tokens, the SDK or a network. A policy document without a `remote` profile MUST load and decide as today.
- **FR-073**: The service MUST be able to tell a call that came through the HTTP program from a call of a local client, by something a local client's connection cannot produce by accident and an HTTP caller cannot influence. A call that came through the HTTP program MUST never be decided under the `local` profile, and a local client's call MUST never be decided under the `remote` profile.
- **FR-074**: The service MUST learn which registered client a remote call belongs to, and MUST establish it from that client's credential by a check of its own. A statement by whatever connected that "this is client X" MUST NOT be enough: a program of the owner's account that connects the way the HTTP program does, without a valid credential, MUST be served nothing as a remote caller. (With no ceiling on remote rules, a remote profile can grant more than the local one, so this matters in both directions.) The HTTP program MAY also refuse a request with no well-formed credential before passing anything on.
- **FR-075**: The number of places in the service that may declare a caller verified MUST stay small and listed: today it is one, and the test that holds it to one MUST be changed to name exactly the places that exist afterwards, and MUST fail on any other.
- **FR-076**: The channel between the HTTP program and the service MUST be on the same device and open only to the owner's account; it MUST carry the caller's departure to the service (FR-035); and it MUST NOT use the sixteen places of local clients (FR-043). **Left to the plan, with these constraints:** the form of that channel; where the token's hash is computed. `sammy serve` MUST NOT gain a dependency for it without the maintainer's explicit agreement; a token MUST NOT be written to a file or a log on the way; and comparing MUST meet FR-021.

#### Tests and evidence

- **FR-056**: Every requirement FR-004, FR-006, FR-014 to FR-036, FR-041 to FR-044, FR-047, FR-064 to FR-070 and FR-072 to FR-075 MUST have an automated test, including each refusal, except FR-027a, which is checked by reading. That nothing was read MUST be shown by the provider's own count. Default deny for remote callers (FR-025) MUST have its own test that does not depend on any rule being present.
- **FR-057**: All tests MUST use synthetic data and loopback addresses only. No test MUST need a real agent, a private network, a second machine or a credential that exists outside the test.
- **FR-058**: A test MUST send every committed search and read case over both paths and compare the answers (FR-064), reusing the fixtures of the stdio path, and a second test MUST send every kind of refused request of FR-065 over both paths and compare (FR-067). Both MUST run against the HTTP program as built, over a loopback connection, not against its parts.
- **FR-059**: A hand-written hostile client MUST be part of the tests: malformed requests, oversized and never-ending requests, headers that disagree with the body, forged identity headers, browser headers, and attempts to approve, revoke or register.
- **FR-060**: It MUST be shown that the new checks can fail: for the credential check, the browser check, the remote default-deny, the separation of local and remote rules, the refusal of a repeated argument key over HTTP, the refusal of `initialize` over HTTP, the departure check and each release-verification row, removing it in a scratch copy makes a named test fail. Each breakage is observed, reverted and recorded.
- **FR-061**: No existing test MUST be skipped, disabled or weakened. A test that asserts a sentence this feature makes untrue MUST be changed to assert the new one, and the change recorded.
- **FR-062**: Results MUST be reported as observed, documented or untested, per platform. Nothing about a real agent product or a real private network MUST be reported as observed. The verification record MUST carry the numbered manual steps of User Story 8, each marked "not observed".
- **FR-063**: Work left out MUST be a tracked issue, never a note in the code. Issues #102, #90, #9, #36, #53, #106, #107 and #101 MUST be told what this feature settles and what it leaves. `CHANGELOG.md` MUST NOT be edited.

### Key Entities

- **HTTP access point**: the opt-in way in over HTTP on the owner's device. It is not a gateway and relays to no other machine.
- **HTTP program**: the separate program that provides the HTTP access point (D11). It listens, checks the shape of a request and hands it to the service. It decides nothing about access.
- **Service**: `sammy serve`, as today. It holds the policy, asks the mail provider, and makes the final decision on every call from either path.
- **SDK**: the official MCP SDK for Rust, on which the HTTP program is built (D12). It is used by the HTTP program only.
- **Client**: one agent, or program acting for one, that the owner registered. It has a name the owner chose and a credential.
- **Credential**: what a client presents on every request to be recognized: a token, a long random secret that Sammy generated for that client (D2). It does not expire; it ends when the client is revoked.
- **Client record**: what Sammy keeps to recognize a credential and to list clients: the name, when it was registered, and a form of the credential from which the credential cannot be recovered (D3).
- **Remote caller**: a caller verified by its credential at the access point. It is a different origin from a local caller and is never given the local profile.
- **Remote profile**: the one set of rules that applies to all remote callers (D7). Empty means deny. The owner may write into it whatever the local profile may hold, including a rule that allows a read without asking (D8).
- **Remote audit record**: an audit record that says the call was remote and names its client (D9).
- **Waiting request**: as in spec 011; for a remote caller, its presence is that of the HTTP request that asked (D10).
- **Limit**: a bound of the access point, fixed and compiled in, with a stated value, separate from the local clients' bounds (D14).
- **Listed difference**: a difference between the two paths' answers to a refused request that is written down, with its reason and an issue, in the verification record (FR-067). It never serves what the stdio path refuses.
- **Forwarder**: a feature of a private network product that passes connections from the owner's other devices to a loopback port. It is not part of Sammy.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner can go from a running service to a remote client's first successful search in at most three actions at the device: turn HTTP access on, register the client, and give the agent the address and credential.
- **SC-002**: For every committed search and read case of the synthetic store (spec 009's record counts 23 search cases and 15 read cases), the answer over HTTP equals the answer over stdio under equivalent rules: 100 % of cases.
- **SC-003**: Of the refused kinds of request in User Story 2 (no credential, unknown, malformed, revoked, in the address, doubled, browser-borne, foreign host), every one is refused and the mail provider's call count stays at zero: 100 %, each by its own test.
- **SC-004**: With no rule for remote callers, 100 % of HTTP calls are denied and none reaches a provider, whatever the local rules allow. With a remote rule that allows a read, the read is served without a request appearing in the owner's list; with one that says "ask", nothing is read before the owner approves.
- **SC-005**: A remote caller's departure closes its waiting request within 1 second without any action by the owner, and in at least 200 repetitions of approval raced with departure no message is read in any repetition where the departure was noticed before the last check.
- **SC-006**: A revoked client's next request is refused, and its waiting requests close, within 1 second of the revocation.
- **SC-007**: While the access point is held at each of its limits by a hostile client, a local client's search through `sammy bridge` still succeeds, in every trial.
- **SC-008**: A caller that asks and leaves repeatedly over HTTP cannot put more than the stated number of requests per minute before the owner; the number is stated and a test holds it.
- **SC-009**: With HTTP access off, the release verification observes no network socket in any of Sammy's processes; with it on, exactly one listener at the address given and no outward network connection.
- **SC-010**: Every deliberate breakage of FR-060 makes its named test fail.
- **SC-011**: A search of the audit file, diagnostics and test output after the whole suite finds no credential, no part of one, and none of the seeded synthetic secrets.
- **SC-012**: Every sentence in SECURITY.md, the README and AGENTS.md about listening, connecting and stored secrets is backed by a named check, or is marked as documented or unverified. Each of the five statements of FR-027a is present in each of the three places it names.
- **SC-013**: No document says that a real agent product, a real private network or a second device was observed to work; the manual checklist has every step marked "not observed" until a person records otherwise.
- **SC-014**: The whole gate passes on every supported platform: format, lint, tests, the check of the product's programs on their minimum toolchain (1.85, unchanged), the check of the HTTP program on the minimum it declares, and the release verification on the commit that holds the change.
- **SC-015**: For every kind of refused request in the table of FR-065 (21 kinds at this writing), the request is refused over HTTP and the mail provider's call count stays at zero: 100 %, each by its own case. The number of listed differences (FR-067) is stated in the verification record, and each has an issue.
- **SC-016**: A request with a repeated argument key gets the same answer over HTTP as over stdio. This is the input spec 009's prototype served remotely (#27); here it is refused.
- **SC-017**: After this feature the lock file content used by `sammy serve`, `sammy bridge`, `sammy owner` and `crates/sammy-core` names no package it did not name before (16 packages at commit `2aa2c09`, the core none), and a check fails if one is added. **Amended 2026-12-29 (maintainer, 2026-12-29: "Use the sha2 crate"):** the one exception is `sha2` and the eight packages it brings, for the hash of a client token; the lock names 25 and the check holds it to those. The core still has none. The HTTP program's package count is stated as counted.

## Assumptions

- The maintainer's direction in issue #102 stands: stdio stays the default; HTTP is opt-in; no relay that Sammy defines; a private network such as Tailscale is how another device reaches the laptop; Unix first.
- The sixteen decisions D1 to D16 were answered by the maintainer on 2026-12-28 (Clarifications). Questions this document leaves to the plan are marked "Left to the plan" in FR-049 and FR-076, each with its constraints; none of them is a question of what the owner gets.
- The served MCP revision is 2026-07-28, "for now" (D15). In that revision each HTTP request stands alone, with no session, and closing the response is the cancellation (research R-M3, R-M6).
- The SDK version the plan starts from is the one spec 009's prototype pinned, `rmcp` 3.17.0, unless the plan finds a reason for another. What that version does over HTTP with the older handshake, with `Origin`, with a repeated argument key at the point Sammy's code receives a call, and with request sizes was **not observed** for this specification; research R-S lists what must be verified at plan time. A finding there can change how the parity requirements are met; it does not change the requirements.
- The parity requirements can be met with the SDK. This is an assumption, not an observation: the prototype did not meet it for one input (#27), and the SDK's own departures from the revision on the stdio transport are recorded in #33. If the plan finds a required property that cannot be met with the SDK, it MUST say so and return to the maintainer; it MUST NOT weaken the requirement.
- No real MCP client has been run against Sammy (#51). Which agents speak the served revision, accept a fixed credential, send browser headers or reuse connections is unverified. The maintainer's intended agent should be tried against a stand-in before the plan is final; a finding there can reopen D2 and D15.
- An agent hosted in a vendor's data centre is not on the owner's private network (inferred; research R-T). Serving it is outside this version (D1) and would be a later specification.
- A private network product's forwarder, where the owner uses one, runs on the owner's device under the owner's control and is trusted as the host is. What it does with disconnects and headers is unverified. In particular, which `Host` it passes on is unverified, so the owner must be able to name it (FR-023).
- Other processes of the owner's account can already do everything Sammy guards (SECURITY.md, "An agent with its own access"). This feature does not change that and does not claim to.
- Spec 011's behaviour for a departed caller, and its stated residual window, are the baseline and are unchanged for local callers.
- The mail providers are unchanged. Apple Mail and classic Outlook stay unverified natively; nothing here observes them.
- Windows serving stays parked (#48). The access point reports unsupported there.
- No Mac, second device, private network or real agent is available to this project's environment. CI on macOS is the only observation off Linux, on loopback.
- `CHANGELOG.md` is written by release-please from the pull request's title and is not edited.

## Out of Scope

- The relay ("gateway") design of spec 009 and its open questions (#8, #92, #95, #96). They stay parked.
- A public address, a tunnel or a relay provided by Sammy; discovery of the access point by other machines.
- Hosted agent products (D1). A further specification is needed before one can be served.
- OAuth; TLS ended by Sammy; a non-loopback listening address; a profile per client; the private network's identity as a condition; older MCP revisions; an allow-list of browser origins; change notifications over a long-lived stream; and credential expiry. Each was a deferred option in the decisions document and is to be tracked as an issue (FR-063).
- A ceiling in the engine on what a remote rule may grant, and any new confirmation step when the owner writes or loads a rule that allows a remote read (D8). The owner is told by the documentation (FR-027a).
- Replacing the hand-written MCP layer of the stdio path with the SDK, or the reverse. Both stay; parity is required between them.
- Applying the new limits to local clients (#36, #53, #107 for the local path) and cancelling a waiting request over stdio (#106).
- Any new tool or operation; send, delete and attachment tools; a shell or script tool.
- Serving on Windows (#48); native verification of Apple Mail or Outlook.
- Rotating, signing or otherwise hardening the audit log (#57 and related).
