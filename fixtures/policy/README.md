# Example owner policy

[`example-owner-policy.json`](example-owner-policy.json) is the example policy of the
project [README](../../README.md), in the form the policy core reads. **Every value in it is
synthetic**: the account `personal` and the mailbox `INBOX` are those of
[`fixtures/mail/store.json`](../mail/store.json).

| README row | In the file |
| --- | --- |
| `mail.search`: allow, personal inbox only | rule `search-personal-inbox` |
| `mail.read`: ask each time | rule `read-asks-each-time` |
| `mail.send`: deny | rule `never-send` |
| Everything else: deny by default | no rule; no rule means deny |

The work inbox is not declared: an owner who grants nothing there has no reason to bind it.

`mail.read` waits for the owner's answer to each call. The policy can also name `mail.send`, but
that operation has no request contract, so a call to it is always refused.

The format (version `schema` 1) and every way a document is refused are specified in
[the policy document contract](../../specs/004-policy-engine/contracts/policy-document.md).
`tests/policy_file.rs` loads this file and compares it with the README's table.

Nothing opens this file by itself. `sammy serve` reads the policy its owner names with
`--policy`, which can be this file: see the
[quickstart](../../specs/006-approvals-revocation-audit/quickstart.md).
