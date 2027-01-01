# Implementation Plan: Owner Scope

**Branch**: `015-owner-scope-plan` (documents); the feature directory is `specs/015-owner-scope-filter` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/015-owner-scope-filter/spec.md`; the maintainer's fourteen answers of 2026-12-29 ([options.md](./options.md), "Decisions"); the research of the same day and the plan-time findings R-P1 to R-P14 in [research.md](./research.md) §11

**Nothing is built by this plan.** It was written by reading the code at commit `b48ce70`. No test was run for it and no Mac was available.

## Summary

An **owner scope** is one optional clause in the owner's policy. It names a **marker**: either a
**container** (where an item is kept; for mail, a mailbox) or a **mark** (something attached to an
item). Once it is set, an agent sees an item only if the item carries the marker when Sammy
fetches it. Sammy adds this limit to every request itself. Nothing a caller sends can widen it.

The first version is step 1 of design D. It is built as two changes:

1. **The clause, its enforcement and its tests, on the synthetic store.** The policy core gains
   the clause as opaque text. The engine puts it inside every authorization it hands out, so a
   provider cannot be called without being told it. A provider says which kinds of marker it can
   apply; the engine refuses, as `unsupported`, before the provider is asked, when it cannot.
   The synthetic store supports both kinds. Each item a provider returns under a scope carries
   what the provider saw on it, and the core refuses to release an answer in which any item's
   observation is not the authorized scope. The tool descriptions gain one fixed sentence.
2. **Apple Mail, the owner's view, and the claims.** The Apple Mail provider accepts a container
   scope with the fixed script unchanged, byte for byte, and answers `unsupported` to a mark.
   Classic Outlook answers `unsupported` to any scope. The owner console gains one word, `scope`,
   and each approval shows the scope and a count. The release-verification suite gains rows, and
   README and SECURITY say what the scope does and does not do.

**The question the spec left to the plan** (a policy that binds a mailbox outside its own owner
scope) is decided: **refused at load.** Reasons are in design note 2.

**What cannot be shown here**: anything about Apple Mail. Checks OS01 to OS04 are written down as
"not observed". Nothing in any document produced by this feature may say that an owner scope
works with Apple Mail.

## Hard invariants

- `crates/sammy-core` keeps **zero dependencies**. It learns one kind word (`container`, `mark`)
  and one bounded text. It never learns what a marker means, and names no mail application,
  flag, colour, tag or mailbox name.
- **Sammy never sets, changes or clears a marker.** No tool, no owner word, no script step and no
  function of a shipped provider does. The fixed Apple Mail script does not change.
- No tool is added and no tool gains an argument. No shell, generic script, send, delete or
  attachment tool exists.
- A policy without `owner_scope` behaves as today in every answer, record and provider call,
  with **one stated exception**: the tool descriptions gain the fixed sentence (decision 9).
- The audit log does not change: same members, same format version, same reason codes
  (decision 8).
- The scope is applied in the provider before matching, ordering and the limit, and is checked
  again by the core before release. It is never applied by filtering a finished answer.
- When Sammy cannot be sure, it serves nothing.
- No `unsafe`. No new dependency in any workspace. Platform code stays behind target
  configuration. The root `Cargo.lock` does not change.
- Synthetic data only. Observed, read-in-code, retrieved and unverified statements are kept apart.

## Technical Context

**Language/Version**: Rust 2024, minimum 1.85 (root), unchanged. `http/` is not changed.

**Primary Dependencies**: none added. Root: `serde`, `serde_json`, `sha2`, as today.

**Storage**: none new. The policy document gains one optional member. The synthetic store
document gains one optional member on a message. No file is written that was not written before.

**Testing**: `cargo test`. Unit tests and doctests in the core; integration tests in `tests/`
with in-process services and the test doubles of `tests/harness/` and `tests/support/`; the
release-claims suite (`tests/release_claims.rs`), which drives the compiled `sammy` only.

**Target Platform**: Linux and macOS serve. Windows builds; the served path is unsupported there
(#48), so the Outlook rows are stand-in tests only.

**Project Type**: a CLI and service with library crates.

**Performance Goals**: none new. No timing claim is made (design note 4, row 4.8).

**Constraints**: marker text is 1 to 256 characters; at most 64 bindings (unchanged), so the
owner's `scope` word makes at most 64 provider calls, within a 30-second budget.

**Scale/Scope**: one scope per policy. Two kinds. Three providers.

## What exists (commit `b48ce70`, read in code)

| Place | What it is today |
| --- | --- |
| `crates/sammy-core/src/policy.rs:39-50, 126-213, 252-254, 462-501` | `PolicyDraft` (five members); `Policy::new` and its order of checks; `is_target` (1 to 256 characters, no control character); the 19 defects |
| `crates/sammy-core/src/engine.rs:256-265, 309-322, 479-490, 567-576` | `Permit`, `PendingApproval`, `Grant`, `Dispatch`: each holds the request and the binding |
| `crates/sammy-core/src/engine.rs:358-380, 609-633` | `PendingApproval::preview` and `Dispatch::run`: the generation recheck before and after the provider, and the two shape checks (an answer no longer than the limit; a read answers for the message asked) |
| `crates/sammy-core/src/engine.rs:668-683, 885-915` | `ForOwner` and `Authorized`: request and binding, sealed by module privacy |
| `crates/sammy-core/src/engine.rs:985-1016, 1036-1113, 1179-1210` | `replace` (different content needs a higher revision, or no policy is in force); `decide`, with the provider-support check at 1072; `redeem` |
| `crates/sammy-core/src/host.rs` | `ProviderCapabilities { search, read }` and `HostState`, both `Copy`, handed in with every call |
| `crates/sammy-core/src/mail.rs:460-498, 604-617, 677-692` | `MessageSummary` (four fields); `MailError` (six codes); `MailProvider` with `search`, `read`, `preview` |
| `crates/sammy-mail-memory/src/lib.rs:104-110, 357-421` | `StoredMessage` (account, mailbox, summary); the search in four steps; `read` and `preview` look only inside the bound pair. The store cannot be changed after it is built |
| `crates/sammy-mail-apple/src/provider.rs:114` on; `src/script.rs:19, 51-59` | `search` only; the binding's two values are the script's two arguments; `read` and `preview` are the trait's defaults (#70) |
| `crates/sammy-mail-apple/tests/script.rs` (S01 to S13) | the allow-list; S11 holds the script equal in three places. **No test pins the script against an earlier commit** |
| `crates/sammy-mail-outlook/src/provider.rs:137` | `search` only |
| `src/policy_file.rs:287-314` | the strict loader; six defined top-level members |
| `src/store_file.rs` | the strict store loader; a message has eight defined members |
| `src/service.rs:542-599, 602-760, 641-661, 766-781, 784-818` | `decide`; `ask`; the preview-failure branch (nobody is asked, the caller gets the provider's error at once); `released`; `shown` |
| `src/provider.rs:105-141` | `AppleMailHost`, `OutlookHost`: what each build supports |
| `src/mcp/schema.rs:10-13, 91-95` | the two tool descriptions |
| `src/control.rs:112-162, 268-293`; `src/owner.rs:27-29, 157-177, 180-259`; `src/approvals.rs:97-124` | the owner's words; the `pending` line with exactly 19 members; the help text; `Shown` |
| `src/audit.rs:213-236` | the record: thirteen members, a fourteenth on counted events only |
| `tests/mcp_schema.rs:14`, `tests/read_session.rs:86`, `fixtures/remote/local-calls-before.txt:2`, `experiments/mcp/transcripts/sammy-local.txt`, `docs/verification/readiness-transcript.txt` | the tool descriptions, pinned |
| `tests/release_claims.rs:1347, 1655-1668, 2136-2147` | the usage line (VO01, VF01); the description check (VT08); the owner's words refused as methods and tools (VA08) |

## Constitution Check

| Principle | How this plan meets it | Result |
| --- | --- | --- |
| I. The owner decides, on the device | The scope is part of the policy in force on the device. The engine copies it into every permit, pending approval, grant and dispatch. A scope of a kind the provider cannot apply is refused before the provider is asked, shown by the provider's own count. **One thing to say plainly:** a read of an out-of-scope identifier does reach the provider, because only the provider can know. That request is allowed; the item is absent for this caller. A spy cannot show this, so those tests seed out-of-scope items with distinctive text and search every surface for it | pass |
| II. Identity only from a verified connection | The scope is not selected by anything a caller sends. The tools gain no argument; the strict schemas refuse an unknown key. One scope covers local and remote callers | pass |
| III. Narrow, typed capabilities | No tool. The provider interface gains one owner-only method (`count`), reachable only with an authority the core makes for the owner. No send, delete, move or flag step anywhere | pass |
| IV. An independent core, native adapters | The core holds a kind and an opaque text and compares texts for equality. "A platform that cannot enforce the approved scope reports unsupported rather than approximating it": Apple Mail for a mark, Outlook for any scope | pass |
| V. Untrusted data, private data out of logs | A marker's text is the owner's configuration. It appears in no audit record, diagnostic, error or answer. It is shown to the owner only, as inert text. In-scope mail stays untrusted text | pass |
| VI. Evidence over claims | Every requirement has a row on the synthetic store. Each check is shown able to fail (breakages B1 to B18). Apple Mail rows are "not observed", with exact steps | pass |
| No mutation by reads | The synthetic store has no write path. For Apple Mail it stays unverified; OS03 run between the snapshots of N10 and N12 is the step that would observe it | pass; unverified natively |
| Development workflow: "user-visible changes are noted in `CHANGELOG.md`" | by the pull request title, as release-please requires (AGENTS.md); the file is not edited by hand | pass |

Re-checked after design: no violation. Complexity Tracking lists four costs that need saying.

## Project Structure

### Documentation (this feature)

```text
specs/015-owner-scope-filter/
├── spec.md  options.md  research.md  plan.md  data-model.md  quickstart.md  tasks.md
└── contracts/
    ├── policy-owner-scope.md    # the policy document member, the core types, the refusals
    ├── enforcement.md           # the provider's duties, the core's recheck, every enforcement point, failing closed
    ├── owner-view.md            # the `scope` word, the count, the approval display
    ├── synthetic-store.md       # the store document's `marks`, the fixtures, the test doubles
    ├── native-providers.md      # Apple Mail (container, script unchanged), Outlook, the native check tool, OS01 to OS19
    ├── document-corrections.md  # the tool sentence, every pinned expectation that changes, the README and SECURITY wording
    ├── release-verification.md  # claims C48 to C56, rows VW01 to VW18
    ├── scenario-matrix.md       # every test row, every breakage, platforms, requirements to rows
    └── follow-on.md             # later steps and the issues the parent session is to file
