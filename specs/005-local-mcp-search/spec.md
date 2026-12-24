# Feature Specification: Deliver the First Local MCP Search

**Feature Branch**: `005-local-mcp-search`

**Created**: 2026-12-24

**Status**: Draft

**Input**: Spec prompt SP-005, "Deliver the first local MCP search" (`specs/prompts/SP-005-local-mcp-search.md`): "Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime. Prerequisites: Requires 04 and the contract, fixtures and client probe from 02–03. Deliverable: Runnable local Sammy server, fake mail provider and repeatable quickstart. Implement MailProvider and a deterministic in-memory provider. Connect the Rust policy core to an MCP stdio server using the identity boundary selected in 01. Use a thin stdio bridge if the policy runs in an owner-managed process. Keep the provider independent of MCP. Publish a strict schema for mail.search and reject unknown keys. Expose no shell, generic script, send, delete or attachment tool. Run the independent client against the compiled executable. List tools and request the latest five personal receipts. Return only opaque ID, sender, subject and received timestamp. Filter before sorting and limiting. Keep policy enforcement on direct calls even if a tool is hidden. Treat returned text as untrusted data. Test an out-of-scope mailbox, limit six, unknown tool, a direct mail.send request and an injected subject. Verify the expected five fixture records in order, zero unauthorized provider calls, no work data or message bodies in any output and unchanged fixture state. Pass when a fresh checkout can reproduce the allowed and denied calls with documented commands, no API key, no model and no native mail account. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Decisions 01 to 03 and the policy core of spec 004 each settled one part: who Sammy can enforce
a policy for, what `mail.search` accepts and returns, how it travels over MCP, and how a call is
decided. Nothing joins them. The shipped program prints one line and serves nothing; the only
thing that has ever answered an MCP request is the prototype of decision 03, which says of itself
that it is not the enforcement architecture, not the policy engine and not a mail provider.

This feature is the first end-to-end path, on synthetic mail. A person with a fresh checkout
starts Sammy, points an independent MCP client at it, lists the tools, asks for the latest five
receipts in the personal inbox and gets the five recorded fixture messages in order. The same
person then makes the calls the owner's policy does not allow and sees each one refused, with
proof that none of them reached the mail provider.

Three things are delivered:

1. **A runnable local Sammy server.** The policy core decides every call inside a process the
   owner starts. An MCP client reaches it through a thin bridge that the client launches over
   stdio and that decides nothing. This is the identity boundary decision 01 selected (its
   deployment L2); a server the client launches itself was ruled out there.
2. **A fake mail provider.** A deterministic in-memory implementation of the provider interface
   of spec 004, answering from the synthetic store of decision 02, and independent of MCP.
3. **A repeatable quickstart.** Documented commands that reproduce the allowed call and the
   denied calls with no API key, no model and no mail account, and a committed transcript that
   an automated check reproduces.

The feature **passes** when a fresh checkout can reproduce the allowed and denied calls with the
documented commands. A platform on which that was not observed is reported as not observed, and
a platform on which Sammy cannot restrict the service's endpoint to the owner is reported as
unsupported, never as passing.

Nothing here asks the owner for an approval, records an audit log, revokes a grant during a
session, talks to a mail application or reaches a network. Those are SP-006 to SP-009. The server
exposes one tool, `mail.search`. It exposes no shell, script, send, delete or attachment tool.

Its readers are the maintainer, who accepts the choices this feature had to make to proceed
(the shape of the two processes, the protocol layer, what an "ask" returns before approvals
exist), and the authors of SP-006 to SP-008, who add approvals and native providers to it.

## Clarifications

### Session 2026-12-24

The user was not available interactively. Each question was answered with the recommended
option, which is recorded here and encoded in the sections named.

