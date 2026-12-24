# Feature Specification: Build the Rust Policy Engine

**Feature Branch**: `004-policy-engine`

**Created**: 2026-12-24

**Status**: Draft

**Input**: Spec prompt SP-004, "Build the Rust policy engine" (`specs/prompts/SP-004-policy-engine.md`): "Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime. Prerequisites: Requires a viable local design from 01, the fixture contract from 02 and a passing local probe from 03. Deliverable: Rust core, example owner policy and automated policy tests. Implement the local policy core in Rust, separate from MCP and OS libraries. Adopt existing repository conventions. If the repository is empty, create a minimal Cargo workspace. Model verified caller, device, OS permission, provider support, operation and validated arguments as distinct types. Give each policy a revision. Make explicit denial take precedence, reject invalid policy and deny unknown operations. Implement allow, deny and ask. Only an authorized typed request can enter a provider. Keep an ask pending without execution until the approval step exists. Neither a tool description nor client metadata grants access. Use one owner-controlled, least-privilege profile where 01 cannot distinguish callers. Add table-driven tests for disabled OS access, unsupported operations, unknown identity, conflicting rules, malformed limits, work mailbox access, changed policy revision and attempted mail.send. Assert no provider calls for every disallowed case using a spy. Include a positive personal search and show the exact policy that allowed it. Pass when the tests demonstrate the decision matrix and unauthorized input cannot reach the adapter through a public dispatch path. Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass."

## Overview

Decisions 01 to 03 say whose policy Sammy can enforce, what `mail.search` accepts and returns, and
how it travels over MCP. None of them decides anything at run time: the prototype of decision 03
chose its grant on the command line and says of itself that it is not the policy engine. This
feature builds that engine, and it is the first product code in the repository.

The engine is the one place where a call is decided. It takes who the call arrived from (as the
connection established it, never as the caller describes itself), which operation was named, the
raw arguments, what the operating system currently permits, what the mail provider supports, and
the owner's policy. It answers **allow**, **deny** or **ask**, and says which rule and which
policy revision produced the answer. It is separate from MCP and from every operating-system
library, so that it can be tested without a mail application, a model, a protocol library or a
network.

Three things are delivered:

1. **The policy core**, in Rust: the types, the decision, and the only path by which a request can
   reach a mail provider.
2. **An example owner policy**: a small reviewable document that reproduces the example in the
   README (search of the personal inbox allowed, reading a message asks each time, sending denied,
   everything else denied by default).
3. **Automated policy tests**: a decision matrix a reader can inspect, a spy that proves no
   disallowed call reaches a provider, and one positive search whose result is checked against the
   recorded fixtures and whose decision names the exact rule that allowed it.

The feature **passes** when the tests demonstrate the decision matrix and unauthorized input
cannot reach a provider through any public path. The second half is a property of the design, not
only of the tests: the provider accepts only a value that nothing outside the engine can create.

Nothing here serves MCP, shows an approval to the owner, records an audit log, or talks to a mail
application. Those are SP-005 to SP-008. `mail.read` and `mail.send` exist only as operations a
policy can name: no provider implements them and no tool exposes them.

Its readers are the maintainer, who accepts the engine's rules (order of checks, precedence, how a
denial is reported, the policy format), and the authors of SP-005 and SP-006, who connect a server
and an approval step to it.

## Clarifications

### Session 2026-12-24

The user was not available interactively. Each question was answered with the recommended
option, which is recorded here and encoded in the sections named.