```

### Source Code (repository root)

```text
crates/sammy-core/src/
├── scope.rs         # NEW: MarkerKind, Marker, OwnerScope, OwnerScopeDraft, Observed, MarkerSupport, ItemCount
├── policy.rs        # PolicyDraft.owner_scope; Policy::owner_scope(); three new defects; Location::OwnerScope
├── engine.rs        # the scope in Permit, PendingApproval, Grant, Dispatch, Authorized, ForOwner; the kind check; the recheck; Census (PR 2)
├── host.rs          # ProviderCapabilities::with_markers(MarkerSupport)
├── mail.rs          # MessageSummary::observed(); MailProvider::count() (PR 2)
└── lib.rs           # the new names
crates/sammy-mail-memory/src/lib.rs   # StoredMessage marks; the scope applied first in search, read, preview; MARKERS; count (PR 2)
crates/sammy-mail-apple/src/{lib.rs,provider.rs}     # PR 2: MARKERS (container); the container check; mark -> unsupported; count. script.rs untouched
crates/sammy-mail-outlook/src/{lib.rs,provider.rs}   # PR 2: MARKERS (none); any scope -> unsupported before Outlook is asked. script.rs untouched
src/
├── policy_file.rs   # the optional `owner_scope` member
├── store_file.rs    # the optional `marks` member of a message
├── provider.rs      # each host reports its provider's MARKERS
├── service.rs       # PR 2: OwnerPort::scope(); the count in `shown`
├── approvals.rs  control.rs  owner.rs   # PR 2: the scope in Shown; the `scope` word; three more members of `pending`
└── mcp/schema.rs    # the fixed sentence in both descriptions
fixtures/scope/      # NEW: store.json, bodies.json, policy-*.json, cases.json, read-cases.json, README.md
fixtures/readiness/  # PR 2: scope-store.json, scope-bodies.json, policy-scope-*.json
tests/
├── owner_scope.rs           # NEW: SS, SR, ST, SN, SX rows, in process
├── owner_scope_faults.rs    # NEW: SC and SF rows, with the faulty providers
├── owner_scope_view.rs      # NEW (PR 2): SV rows
├── harness/scope.rs         # NEW: Swapping (two stores and a switch), Faulty (five ways to be wrong)
├── support/provider_contract.rs   # the non-leak cases every provider is held to
└── policy_file.rs  mcp_schema.rs  read_session.rs  remote_policy.rs  owner_console.rs
    approvals.rs  apple_mail_provider.rs  outlook_provider.rs  independence.rs
    release_claims.rs  readiness/   # changed
