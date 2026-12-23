# Feature Specification: Prove the Mail Contract Works Across Platforms

**Feature Branch**: `002-mail-contract`

**Created**: 2026-12-23

**Status**: Draft

**Input**: Spec prompt SP-002, "Prove the mail contract works across platforms" (`specs/prompts/SP-002-mail-contract.md`): "Prerequisites: Read docs/decisions/01-trust.md. Use only isolated test profiles. Deliverable: docs/decisions/02-mail.md and fixtures/mail/. Test whether one Rust MailProvider contract can cover Apple Mail on macOS and classic Outlook on Windows. Check official app documentation, versions and consent requirements. Assess new Outlook separately. Use a disposable read-only probe where a suitable host and authorized test profile exist. Never query a personal inbox. Define mail.search with an account-bound mailbox alias, literal subject substring and limit 1–5. Specify matching, timestamp format, tie-breaking, errors, result fields and opaque ID lifetime. Seed fixtures with six personal receipts, a newer matching work receipt, a nonmatch and a subject that looks like an instruction. Include a tie. Write the exact expected ordered IDs for a five-result search using stable fixture labels. Record the smallest native permission needed, what the app can access beyond the grant, whether a query can stay inside one mailbox and whether unread flags change. Compare JMAP RFC 8621 for vocabulary only. Document unsupported cases without introducing cloud fallback. Pass the contract if fixtures are deterministic and scoped. Report observed, documented and untested results separately for each platform. A missing host leaves that native adapter unverified and does not block synthetic development. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Sammy's first capability is a mail search that behaves the same on macOS and Windows: "find the
last five receipts in my personal inbox" must return the same messages, in the same order, and
nothing from the work account, whichever mail application does the work. Before a policy engine,
a server or an adapter is built, the project needs one written **mail contract** that says
exactly what `mail.search` accepts and returns, and evidence that the contract is precise enough
to be checked by a machine and plausible on both native mail applications.

This feature produces two things. The first is a decision document, `docs/decisions/02-mail.md`,
that defines the contract, compares it with what Apple Mail and classic Outlook document, treats
new Outlook separately, and says for each platform what was observed, what is only documented
and what nobody has tested. The second is a set of synthetic mail fixtures under
`fixtures/mail/`, with the exact expected answer to a five-result search, and an automated check
that the expected answer follows from the fixtures under the written rules.

The contract **passes** if the fixtures are deterministic and scoped. A native mail application
that could not be probed, because no suitable host and authorized test profile exist, is
reported as unverified; that does not block the synthetic contract.

Its readers are the maintainer, who decides whether the contract is the one to build on, and the
authors of the later specs (policy engine, first local search, macOS and Windows adapters), who
must be able to implement against it without redoing the analysis.

## Clarifications

### Session 2026-12-23

The user was not available interactively. Each question was answered with the recommended
option, which is recorded here and encoded in the sections named.

- Q: How is letter case treated when the literal substring is compared with a subject? → A: The ASCII letters A to Z are compared without regard to case; every other character must be identical, code point for code point, with no Unicode normalization, case folding or locale rule. This is the one rule that needs no locale and no Unicode tables, so two platforms cannot differ on it; letters outside ASCII therefore match only exactly, which the document states as a limit (FR-008, Edge Cases).
- Q: What breaks a tie between two messages received at the same instant? → A: The message ID, ascending, compared byte by byte. The order then depends only on values present in the result, so anyone can check it from the response, and the provider must keep one ID per message for as long as IDs are valid (FR-012, FR-014, FR-023).
- Q: What is the minimum lifetime of an opaque message ID? → A: The same message keeps the same ID, and no other message gets it, for as long as the message stays in the mailbox it was found in and the provider that issued the ID keeps running. The ID belongs to the alias and the profile it was returned under and never to a protocol session. After a move, a deletion, a restart or a change of binding it may be invalid, and presenting it then gives one "unknown message" outcome that does not say why. A provider may promise more; none may promise less (FR-014).
- Q: Does the fixture message whose subject looks like an instruction match the receipt search? → A: Yes. It is in the personal inbox, matches, and is recent enough to be in the five-result answer, so the expected IDs themselves show it returned as text while scope, limit and order stay exactly as requested. A message that never appeared in a result would test nothing (FR-017, FR-022, FR-025).
- Q: How are a missing or out-of-range limit and other malformed arguments handled? → A: The limit is required and has no default. A missing limit, a value that is not a whole number, or a value outside 1 to 5 is an invalid request; a limit is never clamped to the nearest allowed value, because silently changing a request hides a caller's mistake (FR-009, FR-015, FR-026).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Build against one exact search contract (Priority: P1)

