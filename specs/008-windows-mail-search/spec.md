# Feature Specification: Implement Windows Mail Search

**Feature Branch**: `008-windows-mail-search`

**Created**: 2026-12-26

**Status**: Draft

**Input**: Spec prompt SP-008, "Implement Windows mail search" (`specs/prompts/SP-008-windows-mail-search.md`): "Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime. Prerequisites: Requires 02 and 05. Can run independently of the other native adapter on a suitable Windows host. Deliverable: Windows provider, shared contract tests and docs/verification/windows.md. Implement read-only mail.search for classic Outlook through the Outlook COM object model. Use the platform findings in 02. If the API cannot enforce the approved scope, document the limitation and return unsupported. Keep platform dependencies behind Rust target configuration. Resolve one owner-configured account and folder by stable identifiers before searching. Avoid app-wide enumeration of messages, arbitrary script execution and unescaped query construction. Reuse the fixture suite and expected order from 02. Check the policy before querying. Return normalized headers only. Disable body retrieval, attachments, sending, cloud fallback and UI automation. Handle COM apartment lifetime, security prompts and profile selection explicitly. Test missing Outlook, new Outlook only, ambiguous stores and a profile switch. Never dismiss a security prompt automatically. On a prepared test profile, record the OS and app versions, compare returned headers with the fixture expectations and verify unchanged unread flags, counts and folder membership. Confirm unavailable integrations produce a clear error without broadening access. Pass only with observed native test evidence. If a host or prepared profile is missing, run available build and mock tests, provide exact remaining verification steps and mark native support unverified. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Spec 007 added the first native adapter, for Apple Mail, and with it the shape a native adapter
takes here: a provider that depends on the policy core alone, one seam behind which everything
but the conversation with the mail application is tested on every platform, a contract suite
shared by all providers, and a verification record that keeps what was seen apart from what was
not. This feature adds the second: a provider that answers `mail.search`, as decision 02 defines
it, from one folder of one store of classic Outlook on Windows.

**What this run can and cannot show.** The work is done in a Linux container. There is no
Windows host, no Outlook and no prepared test profile, and the maintainer has said that none
will be provided for this run. The prompt is explicit about that case: "run available build and
mock tests, provide exact remaining verification steps and mark native support unverified." So
the best outcome of this feature, as built in this run, is:

- the provider is **built**, and its Windows-only part is compiled, linted and unit-tested on the
  two Windows legs of CI;
- everything about it that does not need Outlook is **tested on every platform** with a stand-in
  for Outlook: scope, matching, order, limit, normalization, every error, and the guarantee that
  no caller text reaches Outlook;
- the **same contract suite** runs against the in-memory provider, the Apple Mail provider and
  this one;
- native support is recorded as **unverified**, and a person with a prepared Windows host has an
  exact, short list of steps that turns each "not observed" row into an observation.

The prompt's pass criterion, "pass only with observed native test evidence", is **not met by this
run and is not claimed**. Issue #14 stays open until the native steps are carried out.

