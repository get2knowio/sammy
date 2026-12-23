# Feature Specification: Validate the Trust Boundary

**Feature Branch**: `001-trust-boundary`

**Created**: 2026-12-23

**Status**: Draft

**Input**: Spec prompt SP-001, "Validate the trust boundary" (`specs/prompts/SP-001-trust-boundary.md`): "Decide what identity Sammy can enforce. Draw two message flows, one for a local MCP client over stdio and one for a remote client via a gateway and a device-initiated connection. Mark which component knows the owner, client, device and agent, what proof each accepts, where data leaves the device and who controls policy files. Compare a client-launched server with an owner-managed service accessed through restricted local IPC. Consider a client that can edit its own launch arguments, two bots sharing one connector, an offline device, a revoked grant and a message subject containing instructions. Separate an untrusted model from a hostile process running as the same OS user. Document what independent shell or desktop access would bypass. Use the MCP authorization specification, Grok Bot local execution docs and OpenClaw node handshake as primary sources. Cite URLs and distinguish documented behavior from inference. Give a decision table for each deployment with proceed, revise or stop and the evidence needed to change that verdict. Pass only if the local design has an enforceable owner-controlled policy for its stated threat model. Where identity cannot be verified, specify a shared least-privilege profile or deny. A model-supplied name cannot select privileges. Evaluate federation independently."

## Overview

Sammy lets the owner of a computer grant specific actions to AI agents, and the device makes
the final access decision. Before any of that is built, the project needs one written decision
on **whose identity Sammy can actually enforce**, because every later step (the mail contract,
the transport choice, the policy engine, approvals, the remote prototype) depends on it.

This feature produces that decision as a single document, `docs/decisions/01-trust.md`. It is a
research and design deliverable: it needs no product code and no live accounts. Its readers are
the maintainer, who decides whether to continue, and the authors of the later specs, who must
be able to rely on it without redoing the analysis.

## Clarifications

### Session 2026-12-23

The user was not available interactively. Each question was answered with the recommended
option, which is recorded here and encoded in the sections named.

- Q: When a named primary source cannot be opened, may the document still describe what that source says? → A: No. It records the source as "not retrieved in this run" with its URL and the reason, makes no "documented" claim from it, and no verdict of proceed may rest only on it (FR-013, FR-014, FR-019, SC-004).
- Q: Which revision of the MCP authorization specification is the authority? → A: The latest dated revision available when the document is written, pinned by its revision identifier and retrieval date, with any difference from the previous revision that affects a conclusion called out (FR-012, Assumptions).
- Q: Must the local design defeat a hostile process running as the same OS user in order to pass? → A: The document states this per deployment and never leaves it implicit. The untrusted model is in scope for every deployment. A hostile same-user process is analysed separately, and each deployment says whether it is in or out of its stated threat model, with the consequence. The local pass is judged against the threat model the document states (FR-008, FR-009, FR-017).
- Q: If federation cannot be shown to work, does the whole decision fail? → A: No. The local and federated deployments get independent verdicts. The overall pass depends on the local design alone, and a federation verdict of revise or stop is recorded as an input to the later remote prototype (FR-016, FR-018, SC-006).
- Q: Which deployments get their own decision table? → A: Three: the local server launched by the client, the local owner-managed service reached through restricted local IPC, and the federated deployment through a gateway with a device-initiated connection (FR-015).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Decide whether the local design can be relied on (Priority: P1)

The maintainer opens the decision document to learn whether a local Sammy can give the owner a
policy that the calling AI client cannot override, and under exactly what assumptions. They
see the local message flow, who knows what at each step, the comparison between a server the
client launches and a service the owner manages, and a verdict for each with the evidence that
would change it.

**Why this priority**: Everything else in the project is built on local mode. If the owner's
policy is not enforceable locally, the project stops or changes shape; no other finding matters
until this one is settled.

**Independent Test**: Give the document to a reader who has not seen the project. They can
state, from the document alone, which party's identity local Sammy enforces, what an AI client
that edits its own launch arguments can and cannot change, and whether the local design passes.

**Acceptance Scenarios**:

1. **Given** the finished document, **When** a reader looks up the local flow, **Then** they find, for each local deployment, a diagram and a table naming, for each component, whether it knows the owner, the client, the device and the agent, what proof it accepts for each, and who controls the policy files.
2. **Given** an AI client that can edit its own launch arguments, **When** the reader looks up that case, **Then** the document says what the client can alter in each local deployment and whether the owner's policy survives.
3. **Given** two bots that share one connector, **When** the reader looks up that case, **Then** the document says whether they can be told apart and, if not, that they share one least-privilege profile or are denied.
4. **Given** the local decision tables, **When** the reader looks for the outcome, **Then** each local deployment shows exactly one of proceed, revise or stop, the reason, and the evidence that would change it.
5. **Given** the stated local threat model, **When** the reader checks the overall result, **Then** the document says pass only if an owner-controlled policy is enforceable against that threat model, and otherwise says it does not pass.

