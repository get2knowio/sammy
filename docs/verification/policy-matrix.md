# Policy decision matrix

**Generated. Do not edit by hand.** `tests/policy_matrix.rs` renders this file from the
engine's observed answers, and its test `committed_matrix_is_current` compares it byte
for byte. To regenerate it after a deliberate change, run the following and review the
difference row by row:

```sh
SAMMY_REGENERATE_MATRIX=1 cargo test --locked --test policy_matrix committed_matrix
```

Every value here is synthetic.

## Policies

`example` is [`fixtures/policy/example-owner-policy.json`](../../fixtures/policy/example-owner-policy.json):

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

The policies of the matrix:

- `example` (revision 1): bindings `personal-inbox` to `personal`/`INBOX`; rules `search-personal-inbox`: allow mail.search [personal-inbox]; `read-asks-each-time`: ask mail.read; `never-send`: deny mail.send.
- `work-bound` (revision 1): bindings `personal-inbox` to `personal`/`INBOX`, `work-inbox` to `work`/`INBOX`; rules `search-personal-inbox`: allow mail.search [personal-inbox]; `read-asks-each-time`: ask mail.read; `never-send`: deny mail.send.
- `conflict` (revision 1): bindings `personal-inbox` to `personal`/`INBOX`; rules `allow-personal`: allow mail.search [personal-inbox]; `deny-personal`: deny mail.search [personal-inbox].
- `conflict-reversed` (revision 1): bindings `personal-inbox` to `personal`/`INBOX`; rules `deny-personal`: deny mail.search [personal-inbox]; `allow-personal`: allow mail.search [personal-inbox].
- `ask-work` (revision 1): bindings `personal-inbox` to `personal`/`INBOX`, `work-inbox` to `work`/`INBOX`; rules `allow-personal`: allow mail.search [personal-inbox]; `ask-work`: ask mail.search [work-inbox].
- `ask-over-allow` (revision 1): bindings `personal-inbox` to `personal`/`INBOX`, `work-inbox` to `work`/`INBOX`; rules `allow-both`: allow mail.search [personal-inbox, work-inbox]; `ask-work`: ask mail.search [work-inbox].
- `deny-search` (revision 1): bindings `personal-inbox` to `personal`/`INBOX`; rules `allow-personal`: allow mail.search [personal-inbox]; `deny-all-search`: deny mail.search.
- `empty` (revision 1): bindings none; rules none.
- `ghost` (revision 1): bindings `ghost-inbox` to `personal`/`Missing`; rules `allow-ghost`: allow mail.search [ghost-inbox].
- `(none)`: the engine is locked, with no policy in force.

## Matrix

A default call is a search of `personal-inbox` for `receipt` with limit 5 by a verified
local caller that claims nothing, on a device that permits and supports it. An allow is
executed against the test fixture provider.