**A second limit, which is older than this feature.** On Windows the owner's service does not run
at all: it has no local endpoint it can restrict to the owner and check (issue #48), so
`sammy serve` reports that it is unsupported there, whatever source of mail is chosen. This
feature does not change that. The consequence is stated plainly throughout: after this feature,
**no agent can reach Outlook through Sammy on any platform**. Off Windows the service starts and
answers `unsupported`; on Windows the service does not start. The provider can be exercised on
Windows only by the verification tool this feature adds, which a person runs. Whether to build a
Windows endpoint is the maintainer's decision under #48 and is not taken here.

What the feature delivers:

1. **A classic Outlook provider.** Read-only `mail.search` over the one store and folder the
   owner's policy binds to the requested alias, in the one Outlook profile the owner named. It
   returns the four normalized header fields of decision 02 and nothing else. It has no operation
   that reads a body or an attachment, sends, deletes, moves or marks a message, drives the user
   interface, answers a security prompt, starts Outlook or reaches a cloud service.
2. **The shared contract suite, extended to a third provider.** The suite of spec 007 is run
   against this provider as it is; only the way a store's names become binding values is left to
   each provider.
3. **A way to select the provider.** The owner starts the service with classic Outlook and names
   the profile, in place of the synthetic store or Apple Mail. Both existing paths are unchanged.
4. **The verification record and the native checklist.** `docs/verification/windows.md`, with
   observed, documented and untested results kept apart and every native row marked not observed,
   and the steps and tools a person on a prepared Windows host needs to finish it.
5. **An honest release record.** The release-claims suite and the readiness record of spec 010
   say today that classic Outlook is not built. They are changed to say what is then true: built,
   natively unverified, verdict still "revise".

Nothing here reads a message body (`mail.read` stays unsupported for Outlook), supports new
Outlook (decision 02 section 11: `unsupported`), builds the Windows endpoint (#48), identifies one
local client apart from another, or changes the policy core.

Its readers are the maintainer, who has to accept or replace the choices this feature made in
order to proceed without `unsafe` code, without a new dependency and without a Windows host
(above all: how Outlook is reached, and that the served path stays unsupported on Windows); and
the person who will run the native steps.

## Clarifications

### Session 2026-12-26

The user was not available interactively. Each question was answered with the recommended
option, which is recorded here and encoded in the sections named.

- Q: With no Windows host in this run, what may the feature claim? → A: Built, tested against a stand-in for Outlook on every platform, compiled, linted and unit-tested on Windows in CI, and native support **unverified**. Every claim about how Outlook or Windows behaves is labelled documented (with its source), inferred or untested; none is labelled observed. The record carries a native checklist whose every row starts as "not observed", and the feature is not reported as passing SP-008 until those rows hold observations (FR-050 to FR-059).
- Q: How does Sammy reach the Outlook object model when `unsafe` code and new dependencies are both ruled out? → A: As spec 007 reaches Apple Mail: through a script host that ships with the operating system, given one fixed script that is compiled into Sammy. No value a caller sends ever appears in the script's text or among the values passed with it; the only values passed are the owner's profile name and the store and folder of the owner's binding, each as hexadecimal text, and none is ever part of the script's text. A native binding would need `unsafe` code or a new dependency; that is the maintainer's decision and is listed first among the assumptions to review. If the helper cannot run under the machine's own script restrictions, Sammy reports an error and never lowers or bypasses a restriction (FR-010 to FR-019).
- Q: What identifies the one store and folder, and how are a profile switch and ambiguous stores handled? → A: The policy's existing binding. Its `account` holds a fingerprint of the store's identifier and its `mailbox` holds the folder's identifier, both as Outlook reports them; neither is a display name, so two stores or folders with the same name cannot be confused. Outlook runs one profile at a time, so the owner names the profile when starting the service; if another profile is open the search is refused with `unavailable` and nothing is read. A fingerprint that matches no store, or more than one, is `unknown_mailbox` (FR-005, FR-006, FR-030 to FR-033).
- Q: Where is the subject filter applied, and what is read? → A: In Sammy. The provider asks Outlook for a read-only table of the one bound folder with a constant, empty filter and six header columns, and applies decision 02's matching, ordering, tie-break and limit itself. Outlook is never asked to search, and the search text never leaves Sammy's process. No message item is opened, no body or attachment is named, and a folder with more messages than a documented bound is answered `unsupported` rather than searched in part (FR-004, FR-007, FR-008, FR-017).
- Q: The served path does not exist on Windows (issue #48). What is the smallest honest scope? → A: Keep #48 as the blocker. This feature builds the provider, the option that selects it, its tests on every platform, and a verification tool that reaches the provider on Windows without the endpoint. It does not build a Windows endpoint: restricting and checking one needs `unsafe` code or a reviewed dependency, which is the decision #48 exists to record. So `serve` with the Outlook option is still unsupported on Windows, reported in the existing fixed line, and off Windows the service starts and answers `unsupported`, as spec 007 does for Apple Mail off macOS. Every document says that no agent can reach Outlook through Sammy yet (FR-034 to FR-038).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Search one bound Outlook folder and get the contract's answers (Priority: P1)

The owner's policy binds the alias `personal-inbox` to one store and folder of classic Outlook
and allows searching it. A search for `receipt` with limit 5 is decided under the policy, the
provider reads the headers of that one folder, and the result is the five messages decision 02
expects, newest first, each with an opaque identifier, a sender, a subject and a received time in
UTC. A matching, newer message in the work store and another in a sibling folder of the same
store are not returned and were never asked for.

**Why this priority**: It is the deliverable. Everything else in the feature protects or
verifies this one path.

**Independent Test**: On any platform, with a stand-in for Outlook that holds the messages of
`fixtures/mail/store.json`: every recorded case of `fixtures/mail/cases.json` that reaches a
provider gives its recorded outcome through the policy engine, compared by message, with the tied
pair ordered by the provider's own identifiers. The same suite gives the same verdict for the
in-memory provider and the Apple Mail provider.

**Acceptance Scenarios**:

1. **Given** the fixture messages behind the stand-in and a policy binding both inboxes, **When** each recorded search is made, **Then** the returned messages and their order are those recorded, with the two messages that share a received second ordered by this provider's identifiers.
2. **Given** the five-result search, **When** it is made, **Then** the result is the instruction-like message first, then the three newer receipts, then whichever of the tied pair has the smaller identifier, and nothing from the work store or the Archive folder.
3. **Given** a folder whose messages carry received times with fractions of a second, **When** it is searched, **Then** each time is cut to the whole second, not rounded, before ordering, and is returned as `YYYY-MM-DDTHH:MM:SSZ`.
4. **Given** a subject or sender longer than the contract's bounds, **When** it is returned, **Then** it is cut to the bound, and matching was done against the subject as returned.
5. **Given** a sender with a name and an internet address, a sender with a name and an address of another kind, a sender with only one of the two, and none, **When** each is normalized, **Then** the name is returned as given, the address is returned only when it is an internet address, and an absent part is null.
6. **Given** the same store and request, **When** the search is repeated, **Then** the same messages come back with the same identifiers for as long as the provider runs.
7. **Given** two messages of one result, **When** their identifiers are compared, **Then** they differ, each matches the contract's identifier syntax, and neither reveals the store, the folder, the subject, the sender or Outlook's own identifier.
8. **Given** the contract suite, **When** it is run against the in-memory provider and the Apple Mail provider, **Then** every row passes with the expectations it had before this feature.

---

### User Story 2 - See that the provider cannot go beyond the approved scope or do anything but read headers (Priority: P1)

A reviewer wants proof that granting a search of one folder grants nothing else. They check that
a denied or invalid call never starts the provider; that what Sammy hands to the system's script
host is always the same script, with only the owner's profile and the bound store and folder
beside it, each as hexadecimal text; that the search text is nowhere in it; and that the script
names nothing that could read a body, open an item, send, delete, move, mark, save, show a
window, answer a prompt, start or log on to Outlook, run another program or script, change a
setting, or reach beyond the one folder.

**Why this priority**: Outlook gives a program running as the signed-in user no narrower grant
than the whole object model: every store, folder and body, and sending, subject to the Object
Model Guard (decision 02 section 10). The only thing that keeps Sammy's use narrow is that Sammy
sends one fixed request. That has to be checkable by reading and by test.

**Independent Test**: On any platform: a recording stand-in sees zero calls for every denied,
invalid, unsupported and permission-missing decision, and for a binding whose values are not of
the documented form; for every served call it sees exactly the fixed script and the three values;
a seeded search text appears in nothing it was given. A structural check of the script's text
passes, and fails when a forbidden term is added.

**Acceptance Scenarios**:

1. **Given** a call the policy denies, an invalid call, an unknown alias, and a call made while the host reports the provider unsupported, **When** each is decided, **Then** the stand-in was not called.
2. **Given** a served search with a distinctive search text, **When** what the provider passed to the stand-in is inspected, **Then** it is the fixed script and the profile, store and folder values, byte for byte, and the search text, the limit and the alias are absent.
3. **Given** two different searches of the same alias, **When** what was passed for each is compared, **Then** it is identical.
4. **Given** the fixed script, **When** its text is checked, **Then** every type, member, operator, word and literal it uses is on a short allowed list, it assigns to nothing in Outlook, its one table filter is the empty constant, and it names no body, attachment, item, read state, search, sort, send, delete, move, save, display, logon, quit, user-interface, registry, other-program or code-loading term.
5. **Given** a subject that reads as an instruction to search another folder with a larger limit, **When** it is returned, **Then** it is returned as text and the next call is decided exactly as before.
6. **Given** a call to `mail.read` under a policy that would allow or ask for it, **When** the service runs with Outlook, **Then** the answer is `unsupported` and the stand-in was not called.
7. **Given** the provider's interface, **When** its operations are listed, **Then** there is `search`, and the `read` and `preview` of the shared interface answer unsupported.
8. **Given** a binding whose store value is not a fingerprint of the documented form or whose folder value is not hexadecimal, **When** the alias is searched, **Then** the answer is `unknown_mailbox` and the stand-in was not called.
9. **Given** the stand-in answers with more messages than the folder bound, or with a message twice, **When** the provider reads the answer, **Then** nothing is returned.

---

### User Story 3 - Get a clear error when the integration is unavailable, and nothing broader (Priority: P1)

Outlook is not installed or not running, or only new Outlook is in use, or the owner has switched
to another profile, or the policy names a store that is not in the profile, or the Object Model
Guard asked and the owner refused. In each case the caller receives one fixed code and no
messages, the owner's audit log records which, and Sammy does not start Outlook, log on, answer
or dismiss a prompt, try another store or folder, or fall back to anything.

**Why this priority**: The prompt names four of these cases and forbids dismissing a prompt. An
adapter that "helpfully" started Outlook, clicked through a warning or searched a different
folder on a failure would defeat the policy.

**Independent Test**: On any platform, with the stand-in scripted to give each failure: classic
Outlook not running, only new Outlook running, Outlook running but not reachable, another profile
open, the store missing, the store matched twice, the folder missing or in another store, the
guard refusing, the script host absent, no answer within the deadline, an answer too large, the
folder over its bound, the folder changing during the read, and an answer that is truncated or
malformed in each position. Each gives its documented code, no message, and at most one call to
the stand-in.

**Acceptance Scenarios**:

1. **Given** classic Outlook is not running and new Outlook is not either, **When** a permitted search is made, **Then** the answer is `unavailable`, and nothing was done that would start Outlook.
2. **Given** classic Outlook is not running and new Outlook is, **When** a permitted search is made, **Then** the answer is `unsupported`.
3. **Given** a profile other than the one the owner named is open, **When** a permitted search is made, **Then** the answer is `unavailable` and no store was looked at; **and given** the named profile is open again, **Then** the next search is served.
4. **Given** the bound store fingerprint matches no store of the open profile, or matches two, **When** a permitted search is made, **Then** the answer is `unknown_mailbox` and no folder was read.
5. **Given** two stores have the same display name and each has a folder named Inbox, **When** the alias bound to one is searched, **Then** only that store's folder is read.
6. **Given** the bound folder identifier resolves to nothing, or to a folder of another store, **When** a permitted search is made, **Then** the answer is `unknown_mailbox`.
7. **Given** the Object Model Guard refuses the request, **When** a permitted search is made, **Then** the answer is `permission_required` with no messages.
8. **Given** Outlook does not answer within the deadline (for example because a security prompt is on screen and unanswered), **When** the deadline passes, **Then** the answer is `unavailable`, the script host has been stopped, nothing was sent to the prompt, and the next call is served normally.
9. **Given** an answer that is cut short, has a field in the wrong form, or states a count that does not match, **When** it is read, **Then** the answer is `provider_failure` and no message of it is returned.
10. **Given** each failure above, **When** the reply, the diagnostics and the audit record are read, **Then** they hold the fixed code and no text from Outlook, no profile, store or folder value and no search text.
11. **Given** a platform other than Windows, **When** the service is started with Outlook and a permitted search is made, **Then** the answer is `unsupported` and the provider was not called.
12. **Given** more than one failure applies, **When** the search is made, **Then** the answer is the first in the documented order.

---

### User Story 4 - Select Outlook without disturbing the other sources, and be told plainly where it cannot run (Priority: P2)

The owner starts the service with the Outlook option and a profile name instead of a store file.
Their policy binds an alias to the store fingerprint and folder identifier Outlook reports. A
person who starts the service with a store file or with Apple Mail sees no difference from spec
007. On Windows the service still does not start, with any source, and says so in the line it
already has.

**Why this priority**: Without it the provider cannot be selected; but it adds no new protection,
so it follows the three stories that do.

**Independent Test**: The command line accepts exactly one of the store, the Apple Mail option
and the Outlook option. On Linux and macOS, the compiled service started with the Outlook option
serves, and a permitted search through the bridge is answered `unsupported`. On Windows the
compiled service started with the Outlook option reports that it is unsupported and creates
nothing. Every existing test passes unchanged except the statements listed as changed.

**Acceptance Scenarios**:

1. **Given** the Outlook option with a profile name and no other source, **When** the command line is read, **Then** Outlook is the source and the profile is the one named.
2. **Given** two sources, the option with a bodies file, the option twice, the option without a name, or a name that is empty, too long or holds a control character, **When** the service is started, **Then** it reports a usage error and opens nothing.
3. **Given** the Outlook option on a platform other than Windows where the service can run, **When** the service starts, **Then** it says in one fixed line that Outlook is unsupported there, serves, and answers every search and read `unsupported` with zero provider calls.
4. **Given** the Outlook option on Windows, **When** the service is started, **Then** it reports the existing "unsupported on this platform" line, exits with the existing status and creates nothing.
5. **Given** a store file, or the Apple Mail option, **When** the service is started, **Then** its behaviour is that of spec 007.
6. **Given** the provider behind the stand-in, **When** the owner revokes or reloads the policy, **Then** later searches are decided under the new state, and a search whose alias was rebound reads the newly bound folder.

---

### User Story 5 - Finish the native verification on a prepared Windows host, mechanically (Priority: P2)

A person with a Windows host prepares an Outlook profile that holds only the synthetic fixture
messages. They follow a numbered checklist. Each step is a command to run or a thing to look at,
and says what to write down. One command runs every recorded case against the real Outlook,
without needing the service's endpoint, and prints, per case, what was expected and what came
back, by fixture label. Another, run before and after, shows whether any unread flag, count or
folder membership changed. A third lists the identifiers the policy needs. When they are done,
every row of the record's native table holds an observation with its date, host and versions.

**Why this priority**: It is the part of the prompt this run cannot do. Making it small and
exact is the most this run can contribute to it.

**Independent Test**: The checklist and its tools exist; the comparison tool builds and is linted
on every platform, and on a platform other than Windows reports every provider case as
unsupported; no step asks for a real account, a real credential or a personal mailbox, changes a
security setting, or answers a prompt on the person's behalf; every native row of the record
reads "not observed" until a person replaces it.

**Acceptance Scenarios**:

1. **Given** the checklist, **When** it is read, **Then** it states the preconditions and stop conditions of decision 02 section 14 before any step, and no step sends, deletes, moves, flags or opens a message or changes a security setting.
2. **Given** the checklist, **When** its steps are counted against the prompt, **Then** there is a step for each of: the OS, Outlook and script-host versions; the object-model terms the script uses; the first search and any security prompt, its wording and the program it names; each recorded case against the fixtures; unread flags, counts and folder membership before and after; Outlook not running and not started; new Outlook only; a missing store; stores that share a name; a profile switch; and that Outlook exits normally afterwards.
3. **Given** the comparison tool on a prepared host, **When** it is run, **Then** it prints one line per recorded case with the expected and the returned fixture labels and a verdict, and it stops with a count and no text if Outlook returns a message that is not a fixture message.
4. **Given** the record as this run leaves it, **When** its native table is read, **Then** every row says "not observed", and the outcome line says native support is unverified.
5. **Given** a later run on a Windows host, **When** a row is filled in, **Then** it names the date, the host's OS and Outlook versions and the step, and the label changes for that row only.

---

### User Story 6 - Trust the records (Priority: P3)

A reader of `docs/verification/windows.md` can tell, for every statement, whether it was seen on
a platform, read in a named source, concluded, or not tested; which CI run showed the
Windows-only code compiling and its tests passing; what the Windows CI legs do not show; and what
the maintainer has to decide next. A reader of the release record can tell that classic Outlook
is built and unverified, that the verdict is still "revise", and that no release may claim it.

**Why this priority**: The constitution's sixth principle. It is last only because it records
the others.

**Independent Test**: The record has every section its contract lists; each Outlook or Windows
claim carries a source identifier or the label inferred or untested; the per-platform table is
filled from a named CI run after the pull request exists; each check that can fail has been seen
to fail; the release-claims suite passes with rows that pin the new status, and the readiness
record cites a run made on the finished tree.

**Acceptance Scenarios**:

1. **Given** the record, **When** a claim about the Outlook object model, the Object Model Guard or the script host is read, **Then** it names a retrieved source or is labelled inferred or untested, and none is labelled observed.
2. **Given** the record's platform table, **When** the Windows columns are read, **Then** they say what CI showed (the provider compiles, lints and passes its stand-in tests there; the script runs under the system's script host against a stand-in) and state that CI did not start or address Outlook.
3. **Given** each access-control check of this feature, **When** the code is broken in the way the plan lists, **Then** a named test fails, and the record lists the breakage and the test.
4. **Given** the release-claims suite, **When** it is run, **Then** it pins the three sources of mail, shows the Outlook option answering `unsupported` where the service runs and the service not starting on Windows, and reports every native Outlook row as not observed.
5. **Given** the readiness record, **When** its Outlook verdict is read, **Then** it is "revise" for the reason that native rows are not observed, it no longer says "not built", and it still says no release may claim classic Outlook.
6. **Given** the work this feature defers, **When** the tree is searched, **Then** there is no inline deferral marker, and each deferral is a tracked issue named in the record.

---

### Edge Cases

- The bound folder is empty: an empty list, not an error.
- A message has no subject: the subject is the empty text, which matches nothing.
- A message has no sender, a sender whose address is not an internet address (an organization-internal form), or a sender with an address and no name.
- A row has no received time (an item that was never delivered, such as a draft or a note left in the folder): the whole answer is refused rather than the row guessed at or dropped.
- A subject or sender contains characters outside the Basic Multilingual Plane, an unpaired surrogate, a line break, a tab or another control character.
- A subject longer than what Outlook's table returns (decision 02 records that table text is cut at 255 bytes or characters; which is unknown).
- Two messages have the same received second (the fixtures' tied pair), and they fall on either side of the limit.
- A received time before 1970 or beyond year 9999.
- Outlook reports the same message identifier twice in one folder.
- The profile name contains spaces, non-ASCII characters, or is 256 characters long.
- The store fingerprint in the binding has upper-case digits; the folder identifier differs from Outlook's only in letter case.
- Outlook gains or loses a message while the folder is being read.
- The folder holds more messages than the bound, or Outlook cannot state how many it holds.
- A security prompt is on screen and unanswered when the deadline passes.
- Outlook is running with different privileges from Sammy, or in another user's session.
- Outlook is closed, or the owner switches profile, between two searches.
- Two calls arrive at once.
- The policy is revoked while the script host is still working.
- The script host is absent, blocked by the machine's policy or security software, cannot be started, exits without output, or writes more than the bound.
- Windows is installed somewhere other than the standard location.
- The bound folder is a search folder or a folder of items that are not mail.

## Requirements *(mandatory)*

### Functional Requirements

#### Scope of the feature

- **FR-001**: The feature MUST deliver a classic Outlook provider for `mail.search`, the provider contract suite run against it, a way for the owner to select it, `docs/verification/windows.md` with the native checklist, and the changes to the release-claims suite and the readiness record that keep them true.
- **FR-002**: The feature MUST NOT change the policy core's behaviour or dependencies, and MUST NOT add a dependency from a package registry to any manifest. The provider MUST be reachable only with a request the policy core has authorized.
- **FR-003**: The provider MUST NOT read a message body or attachment, open a message item, and MUST NOT send, delete, move, flag, mark, save or display anything, drive the user interface, start, log on to or quit Outlook, change a setting, or reach a network or cloud service. `mail.read` MUST be answered `unsupported` when the service runs with Outlook.

#### Scope of a search

- **FR-004**: A search MUST read only the folder named by the store and folder of the authorized binding. It MUST NOT enumerate the messages of any other folder or store, of a search across folders, or of the application as a whole.
- **FR-005**: Before any message is read, the provider MUST confirm that the profile the owner named is the one Outlook has open, resolve exactly one store of that profile by the fingerprint of its identifier, and resolve the folder by its identifier within that store. A fingerprint that matches no store or more than one, and a folder identifier that resolves to nothing or to a folder of another store, MUST give `unknown_mailbox`; another profile MUST give `unavailable`; and in each case nothing is read.
- **FR-006**: Comparison of the profile name, the store fingerprint and the folder identifier with what Outlook reports MUST be exact, character for character, with no case folding, trimming or normalization. Display names MUST NOT be used to identify a store or a folder.
- **FR-007**: Matching, ordering, the tie-break and the limit MUST be those of decision 02 section 5, applied by Sammy to the subject as it will be returned. Outlook MUST NOT be asked to search, filter or sort; the one filter it is given MUST be a constant that selects the folder's visible items.
- **FR-008**: The provider MUST return for each message exactly the four fields of decision 02: an opaque identifier, a sender (name and address, either possibly null), a subject cut to 255 characters and a received time in UTC to the whole second, cut and not rounded. The sender's address MUST be returned only when Outlook marks it as an internet address; otherwise it is null.
- **FR-009**: A message identifier MUST satisfy decision 02's syntax, MUST be the same for the same message for as long as the provider runs and the message stays in its folder, MUST differ between two messages of a result, and MUST NOT reveal Outlook's identifier, the store, the folder, the subject or the sender. That it does not survive a restart MUST be stated.

#### How Outlook is reached

- **FR-010**: Outlook MUST be reached only through its object model, by one fixed request whose text is part of Sammy's source, reviewable in one place.
- **FR-011**: No value a caller supplied (the alias, the search text, the limit, any metadata) may appear in that request's text or among the values passed with it. The only values passed MUST be the owner's profile name and the store and folder of the authorized binding, each as hexadecimal text, passed as data and never as part of the request's text or of anything that is interpreted as code. A binding whose values are not of the documented form MUST be answered `unknown_mailbox` without starting anything.
- **FR-012**: The fixed request MUST use only the types, members, operators, words and literals of a short documented list, MUST assign to nothing in Outlook, and MUST NOT name a body, attachment, item, read-state, search, sort, mutating, saving, logon or user-interface term, a registry or settings term, another program, a shell, or a facility that loads or evaluates other code. An automated check MUST enforce this on the request's text on every platform.
- **FR-013**: The program that carries the request MUST be one that ships with Windows, started by a fixed absolute path, with a fixed environment that holds nothing taken from the caller's environment, no shell, no profile or start-up script of its own, a deadline and a bound on what is read from it. Its diagnostic output MUST be discarded unread. Sammy MUST NOT pass any option that lowers, bypasses or changes a script-execution or security policy of the machine.
- **FR-014**: The provider MUST NOT start Outlook or log on to a profile. It attaches only to a classic Outlook that is already running; if there is none the answer is `unavailable`, or `unsupported` when new Outlook is running in its place.
- **FR-015**: The provider MUST NOT answer, dismiss, hide or wait out a security prompt by any action of its own. It names no user-interface or input facility. If a prompt is refused the answer is `permission_required`; if it is not answered within the deadline the answer is `unavailable`.
- **FR-016**: The whole workspace MUST contain exactly one place per native provider that starts another program, inside that provider's package and compiled into the product only for its platform; an automated check MUST enforce this. `unsafe` code stays forbidden.
- **FR-017**: A folder with more messages than the documented bound, or an answer larger than the documented bound, MUST give `unsupported`; a partial search MUST NOT be returned.
- **FR-018**: Calls to Outlook MUST be made one at a time. Everything Sammy holds of Outlook MUST be released when a call ends: no object, apartment or helper program may outlive the call.
- **FR-019**: What is and is not known about the bitness of Outlook and the helper, the apartment the helper runs in, script-execution policy, language restrictions and security software MUST be documented, each labelled documented, inferred or untested, with a native step for each.

#### Errors

- **FR-020**: Every failure MUST be answered with one code of decision 02's closed set and no messages. No failure may cause another profile, store, folder, application or route to be tried.
- **FR-021**: A request refused by the Object Model Guard MUST give `permission_required`.
- **FR-022**: Classic Outlook not installed, not running, not reachable from Sammy's process or not answering within the deadline, another profile being open, and a script host that cannot be started, MUST give `unavailable`.
- **FR-023**: A missing or ambiguous store and a missing or foreign folder MUST give `unknown_mailbox` (FR-005).
- **FR-024**: An answer that is malformed, truncated, inconsistent with itself, or that changed while it was read, and any other native failure, MUST give `provider_failure`, and no message of that answer may be returned.
- **FR-025**: On a platform other than Windows the provider MUST report search as unsupported, so that the policy core answers `unsupported` without calling it; called directly, it MUST answer `unsupported`. Where new Outlook is running and classic Outlook is not, the answer MUST be `unsupported`.
- **FR-026**: Where more than one failure applies, the answer MUST follow one documented order, and that order MUST be recorded for issue #23.
- **FR-027**: No reply, diagnostic, error value or audit record may contain text from Outlook, a profile name, a store or folder value, a search text or the script host's output.
- **FR-028**: After any failure, including a deadline, the next call MUST be served normally; no failure may leave a program running.
- **FR-029**: The provider MUST NOT panic on any answer; an answer it does not understand is `provider_failure`.

#### Selecting the provider

- **FR-030**: The service MUST accept one new option that selects classic Outlook and takes the name of the Outlook profile. Exactly one of that option, the Apple Mail option and the store file MUST be given; more than one, none, the option with a bodies file, or a profile name that is empty, longer than 256 characters, not text or holding a control character MUST be a usage error.
- **FR-031**: With a store file or with the Apple Mail option, the service's behaviour, replies, diagnostics and audit records MUST be those of spec 007.
- **FR-032**: The owner names the store and folder in the policy document's existing binding fields; no new document or field is introduced, and nothing is read from the environment.
- **FR-033**: The profile name MUST NOT appear in any diagnostic, error or audit record.
- **FR-034**: On a platform other than Windows on which the service can run, the service started with the option MUST say so in one fixed diagnostic line, serve, and answer every search and read `unsupported`.
- **FR-035**: On Windows, where the service cannot run at all (issue #48), it MUST report that as before, with the existing line and status, whichever source was chosen, and MUST create nothing. This feature MUST NOT add a Windows endpoint.
- **FR-036**: Code chosen by platform MUST sit behind target configuration inside the provider's package; the program's own sources gain no platform choice.
- **FR-037**: Approvals, revocation, reload and the audit log MUST work with the Outlook provider as with the others; a rebinding of an alias MUST take effect for the next search.
- **FR-038**: What the host reports as the operating system's permission for this provider, and why a refusal by the Object Model Guard is discovered only when Outlook is asked, MUST be documented. Every status document MUST state that no agent can reach Outlook through Sammy while the served path is unsupported on Windows.

#### Tests without a Windows host

- **FR-040**: The contract suite of spec 007 MUST run against this provider on every CI platform, with its rows and expectations unchanged; the only change permitted to the suite is that each provider says how a store's account and mailbox names become binding values.
- **FR-041**: Everything in FR-004 to FR-029 that does not require Outlook MUST be tested on every platform through a stand-in for the program that carries the request. A spy MUST prove the zero-call cases, including the four the prompt names: Outlook missing, new Outlook only, ambiguous stores and a profile switch.
- **FR-042**: On the Windows CI legs, the fixed request's own logic MUST be run by the system's script host against a stand-in for Outlook written in the request's language, without addressing any application, and the bounded runner MUST be tested there with ordinary system programs. CI MUST NOT start, address or script Outlook.
- **FR-043**: Tests of earlier specs MAY change only in the statements the plan lists, and none may be weakened, skipped or removed.

#### Evidence

- **FR-050**: `docs/verification/windows.md` MUST report observed, documented, inferred and untested results separately, per platform, and MUST state as its outcome that native support for classic Outlook is unverified until the native rows hold observations, and that the served path is unsupported on Windows.
- **FR-051**: Every statement about the Outlook object model, the Object Model Guard, new Outlook or the script host MUST name a retrieved source or be labelled inferred or untested.
- **FR-052**: The record MUST contain the native checklist: preconditions, stop conditions, and numbered steps each with an exact command or action and what to record, covering the items of User Story 5, received-time precision and zone, the form of sender fields, long and non-ASCII subjects, identifier stability, the helper's environment and bitness, the reaction of security software, and what else the object model would allow, listed without doing it. Every native row MUST start as "not observed".
- **FR-053**: The record MUST state that Outlook offers no grant narrower than the whole object model, what the Object Model Guard does and does not protect, and that Sammy cannot tell Outlook which program is asking.
- **FR-054**: A comparison tool MUST run every recorded case against the real provider without the service's endpoint and print expected and returned fixture labels and a verdict per case, printing no message text, and MUST stop if a returned message is not a fixture message.
- **FR-055**: A read-only snapshot helper and a read-only identifier-listing helper, both separate from the product and run only by a person, MUST let the person compare unread flags, counts and folder membership before and after, and write the policy's binding.
- **FR-056**: Each access-control check of this feature MUST be shown able to fail by a listed breakage.
- **FR-057**: After the pull request exists, the record MUST be updated with the observed result of each CI job per platform, naming the run.
- **FR-058**: Deferred work MUST become tracked issues named in the record; no inline deferral marker may remain. Issues #14, #15 and #48 MUST stay open.
- **FR-059**: The release-claims suite and the readiness record MUST state the new status: the usage line names three sources; the Outlook option is observed to answer `unsupported` where the service runs and the service is observed not to start on Windows; the contract and stand-in tests are cited as re-run evidence; every native Outlook row is "not observed"; the verdict for classic Outlook stays "revise", now because native rows are not observed; and no release may claim classic Outlook. The readiness record MUST cite a run made on the finished tree.

### Key Entities

- **Binding**: the owner's mapping of a mailbox alias to an account and a mailbox. For Outlook the account is a fingerprint of the store's identifier and the mailbox is the folder's identifier.
- **Profile**: the Outlook profile the owner named when starting the service. Outlook has one profile open at a time.
- **Store fingerprint**: a fixed-length digest of the identifier Outlook gives a store. It exists because that identifier is longer than a binding value may be.
- **Fixed request**: the one script Sammy sends to the system's script host. Its text never varies.
- **Transport**: what carries the fixed request and the three values to Outlook and brings back bytes. The real one exists only on Windows; tests use a stand-in.
- **Answer**: what the fixed request returns: either the header fields of every message of the bound folder, or one failure kind.
- **Header record**: one message as the answer holds it: Outlook's identifier, the received instant, the subject, and the sender's name, address kind and address.
- **Message summary**: the four normalized fields a search returns (decision 02).
- **Message identifier**: Sammy's opaque identifier for a message, derived for this run of the provider.
- **Native checklist row**: one step of the native verification, with its command, what to record, and its state (not observed, or observed with date, host and versions).
- **Release row**: one row of the release-claims matrix of spec 010 about classic Outlook.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every recorded search case of decision 02 that reaches a provider gives its recorded outcome for the Outlook provider behind a stand-in, for the Apple Mail provider behind its stand-in and for the in-memory provider, from one suite, on all six CI platforms.
- **SC-002**: For every denied, invalid, unsupported and permission-missing decision in the test matrix, and for every binding of the wrong form, the stand-in for Outlook records zero calls.
- **SC-003**: Across all served calls in the tests, what is handed to the transport is byte-identical apart from the three values, every value handed over consists of hexadecimal digits only, and a seeded search text appears in none of it, in no diagnostic and in no audit record.
- **SC-004**: Each of the four cases the prompt names (missing Outlook, new Outlook only, ambiguous stores, a profile switch) and each further failure of the matrix gives its one documented code and no message.
- **SC-005**: The structural check of the fixed request passes, and fails for each of the listed forbidden additions.
- **SC-006**: The existing tests pass with only the listed statements changed, on every platform on which they ran before.
- **SC-007**: The Windows CI legs compile, lint and test the Windows-only code and run the fixed request's logic under the system's script host, without starting or addressing Outlook.
- **SC-008**: The record's native table has a row for every item the prompt asks to be observed natively, and every such row reads "not observed" at the end of this run; the outcome states "native support unverified".
- **SC-009**: A person on a prepared Windows host can complete the checklist with three commands (identifiers, cases, before-and-after comparison) plus the hand steps listed, with no step requiring a real account, a changed security setting or the service's endpoint.
- **SC-010**: No dependency from a package registry is added, no `unsafe` code exists, and the workspace starts another program in exactly two places, one per native provider.
- **SC-011**: The release-claims suite passes on every platform with the Outlook rows changed as listed, and the readiness record's Outlook verdict reads "revise" with no "not built" left for classic Outlook.

## Assumptions

- No Windows host and no prepared Outlook profile exist in this run, and none will be provided. Nothing about Outlook or Windows is observed. What is taken from Microsoft's published pages is labelled documented with the page; everything else is unverified until the native steps are run.
- Reaching the object model through a script host that ships with Windows, with one fixed script, is acceptable to the maintainer as the way to satisfy "through the Outlook COM object model" under the no-`unsafe` and no-new-dependency rules, as it was for Apple Mail (issue #65 records that decision as open). This is the first assumption for review; the alternative is the maintainer's decision.
- Keeping the served path unsupported on Windows (issue #48) is acceptable for this feature. The feature therefore delivers a provider that no agent can yet reach; building the endpoint is a separate decision.
- A read-only table of one folder gives a message's identifier, subject, received time and sender fields without changing read state. Decision 02 records the read-only rule as inferred, the sender fields as behind the Object Model Guard, and table text as cut at 255 bytes or characters. The native checklist establishes each, and if one fails the provider must report `unsupported` or `permission_required` for what it cannot meet.
- A store's identifier is too long for a binding value (the policy core allows 256 characters), which is why its fingerprint is bound instead. A folder's identifier fits. Both are untested.
- Under default settings with healthy antivirus, Outlook shows no security prompt to a program running as the signed-in user (documented in decision 02). The refusal path may therefore be unobservable on a prepared host without changing a security setting, which the checklist forbids.
- Windows is installed at its standard location. Elsewhere the helper cannot be found and the answer is `unavailable`; a tracked issue records this.
- One alias per mailbox, as the policy core enforces (issue #25).
- Decision 02's contract, the fixtures, the policy core of specs 004 to 006, the provider shape and contract suite of spec 007 and the release-claims suite of spec 010 stand as merged.
- Loading the fixtures into a native profile with their received times is unsettled (issue #19). The checklist records the method used and, if times cannot be set, the adjusted expectation, as decision 02 section 14 allows.
