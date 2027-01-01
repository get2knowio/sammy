# Contract: how an owner scope is enforced

**Feature**: `specs/015-owner-scope-filter` | **Plan**: [../plan.md](../plan.md), design notes 3 to 5

The scope is enforced in two places. The **provider** applies it, because only the provider can
see a marker. The **core** checks the provider's answer before releasing it. This document says
what each must do, and what each cannot do.

## 1. What the core hands a provider

Every call a provider receives carries a value only the engine can build: `Authorized` for a
caller's request, `ForOwner` for the owner's preview and the owner's count. Each has
`scope() -> Option<&OwnerScope>`.

- `None`: the policy has no owner scope. The provider does what it does at `b48ce70`.
- `Some(scope)`: the provider must apply it as §4 says.

The scope is the one in the policy that was in force when the engine decided the call. A provider
never reads a scope from anywhere else, and keeps none between calls.

## 2. The kind check, before a provider is asked

`Engine::decide` and `Engine::redeem` already refuse a call when the provider cannot perform the
operation. Beside that check, each makes one more: if the policy has an owner scope and
`call.host.capabilities.markers.support(scope.kind())` is not supported, the call is denied with
the existing reason `unsupported`.

| Seen by | What |
| --- | --- |
| the caller | the existing `unsupported` error of the tool |
| the audit log | the existing record: `decision` `deny`, `reason` `unsupported`, `outcome` `refused`, with the rule and the revision |
| the owner | nothing: nobody is asked, also when the rule is `ask` |
| the provider | nothing: its own call counts stay 0 |

The check sits after the rules have been resolved. So a tool the rules do not grant is still
answered as an unknown tool, and a call the rules deny is still `denied`. `tools/list` does not
depend on the scope.

Capabilities are handed in with each call. A host that reports nothing reports "no marker
support", so a provider written before this feature fails closed under any scope.

## 3. The core's recheck, before anything is released

Under a scope, an answer is released only if **every** item in it carries an observation equal to
the authorized scope: the same kind, and the same text character for character.

| Where | Checked | On a mismatch or a missing observation |
| --- | --- | --- |
| `Dispatch::run`, search | every message of the answer | `Outcome::Failed(MailError::ProviderFailure)`; no message is released |
| `Dispatch::run`, read | the message | the same; no body is released |
| `PendingApproval::preview` | the message | `PreviewError::Failed(MailError::ProviderFailure)`; the owner is not asked |

The order inside each: the generation check, the provider call, the existing shape checks, this
recheck, the generation check again. With no scope, observations are ignored.

An observation is never written to an MCP answer, an audit record, a diagnostic or the owner's
endpoint. `src/mcp/reply.rs` builds answers member by member and does not gain one.

**What the recheck is.** A comparison of what the provider reported with what the owner
authorized.

**What it is not.** Proof that an item carries the marker. A provider that stamps the authorized
scope on an item it did not look at passes. No check in the core can see that. It is caught, if
at all, by the provider's own tests and by the shared suite of §6.

## 4. What a provider must do under a scope

1. **Apply the scope first.** The set of items considered is the binding's items that are in
   scope. Matching, ordering and the limit work on that set only. A body is fetched only for an
   item of that set.
2. **Decide at fetch time.** An item is in scope if it carries the marker at the moment of this
   call. Nothing remembered from an earlier call is used.
3. **Stamp from the source.** Each returned summary carries `observed(kind, text)`, where `text`
   is what the provider found: the mark on the item, or the name of the container the item was
   fetched from. It is not copied from the request without looking. Where a provider can only
   report what it asked for (Apple Mail, step 1), its contract says so.
4. **Hide, do not refuse.** A read or a preview of an identifier that is out of scope answers
   `unknown_message`, exactly as for an identifier that names nothing in the bound mailbox. No
   body lookup is made.
5. **Fail whole.** If a marker cannot be read for an item the provider must consider, the call
   fails with `provider_failure` and returns no item. It never returns "the ones I could check".
6. **Fail on a kind it cannot apply.** `unsupported`, before its source is asked. This is the
   second line behind §2.
7. **A container that is absent or ambiguous at the source** is `unknown_mailbox`, as for a
   binding today. A provider handed a container scope whose marker is not its binding's mailbox
   answers `unknown_mailbox`; a loaded policy cannot cause this (check 22).
8. **Never set, change or clear a marker.** A provider has no function that does.

## 5. Each enforcement point

Rows are defined in [scenario-matrix.md](./scenario-matrix.md).

### 5.1 Search (SS01 to SS07)

