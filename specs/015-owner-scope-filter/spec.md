# Feature Specification: Owner Scope

**Feature Branch**: `015-owner-scope-filter`

**Created**: 2026-12-29

**Status**: Draft. All fourteen of the maintainer's choices are answered (2026-12-29): three in their own words (decision 2, mailbox first; decision 5, optional; decision 6, one scope for all agents) and the other eleven by "Take the recommendations"; see [options.md](./options.md). One smaller question is left to the plan. Ready for planning. Nothing is built, and no fact about Apple Mail in it has been observed on a Mac.

**Input**: The maintainer's words: "research options to have Sammy support a built-in filter so that agent requests are augmented with a filter. For example, when an agent searches email, Sammy would add an "and" clause and an "aiok" or similar tag so that regardless of the agent's criteria it would be scoped to only those emails with that tag. Similar for other Mac constructs."

## Overview

Today an owner's policy says which mailboxes an agent may search and whether a read needs
approval. Within a permitted mailbox, an agent can find every message.

This feature adds an **owner scope**. The owner marks items as allowed for AI, in the mail
application itself. The owner writes in the policy what the marker is. From then on Sammy adds
"and the item carries the owner's marker" to every request. An agent sees a marked item if its
request and the rules allow it, and sees nothing else, whatever it asks for. It cannot tell
whether anything else exists.

Words used in this document:

- **Owner scope**: the limit the owner writes in the policy, which Sammy adds to every request.
- **Marker**: what the owner does to an item to put it in scope. A **container** marker is where
  the item is kept (a mailbox). A **mark** is something attached to the item (a flag colour; for
  files later, a tag).
- **In scope**: the item carries the owner's marker at the moment Sammy fetches it.
- **Fail closed**: when Sammy cannot be sure, it serves nothing.

The draft is written for the design recommended in [options.md](./options.md): one general
clause in the policy, which each mail provider maps to its own marker, built in two steps
Decision 1 is answered (maintainer, 2026-12-29, the recommendation taken): design D, one general clause built in two steps.. Where a requirement depends on
another choice, the marker names the decision.

What the feature delivers:

1. **A clause in the policy that names the owner's marker.** Absent, nothing changes.
2. **A limit no request can widen.** It holds for every rule, every tool and every caller.
3. **Nothing about hidden items leaves Sammy**: not their content, not their number, not the
   fact that they exist.
4. **Fail closed.** If the marker cannot be read or applied, the call is refused.
5. **A view for the owner** of which scope is in force.
6. **The same idea for later resources**, held in the policy core in a form that knows no
   provider.
7. **Honest claims.** The documentation says what the scope does not do, and nothing about Apple
   Mail is claimed until it has been observed.

**What Sammy does not do.** Sammy reads markers. It never sets, changes or removes one. It gains
no tool.

