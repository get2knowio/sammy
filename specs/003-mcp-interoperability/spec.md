# Feature Specification: Test MCP Interoperability Before Choosing the Transport

**Feature Branch**: `003-mcp-interoperability`

**Created**: 2026-12-23

**Status**: Draft

**Input**: Spec prompt SP-003, "Test MCP interoperability before choosing the transport" (`specs/prompts/SP-003-mcp-interoperability.md`): "Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime. Prerequisites: Read decisions 01 and 02. Use the fixture contract only. Deliverable: docs/decisions/03-mcp.md and a reproducible prototype under experiments/mcp/. (Edited 2026-12-23: this said "negotiate a session". MCP revision 2026-07-28, the authority named in decision 01, removed protocol sessions and the `initialize` handshake.) Build the smallest Rust MCP server and independent client probe that can discover the server with `server/discover`, send its protocol version and client capabilities with every request, list mail.search and call it over stdio using synthetic data. Try the official Rust SDK first. Record actual SDK and protocol versions and cite the matching specification. Keep protocol output separate from diagnostics. Capture sanitized requests and replies for a valid search, an unknown tool, a malformed limit and a forbidden mailbox. Verify structured result schemas, predictable errors and no work data. Show that tool discovery and invocation are separately enforced. Do not turn the mock into a production provider. For federation, diagram how a remote MCP client using Streamable HTTP would reach the same operation on a device behind NAT. Identify the additional pairing, routing, authentication, timeout and revocation responsibilities. State which parts MCP supplies and which remain Sammy's responsibility. Pass local interoperability only with a repeatable client transcript. Compare the cost and security of extending an existing gateway versus owning a small broker. Give separate local and remote recommendations. If the SDK cannot express the contract, show the smallest failing example and revise the contract before dependent work. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Decision 01 says who Sammy can enforce policy for, and decision 02 says exactly what
`mail.search` accepts and returns. Neither says how that operation travels between an MCP client
and Sammy. Before a policy engine or a server is built on a protocol library, the project needs
evidence that the chosen MCP revision and the official Rust SDK can carry the mail contract
without bending it, and a written recommendation for how local and remote clients should reach
it.

This feature produces two things. The first is a **reproducible prototype** under
`experiments/mcp/`: the smallest MCP server that answers discovery, lists `mail.search` and calls
it over stdio against the synthetic fixtures of decision 02, together with an independent client
probe and the transcript of their exchanges. The second is a decision document,
`docs/decisions/03-mcp.md`, that records the SDK and protocol versions actually used, how the
mail contract maps onto MCP messages, where the SDK or the protocol forces the contract to be
revised, an analysis of federation for a device behind NAT, and separate recommendations for the
local and the remote path.

Local interoperability **passes** only if a client transcript was actually produced and can be
reproduced. A platform on which the check did not run is reported as not observed.

The prototype is a protocol test with a fake provider. Decision 01 gave a client-launched stdio
server the verdict `stop` as the place where an owner's policy is enforced, and explicitly allowed
it for protocol tests with synthetic data. The prototype is that case, and the document says so:
it is not the enforcement architecture, its stand-in grant is not the policy engine, and its mock
is not a mail provider.

Its readers are the maintainer, who decides the transport and whether to continue with
federation, and the authors of the later specs (policy engine, first local search, paired remote
device), who must be able to build on the mapping without redoing the experiment.

## Clarifications

### Session 2026-12-23

The user was not available interactively. Each question was answered with the recommended
option, which is recorded here and encoded in the sections named.

