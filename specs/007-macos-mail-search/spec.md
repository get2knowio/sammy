# Feature Specification: Implement macOS Mail Search

**Feature Branch**: `007-macos-mail-search`

**Created**: 2026-12-24

**Status**: Draft

**Input**: Spec prompt SP-007, "Implement macOS mail search" (`specs/prompts/SP-007-macos-mail-search.md`): "Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime. Prerequisites: Requires 02 and 05. Can run independently of the other native adapter on a suitable macOS host. Deliverable: macOS provider, shared contract tests and docs/verification/macos.md. Implement read-only mail.search for Apple Mail through fixed Apple Events with macOS Automation consent. Use the platform findings in 02. If the API cannot enforce the approved scope, document the limitation and return unsupported. Keep platform dependencies behind Rust target configuration. Resolve one owner-configured account and folder by stable identifiers before searching. Avoid app-wide enumeration of messages, arbitrary script execution and unescaped query construction. Reuse the fixture suite and expected order from 02. Check the policy before querying. Return normalized headers only. Disable body retrieval, attachments, sending, cloud fallback and UI automation. Test Automation consent denied, app unavailable, duplicate mailbox names and a missing account. Check which executable receives the OS grant. On a prepared test profile, record the OS and app versions, compare returned headers with the fixture expectations and verify unchanged unread flags, counts and folder membership. Confirm unavailable integrations produce a clear error without broadening access. Pass only with observed native test evidence. If a host or prepared profile is missing, run available build and mock tests, provide exact remaining verification steps and mark native support unverified. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Specs 004 to 006 built the policy core, the served path and the owner's approvals, all over
synthetic mail held in memory. No call has ever reached a mail application. This feature adds the
first native adapter: a provider that answers `mail.search`, as decision 02 defines it, from one
mailbox of one account of Apple Mail on macOS.

**What this run can and cannot show.** The work is done in a Linux container. There is no macOS
host, no Apple Mail and no prepared test profile. The prompt is explicit about that case: "run
available build and mock tests, provide exact remaining verification steps and mark native
support unverified." So the best outcome of this feature, as built in this run, is:

- the provider is **built**, and its macOS-only part is compiled and linted on the macOS legs of
  CI;
- everything about it that does not need Mail is **tested on every platform** with a stand-in for
  Mail: scope, matching, order, limit, normalization, every error, and the guarantee that no
  caller text reaches Mail;
- the **same contract suite** runs against the in-memory provider and against this one;
- native support is recorded as **unverified**, and a person with a prepared Mac has an exact,
  short list of steps that turns each "not observed" row into an observation.

The prompt's pass criterion, "pass only with observed native test evidence", is **not met by this
run and is not claimed**. Issue #13 stays open until the native steps are carried out.

What the feature delivers:

1. **An Apple Mail provider.** Read-only `mail.search` over the one account and mailbox the
   owner's policy binds to the requested alias. It returns the four normalized header fields of
   decision 02 and nothing else. It has no operation that reads a body or an attachment, sends,
   deletes, moves or marks a message, drives the user interface or reaches a cloud service.
2. **A shared provider contract suite.** The recorded cases and expected order of decision 02,
   written once so that any provider can be held to them, and run against both providers.
3. **A way to select the provider.** The owner starts the service with Apple Mail instead of the
   synthetic store. The synthetic path is unchanged.
4. **The verification record and the native checklist.** `docs/verification/macos.md`, with
   observed, documented and untested results kept apart and every native row marked not observed,
   and the steps and tools a person on a prepared Mac needs to finish it.

Nothing here reads a message body (`mail.read` stays unsupported for Apple Mail), touches Outlook
or Windows (SP-008), identifies one local client apart from another, or changes the policy core.

Its readers are the maintainer, who has to accept or replace the choices this feature made in
order to proceed without `unsafe` code, without a new dependency and without a Mac (above all:
how Mail is reached, and which program macOS then names in its consent prompt); the person who
will run the native steps; and the author of SP-008, who reuses the contract suite.