---

### User Story 2 - Know the limits honestly (Priority: P1)

The owner of a computer, or a reviewer acting for them, wants to know what Sammy does **not**
protect. They read which adversaries are in scope, how an untrusted model differs from a
hostile program running under their own account, and what an agent with its own shell or
desktop access could do without ever asking Sammy.

**Why this priority**: A permission system whose limits are unstated is believed to do more
than it does. The constitution requires the limit to be documented and forbids implying
otherwise.

**Independent Test**: A reader can list, from the document alone, the actions that bypass
Sammy and the adversaries each deployment does and does not defend against.

**Acceptance Scenarios**:

1. **Given** the document, **When** the reader looks for adversaries, **Then** the untrusted model and the hostile same-user process are described separately, each with what it can do and which deployment, if any, withstands it.
2. **Given** an agent that also has independent shell or desktop access, **When** the reader looks up that case, **Then** the document lists what that access bypasses and does not suggest Sammy prevents it.
3. **Given** a message whose subject contains instructions, **When** the reader looks up that case, **Then** the document says the text is untrusted data that cannot authorize any action, and names which control stops it and which does not.
4. **Given** a grant the owner has revoked, **When** the reader looks up that case, **Then** the document says where and when revocation takes effect in each deployment, including a call already in progress.

---

### User Story 3 - Decide whether federation is worth prototyping (Priority: P2)

The maintainer, and later the author of the remote-device spec, needs an independent verdict
on the federated design: a remote client reaching a paired device through a gateway, over a
connection the device itself opens. They see that flow, where data leaves the device, what the
device can verify about the caller, and what happens when the device is offline or a grant is
revoked.

**Why this priority**: Federation is opt-in and comes late in the sequence. Its verdict must
not hold back local work, but the remote prototype only proceeds if this evaluation supports
it.

**Independent Test**: A reader can say, from the document alone, whether the federated design
is proceed, revise or stop, and name the specific evidence that would move it, without needing
the local verdict.

**Acceptance Scenarios**:

1. **Given** the document, **When** the reader looks up the federated flow, **Then** they find a diagram and a table with the same columns as the local ones, plus each point at which data leaves the device.
2. **Given** a device that is offline, **When** the reader looks up that case, **Then** the document says what the gateway may and may not do on the device's behalf and that local work continues without the gateway.
3. **Given** the federated decision table, **When** the reader looks for the outcome, **Then** it shows exactly one verdict reached without reference to the local verdict, and the evidence that would change it.
4. **Given** a gateway that would allow a call the device's policy denies, **When** the reader looks up that case, **Then** the document says the device's denial stands.

---

### User Story 4 - Check every claim against its source (Priority: P2)

A reviewer wants to check the document's factual claims. For each one they can tell whether it
is something a named source documents, something the authors inferred, or something nobody has
tested, and they can follow a URL to the source.

**Why this priority**: The decision is only as reliable as its evidence. Later specs will cite
it, so an inference mistaken for documented behaviour would propagate.

**Independent Test**: Pick any five factual claims at random. Each carries a label and, where
it claims to be documented, a URL that leads to the supporting text.

**Acceptance Scenarios**:

1. **Given** any factual claim about external behaviour, **When** the reviewer reads it, **Then** it is labelled documented, inferred or untested, and a documented claim cites a URL.
2. **Given** a primary source that could not be opened, **When** the reviewer looks for it, **Then** it is listed as not retrieved with its URL and the reason, and no documented claim is attributed to it.
3. **Given** the end of the document, **When** the reviewer reads the report, **Then** it lists changed files, commands run, actual results, skipped checks and the next decision.

### Edge Cases

- A primary source is unreachable, moved or returns different content from the address given. The gap is recorded and only the checks that do not depend on it continue.
- Two primary sources disagree, or a source is silent on a point the design relies on. The disagreement or silence is reported; silence is never reported as support.
- The source text is retrieved from a mirror or source repository rather than the published page. The document says which, and that equivalence with the published page is assumed, not checked.
- A client presents a name, a tool description or metadata that claims a more privileged identity. The claim selects nothing.
- An agent calls a tool that was never advertised to it. Listing and invocation are treated as separate questions.
- The owner-managed service is not running, or the local IPC endpoint cannot be restricted on a given operating system. The document states the outcome (denied or unsupported) and does not assume the restriction holds where it has not been shown.
- The device loses its connection to the gateway in the middle of a remote call, or reconnects after a grant was revoked while it was away.
- The same owner runs Sammy on two devices, or two OS users share one device.
- The policy files are writable by the process that is asking for access.
- A local finding and a federated finding point in different directions. The verdicts stay independent.

