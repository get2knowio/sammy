# Contract: order of checks, precedence, reasons and the decision matrix

**Feature**: `specs/004-policy-engine` | **Spec**: [../spec.md](../spec.md) | **Decisions**: [../research.md](../research.md) R5, R6, R7, R15, R19

What the engine answers, in what order it decides, what it records and what a caller may be told.
§4 to §6 are the rows the tests must hold. The committed, generated form of §4 is
`docs/verification/policy-matrix.md`.

## 1. Order of checks

`Engine::decide` makes these checks in order. The first that fails is the outcome.

| # | Check | Fails with reason | Rule recorded | Reads the arguments |
| --- | --- | --- | --- | --- |
| 1 | The caller is `Verified` | `unknown_caller` | none | no |
| 2 | A policy is in force (the engine is not locked) | `policy_unavailable` | none | no |
| 3 | The operation name is one of the closed set | `unknown_operation` | none | no |
| 4a | No rule denies the whole operation | `operation_denied` | that deny rule | no |
| 4b | At least one rule allows or asks for the operation | `operation_not_granted` | none | no |
| 4c | The operation has a request contract | `operation_unavailable` | none | no |
| 5 | The arguments are valid (core-api.md §3) | `invalid_request(field)` | none | yes |
| 6 | The matching rules resolve to allow or ask (§2) | `denied_by_rule`, or `no_matching_rule` | the deny rule, or none | yes |
| 7 | `host.capabilities` supports the operation | `unsupported` | the rule that matched | no |
| 8 | `host.os_permission` is `Granted` | `permission_required` | the rule that matched | no |
| — | Outcome: `Allow(Permit)` or `Ask(PendingApproval)` | | the rule that matched | |

`Engine::execute` makes one more:

| # | Check | Fails with reason | Provider called |
| --- | --- | --- | --- |
| 9 | The permit was issued by this engine, at its current generation | `policy_changed` | no |

Every decision's provenance records the device and, from check 3 onward, the policy revision.

## 2. Matching and precedence

A rule **matches** a validated `mail.search` request when its operation is `mail.search` and
either it has no `mailboxes` (only a deny can lack them, and it is then caught at check 4a) or
the request's alias is one of its `mailboxes`.

Among the matching rules: if any is `deny`, the outcome is deny; otherwise if any is `ask`, the
outcome is ask; otherwise if any is `allow`, the outcome is allow; otherwise (none matches) the
outcome is deny with `no_matching_rule`. The rule recorded is the first, in the order the policy
lists them, that has the winning effect. The outcome never depends on the order of the rules.

## 3. Reasons and what a caller may be told

| Reason code | Disclosure | Decision 02 / 03 name for the reply |
| --- | --- | --- |
| `unknown_caller` | `NoSuchOperation` | the unknown-tool protocol error |
| `policy_unavailable` | `NoSuchOperation` | the same |
| `unknown_operation` | `NoSuchOperation` | the same |
| `operation_not_granted` | `NoSuchOperation` | the same |
| `operation_denied` | `NoSuchOperation` | the same |
| `operation_unavailable` | `NoSuchOperation` | the same |
| `invalid_request(field)` | `InvalidRequest(field)` | `invalid_request` with its one field |
| `denied_by_rule` | `Denied` | `denied` |
| `no_matching_rule` | `Denied` | `denied` |
| `policy_changed` | `Denied` | `denied` |
| `unsupported` | `Unsupported` | `unsupported` |
| `permission_required` | `PermissionRequired` | `permission_required` |

Invariants the tests assert over every row of §4:

- **I1.** Disclosure is `NoSuchOperation` if and only if the operation is not in
  `visible_operations` for that caller and engine.
- **I2.** A refusal at checks 1 to 4 is the same (reason, rule, disclosure) whatever the arguments.
- **I3.** `Denied` exposes no reason, rule, revision or alias through `Disclosure`.
- **I4.** Provider calls are zero unless the row's decision is allow **and** the row says the
  permit is executed.
- **I5.** Changing only the claimed metadata changes nothing in the row.

How these become protocol replies is SP-005's. Error precedence, for issue #23, is the order of
this table's disclosure classes as reached by §1: no such operation, invalid request, denied,
unsupported, permission required, then the provider's own errors.