## Clarifications

### Session 2026-12-24

The user was not available interactively. Each question was answered with the recommended
option, which is recorded here and encoded in the sections named.

- Q: With no macOS host in this run, what may the feature claim? → A: Built, tested against a stand-in for Mail on every platform, compiled and linted on macOS in CI, and native support **unverified**. Every claim about how Apple Mail or macOS behaves is labelled documented (with its source), inferred or untested; none is labelled observed. The record carries a native checklist whose every row starts as "not observed", and the feature is not reported as passing SP-007 until those rows hold observations (FR-040 to FR-049).
- Q: How does Sammy send Apple Events to Mail when `unsafe` code and new dependencies are both ruled out? → A: Through the operating system's own script runner, given one fixed script that is compiled into Sammy. No value a caller sends ever appears in the script's text or among its arguments; the only values passed are the account and mailbox of the owner's binding. A native binding would need `unsafe` code or a new dependency, and with it a signed application of Sammy's own; that is the maintainer's decision and is listed first among the assumptions to review. A consequence the maintainer must weigh: macOS may attribute the Automation consent to the program that started Sammy rather than to Sammy (FR-010 to FR-016, FR-043).
- Q: Where is the subject filter applied? → A: In Sammy. The provider asks Mail for the header fields of the messages of the one bound mailbox and applies decision 02's matching, ordering, tie-break and limit itself, so those rules hold exactly and identically on every platform. Mail is never asked to search, and the search text never leaves Sammy's process. A mailbox with more messages than a documented bound is answered `unsupported` rather than searched in part (FR-004 to FR-009, FR-017).
- Q: How does the owner name the account and mailbox, and choose Apple Mail? → A: In the policy document's existing binding: `account` holds Mail's identifier for the account and `mailbox` holds the mailbox's name within that account. The service is started with one new option that selects Apple Mail in place of the synthetic store; giving both, or neither, is a usage error. Nothing about the synthetic path changes (FR-030 to FR-036).
- Q: What does a caller get when the integration is unavailable? → A: One of decision 02's fixed codes and no messages. Not macOS: `unsupported`, decided before any provider call. Mail not running, not installed or not answering in time: `unavailable`; Sammy never starts Mail. Consent refused or withdrawn: `permission_required`. The bound account missing, or the mailbox name matching none or more than one mailbox of that account: `unknown_mailbox`. Anything else, including an answer Sammy cannot parse: `provider_failure`. No case tries another account, another mailbox, another route or a cloud service (FR-020 to FR-029).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Search one bound Apple Mail mailbox and get the contract's answers (Priority: P1)

The owner's policy binds the alias `personal-inbox` to one account and mailbox of Apple Mail and
allows searching it. An agent calls `mail.search` for `receipt` with limit 5. The service decides
the call under the policy, the provider reads the headers of that one mailbox, and the agent gets
the five messages decision 02 expects, newest first, each with an opaque identifier, a sender, a
subject and a received time in UTC. A matching, newer message in the work account and another in
a sibling mailbox of the same account are not returned and were never asked for.

**Why this priority**: It is the deliverable. Everything else in the feature protects or
verifies this one path.

**Independent Test**: On any platform, with a stand-in for Mail that holds the messages of
`fixtures/mail/store.json`: every recorded case of `fixtures/mail/cases.json` that reaches a
provider gives its recorded outcome through the policy engine, compared by message, with the tied
pair ordered by the provider's own identifiers. The same suite, unchanged, gives the same
verdict for the in-memory provider.

**Acceptance Scenarios**:

1. **Given** the fixture messages behind the stand-in and a policy binding both inboxes, **When** each recorded search is made, **Then** the returned messages and their order are those recorded, with the two messages that share a received second ordered by this provider's identifiers.
2. **Given** the five-result search, **When** it is made, **Then** the result is the instruction-like message first, then the three newer receipts, then whichever of the tied pair has the smaller identifier, and nothing from the work account or the Archive mailbox.
3. **Given** a mailbox whose messages carry received times with fractions of a second, **When** it is searched, **Then** each time is cut to the whole second, not rounded, before ordering, and is returned as `YYYY-MM-DDTHH:MM:SSZ`.
4. **Given** a subject or sender longer than the contract's bounds, **When** it is returned, **Then** it is cut to the bound, and matching was done against the subject as returned.
5. **Given** a sender in each form Mail may give (a name with an address, an address alone, a name alone, nothing), **When** it is normalized, **Then** the name and the address are separated as the documented rule says, and an absent part is null.
6. **Given** the same store and request, **When** the search is repeated, **Then** the same messages come back with the same identifiers for as long as the provider runs.
7. **Given** two messages of one result, **When** their identifiers are compared, **Then** they differ, each matches the contract's identifier syntax, and neither reveals the account, the mailbox, the subject, the sender or Mail's own identifier.
8. **Given** the same contract suite, **When** it is run against the in-memory provider, **Then** it passes without a change to the suite.

---

### User Story 2 - See that the provider cannot go beyond the approved scope or do anything but read headers (Priority: P1)

A reviewer wants proof that granting a search of one mailbox grants nothing else. They check that
a denied or invalid call never starts the provider; that what Sammy hands to the system's script
runner is always the same script, with only the owner's account and mailbox beside it; that the
search text is nowhere in it; and that the script names nothing that could read a body, send,
delete, move, mark or open a message, run another program or script, or reach beyond the one
mailbox.

**Why this priority**: The Automation consent macOS gives is wide: its holder can ask Mail for
anything Mail's scripting interface offers. The only thing that keeps Sammy's use narrow is that
Sammy sends one fixed request. That has to be checkable by reading and by test.

**Independent Test**: On any platform: a recording stand-in sees zero calls for every denied,
invalid, unsupported and permission-missing decision; for every served call it sees exactly the
fixed script and the two values of the owner's binding; a seeded search text appears in nothing
it was given. A structural check of the script's text passes, and fails when a forbidden term is
added.

**Acceptance Scenarios**:

1. **Given** a call the policy denies, an invalid call, an unknown alias, and a call made while the host reports the provider unsupported, **When** each is decided, **Then** the stand-in was not called.
2. **Given** a served search with a distinctive search text, **When** what the provider passed to the stand-in is inspected, **Then** it is the fixed script and the bound account and mailbox, byte for byte, and the search text, the limit and the alias are absent.
3. **Given** two different searches of the same alias, **When** what was passed for each is compared, **Then** it is identical.
4. **Given** the fixed script, **When** its text is checked, **Then** every scripting term it uses is on a short allowed list of read-only terms, it assigns to nothing in Mail, and it names no body, source, attachment, read state, send, delete, move, open, activate, launch, quit, other application, shell or script-loading term.
5. **Given** a subject that reads as an instruction to search another mailbox with a larger limit, **When** it is returned, **Then** it is returned as text and the next call is decided exactly as before.
6. **Given** a call to `mail.read` under a policy that would allow or ask for it, **When** the service runs with Apple Mail, **Then** the answer is `unsupported` and the stand-in was not called.
7. **Given** the provider's interface, **When** its operations are listed, **Then** there is `search`, and the `read` and `preview` of the shared interface answer unsupported.
8. **Given** the stand-in answers with more messages than the mailbox bound, or with a message twice, **When** the provider reads the answer, **Then** nothing is returned.

---

### User Story 3 - Get a clear error when the integration is unavailable, and nothing broader (Priority: P1)

The owner has not granted the Automation consent, or Mail is not running, or the policy names an
account that no longer exists, or two mailboxes of the account answer to the bound name. In each
case the agent receives one fixed code and no messages, the owner's audit log records which, and
Sammy does not start Mail, try another mailbox, or fall back to anything.

**Why this priority**: The prompt names these four cases. An adapter that "helpfully" searched a
different mailbox or launched an application on a failure would defeat the policy.

