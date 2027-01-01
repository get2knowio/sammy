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

## Rules for remote callers (`remote`, spec 012)

A policy document may have one more member, `remote`, with its own `rules`. They are the only
rules that decide for a caller of the service's remote endpoint. The example has none.

```json
"remote": {
  "rules": [
    { "id": "remote-read-asks", "operation": "mail.read", "effect": "ask" }
  ]
}
```

1. The remote profile is empty and denies everything until the owner writes a rule there.
2. A rule there may allow a read outright: message bodies then go to whoever presents that
   client's token, with nobody asked and nothing shown at the device.
3. A token does not expire unless the owner asks when adding the client
   (`client add <name> expires=<days>`), so with such a rule whoever holds it reads mail
   unattended until the client is revoked or the token expires. Revoking the client is how to
   stop it.
4. The safer rule is `ask`, which keeps the owner in the decision for each read.
5. The local rules never apply to a remote caller.

Nothing opens this file by itself. `sammy serve` reads the policy its owner names with
`--policy`, which can be this file: see the
[quickstart](../../specs/006-approvals-revocation-audit/quickstart.md).

## Owner scope (spec 015)

The example policy has no owner scope, so under it Sammy searches and reads every message of a
bound mailbox that the rules allow. Policies with an owner scope, over a synthetic store with
marked and unmarked messages, are in [`fixtures/scope/`](../scope/README.md).
