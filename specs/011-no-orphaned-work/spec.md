# Feature Specification: No Orphaned Work

**Feature Branch**: `011-no-orphaned-work`

**Created**: 2026-12-27

**Status**: Draft

**Input**: The maintainer's decisions of 2026-12-27 on issues #89 and #72: "Work must not outlive whoever asked for it. (1) When the caller of a request that is waiting for the owner's approval goes away, the approval closes: it leaves the owner's pending list, a later approve or deny answers that it is not pending, no provider read happens, and the audit log records the request as abandoned, not as served. (2) Put a time limit inside the Apple Mail script itself, so that it gives up by itself even when Sammy has died."

## Overview

Sammy does work on behalf of someone: a caller's request, or its own service. Two pieces of that
work can today outlive whoever asked for it.

**A waiting approval outlives its caller (issue #89).** A `mail.read` that the policy asks the
owner about waits until the owner answers. If the caller goes away meanwhile (the `sammy bridge`
process is killed, or its connection to `sammy serve` closes), the request stays in the owner's
list. If the owner then approves it, Sammy reads the message once, writes the reply to a
connection nobody reads, and the audit log says `served`. This was observed on Linux on
2026-12-26. Spec 006's research (R7) said that such a grant "is dropped unused"; that was wrong,
and the remote prototype of spec 009 records seven scenario rows as "differs (#89)" because of it.

**The Apple Mail script outlives the service (issue #72).** The 30 second limit on the program
that runs Sammy's one script for Apple Mail is kept by the `sammy serve` thread that started it.
If the service stops or is killed during a search, nothing ends the script: it runs until Mail
answers, or for as long as Mail does not. This was found by reading the code. It has **not been
observed**: no Mac has been available to this project.

What the feature delivers:

1. **A request whose caller has gone is closed.** It leaves the owner's list; the owner is told
   why; a later `approve` or `deny` is answered as for any request that is not waiting; no message
   is read for it; and the audit log records it as abandoned, with a reason of its own.
2. **The records are corrected.** The documents that state the old behaviour, or the behaviour
   spec 006 wrongly expected, are amended and marked, without rewriting what was observed at the
   time. The remote prototype's tests and its record assert the new behaviour.
3. **The Apple Mail script has its own time limit.** The fixed script counts its own time and
   stops asking Mail anything once the limit has passed, whether or not Sammy is still there.
4. **An honest statement of what remains.** Where a request can still be read after its caller
   has left, and what a time limit inside a script cannot do, are written down, with the steps a
   person on a prepared Mac needs to observe the second.
5. **The release verification covers it.** The release-claims suite and the readiness record of
   spec 010 gain the rows for the new behaviour.

**What this run can and cannot show.** The work is done in a Linux container. The approval change
can be observed on Linux here, and on macOS only through CI. Nothing about Apple Mail can be
observed anywhere in this run: the script change is checked as text on every platform, against a
stand-in written in Rust on every platform, and against a stand-in run by the system's script
runner on the macOS legs of CI. None of that shows anything about Mail. Native behaviour stays
**unverified**, with exact remaining steps.

Not in this feature: HTTP access to Sammy (#102); repeated argument keys (#27); the relay
prototype's design (#95, #96); serving on Windows (#48); native bindings (#65, #79); a time limit
inside the classic Outlook script (#105); withdrawing a waiting request by an MCP cancellation
(#106); ending a provider call that is already running when its caller leaves.

Its readers are the maintainer, who decided the two changes and has to accept how each was made
and what each leaves open, and the person who will run the native steps on a Mac.

## Clarifications

### Session 2026-12-27

The maintainer was not available during this session. Each question was answered with the most
defensible option, and the reason is recorded so that the maintainer can overrule it.

- Q: How does the service know that a caller has gone, and what of a caller that has ended its input but still reads replies? → A: The one signal is **the end of the caller's input on its connection to the service, or a failure of that connection**. It is looked for before the owner is asked, while the request waits, and once more after an approval and before the message is read. A caller that ends its input while its request waits is treated as gone, even if it would still read a reply; it is answered `denied` if a reply can still be written. Reason: this is the only signal the service can read without `unsafe` code or a new dependency; the two cases look the same to it; ending the input is how an MCP client ends a session over standard input and output; and the remote prototype already keeps the input open "because its end would say that nobody waits". Consequence, accepted: a one-shot pipe into `sammy bridge` no longer works for a request that needs approval, and spec 006's quickstart is corrected to keep the input open.
- Q: Which words does the audit log use, and does its format version change? → A: The call's record has `reason` `caller_gone` and `outcome` `abandoned`. Both are new members of their closed sets. `outcome` `refused` is not reused, because nobody refused; `served` is not used, because nothing was read. The format version stays `1`: the record's members and their order do not change, and no existing value changes meaning. Reason: the maintainer asked for a precise word that is not `served`; a new version would change every recorded line for no gain to a reader.
- Q: What does the owner see, and what if the owner's approval was accepted a moment before the departure was noticed? → A: The owner's interface is told that the request closed, with the reason `caller_gone`, and the request is no longer listed. An `approve` or `deny` after that is answered `not_pending`. If an `approve` was accepted first, it stays answered `ok` and recorded as answered; the grant it made is then dropped unused when the service finds the caller gone before reading, and the call is recorded as abandoned. In neither order is a message read. Reason: exactly one of "approved" and "closed" can be the state of a request; the check before reading is what makes the order between them harmless.
- Q: What is the Apple Mail script's limit, counted from when, and what does it answer? → A: The same 30 seconds as the service's limit on the script runner, counted by the script from its own start. Past it, the script asks Mail nothing further and answers a named kind, `timed-out`, which the provider reports as `unavailable`, as it reports the runner's own timeout. If the script's clock is found to have gone backwards it stops in the same way. Reason: with equal limits, nothing changes for a caller while the service lives (the service's limit ends the runner first), so the script's limit matters only when the service has gone; the script has only a wall clock, so a backwards step must not extend the limit.
- Q: Does the classic Outlook script get the same limit here? → A: No. It is out of scope and tracked as #105. Reason: Windows work is parked (#48), the service does not start on Windows, nothing about Outlook can be observed in this run, and a change to the one script Outlook is given would add unverified text for no caller that can reach it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A request nobody waits for cannot be approved into a read (Priority: P1)

The owner is asked about a read. Before the owner answers, the caller goes away. The owner must
not be left with a request that, if approved, reads a message for nobody.

**Why this priority**: it is the defect that was observed (#89), it touches the owner's approval,
and it is what the remote path depends on to withdraw a request.

**Independent Test**: start the service with the synthetic store and an attached owner's
interface; send a read through `sammy bridge`; kill the bridge; observe the owner's interface, the
answer to `approve`, the provider's call count at stop, and the audit file.

**Acceptance Scenarios**:

1. **Given** a read waiting for the owner, **When** the caller's bridge is killed, **Then** the owner's interface reports the request closed with the reason `caller_gone`, and `list` no longer shows it.
2. **Given** a request closed in that way, **When** the owner sends `approve` or `deny` for it, **Then** the answer is `not_pending`, no message is read, and nothing more is recorded for it.
3. **Given** a read waiting for the owner, **When** the caller's bridge is killed and the owner sends `approve` at once, without waiting to be told, **Then** whichever answer the owner gets (`ok` or `not_pending`), no message is read; this holds in every repetition of a repeated trial.
4. **Given** a caller whose input has already ended when its read is decided, **When** the policy asks the owner, **Then** the owner is not asked, no preview lookup is made, and the caller is answered `denied` if it can still be written to.
5. **Given** a request closed because its caller left, **When** another caller connects and makes an allowed call, **Then** it is served as before.
6. **Given** a search that the policy asks the owner about, **When** its caller leaves while it waits, **Then** it is closed in the same way.

---

### User Story 2 - The audit log says what happened (Priority: P1)

The owner reads the audit file afterwards. A request that was abandoned must not look like one
that was served, refused by the owner, or timed out.

**Why this priority**: the log is the owner's only account of what Sammy did; #89 showed it
overstating what was delivered.

**Independent Test**: after each scenario of User Story 1, read the audit file and compare each
line with the contract.

**Acceptance Scenarios**:

1. **Given** a request that closed while waiting because its caller left, **When** the audit file is read, **Then** it holds `approval_requested` for the request and one `call` record with `decision` `ask`, `reason` `caller_gone`, `outcome` `abandoned` and the request's number, and no `approval_answered` record for it.
2. **Given** an approval accepted just before the departure was noticed, **When** the audit file is read, **Then** it holds `approval_answered` with `approved`, followed by the `call` record with `caller_gone` and `abandoned`; no record says `served`.
3. **Given** a caller already gone before the owner was asked, **When** the audit file is read, **Then** it holds one `call` record with `decision` `ask`, `caller_gone`, `abandoned` and no request number, and no `approval_requested` record.
4. **Given** any of these records, **When** it is inspected, **Then** it has the thirteen members of the format in their order, version `1`, and nothing a caller or a message wrote.

---

### User Story 3 - The Apple Mail script gives up by itself (Priority: P1)

The owner serves Apple Mail. The service is stopped or killed during a search. The script that was
asking Mail must not go on for an unbounded time with nobody to receive its answer.

**Why this priority**: a program Sammy started, holding the owner's Automation consent, should not
outlive Sammy without a bound of its own (#72).

**Independent Test**: on any platform, the script's text is held to its rules, which now include
the limit; the parser and the provider are run against the Rust stand-in with the new answer. On
the macOS CI legs, the script's body is run by the system's script runner against a stand-in that
is slow, with a short limit and no deadline from the runner.

**Acceptance Scenarios**:

1. **Given** the fixed script, **When** its text is checked, **Then** a check of the limit stands before every request it makes of Mail, the limit it is given equals the service's deadline, and every name and member it uses is on the allow-list.
2. **Given** a stand-in whose answers take longer in total than the limit, **When** the script runs with no deadline kept by its starter, **Then** it stops asking, answers `timed-out`, and ends by itself well before the starter's patience.
3. **Given** the answer `timed-out`, **When** the provider receives it, **Then** the search fails with `unavailable`, the same code as for the runner's own timeout.
4. **Given** a stand-in that answers promptly, **When** the script runs, **Then** every answer is what it was before this feature.
5. **Given** the service alive and its 30 second deadline in force, **When** Mail is slow, **Then** what a caller is told does not change.

---

### User Story 4 - The records say what is true (Priority: P2)

A reader of the specifications, the verification records, the README and the security policy must
find the behaviour as it is, and must be able to tell what was observed when.

**Why this priority**: the project's rule is evidence over claims; a research note was wrong and
seven prototype rows assert the old behaviour.

**Independent Test**: read each document listed in the corrections contract; each wrong statement
is amended and marked with this feature's number and date, and no earlier observation is rewritten
as if it had been different.

**Acceptance Scenarios**:

1. **Given** spec 006's research R7, **When** it is read, **Then** the sentence about a dropped grant is marked as wrong, with what happened then and what happens now.
2. **Given** the remote prototype's tests RP09, RG09, RG13, RC02, RC03, RD05 and RD07, **When** they run, **Then** they assert that the waiting request closes, that `approve` answers `not_pending` where it is sent, and that no message is read.
3. **Given** `docs/verification/remote.md`, **When** it is read, **Then** those rows no longer say "differs (#89)" for a run made after this feature, and the earlier result is kept as what was observed on its date.
4. **Given** the README, SECURITY.md and the audit contract, **When** they are read, **Then** they say that a waiting request closes when its caller leaves, what the new audit words mean, and where the last check for a departed caller is.

---

### User Story 5 - The release verification covers the change (Priority: P2)

The release check must fail if the behaviour regresses, and its record must say what was observed.

**Why this priority**: spec 010's suite is what a release decision reads.

**Independent Test**: `sh docs/verification/readiness.sh` on the clean commit; the new rows are in
the transcript; the record cites that run.

**Acceptance Scenarios**:

1. **Given** the release-claims suite, **When** it runs, **Then** it has rows for a caller that leaves (closed, not pending, nothing read, the audit words) and for the approval raced with the departure.
2. **Given** the readiness record, **When** it is read, **Then** it has a claim for abandoned requests, a residual risk for the window after the last check, rows for the script's limit marked by what was and was not observed, and it cites a run of the readiness script made on the commit that holds this change.

---

### User Story 6 - Finish the native observation on a Mac (Priority: P3)

A person with a prepared Mac and a synthetic Mail profile can observe what the script's limit does
against Mail, and what it does not.

**Why this priority**: nothing here can be run on a Mac; the remaining steps must be exact.

**Independent Test**: the native checklist in `docs/verification/macos.md` has numbered steps for
the limit, each with a command, what to record and "not observed".

**Acceptance Scenarios**:

1. **Given** the checklist, **When** it is read, **Then** it has steps for: a search while Mail is suspended, with the starter alive; the same with the starter killed, recording how long the script runner remains; and an orderly stop of the service during a search.
2. **Given** those steps, **When** none has been run, **Then** each is marked "not observed" and the record's outcome for native support is unchanged: unverified.

### Edge Cases

- The caller leaves in the instant between the owner's `approve` being accepted and the read: the grant is dropped unused and nothing is read (User Story 1, scenario 3).
- The caller leaves after the last check, while the message is being read or the reply written: the message is read once and the record says `served`. This is the stated residual window (FR-012).
- The caller has sent further requests behind the waiting one and then left: the departure is seen as long as what it sent fits the service's bounded look-ahead; beyond that bound it is not seen, and an approval reads the message once (FR-013).
- The caller ends its input but keeps reading (a one-shot pipe): treated as gone; answered `denied`.
- The owner's interface leaves, the owner revokes, or the policy changes at the same time as the caller leaves: exactly one reason closes the request; whichever it is, nothing is read.
- The wait's own deadline and the departure fall together: either `approval_timeout` or `caller_gone` is recorded, never both, and nothing is read.
- No owner's interface is attached: the call is denied as before, whether or not the caller is there.
- The audit file cannot be written when the abandonment is to be recorded: the existing rule holds (calls are denied from then on; nothing is read).
- Sixteen callers wait and all leave: every request closes, each with its own record.
- Windows and other targets without the local endpoint: nothing is served there, so there is no caller to leave; the in-process behaviour is still tested on every platform.
- The script's clock steps backwards during a search to before its start: the script stops as if the limit had passed. A smaller step is not seen and lengthens the limit by its size.
- The script's clock steps forwards: the script stops early; the caller is told `unavailable`.
- Mail never answers one request of the script: the script's check cannot run until that request returns or fails. What bounds that single request is not known from any retrieved source (FR-027).
- The script's limit passes after its last request of Mail: the answer already gathered is returned.

## Requirements *(mandatory)*

### Functional Requirements

#### Scope of the feature

- **FR-001**: The feature MUST change how the service treats a request that is waiting for the owner when its caller goes away, and MUST add a time limit to the fixed Apple Mail script. It MUST NOT add a tool, a command-line option, a wire method or a dependency.
- **FR-002**: The policy core (`sammy-core`) MUST NOT change and MUST keep zero dependencies. No `unsafe` code is added anywhere.
- **FR-003**: Platform-specific code MUST stay behind target configuration, and every supported platform MUST keep building, linting and passing its tests.

#### A caller that has gone

- **FR-004**: The service MUST treat a caller as gone when the caller's input on its connection has ended or the connection has failed. Nothing a caller sends MUST be able to make the service treat another caller as gone.
- **FR-005**: A request that is waiting for the owner MUST be closed when its caller is found gone. Closing MUST remove it from what the owner's interface lists as waiting.
- **FR-006**: The owner's interface MUST be told that the request closed, unless it closed before the interface was told of it at all (amended in review, 2026-12-27), with a reason of its own (`caller_gone`), distinct from a denial, a timeout, a revocation, a policy change and the interface leaving.
- **FR-007**: An `approve` or `deny` for a request closed in this way MUST be answered exactly as for any request that is not waiting (`not_pending`), MUST read nothing and MUST record nothing.
- **FR-008**: Closing for a departed caller and the owner's approval MUST be decided under the same exclusion as every other change of a waiting request, so that exactly one of them changes it.
- **FR-009**: After an approval and before the message is read, the service MUST check once more whether the caller has gone. If it has, the grant MUST be dropped unused and no provider read made.
- **FR-010**: Before the owner is asked, the service MUST check whether the caller has already gone. If it has, the owner MUST NOT be asked and no preview lookup MUST be made.
- **FR-011**: A departure MUST be noticed within a bounded time while a request waits. The bound MUST be stated in the contract and MUST NOT depend on the owner answering.
- **FR-012**: The documentation MUST state where the last check for a departed caller is, and that a caller who leaves after it, while the message is read or the reply written, gets the message read once and recorded as `served`. It MUST state that Sammy does not record whether a reply was delivered, and why a written reply does not show delivery.
- **FR-013**: The documentation MUST state the bound on how much a caller may have sent behind a waiting request for its departure still to be noticed, and what happens beyond it.
- **FR-014**: A caller found gone MUST be answered `denied` if a reply can still be written; a failed write MUST end that connection only. No new reply code is added, and nothing in a reply tells a caller why.
- **FR-015**: A departure MUST NOT affect any other caller's request, the policy in force, or the owner's interface.
- **FR-016**: The behaviour MUST be the same for every operation the policy asks about, a search as well as a read.

#### The audit log

- **FR-017**: A request closed because its caller left MUST have one `call` record with `decision` `ask`, `reason` `caller_gone` and `outcome` `abandoned`, carrying the request's number if one was given. It MUST NOT be recorded as `served`, `refused`, `failed` or `suppressed`.
- **FR-018**: The record's members, their order, the bound on its size and the format version MUST NOT change. `caller_gone` and `abandoned` MUST be added to the closed sets in the contract and in the code together, and a test MUST hold the two equal.
- **FR-019**: When an approval was accepted before the departure was noticed, the `approval_answered` record MUST stand and the `call` record MUST follow it with `caller_gone` and `abandoned`.
- **FR-020**: A record of an abandoned request MUST contain nothing a caller or a message wrote, as every record.

#### The Apple Mail script

- **FR-021**: The fixed script MUST count its own time from its start and MUST check the limit before each request it makes of Mail. Past the limit it MUST make no further request and MUST answer a named kind, `timed-out`.
- **FR-022**: The limit MUST be compiled in. It MUST equal the service's deadline on the script runner, and a test MUST hold the two equal. It MUST NOT come from a caller, the policy, the environment or a new argument.
- **FR-023**: If the script finds that its clock has gone backwards since its start, it MUST stop as if the limit had passed.
- **FR-024**: The provider MUST report `timed-out` as `unavailable`. While the service is alive, what a caller is told about a slow or unresponsive Mail MUST NOT change.
- **FR-025**: The script MUST still pass every rule of its allow-list. Each name, member and literal the limit needs MUST be added to the lists deliberately, with its reason in the contract, and nothing else. No denied token is used. A rule MUST fail if a check of the limit is removed from before any request of Mail.
- **FR-026**: The script's text in the code, in spec 007's contract and in the macOS record MUST remain identical, character for character.
- **FR-027**: The documentation MUST state what the limit cannot do: it cannot interrupt a single request that Mail does not answer, because the script runs one step at a time. Whatever is said about what bounds that single request MUST be labelled by where it comes from, and anything not taken from a retrieved source MUST be labelled "unverified, from familiarity".
- **FR-028**: Nothing about Mail's own terms is claimed as verified by this feature. Every Mail term in the script stays unverified until the native steps are run.
- **FR-029**: The classic Outlook script MUST NOT be changed. The same question for it is tracked in #105.

#### Tests

- **FR-030**: Every requirement FR-004 to FR-020 MUST have an automated test, including the cases where nothing is read. That nothing was read MUST be shown by the provider's own count, not by inspecting a reply.
- **FR-031**: A test MUST repeat the owner's approval against the caller's departure, many times, and MUST fail if a message is read in any repetition. It MUST report how often each answer was given, without requiring either.
- **FR-032**: The in-process tests of the closing MUST run on every platform, without a socket. The tests through the executable MUST run where the service runs (Linux and macOS).
- **FR-033**: The script's rules, the parser's handling of `timed-out` and the provider's mapping MUST be tested on every platform against the Rust stand-in. The script's body MUST be run against a slow stand-in by the system's script runner on the macOS legs, where it shows the limit ending the script without help from its starter.
- **FR-034**: It MUST be shown that the new checks can fail: for each of the closing, the check before reading, the check before asking and the script's rule, removing it makes a named test fail. Each such breakage is made in a scratch copy, observed, reverted and recorded.
- **FR-035**: No existing test MUST be skipped, disabled or weakened. A test that asserted the old behaviour (006's X29; the seven prototype rows) MUST be changed to assert the new one, and the change recorded.

#### Evidence and records

- **FR-036**: Results MUST be reported as observed, documented or untested, per platform. Nothing run on Linux MUST be reported as observed on macOS or Windows. Nothing about Apple Mail is observed in this feature.
- **FR-037**: The documents that state the old or the wrongly expected behaviour MUST be amended and marked with this feature and the date. A record of what was observed on an earlier date MUST NOT be rewritten as if it had been different.
- **FR-038**: The remote prototype's tests for RP09, RG09, RG13, RC02, RC03, RD05 and RD07, its README and `docs/verification/remote.md` MUST assert and record the new behaviour. The prototype's design MUST NOT otherwise change.
- **FR-039**: The release-claims suite MUST gain rows for the new behaviour, and the readiness record MUST gain the claim, the residual risk and the rows for the script's limit. The record MUST cite a run of `sh docs/verification/readiness.sh` made on the clean commit that holds the change.
- **FR-040**: The native checklist in `docs/verification/macos.md` MUST gain steps that observe the script's limit against Mail, each marked "not observed".
- **FR-041**: Only synthetic data MUST be used. No personal inbox, real account or live credential is touched, here or in the native steps.
- **FR-042**: Work left out MUST be a tracked issue, not a note in the code: #105 (the Outlook script) and #106 (cancellation without a closed connection). Issues #89 and #72 MUST be told what this feature settles and what it leaves.

### Key Entities

- **Waiting request**: a request the policy asks the owner about, between being shown to the owner and being answered or closed. It has a number, a deadline and, from this feature, a caller whose presence is watched.
- **Caller's presence**: whether the caller's input on its connection is still open. It is known only to the part of the program that holds the connection and is asked for by the part that waits.
- **Closing reason**: why a waiting request stopped waiting without an approval. This feature adds `caller_gone` to `denied_by_owner`, `approval_timeout`, `approval_unavailable`, `revoked` and `policy_changed`.
- **Audit record of an abandoned request**: a `call` record with `caller_gone` and `abandoned`.
- **The script's limit**: a number of milliseconds compiled into the script's entry line, equal to the service's deadline, and the time the script noted when it started.
- **Residual window**: the time between the last check for a departed caller and the reply being written.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In the observed scenario of #89 (kill the bridge of a waiting read, then approve), the answer is `not_pending`, the service stops having read no message, and the audit file has no `served` record for the request. Observed on Linux x86_64; on macOS through CI.
- **SC-002**: In at least 200 repetitions of approval raced with departure, no message is read in any.
- **SC-003**: A caller's departure closes its waiting request within 1 second, without any action by the owner.
- **SC-004**: Every one of the seven prototype rows passes asserting the new behaviour, and none is marked "differs (#89)" for a run after this feature.
- **SC-005**: Each of the four deliberate breakages of FR-034 makes its named test fail.
- **SC-006**: On the macOS CI legs, a script given a limit of under one second and a slow stand-in ends by itself in under ten seconds while its starter would have waited two minutes.
- **SC-007**: Every document listed in the corrections contract carries its amendment, and a search of the repository for the wrong sentence of spec 006's R7 finds it only where it is marked as corrected.
- **SC-008**: The whole gate passes: format, lint and tests for the workspace and both experiment workspaces, the check on the minimum toolchain, and the lint for macOS and Windows targets made from Linux.
- **SC-009**: The readiness record cites a run made on the commit that holds this change, and the per-platform CI results are recorded after the pull request exists.
- **SC-010**: No claim in any record says that the script's limit, or anything else about Apple Mail, was observed against Mail.

## Assumptions

- The maintainer's decisions of 2026-12-27 are final for the two changes; how each is made is this feature's to propose and the maintainer's to accept.
- `sammy bridge`, and any program of the owner's account that connects to the service's socket, is "the caller". A remote caller behind the prototype's connector is represented by the bridge the connector starts, which the connector ends when the remote request is cancelled, expires, loses its link or is retired.
- A real MCP client keeps its input to `sammy bridge` open for as long as it waits for a reply. No real client has been run (#51); if one is found that ends its input early and still expects an approved read, the first clarification is reopened.
- The service's bounded wait for the owner (`--approval-wait`) already closes a request nobody answers, and is unchanged.
- A call already handed to a provider is not interrupted when its caller leaves; the provider interface has no way to be told. For Apple Mail that work is bounded by the service's deadline and, from this feature, by the script's own limit.
- The script runner's language offers the current time as a number of milliseconds without any library. This is **unverified, from familiarity**; the macOS CI legs will show whether the runner accepts it, against a stand-in only.
- No Mac, no Apple Mail, no Windows host and no Outlook are available. CI on macOS and Windows is the only observation off Linux, and it reaches no mail application.
- `CHANGELOG.md` is written by release-please from the pull request's title and is not edited.