- Q: Which protocol revision does the prototype speak, and what happens to a client that opens with the older handshake? → A: Revision 2026-07-28 only, the authority named in decision 01. The server advertises exactly that revision, serves every request statelessly from the metadata the request itself carries, and refuses the older `initialize` handshake and any other revision with the protocol's own version error naming what it supports. Serving two eras would double what has to be shown and would bring back the session state that decisions 01 and 02 rely on being absent (FR-009, FR-010, Edge Cases).
- Q: How is a call refused when the tool exists in the server but is not granted, so it was never listed? → A: Exactly as a call to a tool that does not exist: the same protocol-level error, with the same code and the same fixed message, and without repeating the name that was sent. A caller therefore cannot tell an ungranted tool from a nonexistent one, and learns nothing by probing names (FR-021, FR-016, SC-004).
- Q: How is a search of a mailbox outside the grant reported, and at what point is it decided? → A: As a tool-level error result with the single code `denied`, carrying no reason and no mailbox name, and never accompanied by messages. It is decided after the arguments have been validated and before the alias is looked up, so an alias outside the grant gives `denied` whether or not it is bound to anything, and the mock provider is never reached. The order is therefore: validation, then the grant, then the provider. The shape is provisional: decision 02 leaves the reporting of a denial to SP-004, which may confirm or replace it (FR-021, FR-022, FR-023).
- Q: What makes the client probe "independent" of the server? → A: It shares no code and no types with the server and does not use the server's SDK. It builds every request and reads every reply itself, from the published specification text, and it is able to send requests that a well-behaved client library would refuse to send, such as a call to a tool that was not listed. A second, separately developed MCP client is used once as a cross-check where one can be run; its result is reported separately and is never part of the pass (FR-025, FR-026, FR-032).
- Q: What does "repeatable" require before local interoperability may be called a pass? → A: The committed transcript is reproduced byte for byte by one documented command, by two consecutive captures against freshly started servers, and by the automated check on every platform where it ran. Nothing is masked to achieve this: the transcript is built only from fixed synthetic inputs, and the check fails if a host-specific value (a path, a process number, a clock reading, a user or host name) appears in it. A platform where the check did not run is reported as not observed (FR-028, FR-030, FR-031, SC-002).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Reproduce the local interoperability transcript (Priority: P1)

The maintainer, or anyone with a checkout, runs one documented command. It builds the smallest
MCP server and the independent probe, runs them against each other over stdio with the synthetic
fixtures, and confirms that the exchanges they produce are exactly the committed transcript:
discovery, the tool list, a valid five-result search, an unknown tool, a malformed limit and a
forbidden mailbox. They can also regenerate the transcript and see that nothing changes.

**Why this priority**: "Pass local interoperability only with a repeatable client transcript" is
the prompt's pass condition. Without a transcript that someone else can reproduce, every other
statement in the decision is an opinion about a library.

**Independent Test**: On a machine with no mail application, no account and no network access at
run time, run the documented command. It passes. Change one expected line of the transcript, one
fixture time or one rule of the mock, and it fails.

**Acceptance Scenarios**:

1. **Given** a clean checkout, **When** the documented command is run, **Then** the server and probe build, exchange messages over stdio, and the captured exchanges equal the committed transcript byte for byte.
2. **Given** the transcript, **When** the valid search (personal alias, `receipt`, limit 5) is read, **Then** the returned message IDs are exactly the five recorded for that case in `fixtures/mail/cases.json`, in order, and each message has exactly the four fields of decision 02.
3. **Given** the probe, **When** any request it sent is inspected, **Then** the request carries the protocol version and the client capabilities, and the first request is `server/discover`.
4. **Given** two consecutive captures against freshly started servers, **When** they are compared, **Then** they are identical, and they contain no path, process number, clock reading, user name or host name.
5. **Given** the server's standard output during any exchange, **When** each line is examined, **Then** every line is exactly one protocol message, and all diagnostics are on standard error.
6. **Given** a platform on which the command was not run, **When** the decision document is read, **Then** that platform is reported as not observed, not as passing.

---

### User Story 2 - See that listing and calling are enforced separately, and that nothing private leaks (Priority: P1)

A reviewer wants proof of two rules of the constitution at the protocol boundary: that
discovering a tool grants no authority to run it, and that a refused or malformed request
reveals nothing. They find captured exchanges in which a tool that is not listed is still
refused when called by name, a listed tool is refused for a mailbox outside the grant, and every
error is one of a small fixed set that repeats no value the caller sent.

**Why this priority**: These are the access-control properties later specs build on. If the
protocol library made either impossible, the transport choice would have to change before any
policy code is written.

**Independent Test**: From the transcript alone, a reader can point to one exchange where a tool
absent from the list is refused when called, one where a listed tool is refused for a mailbox,
and can confirm that no reply or diagnostic contains anything from the work account or anything
the probe sent as an argument value in a refused request.

**Acceptance Scenarios**:

