# Feature Specification: Hosted Agents over a Public Address

**Feature Branch**: `014-hosted-agents`

**Created**: 2026-12-28

**Status**: Draft. **Not ready for planning.** Ten decisions are the maintainer's and are open ([decisions-for-maintainer.md](./decisions-for-maintainer.md), D1 to D10). Each is marked `[NEEDS CLARIFICATION]` below and none is resolved here. Nothing is built. Nothing was run for this document.

**Input**: Issue #111: "Serve a hosted agent product over HTTP: public address, OAuth, and who can read the traffic." Deferred from spec 012 by the maintainer's decision D1 of 2026-12-28. The maintainer then said the deferred issues should not be "filed and forgotten" and that work on them should start now. For this issue that means the research ([research.md](./research.md)) and this draft with the choices to make.

## Overview

Spec 012 (`specs/012-http-access/`, specified, not built) gives Sammy an **HTTP access point**:
a separate program on the owner's computer that listens on a loopback address and lets an agent
with a token use `mail.search` and `mail.read` under the owner's rules for remote callers. It
serves agents on the owner's own machines and private network.

It does not serve an agent that runs in a vendor's data centre. Such an agent calls from the
vendor's machines. They are not on the owner's private network. To reach Sammy they need an
address on the public internet, and they may need to sign in the way the MCP specification
describes for HTTP servers, which is OAuth.

This feature is about serving that agent **without giving up what Sammy is for**: the owner
decides, on the device, what an agent may do; the device makes the final decision on every call.

Three things change when the caller is on the public internet (research R-X):

1. **Anyone can send requests**, not only the owner's devices. Whatever runs before the
   credential is checked is exposed to strangers.
2. **Somebody carries the traffic** between the vendor and the laptop. Whoever ends the
   encryption on the way can read every request and every result.
3. **The owner is often elsewhere** when a hosted agent is used. Approval happens only at the
   device.

One fact is missing and shapes everything: **what the maintainer's hosted agent product
requires is not known** (research, "About named products"). This document names no product and
claims nothing about any.

What the feature would deliver, subject to the decisions:

1. **A way for the owner to say "this access point is published at this public address"**, off
   unless the owner turns it on. Sammy itself still listens only on loopback and still provides
   no tunnel and no relay.
2. **Sign-in that a hosted agent can perform**, checked on the device.
3. **Rules for callers that arrive over the public address that are separate** from the rules
   for local callers and for private-network callers, and deny everything until the owner writes
   otherwise.
4. **Containment**: limits that hold against strangers, and a way for the access point to stop
   serving public callers by itself when it is under attack.
5. **An honest statement, per route, of who can read the traffic**, and a release check that
   fails if the documents claim more than was observed.

**What can and cannot be shown.** Sign-in checking, the rules, the limits and the refusals can
be shown on loopback with the synthetic mail store and a stand-in authorization server. A real
public address, a real tunnel, a real identity provider and a real hosted agent product cannot
be observed in this project's environment (research R-V). Those stay **not observed**, with
exact steps for a person to run.

