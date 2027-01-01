# Contract: the synthetic store, its fixtures and the test doubles

**Feature**: `specs/015-owner-scope-filter` | **Amends**: `specs/002-mail-contract/contracts/fixtures.md` (a pointer) and `specs/010-release-verification/contracts/fixtures.md` (PR 2)

The synthetic store is the in-memory mail source used for tests and for trying Sammy. It is the
only provider that supports both kinds of marker. All data here is invented. Every address is on
a reserved `.example` domain.

## 1. The store document

A message object gains one optional member:

| Member | Rule |
| --- | --- |
| `marks` | a list of 0 to 16 texts; each 1 to 256 characters, no control character; none repeated |

Absent means no mark. The schema number stays 1. A document without `marks` builds the store it
builds at `b48ce70`. The loader is as strict as before: a wrong type, a repeated text, a text out
of bounds or a seventeenth entry refuses the document with a defect and a position.

## 2. What the store does under a scope

| Kind | An item is in scope when |
| --- | --- |
| `container` | it is stored in the bound account and in the mailbox named by the marker. After check 22 of the policy that is the bound mailbox |
| `mark` | it is stored in the bound mailbox and its `marks` contain the marker, character for character |

- **Search**: bound mailbox, then scope, then the needle, then newest first, then the limit.
- **Read and preview**: bound mailbox, then scope, then the identifier. An identifier outside
  either is `unknown_message` or `unknown_mailbox` exactly as today.
- **Stamp**: for a mark, the text found in the item's `marks`; for a container, the item's stored
  mailbox name.
- **Count** (PR 2): the number of items of the bound mailbox that are in scope.
- `sammy_mail_memory::MARKERS` reports both kinds supported.

**The store has no function that changes a mark**, and gains none. It is immutable once built.

## 3. Fixtures: `fixtures/scope/` (new, PR 1)

`fixtures/mail/` is not edited. Other readers depend on its bytes (research R-P9).

| File | Content |
| --- | --- |
| `store.json` | two accounts, three mailboxes. In `personal`/`Inbox`: seven messages marked `ai-ok` that match the needle `invoice`; three unmarked messages that match it and are **newer** than every marked one; one message marked `ai-other` only; one marked both. In `work`/`Inbox`: one marked `ai-ok`, two unmarked. In `personal`/`AI`: three messages, for the container cases |
| `bodies.json` | a body for every message |
| `policy-mark.json` | scope `mark` / `ai-ok`; binds `personal-inbox` and `work-inbox`; search allowed, read allowed |
| `policy-mark-ask.json` | the same, read asked |
| `policy-container.json` | scope `container` / `AI`; binds `personal-ai` |
| `policy-none.json` | `policy-mark.json` without the scope, same revision |
| `policy-mark-next.json` | `policy-mark.json` with marker `ai-other` and the next revision |
| `policy-mark-same-revision.json` | the same change at the same revision |
| `refused/*.json` | one document per refusal of [policy-owner-scope.md](./policy-owner-scope.md) §2 |
| `cases.json`, `read-cases.json` | each case: policy, call, expected answer |
| `README.md` | what each file is for; that all of it is synthetic |

**Distinctive strings.** Every out-of-scope message has a different string of the form
`QX4-<field>-<n>` in its sender name, sender address, subject and body, and its identifier is
listed in `cases.json`. No in-scope message, policy, alias or rule contains `QX4-`. A test that
finds `QX4-` on any surface has found a leak. (`ZQ7-` is taken by the readiness fixtures.)

## 4. Fixtures for the release suite: `fixtures/readiness/` (PR 2)

`scope-store.json`, `scope-bodies.json`, `policy-scope-mark.json`, `policy-scope-mark-ask.json`,
`policy-scope-none.json`, `policy-scope-next.json`, `policy-scope-same-revision.json`,
`policy-scope-refused-kind.json`, `policy-scope-refused-binding.json`. Out-of-scope messages
carry `ZQ7-OS-` strings. The existing readiness fixtures are not edited.

## 5. Test doubles (`tests/harness/scope.rs`, test code only)

None of these is compiled into `sammy`. Each implements `MailProvider`.

### `Swapping`

Holds two `MemoryProvider`s, "before" and "after", and a switch the test turns. It forwards each
call to the one selected. It stands for "the owner changed a marker in the mail application
between two calls". It is how a test changes a marker without the store, or Sammy, having a
function that does.

### `Faulty`

Wraps a provider that is given a store and **no** scope handling, and misbehaves in one chosen
way:

| Mode | What it does | Expected of Sammy |
| --- | --- | --- |
| `Ignores` | answers as if there were no scope; stamps nothing | `provider_failure`; nothing released |
| `Unstamped` | filters correctly; stamps nothing | the same |
| `WrongMarker` | stamps every item with another marker, or with the other kind | the same |
| `OneUnstamped` | stamps all but one item of an answer | the same; no part of the answer is released |
| `FailsReading` | fails with `provider_failure` when asked under a scope | `provider_failure`; nothing released |
| `Lies` | returns out-of-scope items stamped with the authorized scope | **released.** The row exists to record, with a passing test, what the core's recheck cannot catch |

`Faulty` also implements `count` by failing, for row SV04.

## 6. What the tests must hold

- A store document without `marks` equals, as a store, the one built at `b48ce70` (SS06).
- Each refusal of §1 has a case with its defect and position.
- No file under `fixtures/scope/` names a real person, address or domain.
- The store's bytes on disk are the same after a full run of the release suite as before (VW18).
