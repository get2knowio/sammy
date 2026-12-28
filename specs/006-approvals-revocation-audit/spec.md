# Feature Specification: Add Local Approvals, Revocation and Audit

**Feature Branch**: `006-approvals-revocation-audit`

**Created**: 2026-12-24

**Status**: Draft

**Input**: Spec prompt SP-006, "Add local approvals, revocation and audit" (`specs/prompts/SP-006-approvals-revocation-audit.md`): "Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime. Prerequisites: Requires 05. Keep all message bodies synthetic. Deliverable: Owner approval interface, local audit log and concurrency tests. Implement mail.read for the fake provider. Require a one-time decision through a trusted owner-only interface separate from MCP. Use a minimal CLI over protected IPC where appropriate. Display verified caller, source device, account, sender and subject as inert text. Never accept approval through model arguments. Bind each grant to the caller, device, operation, normalized arguments, mailbox, message, policy revision and expiry. Resolve opaque IDs only within their original scope. Consume a grant atomically and recheck policy immediately before dispatch. Deny on timeout, unavailable UI or revocation. Define how revocation affects already-running work and suppress results no longer permitted. Record time, pseudonymous caller, tool, decision, reason code and outcome. Exclude raw arguments, message data, search text and credentials from logs and errors. Document file access and retention. Pass when approval permits exactly one read, concurrent reuse succeeds at most once, denial and timeout perform no reads, and revocation invalidates pending approvals and later searches. Scan logs for seeded private strings. Use a fake clock for expiry tests. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Spec 005 delivered the first served path: an owner-started service that decides every call, a
bridge that carries bytes, and one tool, `mail.search`, over synthetic mail. Three things it left
out are what make a permission system the owner can rely on:

- The example owner policy says `mail.read` is "ask each time". Nothing can ask. The policy core
  has no request for `mail.read` (issue #40), and the service answers every "ask" as denied
  because no interface exists through which the owner could answer.
- The owner cannot take a grant back while the service runs. The policy is read once at start,
  and what happens to a call in progress when the policy changes is undecided (issues #41, #5).
- Nothing records what was decided. The service's diagnostics say only what a caller was told,
  and say of themselves that they are not an audit record.

This feature delivers the three, on synthetic mail:

1. **`mail.read` for the fake provider.** One message, named by its opaque identifier and the
   mailbox alias it was found under, returned with a synthetic body. The identifier is resolved
   only inside the mailbox the alias is bound to.
2. **An owner approval interface.** A separate command the owner runs in a terminal, connected to
   the service over an owner-only channel that is not MCP and that an MCP client cannot use. It
   shows each waiting request as inert text and takes one answer for it. An approval becomes a
   grant that is bound to the exact request, expires, is used at most once, and is rechecked
   against the policy immediately before the provider is called.
3. **Revocation and a local audit log.** The owner can revoke while the service runs. Waiting
   approvals die, later calls are decided under the new state, and the result of work already
   running is suppressed. Every call's decision is written to a local file that holds no
   argument, no message data and no search text.

The feature **passes** when an approval permits exactly one read, concurrent reuse of an approval
succeeds at most once, a denial and a timeout perform no read, and a revocation invalidates
waiting approvals and later searches. A platform on which that was not observed is reported as
not observed; a platform on which the served path is unsupported is reported as unsupported.

Nothing here talks to a mail application, sends, deletes or moves mail, reads an attachment,
reaches a network, or identifies one local client apart from another. Those are SP-007 to SP-009
and the open questions they carry.

Its readers are the maintainer, who accepts the choices this feature had to make to proceed (the
`mail.read` contract, what the owner's interface is and how it is protected, whether a call waits
for the owner, what a revocation does to running work, what the audit log holds), and the authors
of SP-007 to SP-009, who put native providers and a remote path behind the same approvals.

## Clarifications

### Session 2026-12-24

The user was not available interactively. Each question was answered with the recommended
option, which is recorded here and encoded in the sections named.

- Q: What does `mail.read` accept and return (issue #40)? → A: It accepts exactly two arguments, both required: `mailbox`, a mailbox alias as in `mail.search`, and `id`, a message identifier as `mail.search` returns it. It returns one message: the four fields of `mail.search` and a plain-text `body`, cut to a documented bound with a flag saying whether it was cut. No attachment, recipient, header, preview, read state, account or folder is returned, and reading changes nothing in the store. An identifier that does not name a message of the mailbox the alias is bound to gives `unknown_message`, whether or not it names a message elsewhere (FR-006 to FR-012).
- Q: Does a call that needs approval wait for the owner, or return at once and expect a retry? → A: It waits. The call blocks until the owner answers or a bounded wait ends, and is then served once or answered `denied`. A caller is told nothing else: an owner's denial, a timeout, an unavailable interface, a revocation and an expired grant all read as `denied`, the same as a policy denial. The wait is set by the owner when the service starts and has a documented default (FR-020 to FR-026).
- Q: What is the owner's interface, and what stops an MCP client from using it? → A: A separate command of the same executable that the owner runs in a terminal. It reaches the service over a second local endpoint, restricted to the owner's account and checked exactly as the MCP endpoint is. Two further controls keep a client inside the threat model of decision 01 out: the service accepts the interface only with a secret it wrote, at start, to a file only the owner's account can read, so the bridge a client launches cannot speak for the owner; and the command refuses to run unless its input is an interactive terminal and takes the owner's answer only as typed there, never as a command-line argument, so a client that launches the command itself gets nothing. No MCP method, argument or metadata can approve, deny, list or revoke (FR-013 to FR-019).
- Q: What does a revocation do to work already running? → A: A waiting approval is closed and its call denied, with no read. A grant already issued and a permit already decided are void. A provider call already in progress is allowed to finish, and its result is discarded: the caller receives `denied` and the audit log records the result as suppressed. A result already written to the caller's connection is not recalled. Every later call is decided under the state the revocation left (FR-030 to FR-036).
- Q: What does the audit log hold, where, and for how long? → A: One line per event in a file the owner names when starting the service; the service refuses to start without one and refuses calls once a record cannot be written. Each line holds the time, a pseudonymous caller, the tool, the decision, a reason code and the outcome, all from closed sets or counters, plus the owner's own rule identifier and policy revision. The pseudonym is the ordinal of the connection within this run of the service: it is derived from nothing a caller sent. The file is created readable and writable by the owner's account only, is only ever appended to, and is never rotated, truncated or deleted by Sammy (FR-037 to FR-046).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Approve one read and see exactly one message returned (Priority: P1)

The owner runs the service with the example policy, in which `mail.read` asks each time, and
opens the owner's interface in a second terminal. An MCP client calls `mail.read` for one of the
receipts a search returned. The owner's terminal shows who is asking (the verified local caller
and what it merely claims to be, kept apart), on which device, for which account and mailbox, and
the sender and subject of the message, all as text that cannot act on the terminal. The owner
types an approval. The client's call, which was waiting, returns that one message with its
synthetic body. A second, identical call waits for a new answer: the first approval is spent.

**Why this priority**: This is the deliverable and the first pass criterion. Until an approval
can be given and is seen to permit exactly one read, nothing else in the feature can be observed.

**Independent Test**: In process, with a counting provider and a scripted owner: one `mail.read`,
one approval, the reply holds the one recorded message and the provider's read count is one; a
second identical call with no further approval is denied at its timeout and the count is still
one. Against the compiled service on a supported platform, the same through the bridge and the
owner's endpoint.

**Acceptance Scenarios**:

1. **Given** the example policy and an attached owner's interface, **When** `mail.read` is called for a message of the personal inbox, **Then** the interface shows the verified caller, the device, the account and mailbox, the sender, the subject and the received time, and the call has not returned.
2. **Given** that waiting request, **When** the owner approves it, **Then** the call returns that message with its body, the provider read exactly one message, and the approval no longer exists.
3. **Given** the approval has been used, **When** the identical call is made again, **Then** it waits for a new answer and is not served by the earlier one.
4. **Given** one approval and several attempts to use it at the same time, **When** they race, **Then** at most one is served and the provider read at most one message.
5. **Given** two identical calls waiting at once, **When** the owner approves one of them, **Then** exactly one call is served and the other still waits.
6. **Given** a sender or subject that contains control characters, an escape sequence, a line break or direction-changing characters, **When** it is shown to the owner, **Then** every such character appears as a visible escape and the display's own lines are intact.
7. **Given** a `mail.read` whose arguments or metadata contain the words of an approval, an approval identifier or the owner's secret, **When** it is decided, **Then** it is treated as any other call: nothing a caller sends approves anything.
8. **Given** a policy that allows `mail.read` outright, **When** it is called, **Then** it is served without asking and the owner's interface shows nothing.

---

### User Story 2 - See that a denial, a timeout and a missing owner all read nothing (Priority: P1)

A reviewer wants proof that an "ask" is a real gate. They deny a waiting request, let another run
out its wait, and make a third with no owner's interface attached. Each call returns `denied`,
indistinguishable from a policy denial, and the counting provider reports that no message was
read. They approve a fourth and hold it past the grant's expiry, using a clock the test controls:
it is denied too.

**Why this priority**: It is the third pass criterion and the reason an approval exists. An
approval that fails open on a timeout or a missing interface would be worse than none.

**Independent Test**: In process, with a clock the test advances: a denial, a wait that ends, an
absent interface, an interface that detaches during the wait, and a grant that expires before it
is used. In every case the reply is the denial and the provider's read count is zero.

**Acceptance Scenarios**:

1. **Given** a waiting request, **When** the owner denies it, **Then** the call returns `denied` and no message was read.
2. **Given** a waiting request and no answer, **When** the clock passes the end of the wait, **Then** the call returns `denied`, no message was read, and a later approval of that request is refused as no longer waiting.
3. **Given** no owner's interface is attached, **When** a call that needs approval is made, **Then** it returns `denied` at once, and the provider was not consulted at all.
4. **Given** a waiting request, **When** the owner's interface disconnects, **Then** the call returns `denied` and no message was read.
5. **Given** an approval that was granted, **When** the clock passes the grant's expiry before it is used, **Then** it is refused and no message was read; one instant before the expiry it would have been served.
6. **Given** an approval granted for one message, **When** it is presented for another message, another mailbox, another operation or another caller, **Then** it is refused and no message was read.
7. **Given** each of these outcomes, **When** the replies are compared, **Then** they are byte for byte the reply of a policy denial with the same request identifier.

---

### User Story 3 - Revoke while the service runs (Priority: P1)

The owner changes their mind. In the owner's interface they revoke. Requests waiting for approval
are closed and their calls denied. The next search, which a minute ago returned five receipts, is
refused. A read that the provider was in the middle of serving finishes inside the provider, and
its result is thrown away: the caller gets `denied`. The owner then edits the policy file to a
higher revision without the read rule and reloads it: searches work again, reads do not.

**Why this priority**: It is the fourth pass criterion, and the first time the product can take
back something it granted. Decision 01 requires the recheck before a result is released; until
now it was trivially true because the policy never changed.

**Independent Test**: In process, with a provider the test can hold inside a call: revoke with
one request waiting, one grant issued and unused, and one provider call in progress. The waiting
call and the granted call are denied with no read; the call in progress is denied and its result
is absent from every output; the next search is refused with no provider call.

**Acceptance Scenarios**:

1. **Given** a request waiting for approval, **When** the owner revokes, **Then** the call returns `denied`, no message was read, and the request can no longer be approved.
2. **Given** a search that was served before, **When** the owner has revoked and the same search is made, **Then** it is refused and the provider was not called.
3. **Given** a provider call in progress, **When** the owner revokes before it returns, **Then** the caller receives `denied`, nothing the provider returned appears in any reply, and the audit log records the result as suppressed.
4. **Given** an approval that was granted and not yet used, **When** the owner revokes, **Then** the grant is refused and no message was read.
5. **Given** a revoked service, **When** the owner reloads a valid policy with a higher revision, **Then** calls are decided under that policy, and nothing decided or approved before the revocation is usable.
6. **Given** a running service, **When** the owner reloads a policy file that is invalid, unreadable or carries different content at the same or a lower revision, **Then** no policy is in force and every call is refused until a valid one is reloaded.
7. **Given** a running service, **When** the owner reloads the policy it already has, **Then** nothing changes and waiting requests stay waiting.
8. **Given** a result that was already sent to the caller, **When** the owner revokes, **Then** it is not recalled, and the documentation says so.

---

### User Story 4 - Read what happened in a log that holds nothing private (Priority: P2)

After a session the owner opens the audit file. Each line says when something was decided, for
which connection, which tool, whether the policy allowed, asked or denied, why, and what came of
it. The owner finds the approved read, the denied one, the timeout, the revocation and the
suppressed result. A reviewer then searches the file, the service's diagnostics and every error
reply for strings that were seeded into the arguments, the search text, the client's claimed
name, the message's subject, sender and body: none is there.

**Why this priority**: The audit log is a named deliverable and a constitutional requirement. It
is second to the gates because it records them.

**Independent Test**: Run a session that contains one of every outcome with a seeded marker in
every text position a caller or a message controls. The audit file has one record per call with
the expected decision, reason and outcome; a search of the audit file, the diagnostics and the
error replies for every marker and for every field of every stored message finds nothing.

**Acceptance Scenarios**:

1. **Given** a session with an allowed search, an approved read, a denied read, a timed-out read, an unavailable interface, a revocation and a suppressed result, **When** the audit file is read, **Then** each has one record with the time, a pseudonymous caller, the tool, the decision, the reason code and the outcome the contract lists.
2. **Given** seeded markers in the arguments, the search text, an unknown tool name, an unknown argument key, the claimed client name and version, and in the subject, sender and body of stored messages, **When** the audit file, the diagnostics and every error reply are searched, **Then** no marker and no field of any stored message is found.
3. **Given** the audit file the service created, **When** its permissions are read on a supported platform, **Then** only the owner's account can read or write it; and a file that others can read is refused at start.
4. **Given** a service started without an audit file, or with one it cannot open, **When** it starts, **Then** it serves nothing and says so in a fixed line.
5. **Given** a running service whose audit file can no longer be written, **When** a call is made, **Then** it is refused, the provider is not called, and the result of the call during which the write failed is not released.
6. **Given** two connections, **When** their records are compared, **Then** each carries its own pseudonym, the same for every record of one connection, and neither pseudonym contains anything the client sent.
7. **Given** a service that is stopped and started again with the same file, **When** the file is read, **Then** the earlier records are intact and the new ones follow them.

---

### User Story 5 - Know that only the owner can answer (Priority: P2)

The maintainer wants the approval channel to be the owner's and nobody else's inside the threat
model of decision 01. They find that MCP has no method that approves, denies, lists or revokes;
that a bridge pointed at the owner's endpoint is not accepted, because it cannot present the
secret; that the owner's command launched the way a client launches a program, without a
terminal, refuses to run; that the answer cannot be passed as an argument; that only one owner's
interface is attached at a time; and that on a platform where the owner's endpoint cannot be
restricted and checked, the command reports unsupported.

**Why this priority**: The approvals of the first three stories are worth only what this channel
is worth. It is second because it is shown by refusals, after there is something to refuse.

**Independent Test**: Send every owner command as an MCP request and as tool arguments: each is
answered as any unknown method or invalid request. Connect to the owner's endpoint and send
commands without the secret, and with a wrong one: the connection is closed with no reply and no
state changed. Start the owner's command with its input not a terminal: it exits with the
documented status and line.

**Acceptance Scenarios**:

1. **Given** the MCP endpoint, **When** its methods and its tools' schemas are listed, **Then** none approves, denies, lists or revokes, and no tool argument names an approval.
2. **Given** the owner's endpoint, **When** a connection sends anything before a valid secret, or a wrong secret, **Then** it is closed without a reply, nothing changed, and the audit log records a rejected owner connection.
3. **Given** the owner's command, **When** it is started with input that is not an interactive terminal, **Then** it connects to nothing, reports that an owner terminal is required in one fixed line, and exits with a documented status.
4. **Given** the owner's command, **When** its accepted arguments are listed, **Then** there is one, the location of the owner's endpoint, and no argument carries an answer.
5. **Given** an attached owner's interface, **When** a second one authenticates, **Then** it is refused and the first is undisturbed.
6. **Given** a service started without an owner's endpoint, **When** a call needs approval, **Then** it is denied as with no interface attached.
7. **Given** a platform on which the endpoint cannot be restricted and checked, **When** the owner's command is started, **Then** it reports unsupported and exits with the documented status.
8. **Given** the secret file and the owner's endpoint, **When** their permissions are read, **Then** only the owner's account can use them, and the service removed both on an orderly stop.

---

### User Story 6 - Trust the contract, the seal and the record (Priority: P3)

A reviewer and the author of SP-007 want to hold later work to what this feature fixes. They find
a written `mail.read` contract with recorded cases a native provider can be measured against;
that the fake provider resolves an identifier only inside the authorized mailbox and changes
nothing; that the policy core still has no dependency and still offers no way to build a permit,
a grant or an authorized request outside itself; that the declared minimum Rust version did not
move; and that the verification record says, per platform, what was observed, what is
unsupported and what was not observed.

**Why this priority**: These protect the claim rather than create it.

**Independent Test**: Run the recorded read cases through the engine and the provider. Run the
core's independence check and its compile-failure checks. Read the record's platform table.

**Acceptance Scenarios**:

1. **Given** the recorded read cases, **When** each is sent through the engine to the fake provider with an approval where the policy asks, **Then** each gives its recorded outcome.
2. **Given** a message identifier that exists in another mailbox or another account, **When** it is read through an alias bound elsewhere, **Then** the outcome is `unknown_message`, identical to that of an identifier that exists nowhere.
3. **Given** any sequence of reads, **When** the store is compared with its state before, **Then** it is equal, the unread flags included, and the fixture files are unchanged.
4. **Given** the policy core after this feature, **When** its independence check runs, **Then** it lists no dependency and names no clock, thread, file, network or operating-system interface.
5. **Given** code outside the core that tries to write down, copy or reuse a grant, to dispatch without one, or to obtain a provider's result without the recheck, **When** it is compiled, **Then** it does not compile, and a check asserts each such failure.
6. **Given** the verification record, **When** a platform's status is read, **Then** it is "observed" only with a named run, "unsupported" where that report was observed, and "not observed" otherwise.

### Edge Cases

- A prerequisite is missing or was changed since it was recorded. The gap is recorded and only the checks independent of it continue.
- `mail.read` is called with no `id`, an `id` that is not text, an `id` outside the identifier syntax, an unknown argument, a repeated argument, or the three arguments of `mail.search`.
- The `id` names a message in another mailbox of the same account, in another account, in a mailbox no alias is bound to, or nowhere.
- The alias is declared and the policy does not cover it; the alias is not declared.
- The policy allows `mail.read` outright, asks for it, denies it for one mailbox, denies it entirely, or does not mention it.
- The policy asks for `mail.search`.
- The provider does not support reading, reports a missing permission, is unavailable, fails, or returns a message other than the one asked for.
- The service was started without bodies for its store.
- A body is empty, is longer than the bound, or contains text that reads as an instruction or as an approval.
- The owner approves an identifier that never existed, one already answered, one that timed out, or one closed by a revocation.
- The owner approves and denies the same request at nearly the same time, from one interface.
- Several calls wait at once; the wait of one ends while another is approved.
- The owner's interface attaches while requests are already being denied as unavailable, detaches while requests wait, or is killed.
- A second owner's interface connects; a connection to the owner's endpoint sends nothing, sends a wrong secret, sends a correct secret twice, or sends a line longer than the bound.
- The bridge is pointed at the owner's endpoint.
- The owner's command is started with piped input, with an extra argument, with an answer as an argument, or on an unsupported platform.
- The owner revokes with nothing waiting; revokes twice; revokes while a search and a read are both inside the provider; reloads while revoked.
- The reloaded policy is identical, has a higher revision, has the same revision and different content, is invalid, or cannot be read.
- The clock stands exactly at a grant's expiry, one instant before it, and far beyond it.
- The audit file does not exist, exists with records, exists and is readable by others, is a directory, or becomes unwritable while the service runs.
- The secret file or the owner's endpoint already exists from a service that was killed.
- A caller's connection closes while its call waits for approval.
- Two test runs use the same machine at the same time.
- The checks can be run on one operating system only. The others are reported as not observed.

## Requirements *(mandatory)*

### Functional Requirements

**Deliverables and scope**

- **FR-001**: The work MUST deliver `mail.read` for the in-memory provider, an owner approval interface, a local audit log, revocation while the service runs, and automated concurrency tests for the approval path.
- **FR-002**: The work MUST NOT build a native mail adapter, anything remote, a way to tell one local client from another, or a graphical interface. It MUST NOT expose a shell, generic script, send, delete, move, mark or attachment tool, and MUST NOT add such an operation to the provider interface. The tools are `mail.search` and `mail.read`.
- **FR-003**: The work MUST begin by reading the repository instructions, the existing work, decisions 01 to 03, the verification records of specs 004 and 005, the policy core, the served path and the open issues that bear on approvals. It MUST record the status of its prerequisite (the served path of spec 005 and what that rests on). If a prerequisite fails or is missing, the gap MUST be recorded and only the checks independent of it may continue.
- **FR-004**: All data MUST be synthetic: fixtures or values invented for a test. Every message body MUST be synthetic. No personal inbox, real account or credential may be queried, shown or stored. Building, testing and the quickstart MUST need no API key, no model, no mail application and, once dependencies are fetched, no network.
- **FR-005**: The work MUST adopt the repository's conventions. It MUST NOT raise the declared minimum Rust version, and SHOULD add no dependency from a registry; one that proves unavoidable MUST be recorded as a decision for the maintainer with its version, licence and declared minimum toolchain before it is used.

**`mail.read`**

- **FR-006**: `mail.read` MUST accept exactly two arguments, both required: `mailbox`, a mailbox alias with the syntax of `mail.search`, and `id`, a message identifier with the syntax of decision 02. Any other argument, a missing one, a repeated one or one of the wrong type MUST be refused as an invalid request naming one field, checked in the order unknown argument, `mailbox`, `id`. Values are never trimmed, folded or corrected.
- **FR-007**: A served `mail.read` MUST return exactly one message: its identifier, sender (name and address, either possibly absent), subject, received time and a plain-text body. The body MUST be cut to a documented bound, with a flag saying whether it was cut. Nothing else may be returned: no attachment or attachment information, recipient, header, preview distinct from the body, read state, account, folder, native identifier or count. The same content MUST be given as structured content and as its text serialization.
- **FR-008**: The identifier MUST be resolved only within the account and mailbox the alias is bound to in the policy that decided the call. An identifier that does not name a message there MUST give `unknown_message`, with no reason, whether or not it names a message anywhere else. The provider MUST never search another mailbox or guess.
- **FR-009**: A message returned by a provider that is not the one asked for MUST NOT be released; the call fails as a provider failure.
- **FR-010**: Reading MUST change nothing. The provider's store after any sequence of reads MUST equal its store before, the unread flags included, and the fixture files MUST be unchanged by any run.
- **FR-011**: The text of a message (subject, sender, body) MUST be returned as data only. The tool's description MUST say that it is untrusted. No returned text may change how a later request is decided, and a body that reads as an instruction or as an approval authorizes nothing.
- **FR-012**: `mail.read` MUST be decided by the policy core like any operation: deny by default, an explicit deny over any allow, listing separate from invocation, and a tool that is not granted indistinguishable from one that does not exist. Where a provider cannot read, the outcome MUST be `unsupported`. The contract MUST be written down with recorded cases that a later provider can be measured against.

**The owner's interface**

- **FR-013**: A decision that needs the owner MUST be given only through an owner-only interface that is separate from MCP. No MCP method, tool, argument, metadata value or text returned by a provider may approve, deny, list or revoke, or change what the interface shows as verified.
- **FR-014**: The interface MUST reach the service over a local endpoint other than the MCP endpoint, restricted to the owner's account and checked before use by the same rule as the MCP endpoint. On a platform where that cannot be done, the interface MUST report unsupported and do nothing.
- **FR-015**: The service MUST accept an owner's interface only after it presents a secret that the service created for this run and stored where only the owner's account can read it. A connection that presents no secret, or a wrong one, MUST be closed with no reply and no change of state, and MUST be recorded. The secret MUST NOT appear in any log, diagnostic, reply or error. The bridge MUST NOT be usable as an owner's interface.
- **FR-016**: The owner's command MUST refuse to run unless its input is an interactive terminal, MUST take the location of the owner's endpoint as its only argument, and MUST take each answer only as typed at that terminal. No argument, environment setting or piped input may carry an answer or disable this check.
- **FR-017**: For each waiting request the interface MUST display: the verified caller (how the connection was verified and its pseudonym); what the caller claims to be, marked as unverified and kept apart from the verified line; the deciding device; the operation; the mailbox alias and the account and mailbox it is bound to; and, for a read, the message's sender, subject and received time. Every value that a caller, a message or a document supplied MUST be rendered as inert text: no character of it may control the terminal, change text direction, start a new display line or imitate the interface's own lines.
- **FR-018**: One answer decides one waiting request. The owner MUST be able to approve or deny each waiting request, to list those waiting, to revoke, and to reload the policy. An answer for a request that is not waiting (unknown, already answered, timed out, or closed) MUST be refused and change nothing.
- **FR-019**: At most one owner's interface is attached at a time. A call that needs approval when none is attached, or whose interface detaches before answering, MUST be denied. The service MUST be startable without an owner's endpoint, in which case every such call is denied.

**Approvals and grants**

- **FR-020**: A call the policy answers "ask" MUST wait until the owner answers or a bounded wait ends. The bound MUST be set only by the owner at start and have a documented default. While it waits, nothing of the request may be executed beyond what FR-027 permits.
- **FR-021**: An approval MUST produce a grant bound to: the verified caller, the deciding device, the operation, the normalized arguments, the account and mailbox the alias was bound to, the message, the rule and policy revision under which the request was decided, and an expiry. The binding and its checks MUST live in the policy core, where the host program cannot construct, alter, copy or extend a grant.
- **FR-022**: A grant MUST be usable at most once. Its consumption MUST be atomic: of any number of concurrent attempts to use one approval, at most one reaches the provider. A grant MUST be delivered only to the call that asked.
- **FR-023**: Immediately before the provider is called, the policy core MUST recheck that the grant was issued by this engine, that the policy under which it was decided is still in force, that it has not expired, that the request presented is the request it was bound to, and that the provider still supports the operation and the operating system still permits it. Any failure MUST refuse the call without calling the provider.
- **FR-024**: The core MUST take the current time as a value given by the host, so that expiry can be tested with a clock the test controls, and MUST NOT read a clock itself. The grant's lifetime MUST be fixed by the core, not chosen by the host per call.
- **FR-025**: A caller MUST be told `denied`, and nothing more, when the owner denies, the wait ends, no interface is attached, the interface detaches, a revocation or policy change intervenes, the grant has expired or the binding does not match. These replies MUST be identical to a policy denial. A caller MUST NOT be told that a rule asks, an approval's identifier, or how long the wait is.
- **FR-026**: A waiting request whose caller has disconnected MUST NOT be served to anyone else, and an approval given for it MUST read nothing that is released.
  *Amended by spec 011 (2026-12-27): this requirement held to the letter and allowed a read for nobody. The stronger rule is
  [spec 011](../011-no-orphaned-work/spec.md) FR-005 to FR-010: such a request is closed and
  nothing is read.*
- **FR-027**: To fill the display of FR-017, the service MAY ask the provider for the sender, subject and received time of the one message a waiting read names, before the owner answers. That lookup MUST be made through an authority distinct from the one that reads a message, MUST never return or touch a body, MUST be confined to the bound mailbox, MUST be made only when an owner's interface is attached, and its result MUST be shown to the owner only and never released to a caller. It is counted apart from reads.

**Concurrency**

- **FR-028**: The service MUST serve concurrent calls while the policy can be replaced. Deciding MUST NOT wait for a provider call in progress, and a revocation MUST NOT wait for one.
- **FR-029**: Automated tests MUST exercise, with real threads: many attempts to use one grant; many answers to one waiting request; several identical calls with fewer approvals than calls; a revocation racing an approval; and a revocation during a provider call. Each MUST assert the provider's read count, not only the replies. The tests MUST NOT depend on fixed delays.

**Revocation**

- **FR-030**: The owner MUST be able to revoke while the service runs, in two ways: revoke everything, after which no policy is in force and every call is refused; and reload the policy file named at start, with the replacement rules of spec 004 (a valid higher revision is installed; an identical policy changes nothing; anything else leaves no policy in force).
- **FR-031**: A revocation or policy change MUST close every waiting request, denying its call with no read, and MUST void every grant and permit decided before it.
- **FR-032**: A provider call in progress when the policy changes MAY finish. Its result MUST NOT be released: the core MUST recheck after the provider returns and before the result leaves it, and the host program MUST have no way to obtain a provider's result without that recheck.
- **FR-033**: A result already written to a caller's connection is not recalled. The documentation MUST state this limit and where the last recheck is.
- **FR-034**: Every call made after a revocation MUST be decided under the state it left, with no provider call for a call that state refuses. This MUST be shown for a search that was served before the revocation.
- **FR-035**: A reload that fails MUST be reported to the owner's interface as leaving no policy in force, in a fixed form that repeats nothing of the file.
- **FR-036**: Revocation and reload MUST be available only through the owner's interface. Nothing a caller sends may trigger either.

**The audit log**

- **FR-037**: The service MUST write one record for every tool call that names a tool, whatever its outcome, and one for each of: a request shown to the owner, an owner's answer, a revocation, a policy reload, a rejected owner connection, and the start and stop of the service.
- **FR-038**: A record MUST hold the time, a pseudonymous caller, the tool, the decision (allow, ask or deny), a reason code and the outcome (served, refused, failed or suppressed). It MAY hold a record sequence number, the event's kind, an approval's identifier, the provider's error code, and the rule identifier and policy revision, which the owner wrote. Every value MUST come from a closed set, a counter or the clock.
- **FR-039**: A record MUST NOT hold an argument value, a mailbox alias, a message identifier, the search text, a tool name as sent (an unknown name is recorded as one fixed word), an unknown key, a claimed client name or version, any field of any message, the secret, a path, or text produced by a parser. The same holds for every diagnostic and every error reply.
- **FR-040**: The pseudonymous caller MUST be derived only from what the service itself established about the connection, MUST be the same for every record of one connection, and MUST NOT be derivable from or contain anything the caller sent.
- **FR-041**: The owner MUST name the audit file when starting the service. The service MUST refuse to start without one, or when it cannot create or open it, or when an existing file can be read or written by another account. It MUST create the file so that only the owner's account can read and write it, and MUST only ever append.
- **FR-042**: If a record cannot be written, the result of the call it belongs to MUST NOT be released, every later call MUST be refused without a provider call until the service is restarted, and the service MUST say so in one fixed diagnostic line.
- **FR-043**: Sammy MUST NOT rotate, truncate or delete the audit file. The documentation MUST state who can read and write the file, that it is not protected against a process of the owner's own account, that it grows by a bounded amount per call, how the owner removes or archives it, and what is and is not flushed when the service stops or is killed.
- **FR-044**: The time in a record and the times used for waits and expiry MUST come from a clock the service is given, so that tests supply their own.
- **FR-045**: An automated check MUST seed distinct private strings into every position a caller or a message controls (argument values, the search text, an unknown tool name, an unknown argument key, the claimed name and version, and the subject, sender name, sender address and body of stored messages) and MUST find none of them, and no field of any stored message, in the audit file, the diagnostics or any error reply.
- **FR-046**: The diagnostics of spec 005 remain a closed set of fixed lines. The audit log is a separate file and is never written to standard output or standard error.

**Checks and evidence**

- **FR-047**: Every access-control requirement MUST have an automated test, including the denied cases, and every case in which no read may happen MUST assert a provider read count of zero in process, with a spy and not by inspecting output.
- **FR-048**: Expiry and the wait MUST be tested with a clock the test controls, at the boundary instant, one instant before and after it.
- **FR-049**: The checks MUST be shown able to fail: for each pass criterion, breaking the rule it tests MUST make a test fail, and this MUST be demonstrated and recorded without committing the breakage.
- **FR-050**: The policy core MUST still have no dependency and do no input or output. Every new guarantee of the seal MUST have a compile-failure check beside the existing ones, and none of the existing ones may be removed or weakened.
- **FR-051**: Platform-specific behaviour MUST be selected by the build's target configuration, in the one place spec 005 established. Everything that does not need a local endpoint (the core's grants, the approval logic, the audit log's format and contents, the owner's display, the clock, the concurrency tests) MUST build and be tested on every supported platform. What is exercised only where the served path is supported MUST be listed.
- **FR-052**: The checks MUST run in continuous integration on every supported platform, from locked dependencies, with no `unsafe` and no `unwrap` in runtime paths. A platform is reported as passing only where a run was observed. Tests that start the executable MUST NOT depend on fixed locations, fixed delays or the order of tests.
- **FR-053**: Tests and documents of specs 004 and 005 that state `mail.read` has no contract, that the tool list is exactly `mail.search`, or that an "ask" cannot be approved MUST be changed to the new behaviour, each change listed with its reason. No other assertion of theirs may be weakened or removed.

**Reporting and follow-up**

- **FR-054**: The work MUST record how it settles or leaves each open question it touches (issues #4, #5, #6, #7, #17, #25, #36, #40, #41, #42, #43, #48, #49, #51, #52, #53): settled here, settled in part, or left open, with the reason. Decisions 01 to 03 MUST NOT be edited; a difference is recorded as a finding.
- **FR-055**: Every choice this feature makes where an earlier decision left a question open MUST be recorded as an assumption for the maintainer to review, with what would reverse it.
- **FR-056**: The work MUST end with a verification record listing changed files, commands run, actual results, skipped checks and the next decision, with a table answering each requirement and pass criterion of the prompt. Observed, documented and untested results MUST be reported separately, per platform, and no pass may be claimed that was not observed.
- **FR-057**: Any question the work cannot settle MUST be a tracked issue referenced by its number, never an inline note to do it later. An existing issue that covers the question MUST be referenced instead of duplicated.
- **FR-058**: Documentation that describes the repository's state (the README, the agent instructions, the experiment's README) MUST be updated to say what is now served, how the owner approves, revokes and reads the audit log, and what is still missing. `CHANGELOG.md` MUST NOT be edited.

### Key Entities

- **Service, bridge, MCP endpoint, local caller, owner policy, mail store**: as in spec 005.
- **Message body**: synthetic plain text held beside the store, returned only by `mail.read`.
- **Read request**: a mailbox alias and a message identifier, validated.
- **Waiting request**: a call the policy answered "ask", held until the owner answers or the wait ends. It executes nothing.
- **Approval**: the owner's answer that a waiting request may proceed once.
- **Grant**: what an approval produces. Bound to caller, device, operation, normalized arguments, account and mailbox, message, rule, policy revision and expiry; usable once; created and checked only by the policy core.
- **Owner's interface**: the command the owner runs in a terminal to see waiting requests and answer them, to revoke and to reload.
- **Owner's endpoint**: the local meeting point of the owner's interface and the service, restricted to the owner's account; not the MCP endpoint.
- **Owner's secret**: a value the service creates for each run and stores for the owner's account only; the owner's interface presents it.
- **Preview**: the sender, subject and received time of the message a waiting read names, shown to the owner only.
- **Inert text**: a rendering of supplied text in which nothing can act on a terminal or imitate the interface.
- **Revocation**: the owner's act of leaving no policy in force, or of replacing the policy, while the service runs.
- **Suppressed result**: what a provider returned for a call whose authority ended before the result was released; it is discarded.
- **Audit record**: one line of the audit file: time, pseudonymous caller, tool, decision, reason code, outcome.
- **Pseudonymous caller**: a label the service gives a connection, derived from nothing the caller sent.
- **Clock**: where the service gets the time for waits, expiry and records; replaceable in tests.
- **Scenario matrix**: the table of requests, owner actions, expected replies, provider counts and audit records the checks enforce.
- **Verification record**: the report of what was changed, run, observed and skipped.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: One approval of one waiting `mail.read` results in exactly one message returned and a provider read count of exactly one; the identical call repeated without a new approval is never served.
- **SC-002**: In every concurrency test, across all repetitions, the number of served calls and the provider's read count never exceed the number of approvals given, and for one approval never exceed one.
- **SC-003**: In 100% of the rows of the scenario matrix in which a request is denied, times out, finds no owner's interface, loses it, or presents an expired or mismatched grant, the counting provider records zero reads.
- **SC-004**: After a revocation, 100% of the requests that were waiting are denied with zero reads, the search that was served before it is refused with zero provider calls, and a provider result in progress at the revocation appears in zero replies.
- **SC-005**: Zero bytes of any seeded private string or of any field of any stored message appear in the audit file, the diagnostics or the error replies of the scan session; and every call of that session has exactly one audit record.
- **SC-006**: Every audit record of every test consists only of values from the contract's closed sets, counters and times, and no record exceeds the contract's bound on a record's length.
- **SC-007**: Expiry is decided correctly at the boundary: with the test's clock one instant before a grant's expiry it is served, at the expiry and after it is refused, in 100% of runs and with no real waiting.
- **SC-008**: Zero MCP requests, arguments or metadata values change the state of any waiting request; a connection without the owner's secret changes nothing; the owner's command without a terminal makes zero connections.
- **SC-009**: Every recorded read case gives its recorded outcome through the engine and the provider; the store and the fixture files are equal before and after every run.
- **SC-010**: The policy core lists zero dependencies, the provider lists exactly one (the core), no dependency is added from a registry, the declared minimum Rust version is the same before and after, and every new guarantee of the seal has a compile-failure check.
- **SC-011**: Every check that does not need a local endpoint runs on all six platforms; the verification record marks each platform as observed (with the run named), unsupported (with the observed report named) or not observed, lists every skipped check with its reason, links every open question to a tracked issue, and the deliverables contain zero inline notes deferring work.

## Assumptions

- The served path of spec 005, the policy core of spec 004 and decisions 01 to 03 stand as merged. The maintainer's acceptance of the decisions' choices and of spec 005's assumptions is still pending; this feature builds on them as they are and records where it extends them.
- The local threat model is decision 01's TM-L: an untrusted model, and a client acting for it, that can send any message, claim any name and choose the arguments and environment of the Sammy process it starts, and cannot otherwise run code under the owner's account, read or write the owner's files or drive the owner's desktop or terminal. Nothing here defends against a process of the owner's own account (issue #6): such a process can read the secret, imitate the owner's interface and alter the audit file.
- All local callers share one profile and cannot be told apart (decision 01). A grant is bound to that verified identity and is delivered only to the call that asked; it is not evidence of which client asked.
- Message bodies exist only as synthetic text supplied beside the synthetic store. How a native provider obtains a body, and what reading does to a message's read state there, are SP-007's and SP-008's.
- Message identifiers remain the fixture labels. How a real provider mints them is open (issue #17).
- The owner names the audit file, the owner's endpoint and the wait when starting the service. Default locations and how the service is run are not decided here (issues #42, #49).
- The owner reaches a terminal on the device. An interface for an owner who is away, a graphical prompt and notifications are out of scope.
- Limiting how often a caller may cause the owner to be asked is part of the unsettled rate-limit question (issue #36); the number of requests waiting at once is bounded by the number of connections.
- This work is carried out on one Linux host. Other platforms are observed only through continuous integration, after a pull request exists. Windows remains unsupported for the served path (issue #48), so the approval, revocation and audit behaviour is observed there in process only.
- The reader is the maintainer or the author of a later spec, comfortable with access-control terms.