1. **Given** a server running with a grant that allows nothing, **When** the probe lists tools and then calls `mail.search` by name, **Then** the list is empty and the call is refused with exactly the reply given to a tool that does not exist.
2. **Given** a server whose grant allows the personal alias only, **When** the probe searches the work alias with otherwise valid arguments, **Then** the tool is listed, the call is refused with the single code `denied`, no message is returned, and the mock provider was not reached.
3. **Given** a request with a malformed limit (zero, six, a string, a fraction or missing), **When** it is called, **Then** the reply is the invalid-request error naming the field `limit`, never a partial or clamped result.
4. **Given** every refused or failed request in the automated check, **When** its reply and the diagnostics are inspected, **Then** neither contains an argument value, the search substring, the tool name as sent, a mailbox name, message contents or internal diagnostic text.
5. **Given** the committed transcript and the diagnostics produced while capturing it, **When** they are searched for every value of the work account's fixtures, **Then** none is found.
6. **Given** two runs that differ only in the client name and version the probe reports, **When** the replies are compared, **Then** they are identical: nothing a caller says about itself selects or widens access.

---

### User Story 3 - Know which SDK and protocol revision to build on, and how the mail contract maps onto MCP (Priority: P2)

The author of the policy engine or the first local search opens the decision document to learn
which SDK version and protocol revision were actually exercised, how each part of `mail.search`
(arguments, result, each error, a denial) appears in MCP messages, and what in the mail contract
had to be revised or added because of the protocol or the SDK. They can start from the mapping
without repeating the experiment.

**Why this priority**: The prompt asks to "try the official Rust SDK first" and to "revise the
contract before dependent work" where the SDK cannot express it. SP-004 and SP-005 depend on that
answer; the transcript alone does not give it.

**Independent Test**: A reader can list, from the document alone, the SDK and protocol versions
used with their sources, the MCP message that carries each outcome of `mail.search`, and every
revision to the contract with the smallest example that shows why it was needed.

**Acceptance Scenarios**:

1. **Given** the document, **When** the reader looks up the SDK, **Then** they find its exact version, where it was obtained, its licence, the protocol revisions it implements, what it adds to the dependency set, and whether each statement was observed or is documented.
2. **Given** each outcome of `mail.search` (a result, each error a fixture store can produce, a denial), **When** the reader looks up the mapping, **Then** they find the exact MCP reply that carries it and the specification text it rests on.
3. **Given** a point where the SDK or the protocol could not express the contract as written, **When** the reader looks it up, **Then** they find the smallest reproducible failing example, the revision made, and the later spec it affects.
4. **Given** the question decision 02 left to this feature (what a repeated argument key means), **When** the reader looks it up, **Then** they find the rule and the observation behind it.

---

### User Story 4 - Decide how a remote client would reach the device (Priority: P2)

The maintainer wants to know what it would take for a remote MCP client, speaking Streamable
HTTP, to reach the same `mail.search` on a device behind NAT. They find one diagram of the path,
a table saying for pairing, routing, authentication, timeout and revocation what MCP supplies
and what remains Sammy's to build, a comparison of extending an existing gateway with owning a
small broker, and a remote recommendation that is separate from the local one.

**Why this priority**: SP-009 proceeds only if decisions 01 and 03 find federation viable. The
analysis decides whether that prototype is planned, but nothing remote is built here.

**Independent Test**: A reader can say, from the document alone, which hop of the remote path is
MCP and which is not, who is responsible for each of the five named concerns, which of the two
build options is recommended and what evidence would change that.

**Acceptance Scenarios**:

1. **Given** the diagram, **When** the reader follows a remote call, **Then** every hop from the remote client to the mail operation is shown, the device opens its own connection outward and listens on no public port, and each hop is marked as MCP or not.
2. **Given** each of pairing, routing, authentication, timeout and revocation, **When** the reader looks it up, **Then** they find what the cited MCP text supplies, what remains Sammy's responsibility, and a label on each statement.
3. **Given** the two build options, **When** the reader compares them, **Then** cost and security are set side by side for named candidates, and anything not established is marked untested rather than assumed.
4. **Given** the recommendations, **When** the reader looks for them, **Then** the local and the remote recommendation are stated separately, each with a verdict and the evidence that would change it, and neither contradicts decision 01.

---

### User Story 5 - Check every claim against its source (Priority: P3)