## Requirements *(mandatory)*

### Functional Requirements

**Deliverable and scope**

- **FR-001**: The work MUST produce exactly one decision document at `docs/decisions/01-trust.md`. It MUST NOT add product code, a tool, an adapter or a dependency, and MUST NOT require a live account.
- **FR-002**: The document MUST state, as its headline decision, which identities Sammy can enforce and which it cannot, for each of the parties owner, client, device and agent.

**Message flows**

- **FR-003**: The document MUST contain a message flow for a local MCP client connected over stdio, drawn as a diagram, from the client's request to the returned result. Because the two local deployments (FR-015) route that flow differently, it MUST be drawn once for each of them.
- **FR-004**: The document MUST contain a message flow for a remote client that reaches a paired device through a gateway over a connection the device initiates, drawn as a diagram.
- **FR-005**: For each flow, the document MUST mark, per component: whether it knows the owner, the client, the device and the agent; what proof it accepts for each; and who controls the policy files. "Does not know" and "accepts no proof" MUST be written explicitly rather than left blank.
- **FR-006**: For each flow, the document MUST mark every point at which data leaves the device, what data it is, and who receives it.

**Comparison and scenarios**

- **FR-007**: The document MUST compare a server launched by the client with an owner-managed service reached through restricted local IPC, covering at least: who starts the process, who can change its arguments and environment, who can read and write the policy files, how the caller is identified, how an approval reaches the owner, and what survives a restart of the client.
- **FR-008**: The document MUST analyse each of the following scenarios and state the outcome for every deployment it applies to:
  - (a) a client that can edit its own launch arguments;
  - (b) two bots sharing one connector;
  - (c) an offline device;
  - (d) a revoked grant, including a call already in progress;
  - (e) a message subject containing instructions.
- **FR-009**: The document MUST treat an untrusted model and a hostile process running as the same OS user as two separate adversaries, describing for each what it can do and, per deployment, whether it is inside or outside that deployment's stated threat model.
- **FR-010**: The document MUST state what an agent with independent shell or desktop access would bypass, and MUST NOT imply that Sammy prevents actions that do not pass through it.

**Identity rules the decision must uphold**

- **FR-011**: The decision MUST satisfy all of the following, and the document MUST show where each is satisfied:
  - (a) privileges are selected only by an identity verified from the connection;
  - (b) a name supplied by a model, in tool arguments, a tool description or client metadata, cannot grant or select privileges;
  - (c) where callers cannot be told apart, they share one least-privilege profile or are denied;
  - (d) the device makes the final access decision, and a gateway may narrow access but cannot override a device denial;
  - (e) discovering a tool grants no authority to call it;
  - (f) the core remains independent of any model or agent runtime;
  - (g) an approval reaches the owner through an owner-only channel separate from the MCP connection, is bound to the exact request, and is rechecked for revocation immediately before execution;
  - (h) an unknown caller, an unknown operation or an invalid policy is denied, and an explicit deny takes precedence over any allow.

**Sources and evidence**

- **FR-012**: The document MUST use, as primary sources, the MCP authorization specification, the Grok Bot local execution documentation and the OpenClaw node handshake documentation, each cited by URL with the revision or retrieval date used.
- **FR-013**: Every factual claim about external behaviour MUST be labelled as documented (a source states it), inferred (a conclusion the authors drew) or untested (nobody observed it), and the three kinds MUST be reported separately.
- **FR-014**: A source that could not be opened MUST be listed as "not retrieved in this run" with its URL and the reason. No documented claim may be attributed to it, and a secondary description of it (a search summary, a mirror of unknown provenance) MUST be labelled as such.

**Verdicts**

- **FR-015**: The document MUST give a decision table for each of three deployments: the local client-launched server (L1), the local owner-managed service (L2), and the federated gateway with a device-initiated connection (F1).
- **FR-016**: Each decision table MUST record exactly one verdict from proceed, revise or stop, the basis for it, and the specific evidence that would change it. The meanings are: **proceed**, build on it as described; **revise**, the approach stays but a named change is required before building; **stop**, do not build this deployment unless the named evidence appears.
- **FR-017**: The document MUST state the threat model for the local design and MUST declare an overall result of pass only if that design has an enforceable, owner-controlled policy for that threat model. Otherwise it MUST declare that it does not pass and say what is missing.
- **FR-018**: The federated deployment MUST be evaluated independently: its verdict MUST NOT be a precondition of, or inherited from, the local verdict.
- **FR-019**: A verdict of proceed MUST NOT rest solely on a source that was not retrieved or on an untested claim. Where the only support is of that kind, the verdict is revise or stop and the missing evidence is named.

**Conduct of the work**