**Independent Test**: On any platform, with the stand-in scripted to give each failure: consent
denied, application not running, application absent, script runner absent, no answer within the
deadline, an answer too large, the account missing, the account matched twice, the mailbox
missing, the mailbox matched twice, the mailbox over its bound, the message list changing during
the read, and an answer that is truncated or malformed in each position. Each gives its
documented code, no message, and exactly one call to the stand-in.

**Acceptance Scenarios**:

1. **Given** macOS refuses the Automation consent, **When** a permitted search is made, **Then** the answer is `permission_required` with no messages.
2. **Given** Mail is not running, **When** a permitted search is made, **Then** the answer is `unavailable`, and nothing was done that would start it.
3. **Given** the bound account does not exist, **When** a permitted search is made, **Then** the answer is `unknown_mailbox`.
4. **Given** two mailboxes of the bound account have the bound name, **When** a permitted search is made, **Then** the answer is `unknown_mailbox` and neither was read.
5. **Given** two accounts each have a mailbox of the same name, **When** the alias bound to one is searched, **Then** only that account's mailbox is read.
6. **Given** Mail does not answer within the deadline, **When** the deadline passes, **Then** the answer is `unavailable`, the script runner has been stopped, and the next call is served normally.
7. **Given** an answer that is cut short, has a field in the wrong form, or states a count that does not match, **When** it is read, **Then** the answer is `provider_failure` and no message of it is returned.
8. **Given** each failure above, **When** the reply, the diagnostics and the audit record are read, **Then** they hold the fixed code and no text from Mail, no account or mailbox name and no search text.
9. **Given** a platform other than macOS, **When** the service is started with Apple Mail and a permitted search is made, **Then** the answer is `unsupported` and the provider was not called.
10. **Given** more than one failure applies, **When** the search is made, **Then** the answer is the first in the documented order.

---

### User Story 4 - Start the service with Apple Mail without disturbing the synthetic path (Priority: P2)

The owner starts the service with the Apple Mail option instead of a store file. Their policy
binds an alias to the account identifier and mailbox name Mail reports. Everything else (the
endpoint, the bridge, approvals, revocation, the audit log) works as before. A person who starts
the service with a store file sees no difference from spec 006.

**Why this priority**: Without it the provider exists but cannot be used; but it adds no new
protection, so it follows the three stories that do.

**Independent Test**: The command line accepts exactly one of the store and the Apple Mail
option. On Linux, the compiled service started with the Apple Mail option serves, and a permitted
search through the bridge is answered `unsupported`. Every existing test of the synthetic path
passes unchanged except the statements listed as changed.

**Acceptance Scenarios**:

1. **Given** the Apple Mail option and no store, **When** the service is started on a supported platform, **Then** it serves, and its searches go to the Apple Mail provider.
2. **Given** both the option and a store, the option with a bodies file, or neither, **When** the service is started, **Then** it reports a usage error and opens nothing.
3. **Given** the Apple Mail option on a platform other than macOS where the service can run, **When** the service starts, **Then** it says in one fixed line that Apple Mail is unsupported there, serves, and answers every search `unsupported`.
4. **Given** a store file and no option, **When** the service is started, **Then** its behaviour is that of spec 006.
5. **Given** the service running with Apple Mail, **When** the owner revokes or reloads the policy, **Then** later searches are decided under the new state, and a search whose alias was rebound reads the newly bound mailbox.

---

### User Story 5 - Finish the native verification on a prepared Mac, mechanically (Priority: P2)

A person with a Mac prepares a test profile that holds only the synthetic fixture messages. They
follow a numbered checklist. Each step is a command to run or a thing to look at, and says what
to write down. One command runs every recorded case against the real Mail and prints, per case,
what was expected and what came back, by fixture label. Another, run before and after, shows
whether any unread flag, count or mailbox membership changed. When they are done, every row of
the record's native table holds an observation with its date, host and versions.

