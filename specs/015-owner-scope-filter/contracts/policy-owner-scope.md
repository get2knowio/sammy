# Contract: the `owner_scope` member of the policy

**Feature**: `specs/015-owner-scope-filter` | **Amends**: `specs/004-policy-engine/contracts/policy-document.md` (a new §8 there points here)

## 1. The member

One optional member at the top level of the policy document:

```json
{
  "schema": 1,
  "revision": 8,
  "profile": "local",
  "owner_scope": { "kind": "mark", "marker": "ai-ok" },
  "mailboxes": [ … ],
  "rules": [ … ]
}
```

| Member | Rule |
| --- | --- |
| `owner_scope` | optional; an object with exactly `kind` and `marker` |
| `kind` | text; `container` or `mark` |
| `marker` | text; 1 to 256 characters; no control character. It is compared character for character. Nothing is trimmed, case-folded or normalized |

`container` means: the marker names where an item is kept. For mail it is a mailbox name, and an
item is in scope when it is kept in the mailbox of that exact name.

`mark` means: the marker names something attached to an item. An item is in scope when it carries
that mark. What a mark is belongs to the provider; the synthetic store's is a text in the
message's `marks` list.

Absent, the policy has no owner scope and means what it means today.

## 2. Refusals

### At the file layer (`src/policy_file.rs`)

The object is as strict as every other. Each of these refuses the document with the existing
`FileDefect` for that mistake and the position of the mistake:

- `owner_scope` is not an object;
- a key in it is repeated;
- a member other than `kind` and `marker` is present;
- `kind` or `marker` is missing;
- `kind` or `marker` is not text.

A second `owner_scope` key at the top level is a repeated key, as for any member.

### At the policy layer (`Policy::new`)

Three defects join the 19 of spec 004's contract §4. Their numbers continue; their place in the
order of checks is stated below.

| # | Defect | Fixed name | When | Location |
| --- | --- | --- | --- | --- |
| 20 | `BadOwnerScopeKind` | `bad_owner_scope_kind` | `kind` is neither `container` nor `mark` | `OwnerScope` |
| 21 | `BadOwnerScopeMarker` | `bad_owner_scope_marker` | `marker` is empty, longer than 256 characters, or has a control character | `OwnerScope` |
| 22 | `BindingOutsideOwnerScope` | `binding_outside_owner_scope` | the kind is `container` and this binding's `mailbox` is not the marker, character for character | `Binding(i)` |

**Order.** Checks 1 to 4 first, as today. Then 20 and 21. Then every binding in order: 5 to 8,
then 22, for each. Then every rule, as today.

**Check 22 in words.** A policy whose owner scope is a container may bind only that container.
Two bindings in two accounts may both name it. A binding to any other mailbox name is refused,
including a name that differs only in case and the name of a mailbox nested inside the marker's.
A `mark` scope puts no condition on a binding. The reasons are in plan.md, design note 2.

### What a refusal does

As for every refused policy: at start, `sammy: policy refused: <defect> at <position>` and exit
status 65; at `reload`, the answer `locked`, and no policy is in force until a valid one is
installed. An engine given the error through `Engine::replace` is locked and denies every call
with zero provider calls.

## 3. What an error may say

The rule of spec 004's contract §5 holds for the new member: an error's text is the defect's
fixed name and its position, and nothing else. It never contains the marker's text or the kind's
text as written. `OwnerScope`, `Marker` and `Observed` print no text through `Debug`.

## 4. A change of scope is a change of policy

`Policy` equality includes the owner scope. So, by the rules `Engine::replace` already has:

| Offered | Result |
| --- | --- |
| the same document | `unchanged` |
| a document that differs only in `owner_scope`, at a higher `revision` | `installed`; everything decided before is void |
| the same, at the same or a lower `revision` | `locked`: no policy is in force |

To change, add or remove the owner scope, the owner raises `revision` and reloads.

## 5. What does not change

- The schema number, the six existing members, the 19 existing defects and their order.
- The `remote` member (spec 012): it has no scope of its own. The one `owner_scope` covers both
  lists of rules.
- `fixtures/policy/example-owner-policy.json` and its README table: unchanged, with no scope.

## 6. What the tests must hold (rows SP01 to SP09)

| Row | Holds |
| --- | --- |
| SP01 | The example document, and every policy fixture that exists at `b48ce70`, loads to a policy equal to the one built from the same draft with `owner_scope: None` |
| SP02 | A document with a `mark` scope and one with a `container` scope load; `owner_scope()` gives the kind and the marker as written |
| SP03 | Each file-layer mistake of §2 is refused with its defect and position |
| SP04 | An unknown kind (`"folder"`, `"Mark"`, `""`) is `bad_owner_scope_kind` at `OwnerScope` |
| SP05 | A marker that is empty, of 257 characters, or with a control character is `bad_owner_scope_marker`; one of 256 characters is accepted; a marker with surrounding spaces is kept as written |
| SP06 | A distinctive string used as the marker, as the kind and as an unknown member's key appears in no error text and in no `Debug` text of a policy, a scope, a permit, a pending approval, a grant or a dispatch |
| SP07 | Container scope: a binding to another mailbox is `binding_outside_owner_scope` at that binding's index; a name that differs only in case is refused; two bindings in two accounts to the marker's name load. Mark scope: bindings to different mailboxes load |
| SP08 | The order: a bad kind and a bad binding together report the kind; a bad binding target and a binding outside the scope together report the target; a binding outside the scope and a bad rule together report the binding. Each refused policy locks the engine, which then denies every call with zero provider calls |
| SP09 | Two policies that differ only in their owner scope are not equal; with the same scope they are |
