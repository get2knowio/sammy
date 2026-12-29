# Contract: the remote profile

**Feature**: `specs/012-http-access` | **Spec**: FR-025 to FR-029, FR-072 | **Data**: [../data-model.md](../data-model.md) §5, §6

## 1. The document

One optional member at the top level, `remote`, an object with exactly one member, `rules`, a
list of rules in the existing form. Strict as the rest: a repeated key, an unknown member or a
wrong type refuses the document.

| Document | Local calls | Remote calls |
| --- | --- | --- |
| no `remote` (every document that exists today) | as today | all denied, `operation_not_granted` |
| `remote` with an empty list | as today | all denied |
| `remote` allows `mail.search` | as today | search allowed; read denied; `tools/list` shows search only |
| `remote` allows `mail.read` | as today | read served **without asking the owner** (FR-027) |
| `remote` asks for `mail.read` | as today | the owner is asked at the device |
| a local rule allows read, `remote` is silent | read as today | read denied |
| `remote` denies and allows the same operation | — | denied (deny first) |

(The reason is the one a local caller gets when no rule names the operation at all;
`no_matching_rule` is for a rule that names it for another mailbox. The first version of this
table named the second.)

## 2. The core

- A remote caller is decided by the remote list and by nothing of the local list; a local caller
  by the local list and by nothing of the remote list. The engine's match on the profile is
  exhaustive, so a third profile does not compile until its grants are written.
- The engine puts no ceiling on a remote rule that it does not put on a local one. `mail.send`
  stays denied for both, as today.
- Rule ids are unique across both lists; a repeat is `DuplicateRule`.
- The bounds stay: at most 256 rules in the two lists together.
- `revoke` leaves no policy in force for either profile. `reload` replaces both lists at once.

## 3. What the documents must say (FR-027a)

Five statements, each in the policy file's documentation, the README's HTTP section and
SECURITY.md: the remote profile is empty and denies everything until the owner writes a rule; a
rule there may allow a read outright; with such a rule and a token that does not expire (the
default; issue #116 added `expires=`), whoever holds the token reads mail unattended until the
client is revoked; the safer rule is `ask`; the
local rules never apply to a remote caller.

## 4. Rows

PR01 to PR07: the seven lines of the table, each with the provider's own count; PR08 a document
without `remote` gives byte-equal answers and records for local calls before and after this
feature; PR09 the strict refusals of the new member; PR10 a repeated id across lists; PR11
`revoke` and `reload` cover both; PR12 `tools/list` for a remote caller is exactly what its rules
permit, and a call to an unlisted tool is decided by the same rules (FR-028).
