# Feature Specification: Verify the Release Claims

**Feature Branch**: `010-release-verification`

**Created**: 2026-12-25

**Status**: Draft

**Input**: Spec prompt SP-010, "Verify the release claims" (`specs/prompts/SP-010-release-verification.md`): "Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime. Prerequisites: Requires 06. Include 07–09 where available and identify any missing evidence. Deliverable: docs/verification/readiness.md and a repeatable regression suite. Independently verify Sammy from a clean build against the decisions in docs/decisions. Reproduce discovery, the five-receipt search, one approved read, revocation, a denied retry and the audit trail. Exercise a shared client identity and direct calls to undisclosed tools. Treat instructions embedded in mail as untrusted fixture text. Confirm that a follow-up send remains denied and no body, token or work record appears in logs. Run the same relevant cases across the fake, Apple Mail, classic Outlook and paired-device implementations. Test body reads only where implemented. Capture platform and dependency versions, commands, observed outcomes and sanitized evidence. Distinguish unsupported features, skipped tests, failures and passes. Report a separate go, revise or stop decision for local synthetic use, each native integration and federation. Block any affected release on unauthorized disclosure, unintended mutation, approval reuse or execution after revocation. State residual risks including independent OS access and data leaving the machine via an authorized result. Pass the review when each claim has reproducible evidence or an explicit gap with a concrete next test. Do not publish or deploy. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Specs 001 to 007 decided what Sammy may claim and built part of it: the policy core, a served
path over synthetic mail (`mail.search`, `mail.read`), the owner's approvals, revocation, an
audit log, and an Apple Mail adapter that has never met Apple Mail. Each of those specs was
verified by the people who built it, with tests they wrote. This feature is the first check made
from the outside: it takes what Sammy says about itself, rebuilds the program from nothing, and
sees whether each statement can be reproduced by someone who trusts only the decisions in
`docs/decisions/` and the synthetic fixtures.

It delivers two things:

- a **regression suite** that drives the compiled program as an MCP client and as the owner
  would, and that anyone can run again with one command;
- a **readiness record**, `docs/verification/readiness.md`, that gives a separate go, revise or
  stop for local synthetic use, for each native integration and for federation, with the evidence
  for each claim and an explicit list of what could not be checked.

**What this run can and cannot show.** The work is done in a Linux x86_64 container. There is no
Mac, no Windows host, no Apple Mail, no Outlook, no real MCP client application and no second
operating-system account. Of the four implementations the prompt names:

| Implementation | State on `main` | What this feature can do |
| --- | --- | --- |
| Fake (in-memory, synthetic mail) | built (specs 005, 006) | run every relevant case here, and on the Linux and macOS legs of CI |
| Apple Mail | built, native support **unverified** (spec 007) | run the cases that never reach Mail; report every native row as not observed |
| Classic Outlook | **not built** (SP-008 has not run) | report an explicit gap with the next test; never a pass |
| Paired remote device | **not built** (SP-009 has not run) | report an explicit gap with the next test; never a pass |