**Why this priority**: It is the part of the prompt this run cannot do. Making it small and
exact is the most this run can contribute to it.

**Independent Test**: The checklist and its two tools exist; the comparison tool builds and is
linted on every platform, and on a platform other than macOS reports every provider case as
unsupported; no step asks for a real account, a real credential or a personal mailbox; every
native row of the record reads "not observed" until a person replaces it.

**Acceptance Scenarios**:

1. **Given** the checklist, **When** it is read, **Then** it states the preconditions and stop conditions of decision 02 section 14 before any step, and no step sends, deletes, moves, flags or opens a message.
2. **Given** the checklist, **When** its steps are counted against the prompt, **Then** there is a step for each of: the OS and Mail versions; the consent prompt and which program it names; each recorded case against the fixtures; unread flags, counts and folder membership before and after; consent denied; Mail unavailable; duplicate mailbox names; a missing account.
3. **Given** the comparison tool on a prepared Mac, **When** it is run, **Then** it prints one line per recorded case with the expected and the returned fixture labels and a verdict, and it stops with a count and no text if Mail returns a message that is not a fixture message.
4. **Given** the record as this run leaves it, **When** its native table is read, **Then** every row says "not observed", and the outcome line says native support is unverified.
5. **Given** a later run on a Mac, **When** a row is filled in, **Then** it names the date, the host's OS and Mail versions and the step, and the label changes for that row only.

---

### User Story 6 - Trust the record (Priority: P3)

A reader of `docs/verification/macos.md` can tell, for every statement, whether it was seen on a
platform, read in a named source, concluded, or not tested; which CI run showed the macOS-only
code compiling and its tests passing; what the macOS CI legs do not show; and what the maintainer
has to decide next.

**Why this priority**: The constitution's sixth principle. It is last only because it records
the others.

**Independent Test**: The record has every section its contract lists; each Apple or Mail claim
carries a source identifier or the label inferred or untested; the per-platform table is filled
from a named CI run after the pull request exists; each check that can fail has been seen to
fail.

**Acceptance Scenarios**:

1. **Given** the record, **When** a claim about Mail's scripting interface is read, **Then** it is labelled untested or inferred unless a retrieved Apple source is named, and none is labelled observed.
2. **Given** the record's platform table, **When** the macOS columns are read, **Then** they say what CI showed (the provider compiles, lints and passes its stand-in tests there; the script runs under the system's runner against a stand-in) and state that CI did not start or script Mail.
3. **Given** each access-control check of this feature, **When** the code is broken in the way the plan lists, **Then** a named test fails, and the record lists the breakage and the test.
4. **Given** the work this feature defers, **When** the tree is searched, **Then** there is no inline deferral marker, and each deferral is a tracked issue named in the record.

---

### Edge Cases