examples/apple_mail_native_check.rs   # PR 2: the `scoped` mode
docs/verification/owner-scope.md      # NEW: the record
docs/verification/{macos.md,readiness.md}   # PR 2: OS01 to OS04 as rows; the claims and rows
```

**Structure Decision**: one new core module, `scope.rs`, holds every scope type, so that the
mail-free part of the idea is in one file a later resource can use. The engine reads it through
accessors and declares no child module (`crates/sammy-core/tests/independence.rs` requires
that). The existing fixtures under `fixtures/mail/` are **not edited**: other readers use them,
among them the Mac test profile and two experiments (research R-P9).

## Design notes

### 1. The data model

Details: [data-model.md](./data-model.md) and [contracts/policy-owner-scope.md](./contracts/policy-owner-scope.md).

**The policy document** gains one optional top-level member:

```json
"owner_scope": { "kind": "mark", "marker": "ai-ok" }
```

- `kind` is `container` or `mark`. `marker` is text of 1 to 256 characters with no control
  character: the bounds of an account or mailbox name today (`is_target`). Nothing is trimmed,
  case-folded or normalized.
- The object is as strict as the rest of the document: a repeated key, an unknown member, a
  missing member or a wrong type refuses the document.
- Absent: no scope. Every document that exists today loads with the same meaning.

**The core** holds it as `OwnerScope { kind: MarkerKind, marker: Marker }`, with private fields
and a redacted `Debug`. It compares two scopes, or a scope and an observation, for equality,
character for character. It does nothing else with the text.

**How the scope travels.** `Engine::decide` copies the policy's scope into the `Permit` or
`PendingApproval` it returns. `approve` copies it into the `Grant`; `begin` and `redeem` copy it
into the `Dispatch`. `Dispatch::run` builds the `Authorized` value from the dispatch, and
`PendingApproval::preview` builds the `ForOwner` value. Both gain an accessor,
`scope() -> Option<&OwnerScope>`. Only the engine can build these values, so a provider cannot be
called without being handed the scope that was in force when the call was decided.

**How a provider says what it can apply.** `ProviderCapabilities` gains `markers: MarkerSupport`,
two answers, one per kind. The default is "neither", so a host that says nothing fails closed.
Each provider crate exports a constant, `MARKERS`, and the hosts in `src/provider.rs` report it.

| Provider | `container` | `mark` |
| --- | --- | --- |
| synthetic store | supported | supported |
| Apple Mail | supported (from PR 2; until then neither) | unsupported |
| classic Outlook | unsupported | unsupported |

**What `unsupported` looks like.** The engine checks the kind where it checks that the provider
supports the operation, in `decide` and again in `redeem`. The denial uses the existing reason
`unsupported`. The caller is answered `unsupported`, as today for an operation the provider
cannot perform. The audit record is the existing form:
`"decision":"deny","reason":"unsupported","outcome":"refused"`, with the rule and the revision.
Nothing in the log is new. A call that the rules do not grant is answered as today (unknown tool,
or denied) and never reaches this check.

### 2. A binding outside a container scope is refused at load

**Decision.** With `kind: container`, every binding of the policy must name the scope's
container: its `mailbox` text must equal the marker, character for character. A binding that does
not is the new defect `binding_outside_owner_scope`, at that binding. The document is refused as
a whole. Then no policy is in force and every call is denied.

With `kind: mark` the rule does not apply: any bound mailbox may hold marked items.

**Why refuse, and not load with that mailbox unreachable.**

1. **It is how this loader already treats a policy that contradicts itself.** A rule that names
   an undeclared alias is `undeclared_alias`. Two aliases for one mailbox are `duplicate_target`,
   which exists so that a second name cannot escape a rule written for the first. None of the 19
   defects is a warning, and none leaves a part of the document without effect.
2. **A binding that can never be reached is text the owner will misjudge.** The owner would see a
   rule that allows a search of `personal-inbox`, and every call would fail, with nothing at load
   to say why.
3. **It keeps the audit log unchanged.** Loading the binding and denying its calls needs a reason
   for the denial. A new reason code would be something new in the log, which decision 8 rules
   out. Reusing `no_matching_rule` would be untrue.
4. **It keeps the engine's decision path as it is.** No new branch decides, call by call, whether
   an alias is inside the scope. The invariant is established once, where a policy is checked.
5. **It fails closed.** A refused policy serves nothing.
6. **It makes "an explicit allow cannot reach outside the scope" (FR-011) true by construction**
   for a container. A read rule covers every bound mailbox (#103); when every bound mailbox is
   the scope's container, a read cannot name another.

**What it costs.** An owner cannot keep a second binding "for later" beside a container scope.
The answer is to add it when the scope changes. The loader's message names the defect and the
binding's index, and repeats no text.

**One judgement to state.** The core compares the binding's `mailbox` text with the marker. It
does not interpret either: it is the same character-for-character comparison `duplicate_target`
makes. The scope type itself stays free of mail (FR-060); this rule lives in `Policy::new`, where
mail bindings are checked.

### 3. What the provider does, and what the core checks again

Details: [contracts/enforcement.md](./contracts/enforcement.md).

**The provider's duty**, when `scope()` is not `None`:

1. Apply the scope **first**: before matching, before ordering, before the limit, and before any
   body is fetched.
2. If a marker cannot be read for any item it must consider, fail the whole call.
3. Stamp each returned item with what it **saw** on that item: `summary.observed(kind, text)`,
   where `text` comes from the store, not from the request. For a mark, it is the mark found on
   the item. For a container, it is the name of the container the item was fetched from.
4. Answer an identifier that is out of scope exactly as an identifier that names nothing:
   `unknown_message`, with no body fetched.

When `scope()` is `None` the provider does what it does today and stamps nothing, so its answers
are equal to today's in every member.

**The core's recheck.** The core cannot know whether an item carries a marker. It can know what
the provider said it saw. Under a scope, `Dispatch::run` and `PendingApproval::preview` require
that **every** returned item's observation equals the authorized scope, in kind and in text. If
one does not, or has none, the whole answer is a `provider_failure` and nothing of it is
released. This catches:

- a provider written without the scope in mind, which stamps nothing;
- a provider whose filter is wrong on some path, when it stamps honestly;
- a provider that kept its own copy of an earlier scope.

It does not catch a provider that stamps the authorized scope on an item without looking. No
check in the core can. The provider's own tests, and the shared suite every provider must pass,
are the first line; the recheck is the second.

**The policy or the scope is replaced while the provider works.** A scope is part of the policy,
so `Policy` equality includes it. `Engine::replace` then treats a document that differs only in
its scope as a different policy: at a higher revision it is installed; at the same or a lower
revision no policy is in force. Either way the generation advances. The existing rechecks do the
rest: a dispatch already running is suppressed after the provider returns; a waiting approval is
closed as `policy_changed`; a grant not yet redeemed is refused. No new mechanism is needed, and
none is added.

### 4. Enforcement points

Each has a row in [contracts/scenario-matrix.md](./contracts/scenario-matrix.md).

| # | Point | What must hold | Rows |
| --- | --- | --- | --- |
| 4.1 | **Search** | Only in-scope items are considered. With more in-scope matches than the limit and newer out-of-scope matches, the answer is the newest in-scope matches. A search that only out-of-scope items match gives the bytes of a search nothing matches. A search answer has no total and no truncation flag today; none is added | SS01 to SS07 |
| 4.2 | **Read by identifier** | An out-of-scope identifier, an identifier in another mailbox and an identifier that names nothing give the same answer bytes, the same audit record but for its sequence number and time, and the same provider-call counts | SR01, SR02, SR05, SR06 |
| 4.3 | **The owner's preview** | Under an `ask` rule the preview applies the scope. An out-of-scope message is never shown. Nobody is asked, no `approval_requested` record is written, and the caller is answered at once, as for an unknown identifier (the existing preview-failure branch) | SR03, SR04 |
| 4.4 | **The core's recheck** | Design note 3. Search, read and preview, each with a faulty provider | SC01 to SC06 |
| 4.5 | **A marker removed between search and read** | The read is `unknown_message`. A marker removed while a read waits for the owner: the approved read is `unknown_message` and no body leaves. Nothing seen earlier is relied on | ST01, ST02 |
| 4.6 | **A change of scope** | Design note 3 | ST03 to ST06 |
| 4.7 | **Errors and counts** | No answer, error, description, diagnostic or record holds the content of an out-of-scope item, a number of them, or a statement that any exist. Tested by seeding out-of-scope items with distinctive text and searching every surface | SS05, SR06, VW01, VW09 |
| 4.8 | **Timing** | **No timing claim is made.** What can be said from the code: with a container, nothing outside the container is asked of the source. With a mark, every search reads the whole bound mailbox, so the time it takes, and a provider's bound on mailbox size, follow the whole mailbox and hint at its size. The documents say so (FR-052). An agent learns nothing about any one item from it | Doc |

**An exception to "indistinguishable", stated.** If a provider is faulty and returns an
out-of-scope item, the caller gets `provider_failure` where an unknown identifier gives
`unknown_message`. Failing closed comes first. This can happen only with a provider that is
already wrong.

### 5. Failing closed

| Case | What happens | Rows |
| --- | --- | --- |
| The provider cannot apply the scope's kind | `unsupported`, before the provider is asked; the provider's own count stays 0. Also after an approval, at `redeem` | SF01 to SF03 |
| A marker cannot be read during a call | the provider fails the whole call; no item is returned | SF04 |
| The scope's container does not exist at the source, or exists twice | `unknown_mailbox`, as today for a binding to such a mailbox; nothing falls back to another | SF05, SA04 |
| A provider ignores the scope | the core's recheck: `provider_failure`, nothing released | SC01 to SC06 |
| The policy's scope is malformed, of an unknown kind, or its marker is out of bounds | the document is refused; no policy is in force | SP02 to SP06 |
| A binding lies outside a container scope | the document is refused (design note 2) | SP07 |
| The scope changes at the same revision | no policy is in force | ST04 |
| A provider is handed a container scope that is not its binding's container (cannot happen after SP07; a second line) | `unknown_mailbox` | SF06 |

### 6. The tool description sentence

Decision 9. One sentence, the same in both descriptions, present whether or not a scope is set:

> The owner may have limited this tool to items the owner marked for AI use; anything outside
> that limit is never returned or acknowledged.

It is inserted before the sentence about untrusted text, which stays last. The full texts and the
list of every pinned expectation that changes are in
[contracts/document-corrections.md](./contracts/document-corrections.md) §1 and §2. In short:
`src/mcp/schema.rs`; `tests/mcp_schema.rs`; `tests/read_session.rs`; the contracts of specs 005
and 006 that quote the descriptions; `fixtures/remote/local-calls-before.txt` (one line);
`experiments/mcp/transcripts/sammy-local.txt` (regenerated); and
`docs/verification/readiness-transcript.txt` (regenerated by the readiness run).

A new row holds that `tools/list` is byte-equal under a policy with a scope and under the same
policy without one (SN03, VW08).

### 7. What the owner sees

Details: [contracts/owner-view.md](./contracts/owner-view.md). This is PR 2.

- **A word at the console: `scope`.** It answers with the scope in force (kind and marker), or
  that none is set, and, for each bound mailbox, how many items are in scope.
- **In each approval.** The `pending` line gains three members: the scope's kind, its marker and
  the count of in-scope items in the mailbox the request names. For a read, the display also says
  that the message carries the marker; that statement comes from the preview the core rechecked.
- **Where the count comes from.** A new provider method, `count`, callable only with the
  `ForOwner` authority the core makes. It is one provider call per mailbox. The core cannot
  verify a count, and the display calls it the provider's count.
- **What it costs on Apple Mail.** One run of the fixed script per mailbox counted, the same cost
  as a search: bounded by the script's 30-second limit and its 5,000-message bound (a larger
  mailbox shows "count unavailable"). The `scope` word stops counting after 30 seconds in all and
  shows the rest as not counted. An approval makes one such call, after the preview succeeded.
- **It must not become a way for a caller to learn anything.**
  - The count is written only to the owner's endpoint. It is in no MCP answer, description,
    record or diagnostic.
  - It is made only after the preview has succeeded, so a hidden or unknown message never causes
    one, and the position of the answer in the exchange is unchanged for them.
  - Whether the count succeeds, fails or is large changes nothing the caller can see. A failed
    count is shown as "unavailable" and the owner is still asked.
  - With no scope set, no count is made at all.
  - `scope` is an owner's word. Sent as an MCP method or a tool name it is refused like the
    others (VA08 grows by one word).
- **No audit record** is written for the `scope` word or for a count, as none is written for
  `list` or for a preview (decision 8).

### 8. Apple Mail and Outlook, step 1

Details: [contracts/native-providers.md](./contracts/native-providers.md). This is PR 2. Until
then both native providers report no marker support, so any owner scope is `unsupported` there.

- **Apple Mail, container.** After design note 2, the scope's marker equals the binding's
  mailbox. The provider checks that once more, then does exactly what it does today: the same two
  arguments, the same script. The answer's items are stamped with the mailbox name that Mail was
  asked for. The script's answer does not name the mailbox, so this stamp is what was asked, not
  something Mail said; the contract says so.
- **The script is byte-identical.** S11 already holds the text equal in the code, spec 007's
  contract and the macOS record. It does not pin the text against the past. A new test, S14,
  holds the SHA-256 of the entry line and of the body, taken at `b48ce70` **before** any change
  (task T002). The verification record also carries
  `git diff --exit-code b48ce70 -- crates/sammy-mail-apple/src/script.rs`.
- **Apple Mail, mark.** `unsupported`: by the engine, with the provider not entered; and by the
  provider, with the transport not entered, as a second line.
- **Outlook.** `unsupported` for any scope, in the same two layers. Its script does not change.
- **The native check tool** gains one mode, `scoped <account-id> <mailbox>`: the same search, run
  under a policy whose owner scope is that mailbox as a container, so that the core's recheck and
  the count run natively. It prints fixture labels, codes and one number. It sets nothing.
- **`docs/verification/macos.md`** gains OS01 to OS04 as rows of its step table, each "not
  observed", to be run with the checks spec 007 still owes. The new
  `docs/verification/owner-scope.md` lists OS01 to OS19, each "not observed".

### 9. The synthetic store

Details: [contracts/synthetic-store.md](./contracts/synthetic-store.md).

- A stored message gains a set of marks, empty by default. The store document's message object
  gains one optional member, `marks`, a list of texts. Documents without it load as today.
- **Container**: the bound mailbox is the container. **Mark**: an item is in scope when its marks
  contain the scope's marker, character for character.
- New fixtures under `fixtures/scope/`, all synthetic, all on reserved `.example` domains: a
  store with marked and unmarked messages that match the same searches, where the unmarked ones
  are newer; out-of-scope messages whose every field holds its own distinctive string; policies
  with a mark scope, a container scope, no scope, and each refused shape.
- **The store cannot change while it is served**, and it stays so: a function that changed a
  mark would be Sammy setting a marker. Tests that need "the owner removed the marker" use a test
  double that holds two stores and a switch (`tests/harness/scope.rs`). So those rows are
  in-process tests, not rows of the release suite.
- **Faulty providers**, test only, in the same file: one that ignores the scope; one that filters
  and stamps nothing; one that stamps another marker; one that leaves one item of five unstamped;
  one that fails while reading markers.

### 10. How it fits what exists

| With | What holds | Rows |
| --- | --- | --- |
| Bindings and #103 | A read rule still covers every bound mailbox. Under a container scope every bound mailbox is the container. Under a mark scope a read reaches only marked items of any bound mailbox. #103 is narrowed, not settled | SX01 |
| The remote profile (spec 012) | One scope. The engine reads it from the policy, not from the profile; a remote caller and a local caller get the same items for the same call | SX02 |
| Approvals and grants made before a scope change | closed or refused as `policy_changed`, as for any policy change | ST03, ST05 |
| `revoke` | unchanged: no policy in force, both tools gone | the VR rows, unchanged |
| Orphaned work (spec 011) | unchanged. The count for an approval is made after the departure check that precedes the preview; the wait looks again at every step | SX03 |
| Per-client limits (spec 012) | unchanged. A call refused by a bound asks no provider, and so causes no count | SX04 |
| The network-trace table (spec 013) | unchanged: nothing new is opened | VC11, unchanged |
| The usage line (VO01, VF01) | unchanged: no command-line option is added | VO01, unchanged |

### 11. Release verification and the claims

Details: [contracts/release-verification.md](./contracts/release-verification.md) and
[contracts/document-corrections.md](./contracts/document-corrections.md) §3.

New rows VW01 to VW18 in `tests/release_claims.rs` and the matrix of spec 010; new claims C48 to
C56 in `docs/verification/readiness.md`; C40 reworded. Three statements must appear, in these
words, in README.md and SECURITY.md:

1. "The owner scope limits what an agent can see. It does not make that mail safe: a marked
   message can still contain text written to mislead an agent."
2. "Anything that can file mail into the marker puts it in scope: the owner's own mail rules, the
   mail service's filters, and any other program or device signed in to the account."
3. "Nothing about the owner scope has been observed with Apple Mail. Checks OS01 to OS04 have not
   been run."

## Phases and pull requests

| PR | Phases of tasks.md | What it delivers | Alone, is it honest? |
| --- | --- | --- | --- |
| **1** | 1 to 6 | the core clause, the policy document member, the synthetic store with both kinds, every enforcement point and every fail-closed case with tests, the faulty providers, the tool sentence, breakages B1 to B13 | yes. An owner scope works on the synthetic store. On Apple Mail and Outlook any scope is `unsupported`. The documents say the owner's view is not built yet |
| **2** | 7 to 9 | the owner's view (`scope`, the count, the approval display), Apple Mail's container mapping with the script pinned, Outlook's second line, the native check mode, rows VW01 to VW18, the claims, the README and SECURITY wording, the record, breakages B14 to B18 | completes the first version |
| — | 10 | the parent session: CI results per platform, the readiness run on a clean commit, the follow-on issues | not a change to the product |
| later | "Follow-on" | the flag colour (step 2), a scope per profile or client, and the others, one pull request each | each on its own |

PR 1 is the first slice because everything that decides is in it, and nothing in it touches a
native provider beyond reporting "no marker support".

## What is not in the first version

| Left out | Why | Tracked as |
| --- | --- | --- |
| A flag colour for Apple Mail (the mark kind there) | it changes the fixed script, which has never run against Mail; it waits on OS05 to OS12 | follow-on F1 |
| A scope per profile, or per HTTP client | decision 6: one scope for all agents | follow-on F2; #114 |
| Categories or a folder as a marker for classic Outlook | the served path is parked on Windows (#48) | follow-on F3 |
| Any other Mac resource (files, calendars, reminders, contacts, notes, photos) | the request asks that the idea carry over, not that one be built | follow-on F4 |
| A warning that a Mail rule fills the scope | it would be new reading of Mail | follow-on F5 |
| Anything in the audit log that names the scope | decision 8 | follow-on F6 |
| Hiding how long a search takes | stated, not hidden (see #67 for the mailbox-size bound) | none |
| Recalling a result returned before a marker was removed | as for `revoke` today | none |

## Where the decisions and the code disagree

Each is a place where an answered decision, the spec or the constitution does not fit the code
as it is. None blocks the plan. Each is stated so the maintainer can overrule it.

| # | What | Where exactly | What this plan does |
| --- | --- | --- | --- |
| 1 | Decision 8 (nothing new in the audit log) and FR-043 (the log must tell that a scope was in force) | `src/audit.rs:213-236`: a record carries `revision` and nothing else of the policy. Sammy keeps no copy of a policy revision. `Engine::replace` forces a higher revision for changed content within one run only; after a restart the same number can carry another scope | FR-043 is met only through the revision number, and only if the owner keeps each revision of the policy file. SECURITY.md says so. Follow-on F6 is the remedy |
| 2 | Constitution, principle I: "a disallowed request never reaches a provider", shown with a spy | `src/service.rs:641-661` and the provider's `read`: a read of an out-of-scope identifier is an allowed request that reaches the provider, which answers that the item is absent | not a breach. The tests for hidden items use seeded text, not a spy alone (FR-070 asks for that) |
| 3 | Spec, US3 scenario 1: under an unsupported scope "any tool" is refused as unsupported | `crates/sammy-core/src/engine.rs:1036-1113`: the support check comes after the rules are resolved | "any call the rules would otherwise allow or ask". A tool the rules do not grant stays an unknown tool (SF07). Otherwise `unsupported` would reveal that a scope is set |
| 4 | Options.md, "what would change": marks added to `fixtures/mail/store.json` | that file is read by the Mac test profile, two experiments, the HTTP workspace and many tests (research R-P9) | a new directory, `fixtures/scope/`; the store format gains an optional member |
| 5 | Decision 10: a count "in each approval" | `src/owner.rs:27-29`: the `pending` line has exactly 19 members by contract, checked on both sides | the line grows to 22 for every policy, with `null` where no scope is set. Tests that pin the line change (PR 2) |
| 6 | FR-033: the core refuses an answer "that holds an item without the scope's marker" | the core cannot see a marker; it holds zero dependencies and no mail knowledge | the core checks what the provider **reported** about each item. A false report passes (SC07 records that) |
| 7 | FR-021: an out-of-scope read is answered like an unknown identifier | with a faulty provider the core answers `provider_failure` | failing closed comes first; stated in the contract |
| 8 | Existing defect names use "scope" for a rule's `mailboxes` list | `crates/sammy-core/src/policy.rs`: `EmptyScope`, `BadScopeAlias`, `DuplicateScopeAlias` | kept, since renaming would change published defect names. The new defects say `OwnerScope` in full |
| 9 | README's policy table has a column headed "Scope" | `README.md:195` | renamed "Covers", after checking that no test pins the heading |

## Gates

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo +1.85 check --workspace --all-targets --locked
cargo test --release --locked --test release_claims
cargo clippy --workspace --all-targets --all-features --locked --target aarch64-apple-darwin -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings
for m in experiments/mcp experiments/remote http; do
  cargo fmt --all --manifest-path $m/Cargo.toml -- --check
  cargo clippy --manifest-path $m/Cargo.toml --all-targets --all-features --locked -- -D warnings
  cargo test --manifest-path $m/Cargo.toml --all-features --locked
done
git diff --exit-code b48ce70 -- crates/sammy-mail-apple/src/script.rs crates/sammy-mail-outlook/src/script.rs Cargo.lock
```