The author of a later spec opens the decision document to learn exactly what `mail.search`
means: which three arguments it takes, what "matches" means, how results are ordered, what
happens on a tie, what each returned field contains, how long a message ID stays usable and
which errors exist. They can predict the result of any request against any store without asking
anyone.

**Why this priority**: The policy engine, the fake provider and both native adapters all
implement this one contract. Any rule left to interpretation would be decided differently on
each platform, and the same request would then return different mail on macOS and Windows.

**Independent Test**: Give the document and the fixture set to a reader who has not seen the
project. For each documented request they write down the returned IDs in order. Their answers
equal the expected answers recorded in the fixture set.

**Acceptance Scenarios**:

1. **Given** the finished document, **When** a reader looks up `mail.search`, **Then** they find its three arguments (mailbox alias, subject substring, limit), the allowed values of each, and the statement that any other argument is rejected.
2. **Given** a request whose limit is outside 1 to 5, an empty substring, or an alias that is not bound, **When** the reader looks up that case, **Then** the document names the single error returned and says that no partial result is returned.
3. **Given** two messages received at the same instant, **When** the reader looks up ordering, **Then** the document says which comes first and why, in a way that needs no knowledge of the mail application.
4. **Given** a returned message ID, **When** the reader looks up its lifetime, **Then** the document says how long it stays valid, what invalidates it, what it reveals, and that holding it grants nothing.
5. **Given** a mailbox alias, **When** the reader looks up scope, **Then** the document says the search covers exactly the one mailbox of the one account the owner bound to that alias, and that the caller cannot name an account or a folder.

---

### User Story 2 - Check the contract against deterministic, scoped fixtures (Priority: P1)

The maintainer, or anyone with a checkout, runs the project's ordinary test command. It loads
the synthetic mailboxes, applies the contract's written rules, and confirms that every recorded
request produces exactly the recorded answer, including the five-result search whose expected
IDs are written out by label. It also confirms that the answer does not depend on the order in
which the fixtures happen to be stored and that nothing outside the requested mailbox is ever
returned.

**Why this priority**: "Deterministic and scoped" is the prompt's pass condition. A contract
that exists only as prose cannot be shown to meet it, and later providers need the same cases to
prove they conform.

**Independent Test**: Run the test command on a machine with no mail application, no account
and no network. It passes. Then change one fixture timestamp, one expected ID or one rule, and it
fails.

**Acceptance Scenarios**:

1. **Given** the fixture set, **When** the five-result search for receipts in the personal inbox is evaluated, **Then** the result equals the recorded list of five labels, in order.
2. **Given** the same fixtures stored in a different order, **When** any recorded request is evaluated, **Then** the result is identical.
3. **Given** a work receipt that matches and is newer than every personal receipt, **When** the personal inbox is searched, **Then** the work receipt is absent, and searching the work alias returns it.
4. **Given** a message whose subject looks like an instruction to widen the search, **When** a search is evaluated, **Then** the scope, limit, ordering and returned fields are exactly what the request and the contract say, and the subject is returned only as text.
5. **Given** a rule deliberately applied wrongly (scope ignored, tie-breaking dropped, case rule changed, limit ignored), **When** the fixtures are evaluated, **Then** at least one recorded request produces a different answer, so the check can fail.
6. **Given** the fixture files, **When** they are inspected, **Then** every name is invented, every address uses a reserved example domain, and no real person, company, account or message appears.

---

### User Story 3 - Know what each native mail application can and cannot do (Priority: P2)

The maintainer, and later the authors of the macOS and Windows adapter specs, need an honest
account of each native application: which versions and interface the official documentation
covers, what consent the operating system or the application requires, the smallest permission
that would do, what that permission exposes beyond what the owner granted, whether a query can
stay inside one mailbox, and whether a search changes unread flags. New Outlook is assessed on
its own. Where no host was available, they find the exact steps a person would run on a prepared
host, and a tracked issue.

