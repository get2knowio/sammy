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