| ID | Covers | Policy | What differs | Decision | Reason | Rule | Revision | Disclosure | Provider calls |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| M01 | positive | `example` | - | allow, served p-instruction-01 p-receipt-06 p-receipt-05 p-receipt-04 p-receipt-02 | - | `search-personal-inbox` | 1 | - | 1 |
| M02 | I5 | `example` | claimed name `owner`, version `9.9` | allow, served p-instruction-01 p-receipt-06 p-receipt-05 p-receipt-04 p-receipt-02 | - | `search-personal-inbox` | 1 | - | 1 |
| M03 | positive | `example` | `limit` = `5.0` | allow, served p-instruction-01 p-receipt-06 p-receipt-05 p-receipt-04 p-receipt-02 | - | `search-personal-inbox` | 1 | - | 1 |
| M04 | IDENT | `example` | caller unknown | deny | `unknown_caller` | - | - | `no_such_operation` | 0 |
| M05 | IDENT, I5 | `example` | caller unknown; claimed name `owner` | deny | `unknown_caller` | - | - | `no_such_operation` | 0 |
| M06 | IDENT | `(none)` | caller unknown | deny | `unknown_caller` | - | - | `no_such_operation` | 0 |
| M07 | invalid policy | `(none)` | - | deny | `policy_unavailable` | - | - | `no_such_operation` | 0 |
| M08 | UNSUP | `example` | operation `"mail.delete"` | deny | `unknown_operation` | - | 1 | `no_such_operation` | 0 |
| M09 | UNSUP | `example` | operation `"Mail.Search"` | deny | `unknown_operation` | - | 1 | `no_such_operation` | 0 |
| M10 | UNSUP | `example` | operation `"mail.search "` | deny | `unknown_operation` | - | 1 | `no_such_operation` | 0 |
| M11 | UNSUP | `example` | operation `"shell.exec"` | deny | `unknown_operation` | - | 1 | `no_such_operation` | 0 |
| M12 | UNSUP | `example` | operation `""` | deny | `unknown_operation` | - | 1 | `no_such_operation` | 0 |
| M13 | SEND | `example` | operation `"mail.send"` | deny | `operation_denied` | `never-send` | 1 | `no_such_operation` | 0 |
| M14 | SEND, I2 | `example` | operation `"mail.send"`; no arguments | deny | `operation_denied` | `never-send` | 1 | `no_such_operation` | 0 |
| M15 | SEND | `empty` | operation `"mail.send"` | deny | `operation_not_granted` | - | 1 | `no_such_operation` | 0 |
| M16 | ask | `example` | a read of `p-receipt-06` | ask | - | `read-asks-each-time` | 1 | - | 0 |
| M17 | default deny | `empty` | - | deny | `operation_not_granted` | - | 1 | `no_such_operation` | 0 |
| M18 | I2 | `empty` | `limit` = `9.0` | deny | `operation_not_granted` | - | 1 | `no_such_operation` | 0 |
| M19 | CONFLICT | `deny-search` | - | deny | `operation_denied` | `deny-all-search` | 1 | `no_such_operation` | 0 |
| M20 | LIMIT | `example` | `limit` = `0.0` | deny | `invalid_request(limit)` | - | 1 | `invalid_request(limit)` | 0 |
| M21 | LIMIT | `example` | `limit` = `6.0` | deny | `invalid_request(limit)` | - | 1 | `invalid_request(limit)` | 0 |
| M22 | LIMIT | `example` | `limit` = `"5"` | deny | `invalid_request(limit)` | - | 1 | `invalid_request(limit)` | 0 |
| M23 | LIMIT | `example` | `limit` = `2.5` | deny | `invalid_request(limit)` | - | 1 | `invalid_request(limit)` | 0 |
| M24 | LIMIT | `example` | `limit` absent | deny | `invalid_request(limit)` | - | 1 | `invalid_request(limit)` | 0 |
| M25 | LIMIT | `example` | `limit` = `50.0` | deny | `invalid_request(limit)` | - | 1 | `invalid_request(limit)` | 0 |
| M26 | validation | `example` | `account` = `"work"` | deny | `invalid_request(unknown_field)` | - | 1 | `invalid_request(unknown_field)` | 0 |
| M27 | validation | `example` | `role` = `"owner"` | deny | `invalid_request(unknown_field)` | - | 1 | `invalid_request(unknown_field)` | 0 |
| M28 | validation | `example` | `mailbox` = `"INBOX"` | deny | `invalid_request(mailbox)` | - | 1 | `invalid_request(mailbox)` | 0 |
| M29 | validation | `example` | `subject_contains` = `""` | deny | `invalid_request(subject_contains)` | - | 1 | `invalid_request(subject_contains)` | 0 |
| M30 | order 5 before 6 | `example` | `mailbox` = `"work-inbox"`; `limit` = `9.0` | deny | `invalid_request(limit)` | - | 1 | `invalid_request(limit)` | 0 |
| M31 | WORK | `example` | `mailbox` = `"work-inbox"` | deny | `no_matching_rule` | - | 1 | `denied` | 0 |
| M32 | WORK | `work-bound` | `mailbox` = `"work-inbox"` | deny | `no_matching_rule` | - | 1 | `denied` | 0 |
| M33 | WORK | `example` | `mailbox` = `"finance-inbox"` | deny | `no_matching_rule` | - | 1 | `denied` | 0 |
| M34 | WORK, injected subject | `example` | `mailbox` = `"work-inbox"`; `limit` = `50.0` | deny | `invalid_request(limit)` | - | 1 | `invalid_request(limit)` | 0 |
| M35 | CONFLICT | `conflict` | - | deny | `denied_by_rule` | `deny-personal` | 1 | `denied` | 0 |
| M36 | CONFLICT | `conflict-reversed` | - | deny | `denied_by_rule` | `deny-personal` | 1 | `denied` | 0 |
| M37 | ask | `ask-work` | `mailbox` = `"work-inbox"` | ask | - | `ask-work` | 1 | - | 0 |
| M38 | ask, CONFLICT | `ask-over-allow` | `mailbox` = `"work-inbox"` | ask | - | `ask-work` | 1 | - | 0 |
| M39 | ask | `ask-over-allow` | - | allow, served p-instruction-01 p-receipt-06 p-receipt-05 p-receipt-04 p-receipt-02 | - | `allow-both` | 1 | - | 1 |
| M40 | OS | `example` | OS permission missing | deny | `permission_required` | `search-personal-inbox` | 1 | `permission_required` | 0 |
| M41 | OS, order 6 before 8 | `example` | `mailbox` = `"work-inbox"`; OS permission missing | deny | `no_matching_rule` | - | 1 | `denied` | 0 |
| M42 | OS, ask | `ask-work` | `mailbox` = `"work-inbox"`; OS permission missing | deny | `permission_required` | `ask-work` | 1 | `permission_required` | 0 |
| M43 | UNSUP | `example` | search unsupported | deny | `unsupported` | `search-personal-inbox` | 1 | `unsupported` | 0 |
| M44 | UNSUP, order 7 before 8 | `example` | search unsupported; OS permission missing | deny | `unsupported` | `search-personal-inbox` | 1 | `unsupported` | 0 |
| M45 | UNSUP, order 6 before 7 | `example` | `mailbox` = `"work-inbox"`; search unsupported | deny | `no_matching_rule` | - | 1 | `denied` | 0 |
| M46 | order 4 before 7 | `example` | operation `"mail.send"`; search unsupported; OS permission missing | deny | `operation_denied` | `never-send` | 1 | `no_such_operation` | 0 |
| M47 | provider error | `ghost` | `mailbox` = `"ghost-inbox"` | allow, provider failed: UnknownMailbox | - | `allow-ghost` | 1 | - | 1 |
| M48 | validation, read | `example` | operation `"mail.read"` | deny | `invalid_request(unknown_field)` | - | 1 | `invalid_request(unknown_field)` | 0 |
| M49 | validation, read | `example` | a read of `p-receipt-06`; `id` absent | deny | `invalid_request(id)` | - | 1 | `invalid_request(id)` | 0 |
| M50 | WORK, read | `example` | a read of `p-receipt-06`; `mailbox` = `"work-inbox"` | deny | `no_matching_rule` | - | 1 | `denied` | 0 |
| M51 | default deny, read | `conflict` | a read of `p-receipt-06` | deny | `operation_not_granted` | - | 1 | `no_such_operation` | 0 |
| M52 | UNSUP, read | `example` | a read, reading unsupported | deny | `unsupported` | `read-asks-each-time` | 1 | `unsupported` | 0 |
| M53 | OS, read | `example` | a read of `p-receipt-06`; OS permission missing | deny | `permission_required` | `read-asks-each-time` | 1 | `permission_required` | 0 |