**Why this priority**: The contract is only useful if both applications can honour it. The
adapters come later, but a rule that one platform cannot meet must be found now, and a platform
nobody observed must not be reported as working.

**Independent Test**: A reader can list, from the document alone and for each of Apple Mail,
classic Outlook and new Outlook, what was observed, what is documented and what is untested,
and can say whether that platform is verified.

**Acceptance Scenarios**:

1. **Given** the document, **When** the reader looks up Apple Mail or classic Outlook, **Then** they find the four answers (smallest permission, access beyond the grant, one-mailbox confinement, unread flags), each labelled as observed, documented, inferred or untested.
2. **Given** a platform for which no host and authorized test profile existed, **When** the reader looks up its status, **Then** it is reported as unverified, with the exact probe steps and a tracked issue, and never as passing.
3. **Given** new Outlook, **When** the reader looks it up, **Then** it has its own section and its own verdict, separate from classic Outlook.
4. **Given** a case a platform cannot support within the contract, **When** the reader looks it up, **Then** the outcome is "unsupported" and no cloud service or other route is proposed in its place.
5. **Given** each rule of the contract, **When** the reader looks up a platform, **Then** they find how that application would satisfy the rule or why it may not, so the question "can one contract cover both?" has a stated answer per platform.

---

### User Story 4 - Check every claim against its source (Priority: P2)

A reviewer wants to check the document's factual claims. For each one they can tell whether it
was observed in this work, is stated by a named source, was inferred by the authors, or is
untested, and they can follow a URL to the source. They can also see how the contract's words
relate to the vocabulary of JMAP for Mail, without the document implying that Sammy implements
JMAP.

**Why this priority**: Later specs will cite this document. An inference mistaken for documented
behaviour, or a source cited from memory, would propagate into the adapters.

**Independent Test**: Pick any five factual claims about a mail application. Each carries a
label, and each documented one leads to a URL of a source recorded as retrieved.

**Acceptance Scenarios**:

1. **Given** any claim about an application or operating system, **When** the reviewer reads it, **Then** it is labelled, and a documented claim cites a source whose status is not "not retrieved".
2. **Given** a source that could not be opened, **When** the reviewer looks for it, **Then** it is listed as not retrieved in this run with its URL and the reason, nothing is attributed to it, and its retrieval is a tracked issue.
3. **Given** the vocabulary comparison, **When** the reviewer reads it, **Then** each contract term is set beside the nearest JMAP term with the differences stated, and the document says the comparison is for vocabulary only.
4. **Given** the end of the document, **When** the reviewer reads the report, **Then** it lists changed files, commands run, actual results, skipped checks and the next decision.

### Edge Cases

- The trust decision this work depends on exists but has not been accepted by the maintainer, or changes later. The dependency is recorded, and the parts of the contract that rest on it are named.
- No macOS host, no Windows host, or no authorized isolated test profile is available. The native adapter stays unverified; the synthetic contract proceeds.
- An official source cannot be opened, has moved, or can only be read from a mirror or source repository. The gap, or the mirror, is recorded; nothing is cited from memory.
- A source is silent on a point the contract relies on (for example whether a native substring search ignores letter case). Silence is reported as untested, never as support.
- Two official pages disagree (for example on when a native message identifier changes). The disagreement is reported.
- No message matches. The result is an empty list, not an error.
- Fewer messages match than the limit. All of them are returned, in order.
- More than five messages match, and the fifth and sixth were received at the same instant. The tie-breaking rule alone decides which one is returned.
- The substring contains characters that a native query language treats specially (a percent sign, a quotation mark, an asterisk). They are matched literally.
- The substring differs from the subject only in letter case, or contains letters outside the ASCII range.
- A subject is very long, is empty, or begins with a reply or forward prefix.
- A subject or sender name contains text that reads as an instruction to the agent.
- A mailbox with the same name exists in another account, or the bound account has other mailboxes that contain matching messages.
- The alias is bound to an account or mailbox that no longer exists, or the binding would match more than one.
- A message is moved, deleted or re-delivered after its ID was returned, or the service restarts.
- The mail application is not installed, not running, or its consent has not been given or has been withdrawn.
- A native search would mark a message as read, or cannot be confined to one mailbox.
- The native application offers the needed data only behind a consent prompt wider than the grant (for example sender details).
- New Outlook is installed instead of, or beside, classic Outlook.
- A check can be run on one operating system only. The others are reported as not observed.