A reviewer can tell, for every factual claim about the protocol, the SDK or another product,
whether it was observed in this work, is stated by a named source, was inferred, or is untested,
and can follow a URL pinned to a revision. The document ends with a report of what was changed,
run, observed and skipped.

**Why this priority**: Later specs will cite this document. An inference recorded as an
observation, or a protocol detail asserted from memory, would propagate into the server.

**Independent Test**: Pick any five factual claims. Each carries a label; each documented one
leads to a pinned URL of a source recorded as retrieved; each observed one names the command or
check that showed it.

**Acceptance Scenarios**:

1. **Given** any claim about the protocol, the SDK or a gateway, **When** the reviewer reads it, **Then** it is labelled, and a documented claim cites a source whose status is not "not retrieved".
2. **Given** a source that could not be opened, **When** the reviewer looks for it, **Then** it is listed as not retrieved in this run with its URL and the reason, and nothing is attributed to it.
3. **Given** the end of the document, **When** the reviewer reads the report, **Then** it lists changed files, commands run, actual results, skipped checks and the next decision, and observed, documented and untested results are reported separately.

### Edge Cases

- Decision 01 or decision 02 exists but has not been accepted by the maintainer, or changes later. The dependency is recorded and the parts of this work that rest on each are named.
- The SDK does not implement the named revision, does not build on the pinned toolchain, or cannot express part of the contract. The smallest failing example is recorded, the contract revision is stated, and what was done instead is described; no pass is claimed for a route that did not work.
- The SDK produces an error on its own, before the server's code runs, that repeats what the caller sent.
- A client opens with the older `initialize` handshake, names a revision the server does not serve, or omits the protocol version or the client capabilities.
- `tools/call` is the very first message a freshly started server receives, with no discovery before it.
- A line on standard input is not valid JSON, is valid JSON followed by other text, or is a batch.
- A request has no identifier, a null identifier, or names a method the server does not have.
- The arguments are not an object, the tool name is missing, or an argument key appears twice with different values.
- The limit is zero, six, a string, a fraction, a whole number written with a fraction part (`5.0`), or missing.
- The request carries an argument the contract does not define, such as an account name.
- The alias is outside the grant and bound; outside the grant and not bound; inside the grant and not bound.
- A tool is implemented by the server but not granted, so it is absent from the list, and is called by name.
- A client reports a different name or version, or claims in an argument to be the owner.
- The matching message whose subject reads as an instruction is returned in a result.
- A reply would contain a value that differs between machines or runs (a path, a process number, a time, a user name).
- The same capture is run on another operating system, where line endings, path separators or executable names differ.
- A separately developed client cannot be installed or does not speak the named revision. The cross-check is reported as not run, with the reason; the pass does not depend on it.
- The remote client's connection, or the device's connection, is lost while a call is in progress; the device is offline; the grant is revoked during a call. These are analysed for federation, not run.
- A source cannot be opened or is readable only from its source repository. The gap, or the mirror, is recorded; nothing is cited from memory.
- The check can be run on one operating system only. The others are reported as not observed.

## Requirements *(mandatory)*

### Functional Requirements

**Deliverables and scope**

- **FR-001**: The work MUST produce a decision document at `docs/decisions/03-mcp.md` and a reproducible prototype under `experiments/mcp/`.
- **FR-002**: The work MUST NOT build the policy engine, a production mail provider, a native adapter, an HTTP server, a gateway or broker, pairing, or any authorization implementation, and MUST NOT build or run anything remote. It MUST NOT add any tool other than `mail.search`, and in particular no shell, generic script, send, delete, move or attachment tool. The prototype MUST be kept apart from the shipped program: the behaviour and the dependencies of the shipped program MUST be unchanged, so that the product acquires no protocol library before the transport decision is accepted.
- **FR-003**: The work MUST begin by reading the repository instructions, the existing work, `docs/decisions/01-trust.md` and `docs/decisions/02-mail.md` in full, and the fixture set. The document MUST say what was read, MUST state the status of both prerequisites (including that their acceptance by the maintainer is still pending, if so), and MUST name what this work takes from each and what would change if it changed.
- **FR-004**: If a prerequisite fails or is missing, the gap MUST be recorded and only the checks independent of it may continue.
- **FR-005**: All data MUST be synthetic and MUST come from the committed fixture contract (`fixtures/mail/`). No personal inbox, real account or live credential may be queried, shown or stored. The prototype MUST need no network access, no mail application and no account at run time.

