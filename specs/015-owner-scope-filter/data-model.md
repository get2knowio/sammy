# Data Model: Owner Scope

**Feature**: `specs/015-owner-scope-filter` | **Date**: 2026-12-29 | **Plan**: [plan.md](./plan.md)

Names of types and functions are proposals read against the code at `b48ce70`. A task may choose
another name; it may not change what a type holds, who can build it, or what it refuses.

Words used here:

- **Owner scope**: the optional clause of the policy that names a marker.
- **Marker**: what the owner uses to say "this is for AI". It is a **container** (where an item
  is kept; for mail, a mailbox) or a **mark** (something attached to an item).
- **In scope**: an item that carries the marker at the moment Sammy fetches it.
- **Observation**: what a provider says it saw on one item it returns.

## 1. In the policy document

One optional top-level member.

| Member | Type | Rule |
| --- | --- | --- |
| `owner_scope` | object, optional | exactly the two members below |
| `owner_scope.kind` | text | `container` or `mark` |
| `owner_scope.marker` | text | 1 to 256 characters, no control character; never trimmed or case-folded |

The schema number of the document stays 1, as it did when `remote` was added by spec 012.

## 2. In the core (`crates/sammy-core/src/scope.rs`, new)

| Type | Holds | Who builds it | Notes |
| --- | --- | --- | --- |
| `MarkerKind` | `Container` or `Mark` | anyone | `Copy`, `Eq`; `code()` is `container` or `mark` |
| `Marker` | one text, 1 to 256 characters, no control character | `Policy::new` only (private constructor) | `Debug` prints `Marker(..)`; `as_str()` for the provider and the owner's view |
| `OwnerScope` | `kind: MarkerKind`, `marker: Marker`, both private | `Policy::new` only | `Clone`, `Eq`; redacted `Debug`; `kind()`, `marker()` |
| `OwnerScopeDraft` | `kind: String`, `marker: String`, public | anyone (it is unchecked input) | the draft form, like `BindingDraft` |
| `Observed` | `kind: MarkerKind`, `text: String`, private | a provider, through `MessageSummary::observed` | redacted `Debug`; compared with an `OwnerScope` by the engine only |
| `MarkerSupport` | `container: Support`, `mark: Support` | anyone | `Copy`; `Default` is unsupported for both; `support(kind)` |
| `ItemCount` (PR 2) | one `u64` | a provider | `Copy`; `get()` |
| `CountRequest` (PR 2) | nothing but the fact that a count is asked | the engine only, inside a `ForOwner` | the binding and the scope come from the `ForOwner` |

`OwnerScope` names nothing about mail. It is the part a later resource would reuse.

## 3. Changes to what exists in the core

| Item | Change |
| --- | --- |
| `PolicyDraft` | new public member `owner_scope: Option<OwnerScopeDraft>` |
| `Policy` | new private member; `owner_scope() -> Option<&OwnerScope>`; equality includes it |
| `PolicyDefect` | three more: `BadOwnerScopeKind` (`bad_owner_scope_kind`), `BadOwnerScopeMarker` (`bad_owner_scope_marker`), `BindingOutsideOwnerScope` (`binding_outside_owner_scope`). The existing names `EmptyScope`, `BadScopeAlias` and `DuplicateScopeAlias` are about a rule's `mailboxes` list and keep their meaning |
| `Location` | one more: `OwnerScope` |
| `ProviderCapabilities` | new member `markers: MarkerSupport`; `new(search)` leaves it at the default; `with_markers(MarkerSupport)` sets it |
| `Permit`, `PendingApproval`, `Grant`, `Dispatch` | each holds `scope: Option<OwnerScope>`, copied from the policy when the call is decided |
| `Authorized<'call, R>` | new private member and `scope() -> Option<&OwnerScope>` |
| `ForOwner<'call, R>` | the same |
| `MessageSummary` | new private member `observed: Option<Observed>`; `observed(self, kind, text) -> Self` sets it; `observation() -> Option<&Observed>` reads it. `new` leaves it `None`, so every existing call site builds what it built before. Equality includes it |
| `Dispatch::run`, `PendingApproval::preview` | the recheck of [contracts/enforcement.md](./contracts/enforcement.md) §3 |
| `Engine::decide`, `Engine::redeem` | the kind check of [contracts/enforcement.md](./contracts/enforcement.md) §2 |
| `MailProvider` (PR 2) | new method `count(&self, ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError>`; the default answers `Unsupported` |
| `Engine` (PR 2) | `census() -> Option<Census>`: for the policy in force, one `ForOwner<CountRequest>` per binding, made only here |
| `PendingApproval` (PR 2) | `count(&self, provider) -> Result<ItemCount, PreviewError>`: the count for the binding the request names |

Not changed: `Reason`, `ReasonCode`, `Disclosure`, `MailError`, `SearchRequest`, `ReadRequest`,
`SearchResult`, `ReadResult`, `Binding`, `Rule`, `Operation`, `Profile`.

## 4. State and transitions

An owner scope has no state of its own. It is part of a policy, and a policy is replaced whole.

| Event | Effect |
| --- | --- |
| A policy with a scope is installed | every later decision carries that scope |
| A policy that differs only in its scope is offered at a higher revision | installed; every permit, pending approval, grant and dispatch made before is void (`policy_changed`) |
| The same, at the same or a lower revision | no policy is in force; every call is denied |
| The identical policy is offered | unchanged; nothing is void |
| `revoke` | no policy is in force |
| The owner adds or removes a marker on an item | nothing in Sammy changes; the next fetch sees it |

## 5. Outside the core

| Item | Change |
| --- | --- |
| `StoredMessage` (`sammy-mail-memory`) | `marks: Vec<String>`, empty by default; `marked(self, marks) -> Self` |
| `sammy_mail_memory::MARKERS`, `sammy_mail_apple::MARKERS`, `sammy_mail_outlook::MARKERS` | `MarkerSupport` constants: both; container (on macOS, from PR 2); neither |
| The store document (`src/store_file.rs`) | a message gains the optional member `marks`: a list of at most 16 texts, each 1 to 256 characters with no control character, none repeated |
| `Shown` (`src/approvals.rs`, PR 2) | `scope_kind`, `scope_marker`, `scope_count` |
| The owner's `pending` line (PR 2) | three more members of the same names; 22 in all |
| The owner's words (PR 2) | `scope` |
| The audit record | no change |
| The MCP tools, their arguments and their answers | no change but the fixed sentence in the two descriptions |

## 6. What every existing document and call site keeps

- A policy document without `owner_scope` builds a policy equal to the one it builds today, with
  `owner_scope()` `None`.
- A store document without `marks` builds the store it builds today.
- With no scope, a provider stamps nothing and the core checks nothing more than today, so every
  answer is equal, member for member, to today's.
- Every literal `PolicyDraft { .. }` gains `owner_scope: None`. A search at `b48ce70` finds 17 in
  11 files (research R-P11); the compiler finds any other. Nothing else about them changes.