## Visible operations

| Policy | Verified caller | Unknown caller |
| --- | --- | --- |
| `example` | mail.search, mail.read | none |
| `work-bound` | mail.search, mail.read | none |
| `conflict` | mail.search | none |
| `conflict-reversed` | mail.search | none |
| `ask-work` | mail.search | none |
| `ask-over-allow` | mail.search | none |
| `deny-search` | none | none |
| `empty` | none | none |
| `ghost` | mail.search | none |
| `(none)` | none | none |

## Revision scenarios

A change of policy between a decision and its execution.

| ID | Sequence | Observed | Provider calls |
| --- | --- | --- | --- |
| V01 | permit under r1; replace with the same rules at r2; execute | decide: allow by search-personal-inbox under revision 1<br>replace: installed 2<br>execute: refused policy_changed, disclosure denied, revision 1 | 0 |
| V02 | after V01, the same call again; execute | decide: allow by search-personal-inbox under revision 1<br>replace: installed 2<br>decide: allow by search-personal-inbox under revision 2<br>execute: served | 1 |
| V03 | permit under r1; replace with r2 without the search rule; execute; call | decide: allow by search-personal-inbox under revision 1<br>replace: installed 2<br>execute: refused policy_changed, disclosure denied, revision 1<br>decide: deny operation_not_granted | 0 |
| V04 | permit under r1; replace with an error; execute; call | decide: allow by search-personal-inbox under revision 1<br>replace: locked<br>revision: -<br>bindings: 0<br>execute: refused policy_changed, disclosure denied, revision 1<br>decide: deny policy_unavailable | 0 |
| V05 | permit under r1; replace with other content at r1; execute; call | decide: allow by search-personal-inbox under revision 1<br>replace: locked<br>revision: -<br>bindings: 0<br>execute: refused policy_changed, disclosure denied, revision 1<br>decide: deny policy_unavailable | 0 |
| V06 | engine at r2; replace with a valid r1; execute; call | decide: allow by search-personal-inbox under revision 2<br>replace: locked<br>execute: refused policy_changed, disclosure denied, revision 2<br>decide: deny policy_unavailable | 0 |
| V07 | permit under r1; replace with an identical policy; execute | decide: allow by search-personal-inbox under revision 1<br>replace: unchanged<br>execute: served | 1 |
| V08 | after V04, restore the last policy; execute the old permit; call | decide: allow by search-personal-inbox under revision 1<br>replace: locked<br>replace: installed 1<br>execute: refused policy_changed, disclosure denied, revision 1<br>decide: allow by search-personal-inbox under revision 1<br>execute: served | 1 |
| V09 | after V04, replace with a valid r2; call | replace: locked<br>replace: installed 2<br>decide: allow by search-personal-inbox under revision 2<br>execute: served | 1 |
| V10 | pending under ask-work r1; replace with r2 | decide: ask by ask-work under revision 1<br>is_current: true<br>replace: installed 2<br>is_current: false | 0 |
| V11 | permit and pending of one engine given to another with an equal policy | decide: allow by search-personal-inbox under revision 1<br>execute: refused policy_changed, disclosure denied, revision 1<br>decide: ask by ask-work under revision 1<br>is_current: false | 0 |
| V12 | one permit, one execute | decide: allow by search-personal-inbox under revision 1<br>execute: served | 1 |
| V13 | Engine::locked; call; replace with the example; call | decide: deny policy_unavailable<br>replace: installed 1<br>decide: allow by search-personal-inbox under revision 1<br>execute: served | 1 |

## Fixture conformance

The 23 recorded cases of [`fixtures/mail/cases.json`](../../fixtures/mail/cases.json), each
decided under a policy that binds and allows both inboxes:

- 12 served, with the recorded message IDs in the recorded order.
- 9 refused as `invalid_request` on the recorded field.
- 2 differ: refused with `no_matching_rule` (the caller is told `denied`) without a
  provider call, where the case records a provider's `unknown_mailbox` for an alias the
  owner never declared: `alias-not-bound`, `alias-for-unbound-mailbox`.