- Only in-scope items are returned.
- The limit is applied after the scope. Fixture: more than five in-scope matches and newer
  out-of-scope matches; the answer is the five newest in-scope matches.
- A search that only out-of-scope items match has the same bytes as a search nothing matches.
- A search answer has no total, no count of matches and no truncation flag at `b48ce70`. None is
  added.
- With a container scope, the answers equal those of the same policy without a scope: the
  container is the bound mailbox.

### 5.2 Read by identifier (SR01, SR02, SR05, SR06)

Three identifiers are compared under an `allow` rule: one out of scope in the bound mailbox, one
of a message in another mailbox, one that names nothing.

| Compared | Must be |
| --- | --- |
| the answer | byte-equal: the tool's `unknown_message` error |
| the audit record | equal in every member but `seq` and `time`: `decision` `allow`, `reason` `allowed_by_rule`, `outcome` `failed`, `error` `unknown_message` |
| the provider's counters (`calls`, `reads`, `previews`) | equal: one read entered |
| the owner's endpoint | nothing written |

### 5.3 The owner's preview (SR03, SR04)

Under an `ask` rule the service previews the message before it asks. For an out-of-scope
identifier the preview answers `unknown_message`, and the existing branch for a failed preview
runs: the caller is answered at once, no `approval_requested` record is written, nothing is sent
to the owner. The audit record is the existing one: `decision` `ask`, `reason` `preview_failed`,
`outcome` `refused`. All of it equals what an unknown identifier gives.

For an in-scope identifier the owner is asked, and what is shown comes from a preview the core
rechecked.

### 5.4 A marker removed after it was seen (ST01, ST02)

- Search returns an item; the owner removes the marker; a read of that identifier is
  `unknown_message`.
- A read waits for the owner; the marker is removed; the owner approves; the read is
  `unknown_message`, recorded as a failed call, and no body leaves.
- What was returned before the marker was removed is not recalled.

### 5.5 A change of scope (ST03 to ST06)

| Moment | Result |
| --- | --- |
| a read waits for the owner; a policy with another scope is installed | the request is closed as `policy_changed` |
| a grant exists and is not redeemed; the same | `redeem` refuses it; the provider is not called |
| the provider is working; the same | the result is dropped (`Suppressed`); nothing is released |
| a policy with another scope is offered at the same revision | no policy is in force; every call is denied |

These are the existing generation rule and the existing revision rule. This feature adds no
mechanism; it adds the tests.

### 5.6 Errors, counts and other surfaces (SS05, SR06, SN04)

No MCP answer, error message, tool description, diagnostic line or audit record contains the
content of an out-of-scope item, a number of out-of-scope items, or a statement that any exist.
The audit record has the members it has at `b48ce70`, and no reason code, error code or outcome
is added.

The test for this is not a spy. The fixtures give every out-of-scope message a distinctive
string in each of its fields and its body; the test collects every byte Sammy wrote on every
surface during the run and searches it for each string.

### 5.7 Timing

No claim is made about timing, and no test measures it.

- **Container.** Only the scope's container is asked of the source. The time a search takes
  follows that container.
- **Mark.** The provider reads the whole bound mailbox on every search. The time a search takes,
  and a provider's refusal of a mailbox above its bound, follow the size of the whole mailbox,
  not of the marked part. An agent can therefore estimate how much mail the mailbox holds. It
  learns nothing about any one item. The documents say this ([document-corrections.md](./document-corrections.md) §3).

### 5.8 One stated exception to "indistinguishable"

If a provider is faulty and returns an out-of-scope item, the caller is answered
`provider_failure`, which differs from the `unknown_message` of an unknown identifier. Failing
closed comes first. It can occur only with a provider that is already wrong.

## 6. The shared provider suite

`tests/support/provider_contract.rs` gains the non-leak cases. Every provider that supports a
kind must pass them for that kind, through the engine and a service, on fixtures with seeded
out-of-scope items:

1. a search returns no out-of-scope item, and the limit is applied after the scope;
2. a read and a preview of an out-of-scope identifier are `unknown_message` with no body lookup;
3. every returned item is stamped, and the stamp equals the scope;
4. no seeded string is in any answer.

The synthetic store runs them for both kinds. The Apple Mail stand-in runs them for the container
kind from PR 2. Outlook supports no kind and runs none.

## 7. What is not guaranteed

- That a provider's stamp is true (§3).
- That in-scope mail is safe to act on. It is untrusted text, as before.
- That mail in the marker is mail the owner chose. A rule, the mail service or another signed-in
  program can file mail there.
- Anything about a result that was returned before a marker was removed or a scope changed.
- Anything about Apple Mail until OS01 to OS04 are observed.