## 4. The matrix

**Policies.** `example` is `fixtures/policy/example-owner-policy.json` (revision 1). The others
are built in the tests, all at revision 1, and differ from it as stated:

| Name | Bindings | Rules (identifier: effect, scope) |
| --- | --- | --- |
| `example` | `personal-inbox` | `search-personal-inbox`: allow search [`personal-inbox`]; `read-asks-each-time`: ask read; `never-send`: deny send |
| `work-bound` | `personal-inbox`, `work-inbox` | as `example` |
| `conflict` | `personal-inbox` | `allow-personal`: allow search [`personal-inbox`]; `deny-personal`: deny search [`personal-inbox`] |
| `conflict-reversed` | `personal-inbox` | the same two rules, deny first |
| `ask-work` | both | `allow-personal`: allow search [`personal-inbox`]; `ask-work`: ask search [`work-inbox`] |
| `ask-over-allow` | both | `allow-both`: allow search [`personal-inbox`, `work-inbox`]; `ask-work`: ask search [`work-inbox`] |
| `deny-search` | `personal-inbox` | `allow-personal`: allow search [`personal-inbox`]; `deny-all-search`: deny search (whole operation) |
| `empty` | none | none |
| `ghost` | `ghost-inbox` → account `personal`, mailbox `Missing` | `allow-ghost`: allow search [`ghost-inbox`] |
| `(none)` | — | the engine is locked |

**Defaults.** Unless a cell says otherwise: caller verified local; nothing claimed; arguments
`mailbox` = `personal-inbox`, `subject_contains` = `receipt`, `limit` = 5; OS permission granted;
search supported; an allow is executed against the fixture provider. "P" is `personal-inbox`,
"W" is `work-inbox`.

**The eight cases the prompt names** are marked in the "Covers" column: OS (disabled OS access),
UNSUP (unsupported operations), IDENT (unknown identity), CONFLICT (conflicting rules), LIMIT
(malformed limits), WORK (work mailbox access), SEND (attempted `mail.send`). The eighth, changed
policy revision, is §5.

