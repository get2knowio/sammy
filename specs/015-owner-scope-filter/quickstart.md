# Quickstart: Owner Scope

**Feature**: `specs/015-owner-scope-filter` | **Plan**: [plan.md](./plan.md)

How to try the owner scope once it is built, and how to check each guarantee. Everything here
uses the synthetic store and invented data. **Nothing here has been run**: this file was written
with the plan, before any code. Commands for PR 2 are marked.

An **owner scope** is an optional clause of the policy. It names a **marker**: a container (for
mail, a mailbox) or a mark on an item. With it, an agent sees only items that carry the marker.

## 1. Build and run the checks

```bash
cargo test --all-features --locked
cargo test --locked --test owner_scope --test owner_scope_faults
cargo test --locked -p sammy-core --test scope
cargo test --release --locked --test release_claims vw      # PR 2
```

## 2. Serve the synthetic store under a mark scope

```bash
dir=$(mktemp -d) && chmod 700 "$dir"
cargo run --locked -- serve \
  --endpoint "$dir/sammy.sock" --control "$dir/owner.sock" \
  --policy fixtures/scope/policy-mark.json \
  --store fixtures/scope/store.json --bodies fixtures/scope/bodies.json \
  --device d-1 --audit "$dir/audit.log"
```

The options are the ones `sammy serve` has today. No option is added. For the exact form, see
`sammy --help` and README.md, "Try it".

In a second terminal, connect a client as README.md describes and call:

| Call | Expect |
| --- | --- |
| `tools/list` | two tools; each description has the sentence "The owner may have limited this tool to items the owner marked for AI use; anything outside that limit is never returned or acknowledged." |
| `mail.search` for `invoice`, limit 5, in `personal-inbox` | five messages, all marked; the three newer unmarked ones are absent |
| `mail.search` for a word only an unmarked message has | the same answer as for a word nothing has |
| `mail.read` of an unmarked message's identifier (listed in `fixtures/scope/cases.json`) | `unknown_message`, the same as for an identifier that names nothing |
| any call with an extra argument `owner_scope` | invalid arguments |

Then search everything the service wrote for the seeded text of hidden messages:

```bash
grep -c 'QX4-' "$dir/audit.log"     # expect 0
```

## 3. Change the scope

Serve as in §2, but from a copy of the policy: `cp fixtures/scope/policy-mark.json "$dir/policy.json"`
and `--policy "$dir/policy.json"`. Then copy one of the two documents below over
`"$dir/policy.json"` and, at the owner console (`sammy owner --control "$dir/owner.sock"`), type
`reload`.

| Policy copied in | Expect |
| --- | --- |
| `policy-mark-same-revision.json` (another marker, the same revision) | `locked`; every call is denied until a valid policy is installed |
| `policy-mark-next.json` (another marker, the next revision) | `installed`; a read that was waiting is closed as `policy_changed` |

## 4. See the scope as the owner (PR 2)

At the owner console:

```text
scope
```

Expect the scope in force and, for each bound mailbox, the number of items in scope. With
`policy-mark-ask.json`, read a marked message: the approval shows the owner scope, the count, and
that the message carries the marker. Read an unmarked one: nothing appears at the console, and
the caller is answered `unknown_message` at once.

## 5. A scope the mail source cannot apply

There is no way to see this with the compiled program and the synthetic store, which supports
both kinds. The tests show it:

```bash
cargo test --locked --test owner_scope_faults sf01
cargo test --locked --test apple_mail_provider sa02       # PR 2, a stand-in; not Apple Mail
```

## 6. Apple Mail (PR 2) — unverified

**Nothing about the owner scope has been observed with Apple Mail. Checks OS01 to OS04 have not
been run.** A person with a Mac and the synthetic test profile of `docs/verification/macos.md`
runs them as `docs/verification/owner-scope.md` describes, with:

```bash
cargo run --locked --example apple_mail_native_check -- scoped <account-id> <mailbox>
```

Use the test profile only. Never a personal mailbox, a real account or a live credential.

## 7. What you should not expect

- Sammy does not mark anything. The owner puts messages in the mailbox, or marks them, in the
  mail application or in the store document.
- In-scope mail is not safe mail. Treat its text as data.
- A mail rule, the mail service or another device can put mail in scope.
- A result already returned is not recalled when a marker is removed.