**What can and cannot be shown.** Everything required here is shown with the synthetic mail
store. Nothing about Apple Mail can be observed in this project's environment. Those rows stay
**not observed**, with exact steps for a person to run on a throwaway account
([research.md §9](./research.md#9-checks-to-run-on-a-real-mac)).

Its readers are the maintainer, who answers the decisions, and an owner who wants to know what
an agent can see.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The agent sees only what the owner marked (Priority: P1)

The owner marks a few messages as allowed for AI and names the marker in the policy. An agent
searches. It finds marked messages only, however it words its search.

**Why this priority**: it is the feature.

**Independent Test**: load the synthetic store with marked and unmarked messages that all match
the same search; load a policy with an owner scope; search through the served path; compare the
answer with the marked messages, and check that no field of any unmarked message appears in any
answer, error, diagnostic or audit record.

**Acceptance Scenarios**:

1. **Given** a mailbox with marked and unmarked messages that match a search, **When** an agent searches, **Then** only marked messages are returned.
2. **Given** more marked matches than the limit, with unmarked matches that are newer, **When** an agent searches, **Then** the answer holds the newest marked matches, up to the limit. The unmarked ones take no place in it.
3. **Given** a search that only unmarked messages match, **When** an agent searches, **Then** the answer is the same empty answer as for a search nothing matches.
4. **Given** a policy with no owner scope, **When** an agent searches, **Then** the answer is what it is today.
5. **Given** any request, **When** it carries an extra argument that names a scope, a marker, or "all", **Then** it is refused as an invalid request, as any unknown argument is.
6. **Given** every committed search case of the synthetic store, **When** each runs under a policy with no owner scope, **Then** each answer is unchanged.

---

### User Story 2 - A hidden message cannot be read, or even detected (Priority: P1)

An agent that has, or guesses, the identifier of an unmarked message tries to read it.

**Why this priority**: a scope that holds for search and not for read is no scope. Each case is
an access-control requirement and needs its own test.

**Independent Test**: with the synthetic store and an owner scope, read a marked message, an
unmarked message of the same mailbox, and an identifier that names nothing; compare the three
answers, what the owner was shown, and the audit records.

**Acceptance Scenarios**:

1. **Given** a rule that allows reads, **When** an agent reads an unmarked message, **Then** it is answered exactly as for an identifier that names nothing, and no body is fetched.
2. **Given** a rule that asks the owner about reads, **When** an agent reads an unmarked message, **Then** the owner is not asked, and the agent is answered as in scenario 1, without waiting.
3. **Given** a message that was marked when it was found by a search, **When** the owner removes the marker and the agent then reads it, **Then** it is answered as in scenario 1.
4. **Given** a read waiting for the owner, **When** the owner removes the marker and then approves, **Then** nothing is released and the agent is not given the body.
5. **Given** the answers of scenarios 1 to 3 and the answer for an identifier that names nothing, **When** they are compared, **Then** they are identical in every member.
6. **Given** any of these calls, **When** the audit file and the diagnostics are read, **Then** they hold nothing of the unmarked message.

---

### User Story 3 - When Sammy cannot be sure, it serves nothing (Priority: P1)

The owner has set a scope. The mail provider cannot apply that kind of marker, or cannot read the
marker this time.

**Why this priority**: the failure that matters is the silent one, where the filter is skipped
and everything is returned.

**Independent Test**: with a policy that has an owner scope, use a provider that cannot apply
the marker's kind, then one that fails while reading markers; read the provider's own call count
and the answers.

**Acceptance Scenarios**:

1. **Given** an owner scope of a kind the provider cannot apply, **When** an agent calls any tool, **Then** the call is refused as unsupported, and the provider's own count shows it was not asked.
2. **Given** a provider that fails while reading markers, **When** an agent searches, **Then** the call fails as a whole and no message is returned.
3. **Given** an owner scope whose marker does not exist at the source, or exists twice, **When** an agent calls, **Then** the call is refused, and nothing is returned.
4. **Given** a policy document whose owner scope is malformed, **When** it is loaded, **Then** the document is refused as a whole and no policy is in force.
5. **Given** a provider that returns a message without the marker under an owner scope, **When** the answer reaches the core, **Then** nothing of the answer is released. Decision 4 is answered (maintainer, 2026-12-29, the recommendation taken): enforced in the provider and rechecked by the core before release.

---

### User Story 4 - The owner can see what is in scope (Priority: P2)

Marks accumulate, and rules can add them without the owner's hand. The owner wants to know what
an agent can currently see.

**Why this priority**: a limit the owner cannot inspect is one the owner will misjudge.

**Independent Test**: with the synthetic store and an owner scope, attach the owner's interface;
ask what scope is in force; trigger a read that asks for approval.

**Acceptance Scenarios**:

1. **Given** a policy with an owner scope, **When** the owner asks at the owner's interface, **Then** the scope in force is shown: its kind and its marker. Decision 10 is answered (maintainer, 2026-12-29, the recommendation taken): the scope in force and a count of items in scope.
2. **Given** a policy with no owner scope, **When** the owner asks, **Then** the interface says that none is set.
3. **Given** a read of a marked message that asks for approval, **When** the owner is shown the request, **Then** the display says the message is in scope.
4. **Given** calls made under an owner scope, **When** the audit file is read, **Then** it can be told that a scope was in force for each call, and no record names or counts a hidden item. Decision 8 is answered (maintainer, 2026-12-29, the recommendation taken): nothing new in the audit log; the policy revision in each record identifies the scope.
5. **Given** anything the owner's interface shows about the scope, **When** an agent calls any tool, **Then** none of it is available to the agent beyond what decision 9 allows.

---

### User Story 5 - Apple Mail: a mailbox as the marker (Priority: P2)

On a Mac the owner keeps a mailbox, for example "AI OK", and files messages into it. The policy
names it as the scope.

**Why this priority**: it is the first marker on a real mail application, and it needs no change
to the fixed script. Decision 2 is answered (maintainer, 2026-12-29: "mailbox first"): Apple Mail's first marker is a mailbox; a flag colour is a later step.

**Independent Test**: on any platform, run the Apple provider against its stand-in with a
container scope and with a mark scope. On a Mac, the numbered checks, each recorded as observed
or not observed.

**Acceptance Scenarios**:

1. **Given** a container scope, **When** the Apple provider searches, **Then** it asks Mail for the scope's mailbox only, with the fixed script unchanged, character for character.
2. **Given** a mark scope, **When** the Apple provider is asked, **Then** the call is refused as unsupported before Mail is asked, until the flag colour is built.
3. **Given** the verification record, **When** it is read, **Then** checks OS01 to OS19 are listed with "not observed" against each that has not been run, and no document says an owner scope works with Apple Mail.
4. **Given** the checklist, **When** it is followed, **Then** only a throwaway account with synthetic mail is used, and any marking is done by the person's hand in Mail, never by a script.

---

### User Story 6 - Apple Mail: a flag colour as the marker (Priority: P3)

The owner flags a message with a chosen colour and leaves it where it is.

**Why this priority**: it is the nearest thing to the "tag" of the request. It changes the fixed
script, which has never run against Mail, so it waits for the Mac checks.
Decision 13 is answered (maintainer, 2026-12-29, the recommendation taken): step 1 of D: the core, the synthetic store with both kinds, the Apple Mail mailbox, Outlook `unsupported`.

**Independent Test**: the script's allow-list tests on every platform; the stand-in with flagged
and unflagged messages; on a Mac, checks OS05 to OS12.

**Acceptance Scenarios**:

1. **Given** a mark scope naming a colour, **When** the Apple provider searches, **Then** only messages flagged with that colour are returned, and rows for other messages are dropped before the script writes its answer.
2. **Given** a policy that names red as the colour, **When** it is loaded, **Then** it is refused, because a plain flag from any mail program is red. Decision 3 is answered (maintainer, 2026-12-29, the recommendation taken): the owner names the colour in the policy and red is refused (this applies to the later flag-colour step).
3. **Given** the changed script, **When** the allow-list tests run, **Then** they pass with exactly one new Mail term, read and never assigned, and the script's text is identical in the code, in spec 007's contract and in the macOS record.
4. **Given** a flag value that is missing or is not a whole number, **When** the script answers, **Then** the whole answer fails.

---

### User Story 7 - The same idea for the next resource (Priority: P3)

A later feature adds another resource, such as files or a calendar. Its author finds the owner
scope already in the policy core and cannot build a provider that ignores it.

**Why this priority**: the request says "similar for other Mac constructs". Nothing is built for
them here; the shape is.

**Independent Test**: read the core's public interface; try, in a compile-time test, to call a
provider without a scope.

**Acceptance Scenarios**:

1. **Given** the policy core, **When** its dependencies are listed, **Then** there are none, and nothing in it names a mail application, a flag, a mailbox name or a tag.
2. **Given** a provider, **When** it is called, **Then** it is handed the owner scope with the authorized request, and there is no way to call it without one.
3. **Given** the documentation, **When** it is read, **Then** it says which resources the idea carries to, and that for Messages no suitable marker is known.

### Edge Cases

- A message is in scope when a search starts and out of scope before it ends, or the reverse: the answer is consistent with one moment, or the call fails as a whole. It never mixes.
- The scope's mailbox is renamed, removed, or a second one of the same name appears: the call is refused; nothing falls back to another mailbox.
- The owner changes the scope and reloads the policy while a request waits for approval: the request is refused as for any policy change, as today.
- The owner revokes: unchanged. Both tools disappear.
- A result was already returned and the owner then removes the marker: nothing is recalled. The documentation says so.
- A Mail rule of the owner's files or flags mail automatically: those messages are in scope. Sammy does not know why a marker is there. The documentation warns of this.
- Another program or device signed in to the mail account sets the marker: the message is in scope. This is a stated limit.
- A marked message contains text written to mislead an agent: it is returned as untrusted text, as today. The scope does not help.
- With a mark, the mailbox holds more messages than the provider's bound although few are marked: the call is `unsupported`, as today for a large mailbox. The documentation says what this reveals.
- A remote caller (spec 012) and a local caller make the same call: the same scope applies to both. Decision 6 is answered (maintainer, 2026-12-29: "one scope for all agents").
- A policy has an owner scope and binds a mailbox that is not part of it: Left to the plan: the maintainer's answers do not settle it..
- Classic Outlook with any owner scope: `unsupported`, before Outlook is asked.
- The owner's interface is not attached: the scope still applies. It does not depend on the interface.

## Requirements *(mandatory)*

### Functional Requirements

#### Scope and invariants

- **FR-001**: The feature MUST add an owner scope to the owner's policy. It MUST NOT add a tool, MUST NOT add an argument to any tool, and MUST NOT expose a shell, generic script, send, delete or attachment tool.
- **FR-002**: Sammy MUST only read markers. Nothing in Sammy (no tool, no owner command, no step of a script) MUST set, change or remove a marker, or move, copy, flag or otherwise change an item. Decision 12 is answered (maintainer, 2026-12-29, the recommendation taken): never.
- **FR-003**: The service on the device MUST apply the owner scope to every call, by the policy in force on the device. Nothing received from a caller, local or remote, MUST be able to widen, replace, suspend or remove it.
- **FR-004**: The policy core MUST stay free of any dependency and of any knowledge of a mail application, an operating system, a marker's meaning, or any model or agent runtime. No `unsafe` code is added anywhere.
- **FR-005**: An owner scope MUST be optional. A policy without one MUST behave exactly as today, and every existing policy document MUST keep loading with the same meaning. Decision 5 is answered (maintainer, 2026-12-29: "optional scope").
- **FR-006**: The concept MUST have one name in every document, message and file. Decision 11 is answered (maintainer, 2026-12-29, the recommendation taken): "owner scope", member `owner_scope`.
- **FR-007**: Platform-specific code MUST stay behind target configuration, and every supported platform MUST keep building.

#### The scope in the policy

- **FR-010**: A policy MUST be able to state one owner scope: a kind (container or mark) and a marker. The core MUST treat the marker as bounded text that it validates for length and characters and never interprets.
- **FR-011**: The owner scope MUST apply to every rule of the policy. No rule MUST be able to exempt itself from it, and an explicit allow MUST NOT reach outside it.
- **FR-012**: The owner scope MUST apply to local and remote callers alike. Decision 6 is answered (maintainer, 2026-12-29: "one scope for all agents").
- **FR-013**: A policy document whose owner scope is malformed, names an unknown kind, or names a marker outside the permitted form MUST be refused as a whole, with a reason that names the defect and no value.
- **FR-014**: A change of the owner scope MUST be a change of the policy: it takes effect on reload, and a request decided under the earlier policy MUST be refused, as today for any policy change.

#### What an agent can and cannot learn

- **FR-020**: Under an owner scope, a search MUST consider only in-scope items. The scope MUST be applied before matching, ordering and the limit, so that out-of-scope items take no place in an answer.
- **FR-021**: A read of an out-of-scope item MUST be answered with the same code and the same members as a read of an identifier that names nothing. No body MUST be fetched.
- **FR-022**: When a read needs the owner's approval and the item is out of scope, the owner MUST NOT be asked, and the caller MUST be answered without waiting for the owner, as for an identifier that names nothing.
- **FR-023**: The scope MUST be checked when an item is fetched, each time. A marker seen during an earlier search or an earlier approval MUST NOT be relied on.
- **FR-024**: No answer, error, tool description, diagnostic or audit record MUST contain the content of an out-of-scope item, the number of out-of-scope items, or a statement that any exist.
- **FR-025**: A request MUST get the same error whether or not out-of-scope items exist, except where the documentation states otherwise by name (FR-052).
- **FR-026**: A result already returned MUST NOT be claimed to be recalled when a marker is later removed. The documentation MUST say so.
- **FR-027**: Text of an in-scope item remains untrusted data. Being in scope MUST NOT authorize anything, change any decision, or relax any existing rule.
- **FR-028**: Tool descriptions Decision 9 is answered (maintainer, 2026-12-29, the recommendation taken): yes, one fixed sentence in the tool description, the same whether or not a scope is set. MUST be the same whether or not an owner scope is set, so that listing the tools reveals nothing about the owner's settings.

#### Where it is enforced, and failing closed

- **FR-030**: A provider MUST be handed the owner scope together with the authorized request, and MUST NOT be callable without it.
- **FR-031**: A provider MUST state which kinds of marker it can apply. When the policy's scope is of a kind the provider cannot apply, every call MUST be refused as unsupported before the provider is asked. Tests MUST show this by the provider's own count.
- **FR-032**: When a provider cannot read a marker during a call, the whole call MUST fail. No item MUST be returned unfiltered. Decision 7 is answered (maintainer, 2026-12-29, the recommendation taken): fail closed.
- **FR-033**: The core MUST refuse to release an answer that holds an item without the scope's marker, as a provider failure, releasing nothing of it. Decision 4 is answered (maintainer, 2026-12-29, the recommendation taken): enforced in the provider and rechecked by the core before release.
- **FR-034**: The scope MUST NOT be applied by filtering an answer after the provider has cut it to the limit.
- **FR-035**: A scope whose marker does not exist at the source, or is ambiguous there, MUST cause the call to be refused. Nothing MUST fall back to another container or to no scope.

#### The owner's view and the audit log

- **FR-040**: The owner's interface MUST show the owner scope in force, or that none is set. Decision 10 is answered (maintainer, 2026-12-29, the recommendation taken): the scope in force and a count of items in scope.
- **FR-041**: Anything shown to the owner about the scope MUST come through the owner's interface only and MUST NOT be reachable through MCP.
- **FR-042**: When the owner is asked to approve a read, the display MUST say that the message is in scope.
- **FR-043**: From the audit log it MUST be possible to tell that an owner scope was in force for a call. No record MUST contain a marker's value, a hidden item or a count of hidden items. Decision 8 is answered (maintainer, 2026-12-29, the recommendation taken): nothing new in the audit log; the policy revision in each record identifies the scope.

#### Mail providers

- **FR-050**: The synthetic store MUST be able to hold items with and without a marker, for both kinds, so that every requirement above has a test without a mail application. Its cases MUST be synthetic.
- **FR-051**: The Apple Mail provider MUST support a container scope without any change to the fixed script, and MUST answer unsupported to a mark scope until a later change adds it. Answered (maintainer, 2026-12-29): mailbox first; the first version is step 1 of D: the core, the synthetic store with both kinds, the Apple Mail mailbox, Outlook `unsupported`.
- **FR-052**: The documentation MUST state, for a mark scope on a mail provider that reads a whole mailbox, that the time a search takes and the provider's bound on mailbox size follow the whole mailbox and so hint at its size.
- **FR-053**: When a flag colour is added: the script MUST gain exactly the terms that reading it needs, each added to the allow-list deliberately with its reason in the contract; nothing MUST be assigned; rows for unmarked messages MUST be dropped before the script writes its answer; the script's text MUST remain identical in the code, the contract and the macOS record; and red MUST be refused as the marker. Decision 3 is answered (maintainer, 2026-12-29, the recommendation taken): the owner names the colour in the policy and red is refused (this applies to the later flag-colour step).
- **FR-054**: The classic Outlook provider MUST answer unsupported when any owner scope is in force. Its script MUST NOT change.
- **FR-055**: A read-only operation under an owner scope MUST leave read state, flags, counts and folder membership unchanged. For Apple Mail this stays unverified until observed.

#### Other resources

- **FR-060**: The owner scope in the core MUST be expressed without reference to mail, so that a later resource can use it unchanged. Nothing for any other resource is built in this feature.
- **FR-061**: The documentation MUST list, for files, calendars, reminders, contacts, notes, photos, messages and browser bookmarks, the marker the idea would use, and MUST say where none is suitable.

#### Tests and evidence

- **FR-070**: Every requirement FR-003, FR-011, FR-020 to FR-025 and FR-030 to FR-035 MUST have an automated test, including each refused case. Tests of hidden items MUST seed the store with out-of-scope items holding distinctive text and MUST search every answer, diagnostic and audit record for that text.
- **FR-071**: The non-leak cases MUST be part of the suite that every mail provider is held to, so that a new provider cannot pass without them.
- **FR-072**: All development, tests, fixtures and records MUST use synthetic data. No personal mailbox, real account or live credential is used, on any platform.
- **FR-073**: A verification record MUST list the checks a person runs on a Mac ([research.md §9](./research.md#9-checks-to-run-on-a-real-mac)), each "not observed" until run, and MUST keep observed, documented and unverified statements apart. Decision 14 is answered (maintainer, 2026-12-29, the recommendation taken): the mailbox checks OS01 to OS04 first, with spec 007's outstanding checks.
- **FR-074**: Each new check MUST be shown able to fail: the property it guards is broken in a scratch copy, the check is seen to fail, and the breakage is reverted and recorded.
- **FR-075**: Everything named under "Out of Scope" as deferred MUST be a tracked issue. `CHANGELOG.md` MUST NOT be edited by hand.

### Key Entities

- **Owner scope**: one per policy. A kind and a marker. Optional.
- **Marker**: bounded text the core does not interpret. For a container, it identifies where in-scope items are kept. For a mark, it identifies what in-scope items carry.
- **Marker kind**: container or mark. A provider supports none, one or both.
- **In-scope item**: an item that carries the marker when it is fetched.
- **Scope view**: what the owner's interface shows: whether a scope is set, its kind and marker, and whatever decision 10 adds.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With a scope set, an owner can make one more message visible to an agent with one action in the mail application, and no action in Sammy.
- **SC-002**: For every committed search and read case of the synthetic store, the answer under a policy with no owner scope is unchanged: 100 % of cases.
- **SC-003**: In a store seeded with out-of-scope messages holding distinctive text, that text appears in 0 answers, 0 diagnostics and 0 audit records, across every search and read case run under a scope.
- **SC-004**: A read of an out-of-scope message and a read of an identifier that names nothing give answers that are equal in every member: 100 % of the cases tested, with at least one case each under "allow" and under "ask".
- **SC-005**: Under "ask", the owner is shown 0 requests for out-of-scope messages.
- **SC-006**: With a scope of a kind the provider cannot apply, the provider's own count of calls stays at 0 across every tool.
- **SC-007**: With a provider that fails while reading markers, 0 messages are returned across every search case.
- **SC-008**: Of the kinds of request that try to widen the scope (an extra argument, a second mailbox argument, a claim in client metadata), every one is refused: 100 %, each by its own test.
- **SC-009**: The policy core has 0 dependencies after the feature, and a check fails if that changes.
- **SC-010**: The fixed Apple Mail script is byte-for-byte unchanged by the first step of the feature, and a check fails if it changes.
- **SC-011**: An owner can learn what scope is in force in one action at the owner's interface.
- **SC-012**: The documentation states, in plain words, five things: what a marker is and how to set one; that Sammy never sets one; that a rule or another program can set one; that the scope does not make marked mail trustworthy; and that nothing is claimed for Apple Mail until observed.
- **SC-013**: Every check of the Mac checklist is present in the verification record with a state, and no document claims a state that was not observed.

## Assumptions

- The maintainer's request stands as quoted. "Similar for other Mac constructs" asks that the idea carry over, not that another resource be built now.
- Apple Mail has no free-form tags. This rests on two third-party copies of Mail's scripting dictionary, of unknown version, and on familiarity. It has not been observed on a Mac.
- A mailbox kept on the owner's mail server is addressable by today's script. This is itself unverified: the script has never run against Mail (`docs/verification/macos.md`).
- That flag colours have stable numbers readable by a script, that they reach the owner's other devices, and that red is what a plain flag becomes, rest on the same dictionary copies and on Apple's open-source IMAP library. None is observed.
- `mail.read` is not built for Apple Mail (#70). The read requirements here bind it when it is built and are tested now with the synthetic store.
- Everything that can write to the owner's mail account can set a marker. The owner scope trusts the account, as Sammy trusts the host. It does not defend against a compromised account.
- Other processes of the owner's account can already do everything Sammy guards (SECURITY.md). This feature does not change that and does not claim to.
- An agent may learn that an owner scope can exist, from the public documentation. It must not learn what a particular owner hid.
- Windows serving stays parked (#48), so nothing about Outlook can be reached through Sammy.
- No Mac, mail server or second device is available to this project's environment.
- The plan may find that a requirement here cannot be met as written. It MUST then say so and return to the maintainer, and not weaken the requirement.

## Out of Scope

- Any tool, command or script step that sets, changes or removes a marker, or moves, copies, flags, sends or deletes anything.
- A flag colour for Apple Mail in the first step, if decision 13 leaves it for later.
- An owner scope for classic Outlook (categories or a folder). It answers unsupported.
- A separate scope for the remote profile, or for each HTTP client (#114), if decision 6 leaves them for later.
- Smart Mailboxes, IMAP keywords, message headers, background colours and Finder tags as markers for mail. Each was examined and set aside ([research.md §5.3](./research.md#53-the-other-candidates)).
- Reading the owner's Mail rules to warn that a rule fills the scope.
- Any resource other than mail: files, calendars, reminders, contacts, notes, photos, messages, bookmarks.
- A defence against prompt injection inside in-scope mail.
- Hiding how long a search takes, or the provider's bound on mailbox size (#67).
- Recalling a result that was returned before a marker was removed.
- Letting a read rule name the mailboxes it covers (#103). The owner scope narrows what a read can reach; it does not settle that issue.
- `mail.read` for Apple Mail (#70), and native verification of spec 007's own checks.
- Rotating, signing or otherwise hardening the audit log (#57).