**The server and the SDK**

- **FR-006**: The prototype MUST contain the smallest MCP server that answers `server/discover`, lists tools and calls `mail.search` over stdio. It MUST offer no other protocol feature (no resources, prompts, subscriptions, sampling, elicitation or tasks).
- **FR-007**: The official Rust SDK MUST be tried first. The document MUST record its exact version and where it was obtained, its licence, the toolchain it requires, the protocol revisions it implements, what it adds to the dependency set, and whether it contains `unsafe` code, each statement labelled as observed or documented, and MUST cite the specification text of the revision actually exercised, pinned to a revision of its source.
- **FR-008**: If the SDK cannot express any part of the contract, the work MUST show the smallest failing example as something a reader can reproduce, MUST state the revision to the contract or the measure taken, and MUST name the later specs that depend on it. A route that did not work MUST NOT be reported as passing.
- **FR-009**: The prototype MUST speak MCP revision 2026-07-28, the authority named in decision 01, and no other. The server MUST advertise exactly the revision it serves. A request that names another revision, and the older `initialize` handshake, MUST be refused with the protocol's version error naming the supported revision, and MUST NOT be executed.
- **FR-010**: Every request the probe sends MUST carry its protocol version and its client capabilities. The server MUST reject a request that lacks either as malformed, without executing it. The server MUST NOT rely on any earlier request: a call sent as the first message to a freshly started server MUST receive the same reply as the same call sent after discovery.
- **FR-011**: Protocol output MUST be kept separate from diagnostics: every line the server writes to standard output MUST be exactly one protocol message, and all diagnostics MUST go to standard error. Diagnostics MUST NOT contain message contents, search substrings, raw arguments or anything else a caller supplied.
- **FR-012**: The server MUST answer from the committed synthetic fixture store by decision 02's rules, and MUST be read-only. It MUST remain a mock: it reads no mail application, account, network or file other than the committed fixtures, keeps nothing between runs, is not part of the shipped program, and is described as a mock wherever it is documented. It MUST NOT be presented as, or shaped into, the provider that SP-005 builds.
- **FR-013**: The listed definition of `mail.search` MUST carry an input schema that requires exactly the three arguments of decision 02 and admits no other, and an output schema that describes every structured reply the tool can give, a result and an error alike. The probe MUST verify both schemas as received and MUST verify that every structured reply it receives fits the output schema.

**Mapping the mail contract onto MCP**

- **FR-014**: A successful search MUST be returned as structured content with the shape of decision 02 (a list of messages, each with exactly the opaque ID, sender, subject and received time), and also as the same content serialized as text. For the valid search in the transcript, the returned IDs MUST equal, in order, the IDs recorded for that request in `fixtures/mail/cases.json`; the expected answer MUST be taken from that file and not written again. The automated check MUST also send every request recorded in `cases.json` through the protocol and compare each outcome with its recorded expectation.
- **FR-015**: The document MUST define how every outcome is reported, using the protocol's two kinds of error as the cited specification describes them: a protocol-level error for a tool that cannot be called at all, a malformed protocol request, an unsupported revision or an unknown method; and a tool-level error result for the outcomes of the mail contract (an invalid request with its one field name, an unbound alias) and for a denial. The set of error codes MUST be closed and listed, and the same request MUST always give the same reply.
- **FR-016**: No error, of either kind, may contain a value the caller supplied (an argument value, the search substring, the tool name as sent, a mailbox name), message contents, account identifiers or internal diagnostic text. This applies equally to errors produced by the SDK before the server's own code runs. The one exception is where the cited specification requires a value to be returned (the requested revision in the version error); the document MUST list every such exception.
- **FR-017**: A malformed limit MUST be reported as the invalid-request error naming the field `limit`, for every malformed-limit request recorded in `cases.json` (zero, six, a string, a fraction, missing). It MUST NOT be clamped, MUST NOT be accompanied by messages, and MUST NOT reach the mock provider.
- **FR-018**: The document MUST settle what decision 02 left to this feature: what a repeated argument key means. Whatever the rule, validation, the grant and the provider MUST all act on one and the same parsed value, and the rule MUST be shown by an observed exchange.

