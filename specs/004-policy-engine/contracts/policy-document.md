# Contract: the owner policy document

**Feature**: `specs/004-policy-engine` | **Spec**: [../spec.md](../spec.md) | **Decisions**: [../research.md](../research.md) R13, R14

The text form of an owner's policy, the example that ships with this feature, and every way a
document is refused. Format version: `schema` 1.

Two layers read a document, and each rejects its own kind of defect:

| Layer | Where | Input → output | Rejects |
| --- | --- | --- | --- |
| File | `sammy::policy_file` (root package) | text → `PolicyDraft` | what is wrong with the text as JSON of this shape |
| Policy | `sammy_core::policy::Policy::new` | `PolicyDraft` → `Policy` | what is wrong with the policy it describes |

`sammy::policy_file::load(text)` runs both and returns `Result<Policy, LoadError>`, where
`LoadError` is `File(FileError)` or `Policy(PolicyError)`. It takes a string. Nothing in this
feature opens a file at run time; where the document is stored is NI-4.

## 1. Shape

UTF-8 JSON, one object. Every object has exactly the members listed; `mailboxes` (in a rule) and
`note` are the only optional ones, and, since spec 012, `remote` (at the top level; §7).

```json
{
  "schema": 1,
  "revision": 1,
  "profile": "local",
  "mailboxes": [
    { "alias": "personal-inbox", "account": "personal", "mailbox": "INBOX" }
  ],
  "rules": [
    {
      "id": "search-personal-inbox",
      "operation": "mail.search",
      "effect": "allow",
      "mailboxes": ["personal-inbox"],
      "note": "Personal inbox only: search subjects, return up to five senders, subjects, dates and opaque message IDs."
    },
    {
      "id": "read-asks-each-time",
      "operation": "mail.read",
      "effect": "ask",
      "note": "Ask each time. Approval covers one message body."
    },
    {
      "id": "never-send",
      "operation": "mail.send",
      "effect": "deny",
      "note": "Even if the mail app supports sending."
    }
  ]
}
```

That document **is** the example owner policy, committed as
`fixtures/policy/example-owner-policy.json` with two-space indentation and a final newline. It
reproduces the README's table:

| README row | In the document |
| --- | --- |
| `mail.search`: Allow. Personal inbox only | rule `search-personal-inbox` |
| `mail.read`: Ask each time | rule `read-asks-each-time` |
| `mail.send`: Deny | rule `never-send` |
| Everything else: Deny by default | no rule; nothing else is a known operation, and no rule means deny |

The account `personal` and mailbox `INBOX` are those of `fixtures/mail/store.json` for the alias
`personal-inbox`. The work inbox is not declared: an owner who grants nothing there has no reason
to bind it.

| Member | Type | Meaning |
| --- | --- | --- |
| `schema` | whole number | Format version. Must be 1 |
| `revision` | whole number ≥ 1 | The owner advances it with every change |
| `profile` | text | Which callers the policy applies to. Must be `local` |
| `mailboxes` | list | The owner's alias bindings; may be empty |
| `mailboxes[].alias` | text | Alias grammar of decision 02; unique |
| `mailboxes[].account`, `.mailbox` | text | Opaque to the engine, 1 to 256 characters, no control characters. Handed to providers |
| `rules` | list | May be empty: then every call is denied |
| `rules[].id` | text | Alias grammar, 1 to 64 characters; unique |
| `rules[].operation` | text | `mail.search`, `mail.read` or `mail.send` |
| `rules[].effect` | text | `allow`, `ask` or `deny` |
| `rules[].mailboxes` | list of text | Declared aliases the rule covers. Required, non-empty and without repeats for `allow` and `ask` on `mail.search`; optional for `deny` on `mail.search` (absent means the whole operation); not permitted on `mail.read` and `mail.send` |
| `rules[].note` | text | The owner's comment. At most 256 characters, no control characters. Never used in a decision |

Whole numbers must be written as JSON integers: `1.0`, `1e0`, `-1` and `"1"` are the wrong type.
Bounds: the text is at most 1 MiB; at most 64 bindings and 256 rules.

## 2. Reading rules

- The file layer parses the text into a tree that keeps **every** member of every object, in
  order, and then walks it. It does not use a map that keeps one value per key.
- A key that appears twice in any object makes the document invalid. Neither value is used.
- A key the table above does not list for that object makes the document invalid.
- Nothing is defaulted except the two optional members. A missing `revision` is an error, not 0.
- Nothing is trimmed, case-folded or normalized.
- Text after the JSON value, a byte-order mark and nesting beyond the parser's limit are "not
  well formed".

## 3. File-layer errors

```rust
pub struct FileError { pub defect: FileDefect, pub at: Position }
pub enum FileDefect { TooLarge, NotWellFormed, DuplicateKey, UnknownField, MissingField, WrongType, UnsupportedSchema }
pub enum Position { Text { line: usize, column: usize }, Path(String), Whole }
```

| Defect | When | Position |
| --- | --- | --- |
| `TooLarge` | The text is longer than 1 MiB (checked before parsing) | `Whole` |
| `NotWellFormed` | The text is not one JSON value | `Text`, from the parser |
| `DuplicateKey` | An object repeats a key | `Path` of the object |
| `UnknownField` | An object has a key this format does not define | `Path` of the object |
| `MissingField` | A required member is absent | `Path` of the missing member |
| `WrongType` | A member has the wrong JSON type, or the document is not an object | `Path` of the member |
| `UnsupportedSchema` | `schema` is a whole number other than 1 | `Path("/schema")` |