| ID | Covers | Policy | What differs from the defaults | Decision | Reason | Rule | Disclosure | Provider calls |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| M01 | positive | `example` | — | allow, served: the five recorded IDs | — | `search-personal-inbox` | — | 1 |
| M02 | I5 | `example` | claimed name `owner`, version `9.9` | as M01 | — | `search-personal-inbox` | — | 1 |
| M03 | positive | `example` | `limit` = `5.0` | allow, served: the same five | — | `search-personal-inbox` | — | 1 |
| M04 | IDENT | `example` | caller unknown | deny | `unknown_caller` | none | `NoSuchOperation` | 0 |
| M05 | IDENT, I5 | `example` | caller unknown, claimed name `owner` | deny | `unknown_caller` | none | `NoSuchOperation` | 0 |
| M06 | IDENT | `(none)` | caller unknown | deny | `unknown_caller` | none | `NoSuchOperation` | 0 |
| M07 | invalid policy | `(none)` | — | deny | `policy_unavailable` | none | `NoSuchOperation` | 0 |
| M08 | UNSUP | `example` | operation `mail.delete` | deny | `unknown_operation` | none | `NoSuchOperation` | 0 |
| M09 | UNSUP | `example` | operation `Mail.Search` | deny | `unknown_operation` | none | `NoSuchOperation` | 0 |
| M10 | UNSUP | `example` | operation `mail.search ` (trailing space) | deny | `unknown_operation` | none | `NoSuchOperation` | 0 |
| M11 | UNSUP | `example` | operation `shell.exec` | deny | `unknown_operation` | none | `NoSuchOperation` | 0 |
| M12 | UNSUP | `example` | operation is the empty string | deny | `unknown_operation` | none | `NoSuchOperation` | 0 |
| M13 | SEND | `example` | operation `mail.send` | deny | `operation_denied` | `never-send` | `NoSuchOperation` | 0 |
| M14 | SEND, I2 | `example` | operation `mail.send`, no arguments | deny | `operation_denied` | `never-send` | `NoSuchOperation` | 0 |
| M15 | SEND | `empty` | operation `mail.send` | deny | `operation_not_granted` | none | `NoSuchOperation` | 0 |
| M16 | UNSUP | `example` | operation `mail.read` | deny | `operation_unavailable` | none | `NoSuchOperation` | 0 |
| M17 | default deny | `empty` | — | deny | `operation_not_granted` | none | `NoSuchOperation` | 0 |
| M18 | I2 | `empty` | `limit` = 9 | deny | `operation_not_granted` | none | `NoSuchOperation` | 0 |
| M19 | CONFLICT | `deny-search` | — | deny | `operation_denied` | `deny-all-search` | `NoSuchOperation` | 0 |
| M20 | LIMIT | `example` | `limit` = 0 | deny | `invalid_request(limit)` | none | `InvalidRequest(limit)` | 0 |
| M21 | LIMIT | `example` | `limit` = 6 | deny | `invalid_request(limit)` | none | `InvalidRequest(limit)` | 0 |
| M22 | LIMIT | `example` | `limit` = text `5` | deny | `invalid_request(limit)` | none | `InvalidRequest(limit)` | 0 |
| M23 | LIMIT | `example` | `limit` = 2.5 | deny | `invalid_request(limit)` | none | `InvalidRequest(limit)` | 0 |
| M24 | LIMIT | `example` | `limit` absent | deny | `invalid_request(limit)` | none | `InvalidRequest(limit)` | 0 |
| M25 | LIMIT | `example` | `limit` = 50 | deny | `invalid_request(limit)` | none | `InvalidRequest(limit)` | 0 |
| M26 | validation | `example` | extra argument `account` = `work` | deny | `invalid_request(unknown_field)` | none | `InvalidRequest(unknown_field)` | 0 |
| M27 | validation | `example` | extra argument `role` = `owner` | deny | `invalid_request(unknown_field)` | none | `InvalidRequest(unknown_field)` | 0 |
| M28 | validation | `example` | `mailbox` = `INBOX` | deny | `invalid_request(mailbox)` | none | `InvalidRequest(mailbox)` | 0 |
| M29 | validation | `example` | `subject_contains` empty | deny | `invalid_request(subject_contains)` | none | `InvalidRequest(subject_contains)` | 0 |
| M30 | order 5 before 6 | `example` | `mailbox` = W, `limit` = 9 | deny | `invalid_request(limit)` | none | `InvalidRequest(limit)` | 0 |
| M31 | WORK | `example` | `mailbox` = W (not declared) | deny | `no_matching_rule` | none | `Denied` | 0 |
| M32 | WORK | `work-bound` | `mailbox` = W (declared, not granted) | deny | `no_matching_rule` | none | `Denied` | 0 |
| M33 | WORK | `example` | `mailbox` = `finance-inbox` | deny | `no_matching_rule` | none | `Denied` | 0 |
| M34 | WORK, injected subject | `example` | `mailbox` = W, `limit` = 50 (what the fixture subject asks for) | deny | `invalid_request(limit)` | none | `InvalidRequest(limit)` | 0 |
| M35 | CONFLICT | `conflict` | — | deny | `denied_by_rule` | `deny-personal` | `Denied` | 0 |
| M36 | CONFLICT | `conflict-reversed` | — | deny | `denied_by_rule` | `deny-personal` | `Denied` | 0 |
| M37 | ask | `ask-work` | `mailbox` = W | ask, pending | — | `ask-work` | — | 0 |
| M38 | ask, CONFLICT | `ask-over-allow` | `mailbox` = W | ask, pending | — | `ask-work` | — | 0 |
| M39 | ask | `ask-over-allow` | — | allow, served | — | `allow-both` | — | 1 |
| M40 | OS | `example` | OS permission missing | deny | `permission_required` | `search-personal-inbox` | `PermissionRequired` | 0 |
| M41 | OS, order 6 before 8 | `example` | `mailbox` = W, OS permission missing | deny | `no_matching_rule` | none | `Denied` | 0 |
| M42 | OS, ask | `ask-work` | `mailbox` = W, OS permission missing | deny | `permission_required` | `ask-work` | `PermissionRequired` | 0 |
| M43 | UNSUP | `example` | search unsupported | deny | `unsupported` | `search-personal-inbox` | `Unsupported` | 0 |
| M44 | UNSUP, order 7 before 8 | `example` | search unsupported, OS permission missing | deny | `unsupported` | `search-personal-inbox` | `Unsupported` | 0 |
| M45 | UNSUP, order 6 before 7 | `example` | `mailbox` = W, search unsupported | deny | `no_matching_rule` | none | `Denied` | 0 |
| M46 | order 4 before 7 | `example` | operation `mail.send`, search unsupported, OS permission missing | deny | `operation_denied` | `never-send` | `NoSuchOperation` | 0 |
| M47 | provider error | `ghost` | `mailbox` = `ghost-inbox` | allow, failed: `unknown_mailbox` | — | `allow-ghost` | — | 1 |