**Discovery and invocation are enforced separately**

- **FR-019**: The forbidden-mailbox and hidden-tool exchanges MUST be produced by a minimal fixed allow rule in the mock: a small closed set of stand-in grants that are built in, each saying whether `mail.search` is granted and for which aliases. It MUST NOT be configurable beyond choosing one of them, MUST NOT read a policy file, and MUST be described as a stand-in that is neither the policy engine (SP-004) nor a precedent for its design. The document MUST state that choosing the grant when the server is launched is exactly the influence that made decision 01 give a client-launched server the verdict `stop`.
- **FR-020**: `tools/list` MUST return exactly the tools the grant in force allows. The list MUST be the same for every caller and every connection, and MUST NOT change as a side effect of other requests.
- **FR-021**: Every `tools/call` MUST be decided on its own, whatever was listed. (a) A call to a tool that is not in the list MUST be refused even though the server implements it, with a reply identical to that given for a tool that does not exist. (b) A call to a listed tool MUST be refused when its mailbox is outside the grant. (c) Whether the tool is granted at all MUST be decided first, before the arguments are looked at, so that a call to an ungranted tool gets the same reply whatever its arguments. For a granted tool the order of checks MUST then be: validation of the arguments, then the grant's mailboxes, then the provider; the first failure is the outcome.
- **FR-022**: A refusal under FR-021(b) MUST be a tool-level error result with the single code `denied`, with no reason and no mailbox name, and without messages. It MUST be decided before the alias is looked up, so that an alias outside the grant gives `denied` whether or not it is bound. The document MUST mark this shape as provisional for SP-004.
- **FR-023**: A request that is refused, unknown, hidden or invalid MUST never reach the mock provider. An automated test MUST prove this with a spy on the provider, not by inspecting output.
- **FR-024**: Nothing a caller supplies MUST select or widen the grant: not the client name or version, not an argument, not text in a previous result. The automated check MUST show that replies are unchanged when the reported client name and version change.

**The probe and the transcript**

- **FR-025**: The prototype MUST contain a client probe that is independent of the server: it shares no code and no types with it, does not use the server's SDK, and builds requests and reads replies itself from the cited specification. The independence MUST be checkable from the prototype's own structure, not only asserted.
- **FR-026**: The probe MUST send `server/discover` first, MUST send the protocol version and client capabilities with every request, MUST list tools and call `mail.search`, and MUST itself check each reply against what the mapping (FR-013 to FR-022) requires, failing with a clear message when a reply differs.
- **FR-027**: The prototype MUST include a committed transcript of sanitized requests and replies for at least: discovery; the tool list; a valid search; an unknown tool; a malformed limit; a forbidden mailbox; the evidence for FR-021(a), namely an empty tool list followed by a direct call to `mail.search`; and the refusals of FR-009 and FR-010.
- **FR-028**: "Sanitized" means that the transcript contains only protocol messages built from fixed synthetic inputs, in one canonical textual form, and no value that differs between machines, users or runs: no path, process number, clock reading, user name or host name. Sanitizing MUST NOT be done by masking values after the fact; the automated check MUST fail if such a value appears.
- **FR-029**: The transcript and the diagnostics produced while capturing it MUST contain no work data: no identifier, subject, sender or address of the work account's fixtures. The automated check MUST verify this against the fixture store.
- **FR-030**: The transcript MUST be repeatable: one documented command regenerates it, two consecutive captures against freshly started servers are identical, and the automated check compares a fresh capture with the committed transcript byte for byte. The check MUST be able to fail, and this MUST be demonstrated by deliberately changing an expectation, a fixture or a rule and observing the failure.
- **FR-031**: Local interoperability passes if, and only if, a repeatable transcript was actually produced and every required exchange in it shows the required outcome. The document MUST record on which platforms this was observed and MUST report every other platform as not observed.
- **FR-032**: Where a separately developed MCP client can be run against the server, the result MUST be recorded as a cross-check, with the client's name and exact version, as observed once. It MUST be reported separately from the transcript and MUST NOT be part of the pass. Where it cannot be run, that MUST be recorded with the reason.
- **FR-033**: The automated check MUST run on every supported platform as part of the project's continuous integration, with no platform-specific code in the prototype, so that repeatability is observed and not claimed. The prototype's own code MUST contain no `unsafe`, MUST pass the project's formatting and lint gates, and MUST build from locked dependencies.