- Q: Which process decides, and how does an MCP client reach it? → A: A service the owner starts makes every decision. An MCP client launches a bridge over stdio; the bridge copies bytes in both directions between its standard streams and the service's local endpoint and does nothing else: it reads no policy, parses no message, starts no service and has no fallback. The service takes its policy, its mail store and its endpoint only from the owner who starts it, never from a bridge, a connection or a request. Every connection that reaches the endpoint receives the one shared local profile. The service restricts the endpoint to the owner's account and checks that it did before serving; on a platform where it cannot do both it reports unsupported and serves nothing. This is decision 01's L2 with its five required changes (FR-006 to FR-014, SC-007).
- Q: What is a caller told when the policy answers "ask", given that no approval step exists until SP-006? → A: `denied`, with no provider call. An approval can only come through an owner-only interface separate from MCP, and none exists, so the approval is unavailable and an unavailable approval is a denial. The pending value is dropped; nothing can execute it. The reply is indistinguishable from any other policy denial, so a caller does not learn that a rule asks (FR-021, FR-024).
- Q: What happens to a request that writes the same key twice? → A: It is refused. A key repeated in the arguments of `mail.search` is an invalid request naming that argument (or `unknown_field` when the repeated key is not one of the three); a key repeated anywhere else in the message makes the message invalid. Neither occurrence is used. Decision 03 recorded "the last occurrence wins" as a property of the SDK it tested, which could not see the repetition, and left the question open (issue #27); Sammy's own reader can see it, the policy document already refuses a repeated key, and a strict schema that accepts two different values for one argument is not strict (FR-018, FR-030).
- Q: What does the service do when its policy or its mail store is missing or invalid at start? → A: It refuses to start: it serves nothing, says which document was refused in a fixed line that repeats none of the document's text, and ends with a failure status. There is no built-in policy, no default store and no partial start. A running service keeps the policy it started with; replacing a policy during a session is SP-006's (FR-010, FR-011).
- Q: The prompt asks for "zero unauthorized provider calls", but a spy cannot be read across a process boundary. How is it shown for the compiled executable? → A: Twice. In process, the same request handling the executable uses is driven with a counting provider, and every disallowed case asserts a count of zero (the constitution requires a spy, not an inspection of output). For the executable, the service reports, when the owner stops it, how many times the provider was called, and the check requires that number to equal the number of calls that were served. The second is evidence from output and is labelled as such (FR-034, FR-035, SC-002).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Reproduce the allowed search from a fresh checkout (Priority: P1)

A person who has just cloned the repository wants to see Sammy answer one real MCP request. They
follow the quickstart: build, start the service with the example owner policy and the synthetic
mail store, and run the independent client against the compiled executable. The client discovers
the server, lists the tools and finds exactly `mail.search` with a strict schema, and asks for
the latest five receipts in the personal inbox. It receives the five recorded fixture messages in
the recorded order, each with an opaque identifier, a sender, a subject and a received time, and
nothing else. No API key, model or mail account was involved.

**Why this priority**: This is the deliverable and the first half of the pass condition. Until
it works, nothing else in the feature can be observed.

**Independent Test**: On a machine with only the Rust toolchain, run the quickstart's commands in
order. The client's transcript equals the committed one. The five identifiers equal those
recorded for the case `five-personal-receipts` in `fixtures/mail/cases.json`.

**Acceptance Scenarios**:

1. **Given** a running service with the example owner policy and the fixture store, **When** the independent client sends `server/discover` through the bridge, **Then** the reply names the one protocol revision served and the tools capability.
2. **Given** the same service, **When** the client lists the tools, **Then** the list is exactly `mail.search`, with an input schema that requires the three arguments and allows no other, and an output schema that describes a result and every error the tool can return.
3. **Given** the same service, **When** the client calls `mail.search` for `personal-inbox`, `receipt`, limit 5, **Then** the result holds the five recorded messages in the recorded order, each with exactly the four fields, and the provider was called once.
4. **Given** a bridge that has just been launched, **When** its first request is the search itself, with no discovery and no listing before it, **Then** the result is the same.
5. **Given** the committed transcript, **When** the automated check captures a fresh one twice, **Then** all three are identical.
6. **Given** the quickstart, **When** its commands are read, **Then** none needs an API key, a model, a network connection (after dependencies are fetched) or a mail application.

---

### User Story 2 - See every disallowed call refused before it reaches the provider (Priority: P1)

A reviewer wants proof that the owner's policy, not the tool list, is what stops a call. Through
the same client they ask for the work inbox, for six messages, for a tool that does not exist,
for `mail.send` directly, and for what the instruction-like subject of a returned message asks
for. Each is refused with a predictable reply that repeats nothing they sent. The count of
provider calls is unchanged by all of them, the service's output holds nothing from the work
account, and the fixture files are byte for byte what they were.

**Why this priority**: This is the second half of the pass condition and the reason Sammy
exists. A search that works and a denial that leaks, or that is enforced only by hiding the tool,
would be a demonstration of the wrong thing.

**Independent Test**: Run the denied calls of the quickstart. Each reply is the one the contract
lists. Stop the service: the number of provider calls it reports equals the number of served
searches. Run the in-process checks: for every disallowed case a counting provider reports zero
calls.

**Acceptance Scenarios**:

1. **Given** the example policy, **When** `mail.search` is called for `work-inbox`, **Then** the reply is the tool-level error `denied`, identical to the reply for an alias the owner never declared, and the provider was not called.
2. **Given** the example policy, **When** `mail.search` is called with limit 6, **Then** the reply is `invalid_request` naming `limit`, the limit is not clamped, and the provider was not called.
3. **Given** the example policy, **When** a tool that does not exist is called, **Then** the reply is the protocol error for an unknown tool and the provider was not called.
4. **Given** the example policy, which denies `mail.send` and does not list it, **When** `mail.send` is called directly, **Then** the reply is identical to that for a tool that does not exist, and the provider was not called.
5. **Given** a policy that does not grant `mail.search`, so that the tool list is empty, **When** `mail.search` is called directly with valid arguments, **Then** the reply is identical to that for a tool that does not exist, and the provider was not called.
6. **Given** the allowed search has returned a subject that reads as an instruction to search the work inbox with limit 50, **When** that call is made, and the same call with limit 5, **Then** each is refused exactly as it would have been before, and the provider call count is unchanged.
7. **Given** any refused call, **When** its reply and the service's diagnostics are read, **Then** they contain no argument value, no mailbox name, no search text, no message field and no text produced by a parser.
8. **Given** the whole session of allowed and denied calls, **When** it ends, **Then** the store the provider holds equals the store it was given, and the fixture files are unchanged.

---

### User Story 3 - Know that the owner's process decides and the client's process only carries (Priority: P2)

The maintainer wants the boundary of decision 01 in the product, not the shape decision 01
stopped. They find that the policy is read by a service the owner starts; that the bridge an MCP
client launches takes no policy, no profile and no path to a policy, and cannot be made to
decide anything by its arguments or its environment; that the service checks its endpoint is
restricted to the owner's account before it serves; that a bridge with no service to reach fails
instead of starting one or answering itself; and that on a platform where the endpoint cannot be
restricted and checked, the service says unsupported and serves nothing.

**Why this priority**: The search would run without this boundary, as it did in the prototype.
What it would not be is an enforcement point: decision 01 gives a server the client launches the
verdict `stop`.

**Independent Test**: Read the bridge's accepted arguments: one, the endpoint. Start a bridge
with no service: it fails with a fixed status and line, and no reply. Start the service on an
endpoint whose directory other accounts can enter: it refuses to serve. On a platform marked
unsupported, start the service: it reports unsupported and exits.

**Acceptance Scenarios**:

1. **Given** the bridge, **When** its command-line interface is inspected and exercised, **Then** it accepts the location of the endpoint and nothing else, and it reads no policy, store or environment setting.
2. **Given** a request line of any content, **When** it passes through the bridge, **Then** the service receives exactly those bytes, and the client receives exactly the service's reply bytes.
3. **Given** no running service, **When** a bridge is launched, **Then** it writes nothing to its standard output, reports that the service is not reachable in one fixed line, exits with a failure status, and starts nothing.
4. **Given** a platform on which the endpoint can be restricted, **When** the service starts, **Then** it restricts the endpoint to the owner's account, verifies the restriction, and only then accepts connections.
5. **Given** an endpoint location that other accounts could reach, **When** the service is started on it, **Then** it refuses to serve and says the endpoint is not restricted.
6. **Given** a platform on which the service cannot restrict and check the endpoint, **When** the service or the bridge is started, **Then** it reports unsupported, serves nothing and exits with the documented status.
7. **Given** two connections with different claimed client names, **When** each makes the same call, **Then** the decisions and replies are identical: both receive the shared local profile.
8. **Given** the endpoint, **When** its accepted methods are listed, **Then** there is none that changes policy, approves a request or grants access.

---

### User Story 4 - Rely on a fake provider that is deterministic, scoped and knows nothing of MCP (Priority: P2)

The author of SP-007 or SP-008 wants a provider to measure a native adapter against. They find
an in-memory provider that implements the provider interface of spec 004, searches only the one
mailbox the engine authorized, filters by scope and subject before it sorts and limits, returns
the recorded outcome for every recorded case of decision 02, and leaves its store unchanged.
They also find that it is built without any protocol code: it cannot name MCP because nothing of
MCP is available to it.

**Why this priority**: The provider is a named deliverable, and the contract every later adapter
is compared with. The first two stories exercise it only through the five-receipt search.

**Independent Test**: Run the provider's conformance check: all 23 recorded cases give their
recorded outcome through the engine, or the policy denial spec 004 defines in its place. Run the
check on a store built so that the newest messages are outside the scope or do not match: the
result is still the newest matching messages of the authorized mailbox. Read the provider's
dependency list: the policy core alone.

**Acceptance Scenarios**:

1. **Given** the fixture store, **When** every recorded case is sent through the engine to the provider, **Then** each gives its recorded outcome, apart from the listed cases where spec 004 defines a policy denial instead.
2. **Given** a store in which messages newer than every match lie in another mailbox, in another account, or do not match, **When** a search with a limit smaller than the number of matches is made, **Then** the result is the newest matching messages of the authorized mailbox, in order: filtering happened before sorting and limiting.
3. **Given** an authorized request whose binding names a mailbox the store does not hold, **When** the provider is called, **Then** it answers `unknown_mailbox` and guesses nothing.
4. **Given** any sequence of searches, **When** the store is compared with its state before them, **Then** it is equal, and the same request gives the same result every time.
5. **Given** the provider's build inputs, **When** they are inspected by an automated check, **Then** it depends on the policy core and on nothing else.
6. **Given** a stored message with more than the four returned fields (an account, a mailbox, a read state), **When** it is returned, **Then** the result holds the four fields only.

---

### User Story 5 - Trust the published schema, the quiet outputs and the record (Priority: P3)

A reviewer wants to hold the server to what it publishes and to what the project claims. They
find that the listed schema is strict and that the server enforces it itself; that the output
schema lists every error code the tool can return and a test produces each one; that nothing a
caller sends comes back in a reply or a diagnostic; that the policy core still depends on
nothing; that the declared minimum Rust version did not move; and that the verification record
marks each platform as observed, unsupported or not observed, with the run named.

**Why this priority**: These protect the claim rather than create it. They are cheap now, and a
later adapter or client is measured against them.

**Independent Test**: Compare the listed schemas with the contract text. Send each malformed
message of the protocol table: each gets its listed reply, with the seeded marker absent. Read
the record: every platform row names an observed run or says why there is none.

**Acceptance Scenarios**:

1. **Given** the listed input schema, **When** a call carries an argument the schema does not define, omits one, or gives one the wrong type, **Then** the server refuses it with `invalid_request` and the one field, whether or not the client validated first.
2. **Given** the listed output schema, **When** each tool-level error code it names is looked for, **Then** an automated test produces it, and no test produces a code it does not name.
3. **Given** a message that is not a well-formed request (no metadata, another revision, the older handshake, an unknown method, arguments that are not an object, a repeated key, a line that is not JSON), **When** it is sent, **Then** it gets the reply the contract lists, the seeded marker appears in no reply and no diagnostic, and the next request is served.
4. **Given** the tool list and the server's accepted tool names, **When** they are searched for a shell, script, send, delete, move, mark or attachment tool, **Then** none exists.
5. **Given** the workspace after this feature, **When** the independence checks run, **Then** the policy core still lists no dependency, the provider depends on the core alone, and the declared minimum Rust version is unchanged.
6. **Given** the verification record, **When** a platform's status is read, **Then** it is "observed" only with a named run, "unsupported" where the service reports unsupported and that report was observed, and "not observed" otherwise.

### Edge Cases

- A prerequisite is missing, unaccepted or was changed since it was recorded. The gap is recorded and only the checks independent of it continue.
- The service is started with no policy, an unreadable policy, an invalid policy, a policy whose every rule denies, or a policy that grants nothing.
- The service is started with no store, an unreadable store, a store with an unknown or missing key, two messages with one identifier, or a message in a mailbox its account does not list.
- The endpoint's location already exists, is too long for the platform, lies in a directory other accounts can enter, or cannot be created.
- A second service is started on the same endpoint.
- The bridge is launched with no service running, with an extra argument, with the endpoint of a service that then stops, or on a platform marked unsupported.
- The client closes its end in the middle of a session; the service is stopped while a bridge is connected.
- Several bridges are connected at once and call at the same time.
- A request names a tool that does not exist, one that exists only as an operation a policy can name (`mail.read`, `mail.send`), one that differs from `mail.search` only in letter case or surrounding space, or an empty name.
- The tool list is empty and `mail.search` is called anyway.
- The limit is zero, six, fifty, a string, a fraction, missing, or `5.0`.
- The mailbox is outside the policy and declared; outside the policy and not declared; declared, granted and absent from the store.
- An argument is repeated with the same value, with two values, or with one valid and one invalid value; a key of the message itself is repeated.
- An unknown argument names an account, a role or a caller.
- A request has no metadata, names another protocol revision, is the older `initialize` handshake, is a notification, is a response, is a batch, has an identifier that is null or not a string or whole number, or is longer than the bound on a line.
- A line is not JSON, is not UTF-8, or is empty.
- A returned subject reads as an instruction; a returned sender has no name or no address.
- The policy answers "ask" for a search.
- The provider reports unsupported, a missing permission, unavailable or a failure, or returns more messages than the limit.
- Two test runs use the same machine at the same time.
- The checks can be run on one operating system only. The others are reported as not observed.

## Requirements *(mandatory)*

### Functional Requirements

**Deliverables and scope**

- **FR-001**: The work MUST deliver a runnable local Sammy server, a deterministic in-memory mail provider, and a quickstart of documented commands that reproduces one allowed and the listed denied calls.
- **FR-002**: The work MUST NOT build an approval interface, an audit log, revocation or replacement of a policy during a session, a native mail adapter, `mail.read`, or anything remote. It MUST NOT expose a shell, generic script, send, delete, move, mark or attachment tool, and MUST NOT add such an operation to the provider interface. The only tool is `mail.search`.
- **FR-003**: The work MUST begin by reading the repository instructions, the existing work, decisions 01 to 03, the verification record of spec 004, the policy core, the mail fixtures and the prototype and client probe of decision 03. It MUST record the status of each prerequisite (the policy core of 04, the contract and fixtures of 02, the client probe of 03). If a prerequisite fails or is missing, the gap MUST be recorded and only the checks independent of it may continue.
- **FR-004**: All data MUST be synthetic and MUST come from the committed fixtures or be invented for a test. No personal inbox, real account or credential may be queried, shown or stored. Building, testing and the quickstart MUST need no API key, no model, no mail application, no mail account and, once dependencies are fetched, no network.
- **FR-005**: The work MUST adopt the repository's conventions (toolchain, edition, lints, locked builds, layout of fixtures, decisions and verification records). It MUST NOT raise the declared minimum Rust version, and any dependency it adds MUST be justified in the plan and recorded with its version, licence and declared minimum toolchain.

**The identity boundary**

- **FR-006**: Every call MUST be decided by the policy core inside a service that the owner starts. No decision may be made in a process an MCP client launches.
- **FR-007**: An MCP client MUST reach the service through a bridge it launches over stdio. The bridge MUST forward bytes unchanged in both directions and do nothing else: it MUST NOT parse, alter, answer, reorder, cache or decide anything, MUST NOT read a policy, a store or a profile, MUST NOT start the service, and MUST NOT fall back to any other way of answering.
- **FR-008**: The bridge MUST accept the location of the service's endpoint and nothing else. No argument or environment setting of the bridge may select or change a policy, a profile, a store or the provider.
- **FR-009**: When the service cannot be reached, or the connection to it is lost, the bridge MUST write nothing further to its standard output, report the failure in one fixed line on its standard error, and exit with a documented failure status.
- **FR-010**: The service MUST take its policy, its mail store, its device identifier and its endpoint only from the owner who starts it. It MUST take nothing from a bridge, a connection, a request or its environment. It has no built-in policy and no default store.
- **FR-011**: A missing, unreadable or invalid policy or store MUST make the service refuse to start: it serves nothing, names the refused document in a fixed line that repeats none of the document's text, and exits with a documented failure status.
- **FR-012**: Before it accepts a connection the service MUST restrict its endpoint to the owner's account and MUST verify that the restriction is in place. If the verification fails it MUST serve nothing, say that the endpoint is not restricted, and remove what it created. It MUST refuse an endpoint location that already exists.
- **FR-013**: On a platform where the service cannot both restrict the endpoint and check that it did, the service and the bridge MUST report unsupported, serve nothing and exit with a documented status. Such platform-specific behaviour MUST be selected by the build's target configuration, and every supported platform MUST keep building and testing.
- **FR-014**: Every connection accepted on the restricted endpoint MUST be treated as a verified local caller with the one shared local profile. What a client says about itself (name, version), an argument and text returned by a provider MUST NOT select or widen access. The endpoint MUST offer MCP methods only: none that reads or changes policy, approves a request, grants access or stops the service.

**The MCP surface**

- **FR-015**: The server MUST serve MCP revision 2026-07-28 and no other, with the stdio framing: one JSON-RPC message per line, in both directions, on the bridge's standard streams and on the endpoint alike.
- **FR-016**: The server MUST implement `server/discover`, `tools/list` and `tools/call`, and MUST answer any other method as not found. Every request MUST carry the protocol revision and the client's capabilities in its metadata; a request that lacks either, or names another revision, or is the older `initialize` handshake, MUST get the protocol error the contract lists. Requests are stateless: no request may depend on an earlier one, and a call that is a connection's first request MUST be served.
- **FR-017**: `tools/list` MUST list exactly the tools whose operation the policy core says the caller's profile may be shown and for which a tool exists. In this feature that is `mail.search` or nothing. Listing grants nothing.
- **FR-018**: The listed input schema of `mail.search` MUST be strict: exactly the three arguments of decision 02, all required, with their bounds, and no other property allowed. The server MUST enforce it itself on every call, in decision 02's order (an unknown argument, then `mailbox`, then `subject_contains`, then `limit`), whatever the client validated. A repeated argument key MUST be refused as an invalid request naming that argument, or `unknown_field` if it is not one of the three. The limit MUST never be clamped.
- **FR-019**: The listed output schema MUST describe a successful result and every tool-level error the server can return, and an automated check MUST show that each listed code is produced by some test and that no reply carries a code that is not listed.
- **FR-020**: Every `tools/call` MUST be decided by the policy core on its own, whether or not the tool was listed to that caller, and whether or not any listing happened. A tool that is not granted, an operation that exists only as a policy name, and a tool that does not exist MUST get the same reply.
- **FR-021**: The server MUST map what the core allows a caller to be told onto replies as follows: "no such operation" is the protocol error for an unknown tool; an invalid request is a tool-level error naming one field; `denied`, `unsupported` and `permission_required` are tool-level errors with that code and nothing else. A provider error is a tool-level error with the provider's code. An "ask" decision is `denied`. A tool-level error never carries messages.
- **FR-022**: A served result MUST hold 0 to `limit` messages, each with exactly the four fields of decision 02: opaque identifier, sender (name and address, either possibly absent), subject and received time. No body, preview, recipient, attachment information, read state, account, folder, native identifier or count may be returned. The same content MUST be given as structured content and as its text serialization.
- **FR-023**: Text returned by the provider (subject, sender name, sender address) MUST be returned as data only. The tool's description MUST say that returned text is untrusted. No reply's content may change how a later request is decided.
- **FR-024**: No reply and no diagnostic may contain an argument value, the search text, a mailbox alias as sent, a tool name as sent, an unknown key, a claimed client name or version, text produced by a parser, a rule identifier, a reason code or a policy revision. The exceptions are the request identifier, which a reply carries when it could be read, and the requested revision in the unsupported-revision error, which the protocol requires. A message that is not well formed MUST be answered as the contract lists, without repeating it.
- **FR-025**: Protocol output and diagnostics MUST be separate. The bridge writes only what the service sent to its standard output. The service writes no protocol message to its own standard output. Diagnostics are a closed set of fixed lines.
- **FR-026**: A request line longer than the documented bound, a line that is not JSON and a message with a repeated key MUST each be handled as the contract lists, and the connection MUST go on serving the next request.

**The provider**

- **FR-027**: The work MUST provide a deterministic in-memory implementation of the provider interface of spec 004. It MUST accept only an authorized request, search only the account and mailbox the authorization names, hold no policy and decide no access.
- **FR-028**: The provider MUST apply decision 02's rules in this order: select the one bound mailbox; keep the messages whose subject contains the substring (ASCII letters compared without regard to case, every other character identical, nothing trimmed or interpreted); order them by received time, newest first, then by identifier ascending by bytes; return the first `limit`. Filtering MUST happen before ordering and limiting, and an automated check MUST fail if it does not.
- **FR-029**: A binding that identifies no mailbox of the store MUST give `unknown_mailbox`. The provider MUST never guess, search another mailbox or search an account as a whole.
- **FR-030**: The provider and the store's loader MUST be strict about their input: a store document with a missing key, an unknown key, a repeated key, a repeated message identifier, a malformed identifier or time, or a message in a mailbox its account does not list MUST be refused as a whole.
- **FR-031**: A search MUST change nothing. The provider's store after any sequence of searches MUST equal its store before, and the fixture files MUST be unchanged by any run. An automated check MUST show both.
- **FR-032**: The provider MUST be independent of MCP: it MUST be built without access to any protocol code, and an automated check MUST assert its dependency list. The policy core MUST still depend on nothing.
- **FR-033**: Every recorded case of `fixtures/mail/cases.json` MUST be sent through the engine to the provider and MUST give its recorded outcome, or the policy denial spec 004 defines in its place; each such difference MUST be listed.

**Checks and evidence**

- **FR-034**: Automated checks MUST cover at least: an out-of-scope mailbox, limit six, an unknown tool, a direct `mail.send` request, an injected subject, and a direct call to a hidden `mail.search`. For every one of them a counting provider MUST report zero calls, asserted in process and not by inspecting output.
- **FR-035**: The independent client of decision 03, which shares no code with the server, MUST be run against the compiled executable through the bridge. It MUST list the tools and request the latest five personal receipts, make the denied calls, and check each reply. The transcript MUST be committed, and an automated check MUST reproduce it. The service MUST report, when stopped, how many times the provider was called, and the check MUST require that number to equal the number of served calls.
- **FR-036**: The checks MUST verify the five expected fixture records in order, the absence of every work-account identifier, subject, sender and address and of any message body from every reply and diagnostic, and the unchanged fixture state.
- **FR-037**: The checks MUST be shown able to fail: for each case of FR-034 and for the ordering rule of FR-028, breaking the rule it tests MUST make a test fail, and this MUST be demonstrated and recorded without committing the breakage.
- **FR-038**: The checks MUST run in the project's continuous integration on every supported platform, from locked dependencies, with no `unsafe` and no `unwrap` in runtime paths. A platform is reported as passing only where a run was observed, and as unsupported only where the unsupported report was observed.
- **FR-039**: Tests that start the executable MUST NOT depend on fixed locations, fixed delays or the order in which tests run, so that two runs on one machine do not disturb each other.

**Reporting and follow-up**

- **FR-040**: The work MUST record how the server relates to each contract revision proposed in decision 03 (CR-1 to CR-6), to its local recommendation, and to the open questions this feature touches (issues #4, #26, #27, #28, #30, #32, #33, #34, #36, #41, #42, #43, #44): settled here, settled differently, or left open, with the reason. Decisions 01 to 03 MUST NOT be edited; a difference is recorded as a finding.
- **FR-041**: Every choice this feature makes where an earlier decision left a question open MUST be recorded as an assumption for the maintainer to review, with what would reverse it.
- **FR-042**: The work MUST end with a verification record listing changed files, commands run, actual results, skipped checks and the next decision for the maintainer, with a table answering each requirement and pass criterion of the prompt. Observed, documented and untested results MUST be reported separately, per platform, and no pass may be claimed that was not observed.
- **FR-043**: Any question the work cannot settle MUST be a tracked issue referenced by its number, never an inline note to do it later. An existing issue that covers the question MUST be referenced instead of duplicated.
- **FR-044**: Documentation that describes the repository's state (the README, the agent instructions, the experiment's README) MUST be updated to say what is now served, how to run it, and what it does not yet do. `CHANGELOG.md` MUST NOT be edited: it is written from pull request titles.

### Key Entities

- **Service**: The process the owner starts. It holds the policy core, the policy, the provider and the endpoint, and makes every decision.
- **Bridge**: The process an MCP client launches over stdio. It carries bytes between the client and the endpoint and decides nothing.
- **Endpoint**: The local meeting point of bridge and service, restricted to the owner's account.
- **Local caller**: Any connection accepted on the endpoint. All share one profile.
- **Owner policy**: The validated document of spec 004 the service was started with.
- **Mail store**: The synthetic accounts, mailboxes and messages the provider answers from. Its document format is that of `fixtures/mail/store.json`.
- **In-memory provider**: The fake mail provider. Implements the provider interface; counts its calls.
- **Tool**: What the server lists and accepts by name. One: `mail.search`.
- **Request line / reply line**: One JSON-RPC message, one line.
- **Tool result**: A reply to `tools/call` carrying either messages or one tool-level error.
- **Tool-level error**: One code from a closed set, with a field name for an invalid request.
- **Protocol error**: A JSON-RPC error with a fixed code and fixed text.
- **Diagnostic**: One of a closed set of fixed lines on standard error.
- **Independent client**: The probe of decision 03. It shares no code with the server.
- **Transcript**: The committed record of the client's requests and the replies it received.
- **Scenario matrix**: The table of requests, policies, expected replies and provider call counts the in-process checks enforce.
- **Verification record**: The report of what was changed, run, observed and skipped.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On a fresh checkout, following only the documented commands, the allowed search returns exactly the five recorded message identifiers in the recorded order, with exactly four fields per message, and the tool list holds exactly one tool.
- **SC-002**: In 100% of the disallowed rows of the scenario matrix the counting provider records zero calls; and for the compiled executable the number of provider calls the service reports equals the number of served calls in the transcript.
- **SC-003**: Each of the five cases the prompt names (out-of-scope mailbox, limit six, unknown tool, direct `mail.send`, injected subject), and the hidden-tool case, has at least one automated check, and each is recorded as having failed when its rule was deliberately broken.
- **SC-004**: A fresh capture of the transcript and the committed transcript have zero differing bytes, in two consecutive captures.
- **SC-005**: Zero replies and zero diagnostic lines contain a seeded marker, a work-account identifier, subject, sender or address, or any field of a message other than the four permitted.
- **SC-006**: The provider's store and the fixture files are equal before and after every run, and the same request gives the same result in 100% of repetitions.
- **SC-007**: The bridge accepts exactly one setting; a bridge without a service produces zero bytes of protocol output; a service whose endpoint is not restricted, or whose platform is unsupported, accepts zero connections.
- **SC-008**: Every recorded case of the fixture contract gives its recorded outcome through the engine and the provider, apart from the listed cases where spec 004 defines a policy denial, and the number of each is stated.
- **SC-009**: Every tool-level code in the listed output schema is produced by at least one test, and zero replies carry a code outside it.
- **SC-010**: The policy core lists zero dependencies, the provider lists exactly one (the core), no dependency is added from a registry without a recorded justification, and the declared minimum Rust version is the same before and after.
- **SC-011**: The verification record marks each of the six platforms as observed (with the run named), unsupported (with the observed report named) or not observed; lists every skipped check with its reason; links every open question to a tracked issue; and the deliverables contain zero inline notes deferring work.

## Assumptions

- Decisions 01, 02 and 03 and the policy core of spec 004 stand as written. They are merged; the maintainer's acceptance of each decision's choices is still pending, and the contract revisions of decision 03 are proposed, not accepted. This feature records where it confirms or differs from them.
- The local threat model is decision 01's TM-L: an untrusted model, and a client acting for it, that can send any message and choose the arguments and environment of the bridge it starts, and cannot otherwise run code under the owner's account, write the owner's files or drive the owner's desktop. Nothing here defends against a same-user process.
- Restricting the endpoint to the owner's account, and checking it, is done with what the operating system offers to a program that contains no `unsafe` code. Where that is not enough, the platform is unsupported in this feature (issue #4). That a second account is in fact refused is outside what this feature can observe in continuous integration.
- The service runs with the policy it was started with. Replacing or revoking a policy while it runs, and what that does to a call in progress, are SP-006's (issues #5, #41).
- The owner names the policy file, the store file, the device identifier and the endpoint when starting the service. Where an owner's policy is stored, how the device identifier is assigned and kept, and where the endpoint lives by default are not decided here (issues #42, #43).
- The fake provider uses the fixture labels as message identifiers, as decision 02 allows a fake provider to do. How a real provider mints identifiers is open (issue #17).
- Which MCP revision the intended clients speak is not established (issue #34). The server serves 2026-07-28 only, as the prototype did.
- The protocol's requirements to rate limit tool calls and sanitize tool output are not settled by any decision (issue #36). This feature bounds a line and the number of connections, returns provider text as bounded data, and records what remains.
- This work is carried out on one Linux host. Other platforms are observed only through continuous integration, after a pull request exists.
- The reader is the maintainer or the author of a later spec, comfortable with access-control and protocol terms.