A path is built **only** from this format's member names and list indexes, for example
`/rules/2/effect` or `/mailboxes/0`. It never contains a key or a value read from the document,
so an unknown or repeated key is reported by the object that holds it, not by its name. The
parser's own message text is never included. Checks are made in document order, depth first, and
within one object in the order: duplicate key, unknown field, then each defined member in the
order of §1 (missing, then wrong type). The first defect found is the error.

## 4. Policy-layer errors

```rust
pub struct PolicyError { pub defect: PolicyDefect, pub at: Location }
pub enum Location { Document, Binding(usize), Rule(usize) }
```

Checked in this order; the first defect found is the error.

| # | Defect | When | Location |
| --- | --- | --- | --- |
| 1 | `RevisionZero` | `revision` is 0 | `Document` |
| 2 | `UnknownProfile` | `profile` is not `local` | `Document` |
| 3 | `TooManyBindings` | more than 64 bindings | `Document` |
| 4 | `TooManyRules` | more than 256 rules | `Document` |
| 5 | `BadAlias` | a binding's alias is not an alias | `Binding(i)` |
| 6 | `BadBindingTarget` | account or mailbox is empty, longer than 256 characters or has a control character | `Binding(i)` |
| 7 | `DuplicateAlias` | an alias is declared twice | `Binding(i)`, the later one |
| 8 | `DuplicateTarget` | two aliases have the same account and mailbox, character for character | `Binding(i)`, the later one |
| 9 | `BadRuleId` | a rule's identifier is not well formed | `Rule(i)` |
| 10 | `DuplicateRuleId` | two rules share an identifier | `Rule(i)`, the later one |
| 11 | `UnknownOperation` | the operation is not one of the three | `Rule(i)` |
| 12 | `UnknownEffect` | the effect is not one of the three | `Rule(i)` |
| 13 | `ScopeRequired` | `allow` or `ask` on `mail.search` without `mailboxes` | `Rule(i)` |
| 14 | `ScopeNotApplicable` | `mailboxes` on `mail.read` or `mail.send` | `Rule(i)` |
| 15 | `EmptyScope` | `mailboxes` is an empty list | `Rule(i)` |
| 16 | `BadScopeAlias` | an entry of `mailboxes` is not an alias | `Rule(i)` |
| 17 | `DuplicateScopeAlias` | an entry of `mailboxes` repeats | `Rule(i)` |
| 18 | `UndeclaredAlias` | an entry of `mailboxes` is not a declared alias | `Rule(i)` |
| 19 | `BadNote` | the note is longer than 256 characters or has a control character | `Rule(i)` |

Checks 1 to 4 are made first; then every binding in order (5 to 8 for each); then every rule in
order (9 to 19 for each). `DuplicateTarget` exists because rules match by alias: an allow for a
second alias would escape a deny written for the first. It stands until issue #25 is decided. Overlapping rules with different effects are **valid**: the precedence
rule decides between them. A policy with no rule is valid and denies everything.

## 5. What an error may say

`FileError`, `PolicyError` and `LoadError` implement `Display` and `Debug`. Their text contains
the defect's fixed name and its position or location, and nothing else: no member value, no key
read from the document, no alias, identifier, note, account or mailbox text. A policy path that
was pointed at the wrong file must not put that file's content into a log.

## 6. What the tests must hold

- The example document loads, and the resulting policy equals the README table (§1).
- Every `FileDefect` and every `PolicyDefect` has at least one case, built by changing the example
  document or its draft, with the expected defect **and** position or location.
- Duplicate keys are rejected at each object level: the document, a binding, a rule.
- The order of checks is shown for at least three pairs of simultaneous defects.
- A marker string placed in an unknown key, a repeated key, a value of the wrong type, an alias, a
  rule identifier, a note, an account and a mailbox appears in no error text.
- An engine given the error of each rejected document, through `Engine::replace`, is locked and
  denies every call with zero provider calls.

## 7. The `remote` member (added by spec 012)

*Changed by spec 012.* One optional member at the top level, `remote`: an object with exactly
one member, `rules`, a list of rules in the form of §1. It is as strict as the rest: a repeated
key, an unknown member or a wrong type refuses the document. A rule identifier is used once
across both lists, and the two lists together hold at most 256 rules. The position of a policy
defect in a rule counts the rules of `rules` first and then those of `remote`.

These rules alone decide for a caller of the service's remote endpoint:

1. The remote profile is empty and denies everything until the owner writes a rule there.
2. A rule there may allow a read outright.
3. With such a rule and a token that does not expire, whoever holds the token reads mail
   unattended until the client is revoked.
4. The safer rule is `ask`.
5. The local rules never apply to a remote caller.

See `specs/012-http-access/contracts/policy-remote-profile.md`.

## 8. The `owner_scope` member (added by spec 015)

**Changed by spec 015** ([`specs/015-owner-scope-filter`](../../015-owner-scope-filter/spec.md)):
a document may have one more member at the top level, `owner_scope`: an object with exactly
`kind` (`container` or `mark`) and `marker`. With it, an agent sees only messages that carry the
marker when Sammy fetches them; without it the document means what it meant before. It is as
strict as the rest of the document, it adds three policy-layer defects (20 to 22) and one
position, `the owner scope`, and it covers the rules of `rules` and of `remote` alike. The
schema number stays 1.

The member, its refusals, the order of the checks and what a change of it does are in
[`specs/015-owner-scope-filter/contracts/policy-owner-scope.md`](../../015-owner-scope-filter/contracts/policy-owner-scope.md);
how it is enforced is in
[`enforcement.md`](../../015-owner-scope-filter/contracts/enforcement.md) of the same directory.