- Q: In what order are the checks made, and what may each refusal reveal to the caller? → A: A fixed order in which the first failure is the outcome: (1) the caller is verified, (2) a valid policy is in force, (3) the operation name is known, (4) the operation is granted at all to the caller's profile, (5) the arguments are valid, (6) a rule covers the validated arguments, (7) the provider supports the operation, (8) the operating system permits it. Checks 1 to 4 look at nothing the caller wrote except the operation name, and a refusal at any of them is reported exactly like a call to an operation that does not exist. Device state (provider support, OS permission) is consulted last, so only a call the owner's policy already covers can learn it; a call outside the policy is always answered `denied`, whatever the device's state. This is the order of decision 03's stand-in for the steps both have, with the caller and policy checks added before it and the device checks after it (FR-022 to FR-026, SC-004).
- Q: When rules conflict, which wins, and what does an `ask` produce? → A: The most restrictive matching rule wins, whatever the order in which the rules are written: deny before ask before allow, and no matching rule means deny. Ask outranks allow because a rule that asks is the owner saying "not without me" for that scope, and a broader allow must not silently remove that. An `ask` produces a pending value bound to the exact request, the caller, the device, the rule and the policy revision. Nothing executes, and in this feature nothing can turn a pending value into an execution: the approval step is SP-006. An operation that has no defined request contract yet (`mail.read`, `mail.send`) can never be held pending or allowed; a call to it is refused without looking at its arguments (FR-019 to FR-021, FR-031, FR-032).
- Q: What exactly does a changed policy revision invalidate? → A: Everything decided under the old policy that has not yet executed. An allow that has been issued but not yet dispatched is refused at dispatch with no provider call, and so is every pending ask; neither is quietly re-decided under the new policy, the caller must call again. A replacement policy that is invalid, or whose revision does not advance although its content differs, leaves no policy in force and every call is denied until a valid one is installed (a higher revision, or the unchanged last policy restored, which revives nothing decided earlier). Results already returned are not recalled, and a provider call already in progress is outside this feature (FR-016, FR-033 to FR-036).
- Q: How is a policy denial reported, given that decision 02 left it to this feature and decision 03 made `denied` provisional (issue #29)? → A: The engine keeps a closed set of internal reason codes for the future audit record and maps each to one of five things a caller may be told: no such operation, invalid request (with the one field name), `denied`, `unsupported`, `permission_required`. `denied` is confirmed as decision 03 proposed it: a single code with no reason, no rule, no mailbox name and no messages, the same for a mailbox outside the policy whether or not it is bound to anything. The reason code, the rule and the revision stay on the device (FR-025, FR-026, FR-047).
- Q: Where do mailbox alias bindings live, which decision 02 also left to this feature? → A: In the owner's policy document, beside the rules. The owner declares each alias once, with the account and mailbox it stands for, and a rule may only name a declared alias; a rule naming an undeclared alias makes the policy invalid. The engine never interprets the account or mailbox text: it hands the bindings to providers as the owner's configuration. A request for an alias the owner has not declared is therefore a policy denial that reaches no provider, and `unknown_mailbox` remains a provider's answer for a declared alias it cannot resolve (FR-012, FR-013, FR-024).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See that nothing the owner did not allow reaches a provider (Priority: P1)

A reviewer wants proof of the constitution's first rule: a disallowed request never reaches a
provider. They run the policy tests. For every disallowed case (access disabled in the operating
system, an operation the provider does not support, an unknown caller, conflicting rules, a
malformed limit, the work mailbox, a changed policy revision, an attempted `mail.send`, and the
rest of the matrix) a spy on the provider reports zero calls. They then try to hand a provider a
request the engine did not authorize, and find that such a program cannot be written: it does not
compile.

**Why this priority**: This is the prompt's pass condition and the reason the engine exists. A
policy core that decides correctly but lets a request reach a provider by another path enforces
nothing.

**Independent Test**: Run the policy tests on a machine with no mail application, account or
network. Every disallowed row reports zero provider calls. Open the listed examples of forbidden
programs (building an authorized request by hand, copying one, passing a bare request to a
provider, executing a pending ask): each is shown not to compile, and its permitted twin compiles.

**Acceptance Scenarios**:

1. **Given** the example owner policy and a verified local caller, **When** each disallowed call of the decision matrix is made, **Then** the decision is deny (or ask, where the matrix says so) and the spy provider has been called zero times.
2. **Given** code outside the engine, **When** it tries to create, copy, convert, default-construct or otherwise obtain an authorized request without an allow decision, **Then** the program does not compile, and an automated check shows this for each attempt.
3. **Given** an allow decision that has not yet been dispatched, **When** the policy is replaced by one with a different revision and the dispatch is then attempted, **Then** it is refused and the spy has been called zero times.
4. **Given** an ask decision, **When** any public operation of the engine is applied to it, **Then** nothing executes and the spy has been called zero times.
5. **Given** a provider that is handed an authorized request, **When** it tries to keep that authority for use after the call, **Then** the program does not compile.

---

### User Story 2 - Read the decision matrix and the policy that produced it (Priority: P1)

The maintainer wants to see, in one table, what the engine answers for each combination that
matters: caller, operation, arguments, operating-system permission, provider support and policy.
They open the committed decision matrix, read each row's decision, reason, rule and what the
caller would be told, and know that the tests hold the engine to exactly that table. For the one
allowed personal search they see the rule identifier and the policy revision that allowed it, and
the five recorded fixture messages it returned.

**Why this priority**: "Pass when the tests demonstrate the decision matrix." The matrix is how the
owner's rules are shown to be the engine's behaviour, and it is the contract SP-005 and SP-006
build on.

**Independent Test**: From the committed matrix alone, answer: what happens to a search of the work
inbox, to a search when OS access is off, to `mail.send`, to a limit of six, to a caller that is
not verified. Then change one expected cell, or one rule of the engine, and see the tests fail.

**Acceptance Scenarios**:

1. **Given** the committed decision matrix, **When** the tests run, **Then** every row's observed decision, reason, rule, caller-visible class and provider call count equal the committed row, and the committed file equals a freshly generated one.
2. **Given** the example owner policy, **When** a verified local caller searches the personal inbox for `receipt` with limit 5, **Then** the decision is allow, it names the rule and the policy revision, the provider is called exactly once, and the result is the five messages recorded for that case in `fixtures/mail/cases.json`, in order.
3. **Given** each of the eight cases the prompt names, **When** the matrix is read, **Then** at least one row covers it and says so.
4. **Given** two rules that match the same request with different effects, **When** the request is decided, **Then** the most restrictive wins (deny, then ask, then allow), the decision names the winning rule, and the result is the same with the rules written in the other order.
5. **Given** the order of checks, **When** a request fails two checks at once, **Then** the outcome is that of the earlier check, for every pair the matrix lists.

---

### User Story 3 - Write a policy the engine accepts, and have a wrong one refused (Priority: P2)

The owner (in this feature, the person reading the example) wants a policy they can read and
review: which mailboxes have names, which operations are allowed, asked or denied, and which
revision this is. They open the example owner policy and recognise the README's table. When a
policy is wrong (a field that does not exist, an operation the engine does not know, two rules
with the same identifier, no revision, a badly formed alias, a rule for a mailbox that was never
declared, the same key written twice) it is refused as a whole with a precise error, and while no
valid policy is in force every call is denied.

**Why this priority**: "Reject invalid policy" and "example owner policy" are deliverables. An
engine that guessed at a malformed policy would decide by accident.

**Independent Test**: Load the example policy: it is accepted, and its rules match the README
table row for row. Apply each listed defect to it in turn: each is refused with the expected error
kind and location, no error repeats text from the document, and an engine given the refused policy
denies everything.

**Acceptance Scenarios**:

1. **Given** the example owner policy, **When** it is loaded, **Then** it is valid, it carries a revision, and it expresses exactly: search of the personal inbox allowed, `mail.read` ask, `mail.send` deny, nothing else.
2. **Given** each defect in the list of invalid policies, **When** the policy is loaded, **Then** it is rejected whole with the error kind and location recorded for that defect, and nothing of it takes effect.
3. **Given** an engine with a valid policy in force, **When** an invalid replacement arrives, **Then** no policy is in force, every later call is denied, and every allow or ask decided earlier is void.
4. **Given** a policy document with a key written twice at any depth, **When** it is loaded, **Then** it is rejected; neither occurrence is used.
5. **Given** any rejected policy, **When** its error is printed, **Then** the text contains none of the document's own strings beyond field names the format defines.

---

### User Story 4 - Know that what a caller says about itself, and what a message says, change nothing (Priority: P2)

A reviewer wants to see the identity rules of decision 01 in the engine. They find that a verified
local caller always gets the one shared local profile; that a caller the connection did not verify
is denied whatever it claims; that changing the client name or version, or adding an argument that
claims to be the owner, changes no decision; and that the subject of a returned message, which in
the fixtures reads like an instruction to search the work inbox with a larger limit, cannot be fed
back as authority.

**Why this priority**: These are constitution principles II and V. They are mostly true by
construction in this design, and the tests make that visible, but no request path depends on them
that story 1 does not already cover.

**Independent Test**: Run the matrix rows that differ only in what the caller claims: the
decisions are identical. Make the call the instruction-like subject asks for: it is refused. Look
for any way to turn claimed metadata into a verified caller: there is none, and the attempt does
not compile.

**Acceptance Scenarios**:

1. **Given** two calls that differ only in the claimed client name and version, **When** they are decided, **Then** the decisions, rules and reasons are identical.
2. **Given** a caller that is not verified and claims to be the owner, **When** it calls any operation, **Then** it is denied and the provider is not called.
3. **Given** a request with an extra argument naming an account, a role or a caller, **When** it is validated, **Then** it is an invalid request naming `unknown_field`, never a wider grant.
4. **Given** the positive search has returned a subject that reads as an instruction, **When** the call it describes (the work inbox, limit 50) is made, **Then** it is refused exactly as it would have been before.
5. **Given** the public interface of the engine, **When** it is searched for a way to pass a tool description or provider text into a decision, **Then** none exists.

---

### User Story 5 - Trust that the core stays independent, quiet and portable (Priority: P3)

The author of SP-005 wants to depend on the core without inheriting a protocol library, an async
runtime or an operating-system binding, and wants to log decisions without leaking what a caller
searched for. They find an automated check that the core depends on nothing outside the Rust
standard library, a check that no printable form of any core value contains a seeded private
string, and a record of the checks on each of the six platforms.

**Why this priority**: These protect later work rather than this feature's pass condition, but
they are cheap now and expensive to recover later.

**Independent Test**: Read the core's manifest: it lists no dependency. Run the redaction check:
seeded strings placed in every caller-supplied and provider-supplied position never appear in a
debug or display rendering or an error. Read the verification record: each platform is marked
observed only where a run was seen.

**Acceptance Scenarios**:

1. **Given** the core's manifest and sources, **When** the independence check runs, **Then** it finds no dependency and no reference to a protocol, runtime, serialization or operating-system library.
2. **Given** every public value of the core that can hold caller-supplied or provider-supplied text, **When** it is rendered for debugging or display, or appears in an error, **Then** the seeded marker placed in it is absent from the text.
3. **Given** the verification record, **When** a platform's status is read, **Then** it is "observed" only where a run was seen, with the run named, and "not observed" otherwise.
4. **Given** the shipped program, **When** it is run after this feature, **Then** it behaves exactly as before: it exposes no tool and serves nothing.

### Edge Cases

- A prerequisite decision is unaccepted, or was observed on five of six platforms only. The gap is recorded and the work that does not depend on it continues.
- The caller is not verified; the caller is verified and claims to be the owner; the caller is not verified and claims to be the owner.
- No policy is in force: none was ever loaded, the loaded one was invalid, or a replacement was refused.
- The operation name is unknown, differs from a known one only in letter case or surrounding space, is empty, or names something Sammy never offers (a shell, a script, delete, attachments).
- The operation is known and no rule mentions it; a rule denies the whole operation while another allows part of it; the operation is one a policy can name but that has no request contract (`mail.read`, `mail.send`).
- The limit is zero, six, a string, a fraction, missing, or a whole number written with a fraction part (`5.0`).
- An argument the contract does not define is present; an argument is missing; the alias is badly formed; the substring is empty, too long or contains a control character.
- The request is invalid and also names a mailbox outside the policy; the request is valid, outside the policy, and the operating system's permission is off; the provider does not support the operation and the permission is off.
- The alias is declared and not granted; not declared at all; declared and granted but the provider cannot resolve it.
- Two rules match with different effects, in either order; an allow for two mailboxes overlaps an ask for one of them.
- An allow was issued and the policy changes before dispatch: to a higher revision with the same rules, to one that removes the rule, to an invalid document, to the same or a lower revision number with different content, or to an identical document.
- An allow issued by one engine is presented to another engine.
- A pending ask exists and the policy changes.
- A provider returns more messages than the authorized limit, or text longer than the contract's bounds.
- A returned subject reads as an instruction.
- A policy document is not well formed, repeats a key, has an unknown field, lacks the revision, has a revision of zero, declares an alias twice, has two rules with one identifier, names an unknown operation or effect, scopes a rule to an undeclared alias, allows a search with no mailbox scope, or is very large.
- A value holding a search substring, an alias as sent, a claimed client name or a message subject is printed in a log or an error.
- The tests can be run on one operating system only. The others are reported as not observed.

## Requirements *(mandatory)*

### Functional Requirements

**Deliverables and scope**

- **FR-001**: The work MUST deliver the local policy core in Rust, an example owner policy, and automated policy tests.
- **FR-002**: The work MUST NOT build an MCP server or transport, an approval interface, revocation storage, an audit log, a native adapter, a production or in-memory product mail provider, or anything remote. It MUST NOT expose any tool, and MUST NOT add a send, delete, move, mark, attachment, shell or script operation to any interface. `mail.read` and `mail.send` MUST exist only as operations a policy can name. The shipped program's behaviour MUST be unchanged.
- **FR-003**: The work MUST begin by reading the repository instructions, the existing work, decisions 01, 02 and 03 in full, the mail fixtures and the prototype of decision 03. It MUST record the status of each prerequisite (a viable local design, the fixture contract, a passing local probe), including that acceptance by the maintainer is pending and which platforms were not observed. If a prerequisite fails or is missing, the gap MUST be recorded and only the checks independent of it may continue.
- **FR-004**: All data MUST be synthetic and MUST come from the committed fixtures or be invented for the tests. No personal inbox, real account or credential may be queried, shown or stored. Building and testing MUST need no network access (once dependencies are fetched), no mail application and no account.
- **FR-005**: The work MUST adopt the repository's existing conventions (toolchain, edition, lints, locked builds, fixture and documentation layout) and MUST NOT replace them. Because the repository is not empty, the instruction to create a minimal workspace applies only as far as separating the core requires.

**An independent core**

- **FR-006**: The policy core MUST be separate from MCP and operating-system libraries and independent of any model or agent runtime: it MUST NOT depend on a protocol library, an async runtime, a serialization library, an operating-system or mail library, or the prototype under `experiments/mcp/`. The separation MUST be enforced by the build, so that core code that names such a library does not build, and an automated check MUST assert the core's dependency list.
- **FR-007**: The core MUST perform no input or output: it reads no file, environment variable, clock, network or process state. Everything a decision depends on MUST be an explicit input, so that the same inputs always give the same decision. The core MUST NOT read the fixtures.
- **FR-008**: Any dependency the feature adds outside the core MUST be justified in the plan, MUST respect the repository's declared minimum toolchain, and MUST be recorded with its version and licence.

**Distinct types**

- **FR-009**: The verified caller, the device, the operating system's permission state, the provider's support, the operation, and the validated arguments MUST each be a distinct type. None may be obtained from another, or from raw text, without the validation or evidence that type stands for, and passing one where another is expected MUST fail to build.
- **FR-010**: A caller's identity MUST come only from the connection it arrived on. A verified local caller MUST always receive the one owner-controlled, least-privilege local profile, because decision 01 cannot distinguish local callers. A caller that is not verified MUST be denied. The model MUST allow a verified remote identity to be added later without changing the engine's public shape.
- **FR-011**: What a caller says about itself (a client name or version), an argument, a tool description and text returned by a provider MUST NOT grant, select or widen access. Claimed metadata MUST be a type with no conversion to a verified caller. The same call MUST receive the same decision whatever is claimed.
- **FR-012**: The device MUST be identified by its own type, every decision MUST record the device that made it, and an authorization or pending ask MUST be usable only on the engine that issued it.
- **FR-013**: Mailbox alias bindings MUST be declared by the owner in the policy, each alias once, with the account and mailbox it stands for. The engine MUST NOT interpret the account or mailbox text and MUST make the bindings available to providers as the owner's configuration, never taking a binding from a request.
- **FR-014**: The set of operations MUST be closed: `mail.search`, `mail.read` and `mail.send`. An operation name MUST be matched exactly; any other name, including one that differs only in letter case or surrounding space, is unknown.
- **FR-015**: Arguments of `mail.search` MUST be validated by the rules of decision 02 and in its order: an unknown argument, then `mailbox` (the alias syntax), then `subject_contains` (1 to 256 characters, no control characters), then `limit` (a whole number from 1 to 5 judged by value, never clamped). A missing argument or a value of the wrong type fails that argument. The first failure is the outcome and names exactly one field and never a value. Validated arguments MUST be a different type from raw arguments, and validation, rule matching and the provider MUST all act on the same validated value.

**Policy**

- **FR-016**: Every policy MUST carry a revision, a positive whole number. Every decision made while a policy is in force MUST record the revision it was made under; a decision made with no policy in force, or refused because the caller is not verified, records that there was none.
- **FR-017**: A policy MUST consist of the profile it applies to, the declared mailbox aliases, and rules. Each rule MUST have an identifier unique within the policy, one operation, one effect (allow, ask or deny) and, for `mail.search`, the declared aliases it covers. A rule that allows or asks for `mail.search` MUST name its aliases; a deny MAY cover the whole operation.
- **FR-018**: An invalid policy MUST be rejected as a whole, and nothing of it may take effect. At least these defects MUST be detected: a document that is not well formed; a key repeated in any object; an unknown field; a missing field; a value of the wrong type; an unsupported format version; a missing or zero revision; an unknown profile; a badly formed or repeated alias; an empty account or mailbox in a binding; a badly formed or repeated rule identifier; an unknown operation or effect; a rule naming an undeclared alias; an allow or ask for `mail.search` with no alias; a mailbox scope on an operation that takes none; an empty or repeating scope; and a document beyond the size or count bounds. The error MUST say which defect and where, and MUST NOT repeat text from the document other than the format's own field names.
- **FR-019**: The work MUST include one example owner policy, in a plain format a person can review, that reproduces the README's example: `mail.search` allowed for the personal inbox only, `mail.read` ask, `mail.send` deny, everything else denied by default. An automated check MUST load it and compare it with that table.

**Decisions**

- **FR-020**: The engine MUST answer every call with exactly one of allow, deny or ask. The default MUST be deny: an unknown operation, an unknown caller, no policy in force, and no matching rule are all deny.
- **FR-021**: Among the rules that match a request, an explicit deny MUST take precedence over ask and over allow, and ask MUST take precedence over allow. The outcome MUST NOT depend on the order in which the rules are written.
- **FR-022**: The checks MUST be made in this order, and the first that fails is the outcome: (1) the caller is verified; (2) a valid policy is in force; (3) the operation name is known; (4) the operation is granted at all: no rule denies the whole operation, at least one rule allows or asks for it, and it has a defined request contract; (5) the arguments are valid; (6) the rules matching the validated arguments are resolved by FR-021, and no match is deny; (7) the provider supports the operation; (8) the operating system permits it. Only then is the answer allow or ask.
- **FR-023**: Checks 1 to 4 MUST NOT depend on the arguments: a call that fails any of them MUST receive the same answer whatever its arguments. Checks 7 and 8 MUST be made only for a call the policy would otherwise allow or ask for, so that a call outside the policy never learns the device's state.
- **FR-024**: A search of an alias that no matching rule covers MUST be denied before any provider is consulted, with the same answer whether the alias is declared, undeclared or bound to nothing.
- **FR-025**: Every deny MUST carry a reason code from a closed set, distinguishing at least: unknown caller, no policy in force, unknown operation, operation not granted, operation denied by a rule, operation not available, invalid request (with its field), denied by a rule, no matching rule, unsupported, permission required, and policy changed. Every decision MUST also record the rule that decided it, where one did.
- **FR-026**: The engine MUST define what a caller may be told, as a closed set of five classes: no such operation, invalid request with one field name, `denied`, `unsupported`, and `permission_required`. A refusal at checks 1 to 4 MUST be in the first class, indistinguishable from an operation that does not exist. `denied` MUST carry no reason, rule, revision or mailbox name. The reason code, rule and revision are for the device's own records.
- **FR-027**: The engine MUST be able to say which operations a caller's profile may be shown (for a later tool list), computed from the same policy. An operation MUST be in that set exactly when a call to it would not be refused as "no such operation". Being shown MUST grant nothing: every call is decided on its own.

**Authorization and dispatch**

- **FR-028**: A provider MUST accept only an authorized typed request. Such a value MUST be creatable only by the engine, only as the consequence of an allow decision, and only at the moment of dispatch. Code outside the engine MUST NOT be able to construct one, copy one, obtain one by default or by conversion from any other value, or read one back from data. Automated checks MUST show, for each of these, that the attempt does not build.
- **FR-029**: There MUST be exactly one public path by which a request reaches a provider, and it MUST pass through the engine's allow decision. Handing a provider a validated but unauthorized request, raw arguments or a pending ask MUST fail to build.
- **FR-030**: The authority handed to a provider MUST NOT outlive the call that receives it, and one allow decision MUST be dispatchable at most once.
- **FR-031**: An ask MUST produce a pending value and execute nothing. The pending value MUST be bound to the exact validated request, the caller, the device, the rule and the policy revision, MUST NOT be constructible or copyable by outside code, and MUST expose what an approval step will need to show without exposing a way to execute it. In this feature no public operation may turn a pending value into an execution.
- **FR-032**: An operation that has no defined request contract MUST NOT be allowed or held pending, whatever the policy says about it; a call to it is refused at check 4.
- **FR-033**: The provider interface MUST be narrow and typed: in this feature it offers `mail.search` only, with typed results of exactly the four fields of decision 02 and the closed set of provider errors. A provider holds no policy and decides no access. A provider error (such as `unknown_mailbox`) MUST remain distinguishable from a policy denial.
- **FR-034**: The engine MUST NOT release more messages than the authorized limit. A provider that returns more is a provider failure and nothing is released.

**Revisions**

- **FR-035**: Dispatch MUST recheck, immediately before the provider is called, that the policy the decision was made under is still the one in force on the same engine. If it is not, the dispatch MUST be refused with the reason "policy changed", the provider MUST NOT be called, and the request MUST NOT be re-decided silently. A pending ask MUST become void in the same way.
- **FR-036**: A replacement policy MUST be accepted only if it is valid and its revision is higher than that of the policy it replaces (or of the last policy that was in force). A policy identical in every part to the one in force is a no-change. A replacement that is invalid, or whose revision is the same or lower with different content, MUST leave no policy in force, so that every call is denied until a valid policy is installed: one with an advanced revision, or one identical to the last policy that was in force. Restoring that last policy MUST NOT revive anything decided before the loss.
- **FR-037**: The work MUST state the limits of revision handling: results already returned are not recalled, and how a change reaches a provider call already in progress belongs to SP-006.

**Privacy**

- **FR-038**: No debug or display rendering of any core value, and no error, may contain a search substring, a mailbox alias as a caller sent it, a raw argument, an argument key the contract does not define, a claimed client name or version, message text, a sender, an address or a message identifier. Reason codes, field names, operation names, rule identifiers and revisions MAY appear. An automated check MUST place a seeded marker in every such position and find it in no rendering.
- **FR-039**: Text returned by a provider MUST be treated as data: the engine MUST offer no way to pass it into a decision, and its presence MUST change no later decision.

**Tests and evidence**

- **FR-040**: The tests MUST be table-driven and MUST cover at least: disabled OS access, unsupported operations, unknown identity, conflicting rules, malformed limits, work mailbox access, changed policy revision and attempted `mail.send`.
- **FR-041**: For every disallowed case the tests MUST assert, with a spy on the provider and not by inspecting output, that the provider was called zero times.
- **FR-042**: The tests MUST include a positive search of the personal inbox whose decision shows the exact rule and policy revision that allowed it, and whose result is compared with the expectation recorded in `fixtures/mail/cases.json`, through a fixture provider that exists only in the tests.
- **FR-043**: The decision matrix MUST be a committed, readable table of inputs and outcomes, and an automated check MUST hold the engine to it: the committed table MUST equal one generated from the engine's observed answers.
- **FR-044**: Every recorded case of the fixture contract MUST be sent through the engine and MUST give its recorded outcome, or the policy denial this specification defines in its place; each such difference MUST be listed.
- **FR-045**: The checks MUST be shown able to fail: for each named case, breaking the rule it tests MUST make a test fail, and this MUST be demonstrated and recorded, without committing the breakage.
- **FR-046**: The checks MUST run in the project's continuous integration on every supported platform, with no platform-specific code, no `unsafe`, no `unwrap` in runtime paths, and from locked dependencies. A platform is reported as passing only where a run was observed.

**Reporting and follow-up**

- **FR-047**: The work MUST record how the engine relates to each contract revision proposed in decision 03 (CR-1 to CR-6) and to the open questions on denial and error precedence (issues #23, #27, #29): confirmed, extended, or different, with the reason. Decisions 01 to 03 MUST NOT be edited; a difference is recorded as a finding.
- **FR-048**: The work MUST end with a verification record listing changed files, commands run, actual results, skipped checks and the next decision for the maintainer, with a table answering each requirement and pass criterion of the prompt. Observed, documented and untested results MUST be reported separately, and no pass may be claimed that was not observed.
- **FR-049**: Any question the work cannot settle MUST be a tracked issue referenced by its number, never an inline note to do it later. An existing issue that covers the question MUST be referenced instead of duplicated.
- **FR-050**: User-visible documentation that describes the repository's state (the README, the agent instructions, the changelog) MUST be updated to say that the policy core exists and what it does not yet do.

### Key Entities

- **Policy core**: The library that decides calls and guards the path to a provider. Depends on nothing but the language's standard library.
- **Caller**: Who a call arrived from, as the connection established it: a verified caller, or unknown.
- **Claimed metadata**: What a caller says about itself. Carried for display only; selects nothing.
- **Profile**: The set of grants a verified caller receives. One shared local profile in this feature.
- **Device**: The computer that makes the decision, by its own identifier.
- **Host state**: What the operating system currently permits and what the provider supports, supplied with each call.
- **Operation**: One of the closed set a policy can name.
- **Raw arguments**: What a caller sent, one value per key, not yet validated.
- **Validated request**: Arguments that passed decision 02's rules. Valid, not yet authorized.
- **Policy**: The owner's validated rules, alias bindings, profile and revision.
- **Policy document**: The reviewable text form of a policy.
- **Rule**: An identifier, an operation, an effect and a scope.
- **Binding**: An alias with the account and mailbox the owner bound it to.
- **Decision**: Allow, ask or deny, with the device, the revision, the rule and, for a deny, a reason code.
- **Disclosure**: Which of five classes a caller may be told.
- **Permit**: The value an allow decision yields; dispatchable once, on the engine that issued it, while its policy is in force.
- **Pending approval**: The value an ask decision yields; executes nothing.
- **Authorized request**: The only value a provider accepts; exists only during a dispatch.
- **Mail provider**: The narrow interface an adapter implements. In this feature only test doubles implement it.
- **Spy provider**: A test double that counts calls.
- **Fixture provider**: A test double that answers from `fixtures/mail/store.json` by decision 02's rules.
- **Decision matrix**: The committed table of inputs and outcomes the tests enforce.
- **Verification record**: The report of what was changed, run, observed and skipped.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In 100% of the disallowed rows of the decision matrix, and in every revision scenario that ends in a refusal, the spy provider records zero calls.
- **SC-002**: Every listed attempt to obtain an authorized request without an allow decision (at least: construct, copy, default, convert, pass a bare request, execute a pending ask, keep the authority after the call) fails to build, and each has a permitted twin that builds.
- **SC-003**: The positive personal search returns exactly the five recorded message identifiers in the recorded order, with exactly one provider call, and its decision names one rule and one revision.
- **SC-004**: The committed decision matrix and a freshly generated one have zero differing bytes; each of the eight cases named in the prompt is covered by at least one row; and for every listed pair of simultaneous failures the earlier check's outcome is the one observed.
- **SC-005**: 100% of the listed policy defects are rejected with their recorded error kind and location, and with no policy in force 100% of calls are denied with zero provider calls.
- **SC-006**: The example owner policy loads as valid and matches the README's example table in every row.
- **SC-007**: Decisions are identical across every pair of matrix rows that differ only in claimed metadata, and an unverified caller is denied in 100% of rows.
- **SC-008**: A seeded marker placed in every caller-supplied and provider-supplied position appears in zero debug renderings, display renderings and errors.
- **SC-009**: The core lists zero dependencies, and the shipped program's behaviour is unchanged.
- **SC-010**: Every recorded case of the fixture contract gives its recorded outcome through the engine, apart from the listed cases where this specification defines a policy denial instead, and the number of each is stated.
- **SC-011**: For each of the eight named cases, a deliberate breakage of the rule it tests is recorded as having made a test fail.
- **SC-012**: The verification record marks a platform as observed only where a run was seen, lists every skipped check with its reason, links every open question to a tracked issue, and the deliverables contain zero inline notes deferring work.

## Assumptions

- Decisions 01, 02 and 03 stand as written. All three are on unmerged branches (pull requests #11, #22 and #37) and their acceptance by the maintainer is pending. The contract revisions of decision 03 are proposed, not accepted; this feature records where it confirms or differs from them.
- The prerequisites are met as far as they were observed: decision 01's local design passes by design for the owner-managed service under its stated threat model; the fixture contract and the local probe were observed passing on five of six platforms, and `macos-aarch64` is not observed (issue #38). None of this is re-run here.
- This work is carried out on one Linux host. Other platforms are observed only through continuous integration, after a pull request exists.
- The engine is used from one place at a time. How it is shared between concurrent calls, and how a change of policy reaches a call already running, belong to SP-005 and SP-006.
- The code that accepts a connection and declares a caller verified is SP-005's. This feature supplies the type that records that fact and trusts whoever constructs it, which is part of the trusted program.
- How an owner edits the policy, where the document is stored and how it is protected from other processes of the same user are outside this feature (decision 01, issue #6). The document's format is decided here and carries a version so that a later spec can change it.
- The provider interface is defined here because the type-level guarantee needs it. SP-005 implements it and may refine the result types.
- `mail.read` has no request contract until a later spec defines one, so the example policy's "ask" for it can be loaded and inspected but cannot yet produce a pending approval. The pending path is exercised with `mail.search` under a test policy.
- The reader is the maintainer or the author of a later spec, comfortable with access-control terms.