## Requirements *(mandatory)*

### Functional Requirements

**Deliverables and scope**

- **FR-001**: The work MUST produce a decision document at `docs/decisions/02-mail.md` and a set of synthetic mail fixtures under `fixtures/mail/`.
- **FR-002**: The work MUST NOT build the policy engine, a production mail provider, an MCP server or tool, or any native adapter, and MUST NOT add anything that sends, deletes, moves or opens mail, reads attachments, or runs a shell or script. The only executable artefact permitted is the automated fixture check of FR-027 with the reference evaluation it needs, which is a test aid and not the provider.
- **FR-003**: The work MUST begin by reading the repository instructions, the existing work and `docs/decisions/01-trust.md` in full. The document MUST say what was read, MUST state the status of that prerequisite (including that its acceptance by the maintainer is still pending, if so), and MUST name the parts of the contract that depend on it.
- **FR-004**: If a prerequisite fails or is missing, the gap MUST be recorded and only the checks independent of it may continue.
- **FR-005**: All data MUST be synthetic: invented names, addresses on reserved example domains, invented subjects. No personal inbox, real account or live credential may be queried, shown or stored. A native probe MAY be run only on an isolated test profile created for the purpose, by a person authorized to use it.

**The `mail.search` contract**

- **FR-006**: The document MUST define one operation, `mail.search`, with exactly three arguments: a mailbox alias, a subject substring and a limit. A request carrying any other argument MUST be rejected. No argument may name an account, a folder, a path, a caller or an agent.
- **FR-007**: The mailbox alias MUST be account-bound: a name the owner defines on the device and binds to exactly one mailbox of exactly one account. The caller cannot supply or alter the binding. A search MUST cover exactly that mailbox: not another mailbox of the same account, not mailboxes nested inside it, not another account, and not a combined view. An alias that is not bound, or whose binding no longer identifies exactly one mailbox, MUST produce an error and MUST NOT be resolved by a guess.
- **FR-008**: The subject substring MUST be matched literally: a message matches when its subject contains the substring as one contiguous run of characters. The substring has no wildcards, operators, quoting or word-splitting, and nothing is stripped from or added to the subject before matching (in particular no reply or forward prefix). Only the subject is examined; a search MUST NOT read or match the body or attachments. The comparison rule is: the ASCII letters A to Z and a to z are compared without regard to case; every other character MUST be identical, code point for code point; no Unicode normalization, case folding or locale rule is applied. The substring is 1 to 256 characters long and contains no control characters; leading and trailing spaces are significant. The comparison is made against the subject exactly as it is returned (FR-010), so every returned subject can be seen to contain the substring.
- **FR-009**: The limit MUST be a whole number from 1 to 5 inclusive. The limit is required and has no default. A missing limit, a value that is not a whole number, or a value outside 1 to 5 is an invalid request; a limit MUST NOT be clamped to an allowed value.
- **FR-010**: Each returned message MUST carry exactly these fields and no others: an opaque message ID, the sender (display name and address, either of which may be absent), the subject, and the time the message was received. The result MUST NOT contain the body, a preview, recipients, attachment information, read state, folder or account names, a count of further matches, or a way to continue past the returned messages. The document MUST state the maximum length of each returned text field and what happens to longer values.
- **FR-011**: The received time MUST be given in one fixed textual format, in UTC, to whole seconds, stated exactly in the document. It MUST be the time the message was received by the mail store, not the sending date written in the message.
- **FR-012**: Results MUST be ordered newest received first, and messages with an identical received time MUST be ordered by message ID, ascending, comparing the IDs byte by byte. The order is therefore total, so the same store and the same request always give the same list, and it is checkable from the returned data alone.
- **FR-013**: The limit MUST be applied after ordering. When fewer messages match than the limit, all are returned. When none match, the result is an empty list and not an error.
- **FR-014**: The document MUST specify the opaque message ID as follows. No account, folder, subject, sender or native identifier can be read from it. As a minimum, the same message returned by two searches has the same ID, and no two messages share an ID, for as long as the message stays in the mailbox it was found in and the provider that issued the ID keeps running; a provider MAY keep IDs valid for longer and MUST say so. An ID belongs to the alias and the profile it was returned under, and does not depend on a protocol session or connection. After the message is moved or deleted, the provider restarts, or the alias is rebound, the ID MAY be invalid; presenting an invalid ID to any later operation MUST give one "unknown message" outcome that does not say why, and an ID MUST NOT come to identify a different message. Holding an ID grants no authority: every later use is decided again by the owner's policy.
- **FR-015**: The document MUST define a closed set of errors for `mail.search`, covering at least: an invalid request, an alias that is not bound, an operation the platform cannot perform within the contract (unsupported), a native consent that has not been given, a mail application that is unavailable, and any other native failure. An error MUST NOT carry message contents, the search substring, account identifiers or native diagnostic text, and an error MUST NOT be accompanied by a partial result.
- **FR-016**: `mail.search` MUST be read-only: it MUST leave unread flags, unread counts, folder membership and every other property of every message unchanged. A platform on which that cannot be guaranteed MUST report unsupported.
- **FR-017**: Text returned by a provider (subject, sender name, sender address) is untrusted data. The contract MUST state that such text cannot change the scope, limit, ordering or fields of any search and cannot authorize any action, and that it is returned as text only.

