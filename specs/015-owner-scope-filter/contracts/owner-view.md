# Contract: what the owner sees

**Feature**: `specs/015-owner-scope-filter` | **Amends**: `specs/006-approvals-revocation-audit/contracts/owner-interface.md` §5 and §6 | **Built in**: PR 2

The owner must be able to see which owner scope is in force and how much it holds: at the
console, and in each approval. This document says what is shown, where the numbers come from,
what they cost, and why a caller learns nothing from them.

## 1. A word at the owner's endpoint: `scope`

The owner's side gains one word, `scope`, with no argument. It joins `list`, `approve`, `deny`,
`revoke`, `reload` and the `client` words. It reads; it changes nothing.

The service answers with zero or more `mailbox` lines and one closing line. Each is one JSON
object with exactly the members shown; a member that does not apply is `null`.

| Line | When |
| --- | --- |
| `{"mailbox":{"alias":<alias>,"account":<text>,"mailbox":<text>,"count":<n or null>,"why":<reason or null>}}` | once per binding, in the policy's order, only when a scope is in force |
| `{"ok":"scope","revision":<n or null>,"kind":<kind or null>,"marker":<text or null>,"mailboxes":<n>}` | last |

- No policy in force: `revision`, `kind` and `marker` are `null`, `mailboxes` is 0, and there is
  no `mailbox` line.
- A policy with no owner scope: `revision` is set, `kind` and `marker` are `null`, `mailboxes` is
  0, and there is no `mailbox` line. **No provider call is made.**
- A policy with an owner scope: one `mailbox` line per binding. `count` is the number of in-scope
  items the provider counted in that mailbox at that moment. When it is `null`, `why` is one of
  the fixed words below.

| `why` | Meaning |
| --- | --- |
| `unsupported` | the provider cannot apply this kind of marker, or cannot count |
| `unavailable` | the provider failed, is busy with another call, the mailbox is missing, or it is larger than the provider's bound |
| `not_counted` | the budget of §3 ran out before this mailbox |

`why` never carries text from the provider or from mail.

## 2. In each approval

The `pending` object gains three members. It then has exactly 22.

| Member | Content | Source |
| --- | --- | --- |
| `scope_kind` | `container`, `mark` or `null` | the owner's policy |
| `scope_marker` | the marker's text or `null` | the owner's policy |
| `scope_count` | the number of in-scope items in the mailbox this request names; `null` when there is no scope or the count could not be made | the provider, for the owner |

With no owner scope all three are `null` and no count is made.

## 3. Where a count comes from, and what it costs

- **Source.** A new provider method, `count`. It can be called only with a `ForOwner` value. The
  engine makes that value in two places: `Engine::census` (one per binding, for the `scope`
  word) and `PendingApproval::count` (for the binding a waiting request names). A caller's
  request never produces one.
- **Meaning.** The number of items in that bound mailbox that are in scope at the moment of the
  call. It is the provider's count. The core cannot check it, and the display calls it a count
  "by the mail source".
- **Bounds.** A policy has at most 64 bindings, so `scope` makes at most 64 calls. The service
  stops starting new counts 30 seconds after the word arrived and reports the rest as
  `not_counted`. One count is bounded by the provider's own limits.
- **Cost by provider.**

| Provider | One count costs | Unavailable when |
| --- | --- | --- |
| synthetic store | one pass over the stored messages | never |
| Apple Mail (container) | one run of the fixed search script for that mailbox: the same cost as one search, up to the script's 30-second limit | the mailbox holds more than 5,000 messages, is missing or ambiguous, Mail does not answer, consent is missing, or Mail is busy with another search or count |
| classic Outlook | nothing: `unsupported` | always |

  The Apple Mail figures are read in code and **unverified**: no run against Mail has been
  observed.
- **No waiting behind callers.** Mail is asked one thing at a time. A count does not wait for its
  turn: if Mail is busy it is unavailable at once. Otherwise searches that callers queue could
  hold the owner's endpoint without limit, and the bound above would be no bound.
- **While it runs.** The word `scope` holds the owner's endpoint for as long as it takes, as a
  `reload` does: with Apple Mail up to about 60 seconds, the 30 of the budget and the 30 of the
  last count. Until it is answered no other word is acted on, `revoke` included, and no new
  request is shown. `sammy owner` waits up to 90 seconds for the answer after `quit` or the end of
  its input. An approval's count is made once, when the request starts waiting; `list` repeats the
  number it has and does not count again.

## 4. Why a caller learns nothing

1. A count is written only to the owner's endpoint, which is separate from MCP and needs the
   owner's key. No MCP answer, tool description, audit record or diagnostic holds one.
2. An approval's count is made only **after** the preview succeeded. A read of an out-of-scope
   or unknown identifier fails at the preview and is answered at once, with no count. So what
   such a caller sees, and when, is what it is today.
3. A failed count changes nothing for the caller: the owner is asked all the same, with
   `scope_count` `null`.
4. For a read that does wait, the count runs before the owner is asked, and the caller is
   already waiting for the owner. The caller sees one wait, longer by the count. The time limit
   for the owner's answer starts after the count, so the length of a refusal or a timeout
   reflects how long the count took and, with Apple Mail, how many messages the marker's mailbox
   holds. No claim is made about timing ([enforcement.md](./enforcement.md) §5.7).
5. With no owner scope no count is ever made, so nothing changes at all.
6. `scope` sent as an MCP method or called as a tool is refused like `approve` and `reload`
   (row VA08 gains the word).
7. No audit record is written for the `scope` word or for a count, as none is written for
   `list` or for a preview.

## 5. What `sammy owner` types and shows

The owner types `scope`. `help` lists it after `reload`.

With no owner scope:

```text
owner scope: none (policy revision 7)
```

With one:

```text
owner scope: mark "ai-ok" (policy revision 8)
  personal-inbox  3 in scope, counted by the mail source
  work-inbox      count unavailable
```

Each approval gains one line, after the `rule` line:

```text
owner scope: mark "ai-ok"; 3 in scope in this mailbox; this message carries it
```

- The last clause is shown for a read only. It is true by construction: the request is waiting
  only because its preview passed the core's recheck.
- For a search the clause is left out.
- With `scope_count` `null`: `count unavailable` in place of the number.
- With no owner scope: `owner scope: none`.

The marker, the account and the mailbox are shown as inert text, by the rule of spec 006's
contract §6 "Inert text": the same escaping, the same length cut.

## 6. What the tests must hold (rows SV01 to SV10)

See [scenario-matrix.md](./scenario-matrix.md). In short: the two shapes of the `scope` answer;
counts equal to the fixture's known numbers; the 22 members, `null` where they do not apply; a
failed count still asks the owner; an out-of-scope or unknown read causes zero counts; `scope`
is refused over MCP; the marker is shown inert; no audit record; the budget; no policy in force.