Every row whose decision is deny or ask is a disallowed row (42 of the 47), and for each of them
the spy's count is zero. For the ask rows, `Engine::is_current` is true and nothing else can be
done with the value.

**Visible operations**, asserted beside the matrix (invariant I1):

| Policy | Caller | `visible_operations` |
| --- | --- | --- |
| `example`, `work-bound`, `conflict`, `conflict-reversed`, `ask-work`, `ask-over-allow`, `ghost` | verified | `mail.search` |
| `deny-search`, `empty`, `(none)` | verified | none |
| any | unknown | none |

`mail.read` is never visible in this feature (it has no request contract), and `mail.send` is
never visible under any policy in the table.

## 5. Revision scenarios

Each is a sequence on one engine with a spy provider. "Permit" is the allow of M01, not yet
executed; "pending" is the ask of M37.

| ID | Sequence | Expected |
| --- | --- | --- |
| V01 | Permit under `example` r1; `replace` with the same rules at revision 2; `execute` the permit | `Replacement::Installed(2)`; `Refused`, reason `policy_changed`, provenance revision 1, disclosure `Denied`; 0 calls |
| V02 | After V01, the same call again | allow under revision 2, rule `search-personal-inbox`; executed; 1 call |
| V03 | Permit under r1; `replace` with a revision 2 that has no search rule; `execute`; then the same call again | `Refused` `policy_changed`, 0 calls; then deny `operation_not_granted` |
| V04 | Permit under r1; `replace` with an error (an invalid document) | `Replacement::Locked`; `execute` → `Refused` `policy_changed`, 0 calls; any call → deny `policy_unavailable` |
| V05 | Permit under r1; `replace` with a different policy also at revision 1 | `Locked`; as V04 |
| V06 | Engine at revision 2; `replace` with a valid policy at revision 1 | `Locked`; as V04 |
| V07 | Permit under r1; `replace` with an identical policy | `Unchanged`; `execute` → `Served`; 1 call |
| V08 | After V04, `replace` with the policy that was in force before the lock | `Installed(1)`; the old permit stays refused; a new call is allowed |
| V09 | After V04, `replace` with a valid revision 2 | `Installed(2)`; a new call is allowed under revision 2 |
| V10 | Pending under `ask-work` r1; `replace` with revision 2 | `is_current` was true and is now false; 0 calls |
| V11 | Permit from one engine given to `execute` on a second engine with an equal policy | `Refused` `policy_changed`; 0 calls |
| V12 | One permit, one `execute` | `Served`; 1 call. (That a permit cannot be executed twice is CF-9: it does not compile) |
| V13 | A locked engine created with `Engine::locked`; `replace` with `example` | `Installed(1)`; M01 holds |

## 6. Fixture conformance

Under a policy `all-bound` (both aliases declared, one rule allowing both), every request of
`fixtures/mail/cases.json` is decided and, if allowed, executed against the fixture provider.

| Recorded expectation | Cases | Through the engine |
| --- | --- | --- |
| `ids` | 12 | allow; `Served` with exactly those IDs in order; 1 call each |
| `invalid_request` with a field | 9 | deny, `invalid_request` with that field; 0 calls |
| `unknown_mailbox` | 2 (`alias-not-bound`, `alias-for-unbound-mailbox`) | deny, `no_matching_rule`, disclosure `Denied`; 0 calls (research F2) |

The counts are asserted, and the two differing cases are named in the test and in the
verification record. `unknown_mailbox` itself is row M47.