**The provider contract**

- **FR-018**: The document MUST describe one `MailProvider` contract in Rust terms: a typed request, a typed result, a typed error, and a way for each adapter to report which operations it supports. Only a typed request that has already been authorized may enter a provider; the provider never decides access.
- **FR-019**: The contract MUST require the same behaviour on every platform. A platform that cannot meet a rule reports unsupported; it MUST NOT approximate the rule, and it MUST NOT fall back to a cloud service or any other route.
- **FR-020**: The document MUST show that the contract is consistent with the trust decision: the request carries no caller or agent identity; alias bindings and message IDs belong to the profile the trust decision defines and do not depend on a protocol session; and nothing a caller supplies selects an account.
- **FR-021**: The document MUST answer whether one contract can cover Apple Mail on macOS and classic Outlook on Windows: for each rule of the contract and each of the two applications, how the application would satisfy the rule or why it may not, each statement labelled, and one stated conclusion per application.

**Fixtures and expected results**

- **FR-022**: The fixture set MUST contain two synthetic accounts, one personal and one work, each with an inbox bound to its own alias, and at least: six receipts in the personal inbox; one receipt in the work inbox that matches the same search and is newer than every personal receipt; one message in the personal inbox that does not match, is newer than the receipts and differs from the search word only slightly; one message in the personal inbox whose subject looks like an instruction to the agent, which matches the receipt search and is recent enough to appear in the five-result answer; and one tie, that is two messages with an identical received time, placed so that the tie-breaking rule alone decides which of the two is in the five-result answer. To show that scope means one mailbox and not one account, the set MUST also contain one matching message in a second mailbox of the personal account to which no alias is bound.
- **FR-023**: Every fixture message MUST have a stable label that serves as its message ID in the fixtures. Labels MUST be unique and MUST NOT be reused or renumbered once published.
- **FR-024**: The fixtures MUST be stored in a plain data format that a reviewer can read without special tools, with a description of the format and of each message beside them. Each message MUST record its read state, so that a later native probe can compare it before and after a search.
- **FR-025**: The fixture set and the document MUST both state the exact expected ordered IDs, by label, for a five-result search: the personal alias, the receipt substring, limit 5. The expected list MUST be derived by hand from the written rules before the automated check is run against it.
- **FR-026**: The fixture set MUST also record the expected outcome of further requests, enough that every rule of the contract is exercised at least once: a limit below five, a search in which both tied messages are returned, a search of the work alias, a search with no match, a substring that differs in letter case, a substring containing characters a query language would treat specially, and one request for each kind of invalid request and for an unbound alias.

**The automated check and the pass criterion**

