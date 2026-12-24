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

The policy can name `mail.read` and `mail.send`, but neither has a request contract yet, so a
call to them is refused. In particular "ask" for `mail.read` cannot yet produce a pending
approval.

The format (version `schema` 1) and every way a document is refused are specified in
[the policy document contract](../../specs/004-policy-engine/contracts/policy-document.md).
`tests/policy_file.rs` loads this file and compares it with the README's table.

Nothing opens this file at run time. No program reads an owner's policy yet.
