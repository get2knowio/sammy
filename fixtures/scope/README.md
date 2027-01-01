# Owner scope fixtures (spec 015)

Synthetic. Every person, address and subject here was invented for Sammy's tests, and every
address is on a reserved `.example` domain. No personal mail, no real account.

| File | What it is for |
| --- | --- |
| `store.json` | the synthetic store: two accounts, three mailboxes, messages with and without marks |
| `bodies.json` | a body for every message of the store |
| `policy-mark.json` | scope `mark` / `ai-ok`; search and read allowed |
| `policy-mark-ask.json` | the same with each read asked |
| `policy-container.json` | scope `container` / `AI`; binds `personal-ai` |
| `policy-none.json` | `policy-mark.json` without the scope, same revision |
| `policy-mark-next.json` | `policy-mark.json` with marker `ai-other`, next revision |
| `policy-mark-same-revision.json` | the same change at the same revision |
| `refused/` | one document for each way a policy with an owner scope is refused |
| `cases.json`, `read-cases.json` | each case: the policy, the call and the expected answer |

## Distinctive strings

A message the `ai-ok` mark does not reach in a bound mailbox carries `QX4-<field>-<n>` in its
sender name, sender address, subject and body, and its identifier is listed in
`cases.json` (`out_of_scope_ids`). No other message, policy, alias or rule contains `QX4-`. A
test that finds `QX4-` on any surface under `policy-mark.json` has found a leak.
(`fixtures/readiness/` uses `ZQ7-`.)

`policy-mark-next.json` puts `out-01` and `w-hid-02` in scope: no case file uses it.