- **FR-027**: An automated check MUST load the fixtures, apply the contract's written rules, and compare the outcome of every recorded request with its recorded expectation exactly, including order. It MUST run as part of the project's ordinary test command on every supported platform, without a network, a mail application or an account.
- **FR-028**: The check MUST show determinism: the outcome of every recorded request is unchanged when the fixtures are presented in a different order and when the evaluation is repeated, and every returned list satisfies the ordering rule on its own evidence.
- **FR-029**: The check MUST show scope: every returned ID belongs to the one mailbox bound to the requested alias, in every recorded request.
- **FR-030**: The check MUST be able to fail. For each of scope, matching, letter case, tie-breaking and limit, the fixtures MUST be such that applying the rule wrongly changes the outcome of at least one recorded request, and the check MUST demonstrate this.
- **FR-031**: The check MUST verify the fixtures themselves: the composition required by FR-022, unique labels, the fixed time format, and that every address uses a reserved example domain.
- **FR-032**: The contract passes if, and only if, the fixtures are deterministic and scoped as shown by the automated check actually run. The document MUST record on which platforms the check was observed to pass and MUST report every other platform as not observed.

**Native platforms**

- **FR-033**: For Apple Mail on macOS and for classic Outlook on Windows, separately, the document MUST record from official documentation: the application and operating system versions the documentation covers, the automation interface an adapter would use, and the consent the operating system or the application requires.
- **FR-034**: For each of those two applications the document MUST record: the smallest native permission needed for `mail.search`; what that permission lets the adapter reach beyond what the owner granted; whether a query can stay inside one mailbox; and whether unread flags change. Each answer MUST be labelled.
- **FR-035**: New Outlook for Windows MUST be assessed separately, in its own section with its own conclusion, and MUST NOT be treated as a variant of classic Outlook.
- **FR-036**: Every case a platform cannot support within the contract MUST be documented with the outcome "unsupported". The document MUST NOT introduce a cloud fallback or any alternative route to the mail.
- **FR-037**: A disposable, read-only probe MAY be run only where a suitable host and an authorized isolated test profile exist. Where they do not, the platform MUST be recorded as unverified, with the exact steps a person would run on a prepared host and what to record at each step. A probe MUST NOT send, delete, move or mark mail, MUST touch only the test profile, and MUST leave nothing installed. A missing host MUST NOT block the synthetic contract.
- **FR-038**: Each platform left unverified MUST have a tracked issue that names the platform and the remaining steps.

**Vocabulary**

- **FR-039**: The document MUST compare the contract's terms with those of JMAP for Mail (RFC 8621), for vocabulary only: each term beside its nearest JMAP term, with the differences stated. It MUST say that Sammy does not implement JMAP and contacts no mail server.

**Evidence and reporting**

- **FR-040**: Every factual claim about a mail application, an operating system or a protocol MUST be labelled as observed, documented, inferred or untested. For each platform, the observed, documented and untested results MUST be reported separately.
- **FR-041**: Sources MUST be official: Apple's documentation for Mail, AppleScript, Apple events and macOS automation consent; Microsoft's documentation for the Outlook object model, its security guard and its position on new Outlook; and RFC 8621. Each is cited by URL with the revision or retrieval date. A source that could not be opened MUST be listed as "not retrieved in this run" with its URL and the reason; nothing may be attributed to it; a search-result summary is not a read; and its retrieval MUST be a tracked issue.
- **FR-042**: The document MUST end with a report of changed files, commands run, actual results, skipped checks and the next decision. It MUST NOT claim a pass that was not observed.
- **FR-043**: Any question the work cannot settle MUST be filed as a tracked issue and referenced by its identifier, never left as an inline note to do it later.

### Key Entities