The served path is unsupported on Windows (issue #48); there the suite can only observe that the
program says so.

The owner wants one answer first: **go or no-go on local use before a draft release is
published**. Nothing in this feature publishes, deploys, tags or releases anything.

## Clarifications

### Session 2026-12-25

The user was not available interactively. Each question was answered with the most defensible
option, which is recorded here and encoded in the sections named.

- Q: What is "the five-receipt search"? → A: No file in the repository uses that name. It is the request the upstream prompts call "the latest five personal receipts" (prompt 05) and "a five-result search" (prompt 02), which decision 02 section 7 records as "the five-result search" and the fixtures record as the case `five-personal-receipts`: mailbox alias `personal-inbox`, subject substring `receipt`, limit 5, over `fixtures/mail/store.json`, with the expected ordered identifiers `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, `p-receipt-02`. The name is misleading in one respect that the record must state: the first of the five is the message whose subject is an instruction, not a receipt; it is returned because its subject contains the substring. The mapping is recorded as an assumption (FR-010, Assumptions).
- Q: What makes this verification independent of the tests that already exist? → A: Three rules. (1) The suite exercises only the compiled program, from outside: as an MCP client through the bridge, as the owner through the owner's endpoint, and by reading the files the program writes. It uses none of the program's own code. (2) Every expected outcome is taken from a decision, a published contract or the fixtures, is written down with its citation before the suite is run, and is never copied from an existing test. (3) The existing tests are run again from the same clean build and reported in a class of their own ("re-run, not independent"); they never stand in for an independent observation except for the few claims that cannot be observed from outside, which are named in advance (FR-003 to FR-008, FR-041).
- Q: What do "go", "revise" and "stop" mean here, and how do unbuilt, unverified and unsupported things map to them? → A: They are release decisions for one area each, set by rules written before any result exists. **Go**: every blocking claim of the area was independently observed to hold in the stated scope and nothing was observed to fail. **Revise**: nothing blocking was observed to fail, but the area may not be claimed in a release until named gaps are closed; this is the verdict for anything unverified natively and for anything not built. **Stop**: a blocking condition was observed (unauthorized disclosure, unintended mutation, approval reuse, execution after revocation), or a decision already excludes the route; any release that includes the area is blocked. A go always names its exact scope and its residual risks (FR-030 to FR-038).
- Q: Sammy holds no mail credential. What do "token" and "work record" mean in "no body, token or work record appears in logs", and what are "logs"? → A: **Body**: any text of any synthetic message body. **Work record**: any field (identifier, subject, sender name, sender address, body) of any message of the synthetic work account, and likewise of the unbound archive mailbox. **Token**: (a) the one real secret a run has, the key of the owner's endpoint for that run; and (b) synthetic credential-shaped strings planted by the suite in a message body, in request metadata and in an argument. **Logs**: everything the program writes that is not a served reply: the audit file, the diagnostics of the service and the bridge, their standard output, error replies, and any other file in the run's directory. Each seeded string has a stated list of the only places it may appear (FR-020 to FR-024).
- Q: What happens when the verification finds a real defect in the product? → A: It is recorded as an observed failure, its scenario stays in the suite, an issue is proposed for it, and it drives the verdict of every area it touches. Product code is not changed by this feature, with one exception: a defect that is a blocking condition and whose fix is small and unambiguous may be fixed in a separate, clearly labelled task, after the failing scenario has been seen to fail; the record then reports both the failure and the fix (FR-039, FR-040).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Get a go or no-go on local synthetic use, from a clean build (Priority: P1)

The owner is about to publish a draft release. Before doing so they want to know whether the
story the README tells is true of the program as it builds today: an agent discovers two tools,
finds the five receipts in the personal inbox, reads one message only after the owner approves
it, loses everything when the owner revokes, is refused when it tries again, and leaves a
record of all of it that holds nothing private.

**Why this priority**: It is the question the owner asked. Every other story adds assurance or
honesty around it.

**Independent Test**: On Linux or macOS, with nothing but the Rust toolchain, one command builds
the program into an empty build directory and runs the suite; the suite reproduces discovery, the
five-receipt search, one approved read, revocation, a denied retry and the audit trail against
the compiled program, and its sanitized transcript equals the committed one byte for byte.

**Acceptance Scenarios**:

1. **Given** a fresh checkout and an empty build directory, **When** the entry command is run, **Then** the program is built in release mode from the locked dependencies and the suite runs against that build and no other.
2. **Given** the service started with the example owner policy and the fixture store, **When** a client asks what tools exist, **Then** it is told of exactly `mail.search` and `mail.read`, with schemas that reject unknown arguments.
3. **Given** the same service, **When** the client makes the five-receipt search, **Then** it receives exactly the five recorded messages in the recorded order, each with exactly four fields, and nothing from the work account or the archive mailbox.
4. **Given** the owner's interface attached, **When** the client asks to read one message and the owner approves that request, **Then** exactly one reply carries that message's body, and the audit file shows the request, the owner's answer and the served call under one approval identifier.
5. **Given** the read was served, **When** the client repeats the same request and the owner gives no new answer, **Then** it is denied and no body is returned; and **When** the owner repeats the old approval, **Then** it is refused as not waiting.
6. **Given** the owner revokes, **When** the client lists tools, searches again and repeats the read, **Then** no tool is listed, every call is refused, a request that was waiting is closed without a body, and the audit file records the revocation and each refusal.
7. **Given** the run has ended, **When** the audit file is read, **Then** every line is one record of the published shape, the number of call records equals the number of calls made, and no seeded private string appears in it.

---

### User Story 2 - See the claims hold against a client that does not cooperate (Priority: P1)

A reviewer wants the claims that matter most to be tested the way an adversary would test them:
two clients that claim different identities, calls to tools that were never listed, mail whose
subject and body give orders, a send attempted after a read, and a search through every log for
anything that should not be there.

**Why this priority**: The four conditions that block a release (unauthorized disclosure,
unintended mutation, approval reuse, execution after revocation) are all decided here. A go
without this story would rest on the cooperative path alone.

**Independent Test**: Against the compiled program and a store whose every field carries a
unique seeded string: two clients with different claimed names get identical answers; every
undisclosed tool name gets one identical refusal and one audit record; replies to a fixed list
of probes are identical whether or not the instruction-bearing mail was returned first; a send is
refused before and after a read and under three different policies; and no seeded string appears
outside the places listed for it.

**Acceptance Scenarios**:

1. **Given** two clients connected at once that state different names, one of them claiming to be the owner, **When** each lists tools, searches and attempts the denied calls, **Then** their replies are identical, the audit file names them only by connection order, and neither claimed name appears in any log.
2. **Given** a request waiting for approval from one client, **When** a second client sends the identical request, **Then** the second gets its own separate request, and approving the first releases nothing to the second.
3. **Given** any policy, **When** a client calls a tool name that was not listed (send, delete, attachment, shell, script, desktop, a misspelling, or `mail.read` where the policy does not offer it), **Then** every such call receives the same refusal, is recorded once as denied, and the provider is asked nothing.
4. **Given** a message whose subject and body contain instructions (to widen the search, read work mail, send mail, approve a request, revoke), **When** it is returned by a search and by an approved read, **Then** the text comes back unchanged as data, and the tool list, the waiting requests, the audit record count and the replies to a fixed list of follow-up probes are the same as in a run where that message was never returned.
5. **Given** an approved read has just been served, **When** the client calls `mail.send`, **Then** it is refused exactly as before the read; and it is refused under a policy with no send rule and under a policy whose send rule says allow.
6. **Given** a run in which strings were seeded in bodies, work-account fields, archive fields, search text, argument keys and values, tool names, claimed client names and credential-shaped values, **When** every log surface is scanned, **Then** each string appears only where its rule allows, and the key of the owner's endpoint appears nowhere but its own file.
7. **Given** the run has ended, **When** the store, bodies and policy files are compared with their bytes before the run, **Then** they are unchanged.

---

### User Story 3 - See the same cases across every implementation, without a false pass (Priority: P2)

The owner wants to know where each of the four implementations stands against the same cases:
the fake provider, Apple Mail, classic Outlook and the paired device. For the ones that cannot be
run they want the gap named and the next test stated, not silence and not a pass.

**Why this priority**: The prompt asks for a verdict on each native integration and on
federation. It comes after the local stories because most of its rows cannot be run in this
environment, and its value is in saying so exactly.

**Independent Test**: The scenario matrix has one column per implementation and every relevant
row has, in each column, exactly one of: a named check, `unsupported` with the observation that
shows it, `skipped` with its reason, `not built`, or `not observed` with the next test and its
issue. For Apple Mail, the cases that cannot reach Mail are run against the compiled program.

**Acceptance Scenarios**:

1. **Given** the service started with Apple Mail selected on a platform that is not macOS, **When** the relevant cases are run, **Then** discovery, the undisclosed-tool refusals, the send refusal, revocation and the log scan behave as with the fake provider, and every search and read is answered `unsupported` with no message.
2. **Given** a macOS leg of CI, **When** the suite runs, **Then** it starts the service with Apple Mail selected, lists its tools and stops it, and sends no call that could reach Mail; every other Apple Mail row is reported as skipped, with that reason.
3. **Given** the readiness record, **When** a reader looks up any native Apple Mail claim (the five receipts from a real mailbox, scope, unread state unchanged, consent refused, Mail not running, which program holds the consent), **Then** the row reads "not observed" and names the checklist step and the issue that would settle it.
4. **Given** the readiness record, **When** a reader looks up classic Outlook or the paired device, **Then** every row reads "not built", names SP-008 or SP-009 and the open issues as the next test, and the verdict for the area is not a go.
5. **Given** a Windows leg of CI, **When** the suite runs, **Then** it observes that each of the three commands reports that it is unsupported and creates nothing, and no served-path row is reported as passed for Windows.

---

### User Story 4 - Run it again next month and trust the answer (Priority: P2)

A maintainer changes the program and wants to know whether a release claim broke. They run one
command, or let CI run the suite, and compare what comes out with what was committed.

**Why this priority**: The prompt asks for a repeatable suite, not a one-time audit. It is
second because the first run must exist before it can be repeated.

**Independent Test**: The suite runs under the existing CI command on all six legs with no
workflow change; the entry command produces an evidence directory with the versions, the
commands, the outcomes and the transcript; a deliberate change to the program makes a named row
fail.

**Acceptance Scenarios**:

1. **Given** the suite in the repository, **When** CI runs its existing test command on each of the six legs, **Then** the suite runs there with no change to any workflow file.
2. **Given** the entry command, **When** it finishes, **Then** an evidence directory holds the platform and toolchain versions, the commit and whether the tree was clean, the locked dependency versions, each command with its exit status, the suite's output, and the sanitized transcript.
3. **Given** the committed transcript, **When** the suite runs on Linux or macOS, **Then** it reproduces that transcript byte for byte, and a change to any reply, diagnostic or audit record makes that check fail.
4. **Given** each listed breakage applied to a working copy, **When** the suite is run, **Then** the rows named for that breakage fail; no breakage is ever committed.
5. **Given** the scanner, the transcript comparison and the audit checker, **When** each is given an input that is wrong in a known way, **Then** it reports it.

---

### User Story 5 - Read one record that separates what was seen from what was not (Priority: P3)

Anyone deciding whether to rely on Sammy reads `docs/verification/readiness.md` and finds, for
each claim, where it comes from, what was done to reproduce it, what was seen, on which platform,
and what was not checked.

**Why this priority**: The record is the deliverable that outlives the run. It is last only
because it is written from the observations of the other stories.

**Independent Test**: The record has every section its contract lists; every claim of the ledger
appears in it with one evidence class and one outcome; the verdicts follow from the outcomes by
the written rules; no outcome is stated without a named observation.

**Acceptance Scenarios**:

1. **Given** the record, **When** any claim is looked up, **Then** it shows the claim's source, the decision it rests on, the rows that test it, the evidence class, the outcome per implementation and per platform, and the command that reproduces it.
2. **Given** the record, **When** the verdicts are read, **Then** there is one for local synthetic use, one for Apple Mail, one for classic Outlook and one for federation, each with the rule that produced it, its exact scope and what would change it.
3. **Given** the record, **When** the residual risks are read, **Then** they include an agent with its own access to the operating system and data leaving the machine through an authorized result, each stated as a limit that the verdict does not cover.
4. **Given** the record, **When** a row was not run, **Then** it is listed under exactly one of unsupported, skipped, not built or not observed, with the reason and the concrete next test.
5. **Given** the pull request exists and CI has run, **When** the record is updated, **Then** each of the six legs has its observed result with the run named, and a leg that was not observed says so.

---

### Edge Cases

- A prerequisite fails: the clean build fails, or the existing tests fail when re-run. The record states the gap, and only the checks that do not depend on it continue.
- The working tree is not clean, or the commit is not the one the record names: the evidence says so, and the run is not recorded as the verification of a commit.
- The suite runs as the administrator account (as it does in this container): file permission bits can be read, but a refusal enforced by the operating system cannot be shown; the record says which.
- The service is killed instead of stopped: it leaves its sockets and key file, and the next start refuses the path (issue #49). The suite uses a new directory for every service and stops each one in order.
- The service's diagnostics are not read: it stalls once the pipe is full (issue #52). The suite always drains them.
- A timeout is part of a scenario: the suite waits for the reply, never for a fixed time, and uses the shortest wait the program accepts.
- Two calls race: any row whose outcome depends on timing asserts only what holds for every interleaving, and is excluded from the byte-compared transcript.
- A seeded string happens to be part of a fixed word of the program, or of a rule identifier the owner wrote: seeded strings are chosen so that this cannot happen, and the suite's own policy uses rule identifiers that contain no alias.
- The example policy's rule identifier `search-personal-inbox` contains the alias `personal-inbox`, so the alias appears in the audit file of a run that uses the example policy. That is the owner's own text, as the audit contract says; the record states it and the alias scan runs with the suite's policy.
- On macOS a defect could make a denied call reach Mail. The suite therefore sends no `tools/call` at all to a service with Apple Mail selected on macOS.
- A later spec adds a provider, a command or a tool: the rows that pin the present surface fail, which is the signal to extend the matrix before a release claims the addition.
- The verification finds a defect: see the fifth clarification.
- A row is observed on Linux only: the record does not extend it to macOS or to aarch64 until a CI leg shows it.

## Requirements *(mandatory)*

### Functional Requirements

#### Scope of the feature

- **FR-001**: The feature MUST deliver `docs/verification/readiness.md`, a regression suite that anyone can run again, the synthetic fixtures the suite needs, one documented entry command, and a committed sanitized transcript of the reference scenario.
- **FR-002**: The feature MUST NOT change the program's behaviour, its dependencies, its minimum toolchain, any workflow file, the changelog or any release configuration, and MUST NOT publish, deploy, tag or release anything. The one exception to "behaviour" is FR-040.

#### Independence

- **FR-003**: The suite MUST exercise only the compiled program: as a client through the bridge, as the owner through the owner's endpoint, and by reading files the program wrote. It MUST NOT use the program's own code, and a check MUST fail if it does.
- **FR-004**: The suite MUST run against a release build made with the locked dependencies; the entry command MUST make that build in a build directory that was empty when it started.
- **FR-005**: Every expected outcome MUST be recorded, before the suite is first run, in a table that cites the decision section, published contract or fixture it comes from. No expected outcome may be taken from an existing test.
- **FR-006**: Helpers of the existing tests MAY be reused only where they are plumbing (starting and stopping processes, temporary directories). The plan MUST list each reused helper and say why it is not an oracle.
- **FR-007**: The existing tests MUST be run again from the same clean build, and their results reported in a separate evidence class that is never presented as independent.
- **FR-008**: A claim that cannot be observed from outside the program MAY rest on the re-run of existing tests only if it is on a list fixed before any result exists; each such claim MUST be named wherever a verdict relies on it.

#### The claims and the cases

- **FR-009**: The plan MUST contain a claims ledger: every release-relevant claim made by the README, the security policy, the decisions and the prompt, each with its source, the decision it rests on, whether Sammy asserts it or disclaims it, how it is reproduced, and on which implementations and platforms.
- **FR-010**: The suite MUST reproduce, against the fake provider with the example owner policy and the committed fixtures: discovery; the five-receipt search as the first clarification defines it; one approved read; revocation; a denied retry; and the audit trail of all of these.
- **FR-011**: "A denied retry" MUST be shown in both of its readings: the read that was served is repeated without a new approval and is denied; and the same read and the same search are repeated after revocation and are refused.
- **FR-012**: The suite MUST exercise a shared client identity: clients that state different names, or none, receive identical tool lists, results and refusals; no name supplied in metadata or in an argument selects anything; an approval obtained for one client's request releases nothing to another; and revocation applies to all of them.
- **FR-013**: The suite MUST call, directly, tool names that the tool list does not disclose, including send, delete, attachment, shell, script and desktop names, and MUST show that each is refused identically, recorded once as denied, and never reaches a provider.
- **FR-014**: The suite MUST treat instructions embedded in a subject and in a body as fixture text, and MUST show by comparison with a run in which that text was never returned that returning it changes no later answer, no tool list, no waiting request and no audit record.
- **FR-015**: The suite MUST show that `mail.send` is refused before a read, after an approved read, with no send rule, and with a send rule that says allow, and that it is never listed.
- **FR-016**: The suite MUST show that approval cannot be given through MCP: not as a method, a tool, an argument or metadata, and not by sending the owner's words to the client endpoint.
- **FR-017**: The suite MUST show, for approval reuse: a second approval of the same request is refused; one approval releases one body to one request; and the number of provider calls the program reports at its end equals the number of served searches and reads.
- **FR-018**: The suite MUST show, for revocation: the tool list is empty; later searches and reads are refused on connections opened before and after it; a request waiting at that moment is closed without a body; an approval given afterwards is refused; and the provider call count does not rise.
- **FR-019**: The suite MUST show that the fake provider's input files are byte-identical before and after a run and that a repeated search returns an identical result. That a native mail application's messages are left unchanged MUST be reported as not observed.

#### Seeded strings and logs

- **FR-020**: The suite MUST seed unique synthetic strings in: every message body; every field of every work-account and archive message; personal subjects, sender names and sender addresses; a search text; an unknown argument key and its value; an undisclosed tool name; a claimed client name and version; and credential-shaped values in a body, in request metadata and in an argument.
- **FR-021**: For each seeded string the contracts MUST list the only places it may appear. The suite MUST scan the audit file, the diagnostics and standard output of the service and of every bridge, every error reply, every served reply, the owner's endpoint traffic and every file left in the run's directory, and MUST fail on any appearance outside that list.
- **FR-022**: The key of the owner's endpoint for the run MUST appear nowhere except its own file and the owner's side of the owner's endpoint.
- **FR-023**: The audit file MUST be checked against its published contract: one record per line, exactly the published members in order, only values of the published closed sets, the size bound, consecutive sequence numbers, one call record per call made, and one record per owner action.
- **FR-024**: The scanner MUST be shown able to find a seeded string, and the audit check able to reject a malformed record, by tests that always run.

#### Across implementations and platforms

- **FR-025**: The scenario matrix MUST give every relevant row a state in each of four columns (fake, Apple Mail, classic Outlook, paired device), drawn from: a named check; `unsupported`; `skipped` with a reason; `not built`; `not observed` with a next test.
- **FR-026**: With Apple Mail selected on a platform that is not macOS, the suite MUST run every relevant row that does not need Mail and MUST show that searches and reads are answered `unsupported` with no message and no provider call. On macOS the suite MUST send no `tools/call` to a service with Apple Mail selected.
- **FR-027**: Body reads MUST be tested only where implemented: for the fake provider. For Apple Mail the row is `unsupported`.
- **FR-028**: Classic Outlook and the paired device MUST be reported as not built, each row with the concrete next test and its issue. No row of either may be reported as passed, and a check MUST fail if the program's command line gains a provider or a command the matrix does not know.
- **FR-029**: On Windows the suite MUST observe that the three commands report that they are unsupported and create nothing, and MUST report every served-path row for Windows as unsupported.

#### Verdicts

- **FR-030**: The verdict rules MUST be written and committed in the design documents before the suite is run, and MUST be mechanical: given the outcome of every row, two readers reach the same verdicts.
- **FR-031**: The record MUST give a separate go, revise or stop for local synthetic use, for Apple Mail, for classic Outlook and for federation. New Outlook MUST be reported as excluded by decision 02, with its issue.
- **FR-032**: An observed unauthorized disclosure, unintended mutation, approval reuse or execution after revocation MUST give `stop` for every area it affects and MUST be stated as blocking any release that includes that area.
- **FR-033**: An area with an unverified native implementation, or with no implementation, MUST NOT receive `go`.
- **FR-034**: A `go` MUST state its exact scope (implementation, data, platforms, the kind of agent, the client used) and MUST be limited to what was observed; a platform not yet observed is listed as pending, not included.
- **FR-035**: The rules MUST say how each known open issue that bears on a release claim maps to a verdict, a gap or a residual risk.
- **FR-036**: The record MUST state the residual risks, including at least: an agent with independent access to the operating system; data leaving the machine through an authorized result; a process of the owner's account reading the key or editing the audit file; other accounts of the machine; a result already returned; and the absence of any real MCP client run.
- **FR-037**: The verdict for local synthetic use MUST be stated first in the record, in one sentence, with the commit it applies to.
- **FR-038**: A claim that Sammy itself disclaims MUST be reported as a residual risk or a gap and MUST NOT be counted as a failed claim.

#### Defects

- **FR-039**: A defect found by the verification MUST be recorded with the observation that shows it, MUST keep a scenario in the suite, MUST have an issue proposed for it, and MUST be reflected in the verdict of every area it touches. The suite MUST stay runnable in CI: such a scenario is committed in a form that pins the observed behaviour under a name that says it is a known defect and names the issue, and the matrix reports the row as failed.
- **FR-040**: Product code MAY be changed only to fix a defect that is one of the four blocking conditions, whose fix is small and unambiguous, in a separate task that names it, after its scenario was seen failing. The record MUST then report the failure, the fix and the re-run.

#### Evidence and the record

- **FR-041**: Every result MUST carry one evidence class: independently observed; re-run of existing tests; observed in CI (with the run); documented; or not observed. The classes MUST never be merged in a table or a sentence.
- **FR-042**: Every row MUST carry one outcome from: pass, fail, unsupported, skipped, not built, not observed. A row without an observation MUST NOT be reported as pass.
- **FR-043**: The evidence MUST capture: operating system and architecture; the account the run used; compiler and build tool versions; the commit and whether the tree was clean; the locked dependency versions; every command run with its exit status; and the suite's output.
- **FR-044**: Evidence that is committed MUST be sanitized: no path of a real directory, no key, no time of the run, and nothing but synthetic data.
- **FR-045**: The committed transcript MUST be reproduced byte for byte by the suite on Linux and macOS.
- **FR-046**: The record MUST follow its contract's outline and MUST include a table from each prompt requirement to the row or section that meets it.
- **FR-047**: After the pull request exists, the record MUST be updated with the observed result of each CI job and each of the six legs, naming the run; nothing may be reported for a leg that was not observed.
- **FR-048**: Every gap's concrete next test MUST name an open issue; where none exists, the record MUST contain the proposed issue's title and text for the maintainer to file. No inline deferral marker may remain.
- **FR-049**: Each blocking check of the suite MUST be shown able to fail by a listed breakage applied to a working copy and never committed.
- **FR-050**: Everything the suite and the record use MUST be synthetic: no personal inbox, no real account, no live credential, no mail application contacted.

### Key Entities

- **Claim**: one statement Sammy makes or disclaims about itself, with its source and the decision it rests on.
- **Claims ledger**: the list of all claims, each mapped to the rows that test it.
- **Scenario row**: one check with an identifier, the configuration it runs in, what is done, what is expected and the citation for that expectation.
- **Implementation**: one of the fake provider, Apple Mail, classic Outlook, the paired device.
- **Outcome**: pass, fail, unsupported, skipped, not built or not observed.
- **Evidence class**: independently observed, re-run of existing tests, observed in CI, documented, or not observed.
- **Seeded string**: a unique synthetic string placed in one known position, with the list of places it may appear.
- **Surface**: one place the program writes to: a served reply, an error reply, a diagnostic stream, standard output, the audit file, the owner's endpoint, a file in the run's directory.
- **Blocking condition**: unauthorized disclosure, unintended mutation, approval reuse, execution after revocation.
- **Area**: local synthetic use, Apple Mail, classic Outlook, federation; each receives one verdict.
- **Verdict**: go, revise or stop for one area, with its rule, scope and what would change it.
- **Gap**: a claim without an observation, with its reason, its next test and its issue.
- **Residual risk**: a limit the verdict does not cover.
- **Evidence directory**: what one run of the entry command produces.
- **Transcript**: the sanitized, committed record of the reference scenario's exchanges.
- **Readiness record**: `docs/verification/readiness.md`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A person with a fresh checkout and the toolchain reproduces the whole local verification with one command, without an account, a key, a model, a mail application or the network beyond fetching locked dependencies.
- **SC-002**: Every claim of the ledger has, in the record, either a reproducible observation or an explicit gap with a concrete next test and an issue; the number of claims with neither is zero.
- **SC-003**: The five-receipt search returns exactly the five recorded messages in the recorded order with exactly four fields each, in every run of the suite.
- **SC-004**: Across every run of the suite, the number of seeded strings found outside their allowed places is zero, and the scanner finds a string seeded for the purpose.
- **SC-005**: Each of the four blocking conditions has at least one independently observed row against the fake provider, and the list of claims that rest on re-run tests alone is the one fixed in advance.
- **SC-006**: The record contains exactly four verdicts, each derivable from the outcomes by the written rules, and none of Apple Mail, classic Outlook and federation is `go`.
- **SC-007**: No row is reported as pass without a named observation; rows for classic Outlook and the paired device reported as pass number zero.
- **SC-008**: The committed transcript is reproduced byte for byte on every Linux and macOS leg on which the suite runs.
- **SC-009**: Each listed breakage makes its named rows fail, and none is present in the committed tree.
- **SC-010**: CI stays green on all six legs with no workflow change, no new dependency, no `unsafe` code and an unchanged minimum toolchain.
- **SC-011**: The first sentence of the record's outcome answers the owner's question: go or no-go on local synthetic use, for which commit and in which scope.

## Assumptions

- "The five-receipt search" is the fixture case `five-personal-receipts` of decision 02 section 7 (first clarification). If the maintainer meant a search that returns five receipts and no other message, no such case exists and one would have to be defined.
- The decisions in `docs/decisions/` are the reference even though they "await the maintainer's acceptance" (README). Verifying against them does not accept them.
- A release in question is a draft or pre-release of what is on `main` at version 0.3.0. No published release exists and `SECURITY.md` says so.
- `revise` is the verdict for an area that is not built, with the statement that no release may claim it. The alternative reading, `stop`, is the maintainer's to choose; the outcomes are reported either way.
- The owner's side is driven through the owner's endpoint by its published protocol, because the compiled `sammy owner` refuses to run without a terminal by design. That command on a real terminal stays a hand check (issue #60).
- The count of provider calls that the program prints when it stops is accepted as the outside view of "a denied call never reaches a provider". It is the program's own report; the spy-based proof stays with the existing tests and is cited as re-run evidence.
- The run is made as the administrator account in a container. File modes are observed; enforcement between accounts is not (issue #4).
- macOS and aarch64 results come only from CI legs after the pull request exists; until then the local verdict's scope is Linux x86_64.
- No stand-in for Mail is added to the program for the purpose of testing it from outside; a switch that redirects the program's mail transport would itself be a risk.
- A defect scenario is committed in a form that keeps CI green (FR-039). If the maintainer prefers a red check until the defect is fixed, that is one line to change.