Not in this feature, whatever is decided: a tunnel or relay provided by Sammy; the relay
prototype of spec 009 (its "gateway", parked, #95, #96); any new tool; send, delete, attachment,
shell or script tools; approval by any route but the owner's interface; a cloud fallback;
storing requests or results for a sleeping device; serving on Windows (#48).

Its readers are the maintainer, who must answer the decisions, and an owner who wants to know
what publishing the access point exposes.

## Open decisions

These are the maintainer's. They are laid out with options, costs and a recommendation in
[decisions-for-maintainer.md](./decisions-for-maintainer.md). Requirements that depend on one
carry its marker. The speckit default of at most three markers is exceeded on purpose: these
are choices of scope and security with no safe default, and guessing any of them would be
deciding architecture for the maintainer.

| # | Decision | Marker appears in |
| --- | --- | --- |
| D1 | How the public address is obtained, and who may read the traffic on the way | FR-010 to FR-014 |
| D2 | Who issues sign-in (the authorization server), and what the owner must set up | FR-020 to FR-031 |
| D3 | Whether the HTTP program may connect outward to check a sign-in | FR-027, FR-052 |
| D4 | Whether public callers get rules of their own, and whether such a rule may let one read without asking | FR-032, FR-033 |
| D5 | How the owner approves when away from the device | FR-037 |
| D6 | What limits and lockouts apply to public callers | FR-040 to FR-043 |
| D7 | Whether a person must review the security before any release claims this | FR-054 |
| D8 | Whether the constitution's sentence on a public listening port needs rewording | FR-053 |
| D9 | The smallest first slice | FR-003 |
| D10 | Whether to build any of this now | Status; FR-003 |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A hosted agent signs in and searches (Priority: P1)

The owner uses an agent that runs in a vendor's cloud. The owner publishes the HTTP access point
at a public address by a route of their choosing, tells Sammy that address, and registers the
hosted agent as a client. The agent signs in, lists the tools it may use, and searches the mail.

**Why this priority**: it is the feature.

**Independent Test**: on loopback, with the synthetic store, a policy that allows public callers
to search, and a stand-in authorization server that signs test tokens: send MCP requests that
carry a valid sign-in and that name the configured public address; compare the answers with what
the same requests get through `sammy bridge` under equivalent rules.

**Acceptance Scenarios**:

1. **Given** public access is on and a hosted client is registered, **When** the client presents a valid sign-in and asks which tools exist, **Then** it is told exactly the tools its rules permit.
2. **Given** a policy that allows public callers to search the synthetic inbox, **When** the client searches, **Then** it receives the same permitted fields as a local client receives for the same search under an equivalent rule.
3. **Given** a request with no sign-in, **When** it arrives, **Then** the answer tells a standards-following client where to sign in, and tells it nothing else about the device, the owner or the mail.
4. **Given** public access has not been turned on, **When** a request names the public address or carries a sign-in of the public kind, **Then** it is refused as spec 012 refuses any request without a registered token.
5. **Given** public access is on, **When** a local client uses `sammy bridge` or a private-network client uses its token, **Then** each works exactly as before.

---

### User Story 2 - Nobody else on the internet gets in (Priority: P1)

Anyone can send requests to a public address. Every request that does not carry a sign-in made
for this access point, for a client the owner registered, must be refused before anything of the
owner's is touched.

**Why this priority**: this is the difference between a private listener and a public one. Each
refusal is an access-control requirement and needs its own test.

**Independent Test**: with public access on and one registered hosted client, send requests
whose sign-in is missing, malformed, unsigned, signed by another key, expired, not yet valid,
from another issuer, made for another address, valid but for a subject the owner did not
register, in the address instead of the header, or doubled; read the mail provider's own call
count and the audit file afterwards.

**Acceptance Scenarios**:

1. **Given** each kind of bad sign-in above, **When** it arrives, **Then** it is refused, nothing is asked of the mail provider, and the answer does not say which kind it was beyond what the sign-in standard requires.
2. **Given** a sign-in that is valid in every way but was made for a different address, **When** it arrives, **Then** it is refused.
3. **Given** a sign-in that is valid but whose subject the owner has not registered as a client, **When** it arrives, **Then** it is refused: a valid sign-in alone grants nothing.
4. **Given** a valid hosted client, **When** it names another client, a private or local profile, or the owner in a header, an argument, a scope or its self-description, **Then** its rules do not change.
5. **Given** a request that carries a header a forwarder or tunnel would add to say who or where the caller is, **When** it arrives, **Then** that header selects no client, no profile and no privilege.
6. **Given** any refused request, **When** the audit file and the diagnostics are read, **Then** they hold no sign-in, no part of one, no header value the caller chose, no search text and no message content.
7. **Given** a request from a web page in a browser, **When** it arrives, even with a valid sign-in, **Then** it is refused, as in spec 012.

---

### User Story 3 - Public callers get rules of their own (Priority: P1)

The owner already has rules for local agents and may have rules for an agent on their private
network, perhaps one that reads without asking. Publishing the access point must not hand any of
that to callers on the public internet.

**Why this priority**: spec 012 has one set of rules for all HTTP clients and lets the owner
allow a remote read outright. On a public address that combination must not apply by accident.

**Independent Test**: load a policy with local rules, private-network rules that allow a read
outright, and no rule for public callers; make the same calls on all three paths; compare
decisions; read the audit file.

**Acceptance Scenarios**:

1. **Given** a policy with no rule for public callers, **When** a registered hosted client calls any tool, **Then** the call is denied and no provider is asked, whatever the local and private-network rules allow.
2. **Given** a private-network rule that allows `mail.read` outright, **When** a hosted client reads over the public path, **Then** that rule does not serve it.
3. **Given** a policy whose rules for public callers say "ask" for a read, **When** a hosted client reads, **Then** the owner is asked at the device and nothing is read until the owner approves.
4. **Given** calls made on all three paths, **When** the audit file is read, **Then** every record of a public call is marked as such and names its client, and no other record is.
5. **Given** a rule for public callers and the other rules, **When** the owner revokes, **Then** no path is served, as today.

---

### User Story 4 - Approval stays at the device (Priority: P2)

A hosted agent asks to read a message under a rule that says "ask". The owner is asked at the
device, and only there. If the owner is not there, the request is denied when the wait ends.

**Why this priority**: it is the constitution's rule, and with a hosted agent the owner is often
somewhere else.

**Independent Test**: as spec 012's User Story 4, over the public path with a stand-in sign-in.

**Acceptance Scenarios**:

1. **Given** a public read that the policy asks about, **When** the owner approves it at the owner's interface, **Then** the client receives the body once.
2. **Given** a public read waiting for the owner, **When** nobody answers within the waiting time, **Then** it closes and the client is told it was denied.
3. **Given** any request over the public path, **When** it carries anything that claims to be an approval, **Then** nothing is approved.
4. **Given** a public read waiting for the owner, **When** the client ends its request, **Then** the request closes as spec 012 requires.
5. **Given** the documentation, **When** it is read, **Then** it says plainly what "ask" means for an owner who is away: the read is denied.

---

### User Story 5 - Strangers cannot wear the owner down or shut the door (Priority: P2)

A stranger sends floods of requests with no sign-in or bad ones. A hosted agent with a valid
sign-in loops and asks to read again and again.

**Why this priority**: #107 describes prompt flooding for local callers. A public address makes
it reachable by anyone, at any hour.

**Independent Test**: send refused requests faster than the stated bound; send reads that need
approval faster than the stated bound with a valid stand-in sign-in; meanwhile use `sammy
bridge` and a private-network token.

**Acceptance Scenarios**:

1. **Given** a flood of requests without a valid sign-in, **When** it passes the stated bound, **Then** the access point does what decision D6 chooses, local clients and private-network clients are still served, and the audit log holds counts, not one record each.
2. **Given** a hosted client sending reads that need approval, **When** they exceed the stated bound, **Then** the owner's list does not grow past it.
3. **Given** the access point has stopped serving public callers by itself, **When** the owner looks at the owner's interface, **Then** it says so and says how to resume; nothing resumes without the owner.
4. **Given** any bound of the public path is reached, **When** local and private-network clients call, **Then** they are unaffected.

---

### User Story 6 - See it, and cut it off (Priority: P2)

The owner wants to know that the access point is published, who used it, and to end one hosted
client's access or all public access at once.

**Why this priority**: publishing without a visible off-switch is not control.

**Independent Test**: register two hosted clients; revoke one while its sign-in is still valid;
turn public access off while requests are waiting; read the owner's interface and the audit file.

**Acceptance Scenarios**:

1. **Given** a hosted client whose sign-in has an hour left to run, **When** the owner revokes that client at the device, **Then** its next request is refused: the device's revocation does not wait for the sign-in to expire.
2. **Given** public access is on, **When** the owner turns it off, **Then** waiting public requests close, later public requests are refused, and local and private-network clients carry on.
3. **Given** public access is on, **When** the owner's interface or the start-up line is read, **Then** it says that the access point is published and at which address.
4. **Given** the audit file, **When** it is read, **Then** registering, revoking, turning public access on or off, and a self-imposed stop are each recorded.

---

### User Story 7 - The documents say who can read the traffic (Priority: P2)

An owner choosing a route to a public address must be able to read, before choosing, who will be
able to read their requests and results on that route, and what was and was not observed.

**Why this priority**: it is the third part of the issue's title, and evidence over claims.

**Independent Test**: read SECURITY.md, the README and the verification record; run the release
verification; break each new check on purpose in a scratch copy.

**Acceptance Scenarios**:

1. **Given** the documentation, **When** it is read, **Then** for each route it describes it says who ends the encryption and can therefore read requests and results, what was read in a source and what is unverified, and that the hosted agent product and its model provider read every result in any case.
2. **Given** the documentation, **When** it is read, **Then** it says that nothing is served while the computer sleeps, and that nothing is stored for later.
3. **Given** SECURITY.md after this feature, **When** it is read, **Then** every statement about listening, connecting and stored secrets is true, program by program.
4. **Given** no person has run the manual steps, **When** any document is read, **Then** none says that a hosted agent product, a public address or an identity provider was observed to work.

---

### User Story 8 - A person tries it for real (Priority: P3)

A person with a public route and an account at the hosted agent product can follow written steps
and record what happens.

**Why this priority**: it is the maintainer's purpose, and nothing in this project's environment
can observe it.

**Independent Test**: the verification record has a numbered checklist; each step has what to
do, what to record, and "not observed".

**Acceptance Scenarios**:

1. **Given** the checklist, **When** it is read, **Then** it has steps for: publishing by the chosen route; confirming from outside where the encryption ends; a refused request with no sign-in from outside; the product's sign-in; a search; a read approved at the device; a read with the owner away; revoking; the laptop asleep; and what the product needed (sign-in style, MCP revision).
2. **Given** the checklist, **When** it is followed, **Then** only the synthetic mail store is used. No real mailbox is published.
3. **Given** none of the steps has been run, **When** the record is read, **Then** each is marked "not observed".

### Edge Cases

- The computer sleeps or is off: nothing is served; nothing is queued or stored anywhere by Sammy; the documentation says what the caller is expected to see, marked unverified until observed.
- The route's operator ends the encryption and reads the traffic: Sammy cannot detect this. The documentation says which routes do, and the manual checklist has a step to check it.
- A forwarder keeps its connection to the access point open after the remote caller left: the departure is not seen; the waiting time is the bound (a stated limit in spec 012).
- The sign-in is valid but was issued for the same owner's other service: refused (wrong address).
- The authorization server changes its signing key: sign-ins made with the new key are refused until Sammy has the new key by whatever means D3 allows; nothing falls back to accepting unchecked sign-ins.
- The public address the owner configured and the address a request names disagree: refused.
- The owner changes the public address: sign-ins made for the old address are refused.
- Two authorization servers are named, or none while public access is on: the access point refuses to start public access and says why.
- A hosted client's sign-in carries scopes: they can only narrow what the device's rules allow, or are ignored. They never widen it.
- The hosted product speaks an older MCP revision: it is refused as an unsupported revision (spec 012, D15). The documentation says so.
- The clock of the device is wrong: sign-ins may be refused as expired or not yet valid; the answer does not say more than "invalid"; the owner's diagnostics say that time-based checks failed, with no token text.
- A stranger triggers the self-imposed stop on purpose: public callers, including the owner's own hosted agent, are refused until the owner resumes. This is a stated cost (D6).
- A token of spec 012's kind is presented over the public path: [NEEDS CLARIFICATION: whether a spec 012 token is accepted for a public caller at all. See D2, option C.]
- The audit file cannot be written: calls are denied, as today, on every path.
- Windows and other targets without the served path: unsupported, as in spec 012.

## Requirements *(mandatory)*

### Functional Requirements

#### Scope and invariants

- **FR-001**: The feature MUST add no tool and MUST NOT expose a shell, generic script, send, delete or attachment tool. The tools are spec 012's.
- **FR-002**: Everything spec 012 requires of the HTTP access point MUST still hold for local and private-network callers, unchanged, whether public access is on, off, or has failed. This feature MUST be specified, planned and built only after spec 012's HTTP program exists.
- **FR-003**: What is built first is [NEEDS CLARIFICATION: the first slice, and whether to build any of it now. See D9 and D10.] Whatever the slice, every part left out MUST be a tracked issue.
- **FR-004**: Public access MUST be off unless the owner turns it on with an explicit action, separate from turning the HTTP access point on. No default, environment, policy content or request MUST turn it on.
- **FR-005**: The service on the device MUST make the final decision on every public call, by the same policy engine as for every other call. A call the policy does not permit MUST NOT reach a provider; tests MUST show this by the provider's own count.
- **FR-006**: The policy core (`crates/sammy-core`) MUST stay free of any dependency and of any knowledge of HTTP, OAuth, tokens, a network, or any model or agent runtime. It MAY gain a further origin of a verified caller and a further profile, and nothing else. Sammy's own code MUST contain no `unsafe`.
- **FR-007**: Nothing received over the public path MUST be able to approve a request, revoke, reload the policy, register or revoke a client, turn public access on or off, or change any setting.
- **FR-008**: Sammy MUST NOT provide, start, configure or require a tunnel, a forwarder or a relay, and MUST NOT store a request or a result for later delivery. No cloud fallback is added.
- **FR-009**: The identity of a public caller MUST come only from a sign-in that the device itself checked. Nothing a tunnel, forwarder, relay or caller writes in a header MUST count as identity, as an address to trust, or as a reason to limit or lock (constitution, principle II).

#### The public address, and who can read the traffic

- **FR-010**: The HTTP access point MUST go on listening only on a loopback address, as spec 012 requires, unless the maintainer decides otherwise: [NEEDS CLARIFICATION: which routes to a public address Sammy supports and documents, and whether any of them needs Sammy to listen beyond loopback or to end TLS itself. See D1.]
- **FR-011**: The owner MUST tell the access point the one public address at which it is published. The access point MUST treat a request as public only under the rule the plan derives from D1, MUST refuse a request that names a host other than the loopback names, the owner's listed private names (spec 012 FR-023) or that public address, and MUST refuse to turn public access on without it.
- **FR-012**: The documentation MUST state, for each route it describes, who ends the encryption and can read requests and results; what the route says about the caller (and that Sammy ignores it); what it costs, where known; and what happens while the computer sleeps. Each statement MUST be labelled as read in a named source, observed by a person, or unverified. Which routes are described: [NEEDS CLARIFICATION: see D1.]
- **FR-013**: The documentation MUST say that the hosted agent product and the model provider behind it read every result Sammy returns to that agent, on every route.
- **FR-014**: Whether Sammy refuses, warns about, or says nothing of a route whose operator can read the traffic: [NEEDS CLARIFICATION: see D1. Sammy cannot detect it; the choice is what the documents recommend and what the manual checklist requires.]

#### Sign-in

- **FR-020**: How a public caller signs in: [NEEDS CLARIFICATION: OAuth as the MCP specification describes, with Sammy checking tokens that an authorization server issues; or spec 012's fixed token over the public address; or both. And who runs the authorization server. See D2.] FR-021 to FR-031 apply if sign-in is OAuth.
- **FR-021**: A request over the public path without a sign-in MUST be answered as unauthorized, with the pointer that lets a standards-following client find where to sign in. That answer and the document it points to MUST contain only what the standard requires: the access point's public address, the authorization server's address, and the scopes if any. They MUST NOT reveal the owner, the device, the clients, the policy or whether any mail exists.
- **FR-022**: Every public request MUST carry its sign-in in the authorization header. A sign-in in the address or the body MUST be refused. Two sign-ins MUST be refused.
- **FR-023**: The access point MUST accept a sign-in only if every one of these holds: it was issued by the one authorization server the owner configured; it was issued for this access point's public address and no other; it is within its validity period; and its integrity is verified by the device. A sign-in that fails any of them MUST be refused before the policy is consulted and before any provider is asked.
- **FR-024**: A sign-in that names no audience, or whose audience cannot be verified, MUST be refused. The access point MUST NOT accept a sign-in on the ground that the authorization server "does not support" binding one to an address.
- **FR-025**: The access point MUST NOT pass a sign-in it received to any other party.
- **FR-026**: A valid sign-in MUST identify a client only through a registration the owner made at the owner's interface, which ties a subject of that authorization server to a client name. A valid sign-in for an unregistered subject MUST be refused. The registration MUST be listable and revocable there, and nowhere else.
- **FR-027**: How the device obtains what it needs to verify a sign-in (for example the authorization server's public key): [NEEDS CLARIFICATION: from a file the owner supplies, so that no program of Sammy connects outward, as spec 012 FR-007 requires; or fetched from the authorization server, which changes that requirement. See D3.] In either case a sign-in that cannot be verified MUST be refused, and nothing MUST fall back to accepting it.
- **FR-028**: Scopes or other claims in a sign-in MUST NOT widen what the device's rules allow. Whether they may narrow it, or are ignored, is for the plan; the default assumed here is that one fixed scope is required and no other has meaning.
- **FR-029**: The device's own revocation of a client MUST take effect for the next request, whatever validity the sign-in has left.
- **FR-030**: No sign-in, no part of one, and no secret used to verify one MUST be written to any log, audit record, diagnostic or error. Verification keys the owner supplies MUST be read from a file only the owner's account can write.
- **FR-031**: If Sammy is to run an authorization server itself: [NEEDS CLARIFICATION: see D2, option A. Not specified here. It would need its own specification: a sign-in and consent surface that is the owner's interface and not MCP, token issuing and rotation, how a hosted client is made known, and a public HTTPS address of its own.]

#### Rules for public callers

- **FR-032**: Public callers MUST be decided by rules that are separate from the rules for local callers and from the rules for private-network callers. With no rule for public callers, every public call MUST be denied. A rule written for another kind of caller MUST NOT decide a public call, and the reverse; each direction MUST have a test. A policy document that says nothing about public callers MUST load and behave as it does without this feature. [NEEDS CLARIFICATION: this departs from spec 012 D7, which has one `remote` profile for all HTTP clients. It is written here as a requirement because without it a private-network rule would apply to public callers. Confirm or reject. See D4, part 1.]
- **FR-033**: Whether a rule for public callers may allow `mail.read` without asking: [NEEDS CLARIFICATION: spec 012 D8 lets the owner write such a rule for remote callers ("but not by default"). Whether the same holds on a public address, or a read there is always "ask" or "deny", or "allow" needs a second explicit switch. See D4.] Whatever is decided, the default MUST be that public callers can do nothing.
- **FR-034**: The tool list a public caller is given MUST be exactly what its rules permit, and a call to a tool that was not listed MUST be decided by the same rules.
- **FR-035**: An explicit deny MUST take precedence over any allow, and the owner's revocation MUST stop every path.

#### Approvals

- **FR-036**: A public call that the policy asks about MUST be put before the owner at the owner's interface as any other is, MUST show that it came over the public path and from which client, and MUST be answerable only there. Nothing arriving over HTTP MUST approve anything.
- **FR-037**: How an owner who is away from the device approves: [NEEDS CLARIFICATION: not at all (the request is denied when the wait ends); or by reaching the existing owner's interface on the device over the owner's private network, which Sammy documents and does not build; or by something new. See D5.] No answer MUST let approval travel through MCP, through the agent, or through the hosted product.
- **FR-038**: Spec 012's requirements for a departed caller and for the waiting time MUST apply to public callers unchanged.

#### Limits

- **FR-040**: Spec 012's fixed limits MUST apply to public callers at least as strictly as to private-network callers, and MUST be counted separately, so that no public caller or flood uses up what local or private-network clients may use.
- **FR-041**: What happens when requests without a valid sign-in arrive faster than a stated bound: [NEEDS CLARIFICATION: nothing beyond refusing each; or the access point stops serving all public callers until the owner resumes at the device; or reliance on the route's own limits. See D6.] No limit or lockout MUST be keyed on an address or header that a caller or a forwarder supplies (FR-009).
- **FR-042**: The number of requests all public callers together may put before the owner in a period MUST be bounded, with a stated value and a test. Its value: [NEEDS CLARIFICATION: see D6.]
- **FR-043**: Each bound and its value MUST be in the documentation, and each MUST have a test that passes it. Whether the bounds are fixed and compiled in, as spec 012 D14, or settable for the public path: [NEEDS CLARIFICATION: see D6.]
- **FR-044**: A self-imposed stop MUST be visible at the owner's interface, MUST be recorded, MUST leave local and private-network callers served, and MUST end only by the owner's action at the device.

#### Audit

- **FR-045**: Every audit record of a public call MUST say that it came over the public path and name its client; no other record MUST. The record's members and format version MUST NOT change unless the plan shows they must, and then it returns to the maintainer.
- **FR-046**: Turning public access on or off, registering and revoking a hosted client, a self-imposed stop and its end MUST be recorded. Refused sign-ins MUST be recorded as a count per period, not one record each.

#### Claims and governance

- **FR-050**: SECURITY.md, the README and AGENTS.md MUST be reworded so that every statement about listening, connecting, stored secrets and who is protected against is true after this feature, program by program, and says what is exposed to the public internet when public access is on.
- **FR-051**: The release verification MUST gain rows that can fail for: public access off by default; nothing of the public path answering when it is off; the refusals of User Story 2; the separation of FR-032; and, with the HTTP program running and public access on, the sockets it holds.
- **FR-052**: Spec 012's requirement that no program of Sammy connects to another machine (its FR-007, and the claim of its D13) MUST hold, or be changed deliberately: [NEEDS CLARIFICATION: see D3.] If it is changed, the claim, the source scan and the runtime check MUST change in the same pull request, naming exactly which program may connect to exactly which host.
- **FR-053**: The constitution says "the device MUST NOT need a public listening port". Under this feature Sammy listens on loopback only and the feature is opt-in, so the sentence holds in the letter, while the device becomes reachable from the public internet through someone else's port. Whether the constitution is reworded: [NEEDS CLARIFICATION: see D8.] The plan MUST NOT leave the constitution contradicted or silently reinterpreted.
- **FR-054**: Whether a named person must review the security of the public path before any release or document claims that Sammy serves hosted agents: [NEEDS CLARIFICATION: see D7.] Until whatever D7 requires has happened, the documentation MUST call public access experimental and say what has and has not been reviewed and observed.

#### Tests and evidence

- **FR-060**: Every requirement FR-005, FR-007, FR-009, FR-021 to FR-029, FR-032 to FR-036, FR-040 to FR-046 MUST have an automated test once its decision is made, including each refusal. That nothing was read MUST be shown by the provider's own count. Default deny for public callers MUST have its own test that depends on no rule being present.
- **FR-061**: All tests MUST use synthetic data and loopback addresses only. Sign-ins in tests MUST come from a stand-in authorization server that is part of the tests, holds only test keys made for the test, and is never part of the product. No test MUST need a real agent product, identity provider, tunnel, public address, certificate authority or credential that exists outside the test.
- **FR-062**: A hand-written hostile client MUST be part of the tests: forged, unsigned, expired, wrong-audience and oversized sign-ins; forged forwarder headers; floods without a sign-in; attempts to approve, revoke, register or switch public access.
- **FR-063**: It MUST be shown that the new checks can fail: removing the signature check, the audience check, the expiry check, the registration check, the public default-deny or the profile separation in a scratch copy makes a named test fail. Each breakage is observed, reverted and recorded.
- **FR-064**: Results MUST be reported as observed, documented or untested. Nothing about a real hosted agent product, a real identity provider, a real tunnel or a real public address MUST be reported as observed unless a person ran the manual steps and recorded it. The verification record MUST carry the numbered manual steps of User Story 8, each marked "not observed" until then.
- **FR-065**: The manual steps MUST use the synthetic mail store only. No document MUST suggest publishing a real mailbox in order to try the feature.
- **FR-066**: Work left out MUST be a tracked issue, never a note in the code. Issues #111, #92, #107, #112 and #115 MUST be told what this feature settles and what it leaves. `CHANGELOG.md` MUST NOT be edited.

### Key Entities

- **HTTP access point**: spec 012's opt-in way in over HTTP on the owner's device. It is not a gateway.
- **Public access**: a further opt-in state of the HTTP access point in which it accepts callers that arrive by its public address.
- **Public address**: the one `https` address at which the owner has published the access point, by a route outside Sammy.
- **Route**: how connections from the public internet reach the loopback listener: a private network's public forwarding, a third party's tunnel, the owner's own relay, or the owner's router. Not part of Sammy.
- **Sign-in**: what a public caller presents on each request. Under OAuth, an access token.
- **Authorization server**: the service that signs a user or a client in and issues sign-ins. Who runs it is decision D2.
- **Stand-in authorization server**: a test helper that issues test sign-ins. Never part of the product.
- **Hosted client**: a client the owner registered for the public path, tied to a subject of the authorization server.
- **Public caller**: a caller verified by its sign-in on the public path. A different origin from a local caller and from a private-network caller.
- **Rules for public callers**: the set of rules that alone decides public calls. Empty means deny.
- **Self-imposed stop**: the access point ceasing to serve public callers by itself, until the owner resumes (if D6 chooses it).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Of the kinds of bad sign-in in User Story 2 (at least eleven), every one is refused and the mail provider's call count stays at zero: 100 %, each by its own test.
- **SC-002**: With no rule for public callers, 100 % of public calls are denied and none reaches a provider, whatever the other rules allow, including a private-network rule that allows a read outright.
- **SC-003**: For every committed search and read case of the synthetic store, the answer over the public path equals the answer over stdio under equivalent rules: 100 % of cases.
- **SC-004**: A revoked hosted client's next request is refused within 1 second of the revocation, with a sign-in that is otherwise still valid.
- **SC-005**: While the public path is held at each of its bounds by a hostile client, a local client's search and a private-network client's search still succeed, in every trial.
- **SC-006**: All public callers together cannot put more than the stated number of requests per period before the owner; the number is stated and a test holds it.
- **SC-007**: With public access off, no request is treated as public and the release verification shows it; with it on, the HTTP program holds exactly the sockets the decisions permit.
- **SC-008**: A search of the audit file, diagnostics and test output after the whole suite finds no sign-in, no part of one, no verification secret, and none of the seeded synthetic secrets.
- **SC-009**: Every deliberate breakage of FR-063 makes its named test fail.
- **SC-010**: Every sentence in SECURITY.md, the README and AGENTS.md about the public path is backed by a named check, or is marked documented or unverified. For each route described, the documents name who can read the traffic.
- **SC-011**: No document says that a hosted agent product, an identity provider, a tunnel or a public address was observed to work; the manual checklist has every step marked "not observed" until a person records otherwise.
- **SC-012**: An owner who has a route and an authorization server set up can go from a running HTTP access point to a hosted client's first successful search in at most four actions at the device: name the public address, name the authorization server, register the client, turn public access on.

## Assumptions

- Spec 012 is built first. This feature changes the program spec 012 defines and cannot start before it exists.
- Spec 012's answers stand for local and private-network callers: loopback only, plain HTTP on loopback, a token per client, one `remote` profile, "allow" permitted for remote reads if the owner writes it, MCP 2026-07-28 only, the official MCP SDK in a separate program.
- **What the maintainer's hosted agent product requires is unknown.** Whether it signs in with OAuth or can send a fixed token, how it makes itself known to an authorization server, which MCP revision it speaks, and whether it can wait up to the approval wait for an answer, have not been retrieved from any source. Finding out is step zero of the decisions document and can change D2 and D9.
- The SDK offers nothing for checking sign-ins on the server side (research R-K, read in its source, not run). Whatever checks them is new code or a new outside package, in front of strangers.
- The MCP authorization pages were retrieved at the pinned commit. The OAuth documents they cite were not retrievable here; statements that rest on them are marked unverified in the research.
- A route that ends the encryption on the device exists (one product's source was read; not observed). Other routes were not verified.
- Sammy cannot detect who reads the traffic on a route. That is stated in documents and checked by a person.
- When the computer sleeps nothing is served. No wake-up mechanism is assumed or built.
- The owner's interface is the only place approvals come from. An owner may be able to reach it from another of their devices over their private network with ordinary remote-login tools; that is outside Sammy and unverified.
- No public address, tunnel, identity provider, second device or hosted agent product is available to this project's environment. CI on macOS is the only observation off Linux, on loopback.
- `CHANGELOG.md` is written by release-please and is not edited.

## Out of Scope

- A tunnel, forwarder or relay provided by Sammy; the relay ("gateway") design of spec 009 and its questions (#8, #92 as tied to the relay, #95, #96). They stay parked.
- Storing requests or results for a device that is asleep; waking the device.
- Approval through the agent, through MCP, or through the hosted product.
- An authorization server inside Sammy, unless D2 chooses it; then it needs a specification of its own (FR-031).
- Sammy ending TLS itself (#112) and listening beyond loopback, unless D1 chooses a route that needs them.
- The private network's identity as a condition on a token (#115).
- Older MCP revisions; a profile per client; token expiry for spec 012's tokens. These are spec 012's deferred items.
- Any new tool or operation; send, delete and attachment tools; a shell or script tool.
- Serving on Windows (#48); native verification of Apple Mail or Outlook.
- Hardening the audit log (#57 and related), beyond the records this feature adds.