The three nested workspaces build `sammy` and construct policies, so they must keep passing.
None of them is changed beyond a draft's new member and one regenerated transcript.

## Risks

| Risk | What is done |
| --- | --- |
| A provider stamps the authorized scope without looking, and the recheck passes | said plainly in the contract; the shared provider suite seeds out-of-scope items and searches for their text; a breakage per provider path |
| The core's equality check is read as proof that an item is marked | the contract and SECURITY.md call it a check of what the provider reported |
| The tool sentence makes an agent ask its user about a limit that is not set | the sentence says "may have"; it is the same for everyone, which is its purpose |
| The count is slow on a large Apple Mail mailbox and delays the owner's console | one call per mailbox, a 30-second budget for the `scope` word, "unavailable" above the provider's bound; all of it unverified natively |
| An owner edits the scope without advancing the revision | within one run, no policy is then in force (ST04). Across a restart nothing detects it, as for any other edit today; the documents say so, and follow-on F6 is the remedy |
| `fixtures/remote/local-calls-before.txt` is regenerated carelessly and hides a real difference | only line 2 may change; a task diffs the file and requires every other line to be byte-equal |
| The Apple Mail rows are read as evidence | every one is labelled "not observed"; a task searches the changed documents for a claim |
| A mailbox as marker is not a clean container on a real Mac (nested mailboxes, conversations) | OS03 and OS04 are the checks; until they are run the documents claim nothing |

## Complexity Tracking

| Cost | Why it is needed | Simpler alternative rejected because |
| --- | --- | --- |
| Each returned item carries an observation, and the core compares it | decision 4: enforced in the provider and rechecked by the core; FR-033 | one flag per answer ("I applied the scope") cannot catch a filter that is wrong for one item; no recheck leaves a provider written without the scope undetected |
| The core compares a binding's mailbox text with a container marker | design note 2: the refusal at load | leaving the comparison to each provider would let a policy load whose bindings can never be served, and would need a new denial reason in the audit log |
| A new provider method, `count`, and a core value that runs it for the owner | decision 10: a count of items in scope, at the console and in each approval | counting by a search would pass through the limit of five; a count kept from an earlier moment would mislead |
| The `pending` line grows from 19 to 22 members, even when no scope is set | the line's membership is fixed by contract, with `null` where a member does not apply | a line whose membership depends on the policy would need two shapes on both sides of the owner's endpoint |