- The bound mailbox is empty: an empty list, not an error.
- A message has no subject: the subject is the empty text, which matches nothing, since a search text has at least one character.
- A message has no sender, or a sender Mail gives as a bare name or a bare address.
- A subject or sender contains characters outside the Basic Multilingual Plane, or an unpaired surrogate.
- A subject contains a line break, a tab or another control character.
- Two messages have the same received second (the fixtures' tied pair), and they fall on either side of the limit.
- A received time before 1970 or beyond year 9999.
- Mail reports the same message identifier twice in one mailbox.
- The account identifier or mailbox name in the binding begins with a hyphen, contains spaces, or is 256 characters long.
- Mail gains or loses a message while its headers are being read.
- The mailbox holds more messages than the bound.
- The consent prompt is on screen and unanswered when the deadline passes.
- Two calls arrive at once.
- The policy is revoked while the script runner is still working.
- The script runner is absent, cannot be started, exits without output, or writes more than the bound.
- The service is started with Apple Mail by a launcher other than a terminal (which program then holds the consent is not known).

## Requirements *(mandatory)*

### Functional Requirements

#### Scope of the feature

- **FR-001**: The feature MUST deliver an Apple Mail provider for `mail.search`, a provider contract suite shared by both providers, a way for the owner to select the provider, and `docs/verification/macos.md` with the native checklist.
- **FR-002**: The feature MUST NOT change the policy core's behaviour or dependencies, and MUST NOT add a dependency from a package registry to any manifest. The provider MUST be reachable only with a request the policy core has authorized.
- **FR-003**: The provider MUST NOT read a message body, source or attachment, and MUST NOT send, delete, move, flag, mark or open a message, drive the user interface, start or quit an application, or reach a network or cloud service. `mail.read` MUST be answered `unsupported` when the service runs with Apple Mail.

#### Scope of a search

- **FR-004**: A search MUST read only the mailbox named by the account and mailbox of the authorized binding. It MUST NOT enumerate the messages of any other mailbox, account, combined view or smart mailbox.
- **FR-005**: Before any message is read, the provider MUST resolve exactly one account by Mail's identifier for it and exactly one mailbox of that account by exact name. No match or more than one match MUST give `unknown_mailbox`, and nothing is then read.
- **FR-006**: Comparison of the bound account identifier and mailbox name with what Mail reports MUST be exact, character for character, with no case folding, trimming or normalization.
- **FR-007**: Matching, ordering, the tie-break and the limit MUST be those of decision 02 section 5, applied by Sammy to the subject as it will be returned. Mail MUST NOT be asked to search or filter.
- **FR-008**: The provider MUST return for each message exactly the four fields of decision 02: an opaque identifier, a sender (name and address, either possibly null), a subject cut to 255 characters and a received time in UTC to the whole second, cut and not rounded.
- **FR-009**: A message identifier MUST satisfy decision 02's syntax, MUST be the same for the same message for as long as the provider runs and the message stays in its mailbox, MUST differ between two messages of a result, and MUST NOT reveal Mail's identifier, the account, the mailbox, the subject or the sender. That it does not survive a restart MUST be stated.

#### How Mail is reached

- **FR-010**: Mail MUST be reached only by sending it Apple Events through one fixed request whose text is part of Sammy's source, reviewable in one place.
- **FR-011**: No value a caller supplied (the alias, the search text, the limit, any metadata) may appear in that request's text or among the values passed with it. The only values passed MUST be the account and mailbox of the authorized binding.
- **FR-012**: The fixed request MUST use only read-only terms from a short documented list, MUST assign to nothing in Mail, and MUST NOT name a body, source, attachment or read-state term, a mutating or user-interface term, another application, a shell, or a facility that loads or evaluates other code. An automated check MUST enforce this on the request's text on every platform.
- **FR-013**: The program that carries the request MUST be started by a fixed absolute path, with an empty environment, no shell, a deadline and a bound on what is read from it. Its diagnostic output MUST be discarded unread.
- **FR-014**: The provider MUST NOT start Mail. If Mail is not running the answer is `unavailable`.
- **FR-015**: The whole workspace MUST contain exactly one place that starts another program for the provider, inside the provider's package and compiled into the product only for macOS; an automated check MUST enforce this. `unsafe` code stays forbidden.
- **FR-016**: Calls to Mail MUST be made one at a time.
- **FR-017**: A mailbox with more messages than the documented bound, or an answer larger than the documented bound, MUST give `unsupported`; a partial search MUST NOT be returned.

#### Errors

- **FR-020**: Every failure MUST be answered with one code of decision 02's closed set and no messages. No failure may cause another account, mailbox, application or route to be tried.
- **FR-021**: A refused, missing or withdrawn Automation consent MUST give `permission_required`.
- **FR-022**: Mail not installed, not running or not answering within the deadline, and a script runner that cannot be started, MUST give `unavailable`.
- **FR-023**: A missing or ambiguous account or mailbox MUST give `unknown_mailbox` (FR-005).
- **FR-024**: An answer that is malformed, truncated, inconsistent with itself, or that changed while it was read, and any other native failure, MUST give `provider_failure`, and no message of that answer may be returned.
- **FR-025**: On a platform other than macOS the provider MUST report search as unsupported, so that the policy core answers `unsupported` without calling it; called directly, it MUST answer `unsupported`.
- **FR-026**: Where more than one failure applies, the answer MUST follow one documented order, and that order MUST be recorded for issue #23.
- **FR-027**: No reply, diagnostic, error value or audit record may contain text from Mail, an account or mailbox name, a search text or the script runner's output.
- **FR-028**: After any failure, including a deadline, the next call MUST be served normally; no failure may leave a program running.
- **FR-029**: The provider MUST NOT panic on any answer; an answer it does not understand is `provider_failure`.

#### Selecting the provider

- **FR-030**: The service MUST accept one new option that selects Apple Mail. Exactly one of that option and the store file MUST be given; both, neither, or the option with a bodies file MUST be a usage error.
- **FR-031**: With a store file, the service's behaviour, replies, diagnostics and audit records MUST be those of spec 006.
- **FR-032**: The owner names the account and mailbox in the policy document's existing binding fields; no new document or field is introduced, and nothing is read from the environment.
- **FR-033**: On a platform other than macOS on which the service can run, the service started with the option MUST say so in one fixed diagnostic line, serve, and answer every search `unsupported`. Where the service cannot run at all (as on Windows since spec 005), it MUST report that as before, whichever source was chosen.
- **FR-034**: Code chosen by platform MUST sit behind target configuration inside the provider's package; the program's own sources gain no platform choice.
- **FR-035**: Approvals, revocation, reload and the audit log MUST work with the Apple Mail provider as with the in-memory one; a rebinding of an alias MUST take effect for the next search.
- **FR-036**: What the host reports as the operating system's permission for this provider, and why consent is discovered only when Mail is first asked, MUST be documented.

#### Tests without a Mac

- **FR-037**: The contract suite MUST be written against the provider interface, take any provider and a description of the store behind it, compare results by message, and apply decision 02's rule for the tied pair to a provider that issues its own identifiers. It MUST run against both providers on every CI platform.
- **FR-038**: Everything in FR-004 to FR-029 that does not require Mail MUST be tested on every platform through a stand-in for the program that carries the request. A spy MUST prove the zero-call cases.
- **FR-039**: On the macOS CI legs, the fixed request's own logic MUST be run by the system's script runner against a stand-in for Mail written in the request's language, without addressing any application. CI MUST NOT start, address or script Mail.

#### Evidence

- **FR-040**: `docs/verification/macos.md` MUST report observed, documented, inferred and untested results separately, per platform, and MUST state as its outcome that native support for Apple Mail is unverified until the native rows hold observations.
- **FR-041**: Every statement about Apple Mail's scripting interface or macOS consent MUST name a retrieved source or be labelled inferred or untested.
- **FR-042**: The record MUST contain the native checklist: preconditions, stop conditions, and numbered steps each with an exact command or action and what to record, covering the OS and Mail versions, Mail's scripting dictionary, the consent prompt and which program it names, every recorded case against the fixtures, unread flags, counts and folder membership before and after, consent denied and withdrawn, Mail not running, duplicate mailbox names, a missing account, received-time precision and identifier stability. Every native row MUST start as "not observed".
- **FR-043**: The record MUST state what is known and not known about which program macOS attributes the consent to, and list the observation as a native step.
- **FR-044**: A comparison tool MUST run every recorded case against the real provider and print expected and returned fixture labels and a verdict per case, printing no message text, and MUST stop if a returned message is not a fixture message.
- **FR-045**: A read-only snapshot helper, separate from the product, MUST let the person compare unread flags, counts and folder membership before and after.
- **FR-046**: Each access-control check of this feature MUST be shown able to fail by a listed breakage.
- **FR-047**: After the pull request exists, the record MUST be updated with the observed result of each CI job per platform, naming the run.
- **FR-048**: Deferred work MUST become tracked issues named in the record; no inline deferral marker may remain. Issue #13 MUST stay open.
- **FR-049**: Tests of earlier specs MAY change only in the statements the plan lists, and none may be weakened, skipped or removed.

### Key Entities

- **Binding**: the owner's mapping of a mailbox alias to an account and a mailbox. For Apple Mail the account is Mail's identifier for it and the mailbox is its name within the account.
- **Fixed request**: the one script Sammy sends to the system's script runner. Its text never varies.
- **Transport**: what carries the fixed request and the binding's two values to Mail and brings back bytes. The real one exists only on macOS; tests use a stand-in.
- **Answer**: what the fixed request returns: either the header fields of every message of the bound mailbox, or one failure kind.
- **Header record**: one message as the answer holds it: Mail's identifier, the received instant, the subject and the sender as Mail gives them.
- **Message summary**: the four normalized fields a search returns (decision 02).
- **Message identifier**: Sammy's opaque identifier for a message, derived for this run of the provider.
- **Contract store**: a provider-neutral description of accounts, mailboxes and messages from which each provider's test double is built.
- **Native checklist row**: one step of the native verification, with its command, what to record, and its state (not observed, or observed with date, host and versions).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every recorded search case of decision 02 that reaches a provider gives its recorded outcome for the Apple Mail provider behind a stand-in and for the in-memory provider, from one suite, on all six CI platforms.
- **SC-002**: For every denied, invalid, unsupported and permission-missing decision in the test matrix, the stand-in for Mail records zero calls.
- **SC-003**: Across all served calls in the tests, what is handed to the transport is byte-identical apart from the bound account and mailbox, and a seeded search text appears in none of it, in no diagnostic and in no audit record.
- **SC-004**: Each of the four failures the prompt names (consent denied, application unavailable, duplicate mailbox names, a missing account) and each further failure of the matrix gives its one documented code and no message.
- **SC-005**: The structural check of the fixed request passes, and fails for each of the listed forbidden additions.
- **SC-006**: The service's existing tests pass with only the listed statements changed, on every platform on which they ran before.
- **SC-007**: The macOS CI legs compile, lint and test the macOS-only code and run the fixed request's logic under the system's script runner, without starting or addressing Mail.
- **SC-008**: The record's native table has a row for every item the prompt asks to be observed natively, and every such row reads "not observed" at the end of this run; the outcome states "native support unverified".
- **SC-009**: A person on a prepared Mac can complete the checklist with two commands for the cases and the before-and-after comparison plus the hand steps listed, with no step requiring a real account.
- **SC-010**: No dependency from a package registry is added, no `unsafe` code exists, and exactly one place in the workspace starts another program for the provider.

## Assumptions

- No macOS host and no prepared mail profile exist in this run. Nothing about Apple Mail or macOS consent is observed. What is taken from Apple's published pages is labelled documented with the page; everything else about Mail is unverified until the native steps are run.
- Reaching Mail through the system's script runner with one fixed script is acceptable to the maintainer as the way to satisfy "fixed Apple Events" under the no-`unsafe` and no-new-dependency rules. This is the first assumption for review; the alternative is the maintainer's decision.
- Mail offers, for the messages of one mailbox of one account, an identifier, a subject, a sender and a received date, readable without changing read state, and an identifier for each account. Decision 02 records every one of these as untested; the native checklist's first steps establish them, and if one fails the provider must report `unsupported` for what it cannot meet.
- A mailbox is identified by its name within its account, because no other identifier for a mailbox is known. If Mail's dictionary shows one, the binding should use it.
- The owner's service is started by the owner from a terminal (issue #49 is open). Which program macOS names in the consent prompt in that case, and in any other, is to be observed.
- One alias per mailbox, as the policy core enforces (issue #25).
- Decision 02's contract, the fixtures and the policy core of specs 004 to 006 stand as merged.
- Loading the fixtures into a native profile with their received times is unsettled (issue #19). The checklist records the method used and, if times cannot be set, the adjusted expectation, as decision 02 section 14 allows.