- **FR-020**: The work MUST begin by reading the repository instructions and existing work, and the document MUST say what was read.
- **FR-021**: All examples MUST use synthetic data. No personal inbox, real account or live credential may be queried or shown.
- **FR-022**: If a prerequisite fails, the gap MUST be recorded and only the checks independent of it may continue.
- **FR-023**: The document MUST end with a report of changed files, commands run, actual results, skipped checks and the next decision. It MUST NOT claim a pass that was not observed.
- **FR-024**: Any question the document cannot settle MUST be filed as a tracked issue and referenced by its identifier, never left as an inline note to do it later.
- **FR-025**: The document MUST state the outcome of each of these boundary conditions, for every deployment it applies to: a call to a tool that was never advertised to the caller; policy files that the requesting process can write; an owner-managed service that is not running, or whose local IPC endpoint cannot be restricted on a given operating system (the outcome is denied or unsupported, never an assumed restriction); two OS users sharing one device; one owner with two devices; and a device that loses its gateway connection during a remote call.

### Key Entities

- **Owner**: The person who controls the device and sets policy. The only party whose decision is final.
- **Client**: The program that opens the connection to Sammy (an MCP client). The unit to which a verified connection can be attributed.
- **Agent**: A model-driven actor working through a client. May or may not be distinguishable from other agents behind the same client.
- **Device**: The owner's computer, where Sammy and the mail application run, and where the final decision is made.
- **Gateway**: A remote component that relays requests to a paired device. May narrow access; cannot widen it.
- **Component**: Any box in a message flow (client, local server, owner-managed service, policy store, adapter, gateway, device link).
- **Proof**: What a component accepts as evidence of an identity (for example a connection property, a paired credential, a signed challenge), or "none".
- **Policy store**: The files that hold the owner's rules. Characterised by who can read them and who can write them.
- **Grant**: Permission the owner has given to a verified identity, and its revocation.
- **Deployment**: One of the three arrangements that receive a verdict.
- **Adversary**: An untrusted model, a hostile same-user process, or an agent with independent shell or desktop access.
- **Scenario**: One of the five situations in FR-008, evaluated per deployment.
- **Source**: A cited reference, with its URL, revision or retrieval date, and retrieval status.
- **Claim**: A factual statement labelled documented, inferred or untested.
- **Verdict**: Proceed, revise or stop, with its basis and the evidence that would change it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A reader new to the project can answer, from the document alone and in under ten minutes, "whose identity does Sammy enforce locally, and does the local design pass?"
- **SC-002**: The local flow (drawn for L1 and for L2) and the federated flow (F1) are present, and for each diagram 100% of components have an explicit entry for owner, client, device and agent knowledge, accepted proof and policy-file control, with no blank cells.
- **SC-003**: All five scenarios, both adversaries, the independent-access bypass and the six boundary conditions of FR-025 are each addressed for every deployment they apply to: 100% coverage, checkable by a list.
- **SC-004**: 100% of factual claims about external behaviour carry a documented, inferred or untested label; 100% of documented claims cite a URL; and zero documented claims are attributed to a source listed as not retrieved.
- **SC-005**: Each of the three deployments has exactly one verdict and at least one named piece of evidence that would change it.
- **SC-006**: The local and federated verdicts can each be understood and justified without reading the other, and the overall pass statement refers only to the local design.
- **SC-007**: The document contains zero real names, addresses, account identifiers, message contents or credentials.
- **SC-008**: The closing report lists changed files, commands run, actual results and skipped checks, and every skipped or failed check has a stated reason.
- **SC-009**: The change that delivers the document alters no product code and adds no tool, adapter or dependency.
- **SC-010**: Every open question in the document is linked to a tracked issue; the document contains zero inline notes deferring work.

## Assumptions

- The reader is the maintainer or the author of a later spec, comfortable with security terms but not necessarily with any one vendor's product.
- "The latest dated revision" of the MCP authorization specification is the one current when the document is written. It is pinned in the document so that a later revision does not silently change the basis.
- The primary sources are public documentation. Vendor products are not installed, run or signed in to; nothing about them is observed directly, so claims about them are at most "documented".
- Because no code and no accounts are involved, no claim in this document can be "observed" except facts about this repository itself. Enforcement claims about operating-system mechanisms (file ownership, restricted local IPC, peer identification) are inferred or documented, and their observation is left to the specs that build them.
- Diagrams are written in a text form that renders in the repository's ordinary document view, each accompanied by a table so the content does not depend on rendering.
- The prior art listed in `README.md` may be used as secondary context. Only the three named sources are required primary sources.
- Sammy's intended tool surface (search and read of mail, no send, delete, attachment, shell or script tool) is as described in `README.md` and the constitution. This document does not add to it.
- Verification on real macOS and Windows hosts is out of scope here and belongs to later specs.