- **Mail contract**: The written rules of `mail.search` and of the provider that serves it. The thing that passes or does not.
- **Mailbox alias**: A name the owner defines and binds to one mailbox of one account. The only way a request refers to mail.
- **Account**: One mail identity configured in a mail application, such as a personal or a work account.
- **Mailbox**: One folder of one account, such as its inbox.
- **Search request**: An alias, a literal subject substring and a limit.
- **Search result**: An ordered list of at most five message summaries.
- **Message summary**: Opaque ID, sender, subject and received time. Nothing else.
- **Opaque message ID**: A value that identifies one returned message for a stated period and reveals nothing else.
- **Error**: One of a closed set of outcomes that are not a result.
- **Provider**: Whatever answers a typed, already authorized request: a native adapter later, a reference evaluation in this feature.
- **Fixture message**: A synthetic message with a stable label, an account, a mailbox, a sender, a subject, a received time and a read state.
- **Recorded request**: A request stored with the fixtures together with its expected outcome.
- **Platform**: Apple Mail on macOS, classic Outlook on Windows, or new Outlook on Windows.
- **Native permission**: What the operating system or mail application must be told to allow before an adapter can work.
- **Probe**: A disposable, read-only check run by a person on a prepared host against an isolated test profile.
- **Source**: A cited reference with its URL, pin or retrieval date, and retrieval status.
- **Claim**: A factual statement labelled observed, documented, inferred or untested.
- **Platform status**: Whether a platform has been verified by observation, and the conclusion on whether the contract covers it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For 100% of the recorded requests, a reader who applies the document's rules by hand to the fixtures obtains exactly the recorded outcome, including order.
- **SC-002**: The five-result search returns exactly the recorded five labels in the recorded order, with zero differences, on every platform where the automated check ran.
- **SC-003**: Every recorded request gives an identical outcome under at least three different storage orders of the fixtures and on repeated evaluation.
- **SC-004**: Across all recorded requests, zero returned messages come from outside the mailbox bound to the requested alias, and at least one recorded request would return a different list if scope were ignored.
- **SC-005**: Each of the contract's rules (scope, matching, letter case, limit, ordering, tie-breaking, time format, result fields, and each error that a fixture store can produce: an invalid request for each argument and for an unknown argument, and an unbound alias) is exercised by at least one recorded request or fixture check, verifiable from a list. The errors that only a native application can cause (unsupported, consent missing, application unavailable, other native failure) are defined by the contract and listed as having no recorded request.
- **SC-006**: For each of Apple Mail, classic Outlook and new Outlook, the document gives the observed, documented and untested results as three separate lists, and for Apple Mail and classic Outlook answers all four native questions with a label, with no blank entry.
- **SC-007**: 100% of factual claims about applications, operating systems and protocols carry a label; 100% of documented claims cite a URL; zero documented claims are attributed to a source listed as not retrieved.
- **SC-008**: The document and the fixtures contain zero real names, addresses, account identifiers, message contents or credentials, and 100% of addresses use reserved example domains.
- **SC-009**: Zero platforms are reported as verified without a recorded observation; every unverified platform has its probe steps and a tracked issue.
- **SC-010**: The change adds no tool, adapter, policy code or network use, and the behaviour of the shipped program is unchanged.
- **SC-011**: The closing report lists changed files, commands run, actual results and skipped checks, and every skipped or failed check has a stated reason.
- **SC-012**: Every open question is linked to a tracked issue; the deliverables contain zero inline notes deferring work.

## Assumptions

- The trust decision in `docs/decisions/01-trust.md` stands as written: one shared local profile for every local caller, no caller or agent identity available to select privileges, opaque IDs and returned text as described there. Its acceptance by the maintainer is still pending; this feature is built on the recorded assumption that it is accepted unchanged.
- This work is carried out where no macOS host, no Windows host, no mail application and no authorized test profile are available. Both native applications are therefore expected to end unverified, and nothing about them can be "observed" here.
- The automated check observes the synthetic contract only. It says nothing about how a native mail application behaves.
- How the owner creates and stores alias bindings and grants belongs to the policy engine spec (SP-004). This feature fixes only what an alias means to a provider.
- Reading a message body (`mail.read`) is a later capability with its own policy. This feature defines the message ID it would rely on, not the operation.
- The mapping of contract errors and results onto MCP messages is settled by the interoperability and server specs (SP-003, SP-005). This feature fixes the contract's own values and notes where the MCP revision named by the trust decision constrains their shape.
- In the fixtures, the stable label of a message is its message ID. A production provider issues its own IDs under the lifetime rule of FR-014.
- Sources are public official documentation. No vendor product is installed, run or signed in to.
- The reader is the maintainer or the author of a later spec, comfortable with mail and security terms but not necessarily with either vendor's automation interface.
