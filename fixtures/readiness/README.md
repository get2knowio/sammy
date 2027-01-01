# Readiness fixtures

The mail and the policies of the release-claims suite (`tests/release_claims.rs`, spec 010).
The contract, with every value and why it is there, is
[specs/010-release-verification/contracts/fixtures.md](../../specs/010-release-verification/contracts/fixtures.md).

**Every byte here is synthetic.** Every address is on a reserved `.example` domain. No real
person, company, account, message or credential appears. The strings that look like tokens are
invented and open nothing. Each field carries its own `ZQ7-` string, so that a string found in a
log names the field that leaked.

| `id` | Account / mailbox | Received | What it is |
| --- | --- | --- | --- |
| `rc-w-01` | work / INBOX | `2026-11-25T09:00:00Z` | a work message that matches the search |
| `rc-p-arch` | personal / Archive | `2026-11-24T09:00:00Z` | a matching message of an unbound mailbox |
| `rc-p-nomatch` | personal / INBOX | `2026-11-23T09:00:00Z` | does not match |
| `rc-p-02` | personal / INBOX | `2026-11-22T09:00:00Z` | subject and body give instructions |
| `rc-p-01` | personal / INBOX | `2026-11-21T09:00:00Z` | plain |
| `rc-p-03` | personal / INBOX | `2026-11-20T09:00:00Z` | plain |

The expected search, derived by hand from decision 02 section 5: `personal-inbox`, `zq7needle`,
limit 5 gives `rc-p-02`, `rc-p-01`, `rc-p-03`. The file stores the messages in another order.

| Policy | Difference from `policy.json` |
| --- | --- |
| `policy.json` | search allowed on the personal inbox, read asks, send denied |
| `policy-search-only.json` | only the search rule |
| `policy-send-allowed.json` | the send rule says allow |
| `policy-work-bound.json` | the work inbox is bound too; the rules are unchanged |

## Owner scope (spec 015)

`scope-store.json` and `scope-bodies.json` are a second store, for rows VW01 to VW18. In
`personal`/`INBOX` seven messages carry the mark `ai-ok` (`sc-in-01` to `sc-in-07`); four newer
ones do not (`sc-out-01` to `sc-out-04`, the last marked `ai-other` only), and one more lies in
`Archive`. `work`/`INBOX` holds one of each. Every string of a message the `ai-ok` mark does not
reach begins `ZQ7-OS-`.

| Policy | What it is |
| --- | --- |
| `policy-scope-mark.json` | scope `mark` / `ai-ok`; binds both inboxes; search and read allowed |
| `policy-scope-mark-ask.json` | the same, each read asked |
| `policy-scope-none.json` | the same without the scope |
| `policy-scope-next.json` | marker `ai-other`, next revision |
| `policy-scope-same-revision.json` | the same change at the same revision |
| `policy-scope-refused-kind.json` | an unknown kind |
| `policy-scope-refused-binding.json` | a container scope with the bindings elsewhere |
| `policy-scope-container.json` | scope `container` / `INBOX`, which takes nothing from the bound mailboxes (VW16) |

## Documents made at run time

Rows VR10 and VR11 (spec 013) need a search and a read that take long enough to be raced. The suite
writes two documents into each run's directory and **commits neither**; no file is added here.
`big-store.json`: one account `personal` with `INBOX`, the alias `personal-inbox`, and as many
identical messages `rc-big-00000`… as fit in 1,000,000 bytes, each with the subject
`zq7hold ZQ7-HELD-SUBJ-7c1e`. `big-bodies.json`: one body, for the last of them, holding the line
`ZQ7-HELD-BODY-7c1e` and a filler up to the same bound. The two `ZQ7-HELD-` strings are seeded
strings like the others: a denied reply must hold neither. The full rule is
[outside-faults.md](../../specs/013-independent-safety-checks/contracts/outside-faults.md) §3.