**Federation**

- **FR-034**: The document MUST contain one diagram showing how a remote MCP client using Streamable HTTP would reach the same `mail.search` operation on a device behind NAT, from the remote client to the mail operation, with each hop marked as MCP or not. The device MUST be shown opening its connection outward and listening on no public port. Nothing in the diagram is built or run in this feature, and the document MUST say so.
- **FR-035**: For each of pairing, routing, authentication, timeout and revocation, the document MUST identify the additional responsibilities the remote path creates, and MUST state which parts MCP supplies, citing the specification text, and which remain Sammy's responsibility. Authentication MUST be treated per hop (remote caller to gateway, gateway and device to each other, remote caller to device). Each statement MUST be labelled.
- **FR-036**: The document MUST compare extending an existing gateway with owning a small broker, on cost (what must be built, operated and depended upon) and on security (who can read results, who can widen access, whether the device's denial stays final, how revocation takes effect), for named candidates read from their own sources. Anything not established MUST be marked untested.
- **FR-037**: The document MUST give a local recommendation and a remote recommendation, separately, each with a verdict and the evidence that would change it. The local recommendation MUST name the SDK, the revision and the shape of the local connection to build on, and MUST state that the client-launched stdio prototype is not the enforcement architecture. The remote recommendation MUST say whether the paired-device prototype (SP-009) should proceed and on what conditions.
- **FR-038**: Both recommendations MUST be consistent with decision 01: the device makes the final decision; a gateway may narrow access and cannot override a denial; indistinguishable callers share one profile; a caller's token is not passed through to the device; and the tool list does not vary per connection. The document MUST record what the cited revision says about per-caller tool lists, the question tracked in issue #9.

**Evidence and reporting**

- **FR-039**: Every factual claim about the protocol, the SDK, another client or a gateway MUST be labelled as observed, documented, inferred or untested. Observed, documented and untested results MUST be reported separately, and observations per platform.
- **FR-040**: Sources MUST be the official specification and the official repositories of the products discussed, each cited by URL pinned to a revision or version. A source that could not be opened MUST be listed as "not retrieved in this run" with its URL and the reason; nothing may be attributed to it; a search-result summary is not a read.
- **FR-041**: The document MUST list in one place every point where the protocol or the SDK changes, adds to or constrains the mail contract of decision 02, or leaves a choice to SP-004 or SP-005, so that dependent work starts from the revised contract.
- **FR-042**: The document MUST end with a report of changed files, commands run, actual results, skipped checks and the next decision, with a table answering each pass criterion of the prompt. It MUST NOT claim a pass that was not observed.
- **FR-043**: Any question the work cannot settle MUST be a tracked issue referenced by its identifier, never an inline note to do it later. An existing issue that already covers the question MUST be referenced instead of duplicated.

### Key Entities

- **Prototype**: The server, the probe, the transcript and the check under `experiments/mcp/`. An experiment, not part of the shipped program.
- **Mock server**: The smallest MCP server that answers discovery, lists `mail.search` and calls it against the fixture store.
- **Mock provider**: The part of the mock server that evaluates a search on the fixtures by decision 02's rules. Not a mail provider.
- **Stand-in grant**: One of a small closed set of built-in allow rules: whether `mail.search` is granted and for which aliases. Not the policy engine.
- **Probe**: The independent client that sends requests and checks replies. Shares nothing with the server.
- **Exchange**: One request and its reply, or a request and the observation that no reply is due.
- **Transcript**: The committed, sanitized record of the exchanges, in a canonical form.
- **Protocol-level error**: A reply saying the request could not be handled as a tool call at all.
- **Tool-level error**: A tool result marked as an error, carrying one code from the closed set.
- **Mapping**: The table from each outcome of the mail contract to the MCP reply that carries it.
- **Contract revision**: A change or addition to decision 02's contract that the protocol or the SDK made necessary, with its failing example.
- **SDK record**: The SDK's version, origin, licence, toolchain, revisions implemented and dependency footprint, each labelled.
- **Cross-check**: A run of a separately developed MCP client against the mock server, observed once and reported apart from the transcript.
- **Remote path**: Remote client, gateway or broker, device link, device service, mail operation. Analysed, not built.
- **Responsibility**: One of pairing, routing, authentication, timeout or revocation, with what MCP supplies and what remains Sammy's.
- **Build option**: Extending an existing gateway, or owning a small broker.
- **Recommendation**: A verdict for the local path or the remote path, with the evidence that would change it.
- **Source**: A cited reference with its URL, pin and retrieval status.
- **Claim**: A factual statement labelled observed, documented, inferred or untested.
- **Platform observation**: Whether the check was observed to pass on one of the six supported platforms (`CheckObservation` in the data model).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: One documented command, run on a clean checkout with no mail application or account, reproduces the committed transcript with zero differing bytes.
- **SC-002**: Two consecutive captures are identical, and the transcript contains zero values that differ between machines, users or runs; a platform is reported as passing only where a run was observed.
- **SC-003**: The valid search returns exactly the five recorded IDs in the recorded order, and 100% of the requests recorded in the fixture contract give their recorded outcome when sent through the protocol.
- **SC-004**: A call to an unlisted tool and a call to a nonexistent tool receive replies with zero differences other than the request identifier; a listed tool is refused for a mailbox outside the grant; and in 100% of refused, hidden, unknown and invalid calls the mock provider is observed, by a spy, not to have been reached.
- **SC-005**: Across every error reply and every diagnostic line produced by the automated check, zero contain a caller-supplied value, message contents or work-account data, apart from the listed exceptions the specification requires.
- **SC-006**: 100% of the lines the server writes to standard output are single protocol messages, in every exchange of the automated check.
- **SC-007**: 100% of requests sent by the probe carry the protocol version and the client capabilities; a request lacking either, a request for another revision, and the older handshake are each refused, and none is executed.
- **SC-008**: Every outcome of `mail.search` that a fixture store or the stand-in grant can produce appears in the mapping with the reply that carries it, and every contract revision is listed with a reproducible example, verifiable from one table each.
- **SC-009**: The federation analysis covers all five named responsibilities with no blank entry, states for each what the protocol supplies and what remains Sammy's, and compares both build options on cost and on security.
- **SC-010**: The local and the remote recommendation are stated separately, each with exactly one verdict and the evidence that would change it, and neither contradicts a verdict of decision 01.
- **SC-011**: 100% of factual claims about the protocol, the SDK, other clients and gateways carry a label; 100% of documented claims cite a pinned URL; zero are attributed to a source listed as not retrieved.
- **SC-012**: The shipped program's behaviour and dependency set are unchanged, and the change adds no tool other than `mail.search`, no network use and no real data.
- **SC-013**: The closing report lists changed files, commands run, actual results and skipped checks; every skipped or failed check has a stated reason; every open question is linked to a tracked issue; and the deliverables contain zero inline notes deferring work.

## Assumptions

- Decisions 01 and 02 stand as written. Both are on unmerged branches (pull requests #11 and #22) and their acceptance by the maintainer is pending; this feature is built on the recorded assumption that they are accepted unchanged.
- MCP revision 2026-07-28 is the authority, as decision 01 states. The published specification site cannot be reached from the working environment, so the specification is read from its source repository at a pinned revision, as in decisions 01 and 02.
- This work is carried out on one Linux host. Other platforms are observed only through continuous integration, after a pull request exists, and are reported as not observed until a run has been read.
- The stand-in grant exists only to produce the forbidden and hidden exchanges. How grants are stored, matched and reported belongs to SP-004, which may replace the provisional `denied` shape.
- The mock provider reuses decision 02's rules and its recorded cases. Message IDs are the fixture labels, as decision 02 permits for a fake provider; minting opaque IDs belongs to SP-005.
- A client-launched stdio server is acceptable here because the provider is fake and the data synthetic (decision 01, verdict for L1). The owner-started service and its relay (L2) are recommended or not by this decision, and built by SP-005.
- Federation is analysed from documents. No gateway, broker, HTTP endpoint, pairing or credential is created, and no vendor product is installed or signed in to.
- A separately developed client used for the cross-check is a development tool run by hand. It is not a dependency of the prototype and not part of its automated check.
- The reader is the maintainer or the author of a later spec, comfortable with protocol and security terms.
