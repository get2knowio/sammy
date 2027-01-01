# Contract: Apple Mail and classic Outlook, step 1

**Feature**: `specs/015-owner-scope-filter` | **Amends**: `specs/007-macos-mail-search/contracts/apple-mail-provider.md` (a pointer; §3 there, the script, is not touched) | **Built in**: PR 2

**Label for everything about Apple Mail here: read in code, exercised with a stand-in,
unverified.** No part of it has been run against Apple Mail.

Until PR 2 is merged, both native providers report no marker support, so any owner scope is
`unsupported` with them.

## 1. Apple Mail

### 1.1 What it supports

| Kind | Answer |
| --- | --- |
| `container` | supported where the provider is supported (macOS) |
| `mark` | `unsupported` |

`sammy_mail_apple::MARKERS` says so, and `AppleMailHost` reports it.

### 1.2 A container scope

The marker is a mailbox name. Check 22 of the policy guarantees it equals the binding's mailbox.
The provider:

1. compares the marker with the binding's mailbox once more; if they differ, `unknown_mailbox`
   and Mail is not asked;
2. runs the fixed script with the two arguments it uses at `b48ce70`: the account and the
   mailbox;
3. filters, orders and limits in Rust, as at `b48ce70`;
4. stamps each returned summary `container` and the mailbox name.

So a search under a container scope asks Mail exactly what the same search asks without a scope.

**About the stamp.** The script's answer does not name the mailbox it read. The stamp is the name
the provider asked for. It says "these came from the one mailbox I addressed", and rests on the
script addressing exactly one mailbox by exact name. Whether Mail returns only that mailbox's
messages is check OS03.

`mail.read` stays unsupported with Apple Mail (#70), so the read rows do not apply to it.

### 1.3 The script does not change

- `crates/sammy-mail-apple/src/script.rs` is not edited.
- **S14** (new, in `crates/sammy-mail-apple/tests/script.rs`): the SHA-256 of the script's entry
  line and of its body, each as the bytes handed to the transport, equal two constants. The
  constants are computed at `b48ce70`, before any other change of this feature (task T002), and
  written into the test and into `docs/verification/owner-scope.md`.
- The record also carries the output of
  `git diff --exit-code b48ce70 -- crates/sammy-mail-apple/src/script.rs`.
- S01 to S13 are unchanged and keep passing.

### 1.4 A mark scope

Two lines:

1. the engine refuses the call as `unsupported` and the provider is not entered;
2. if the provider is entered with a mark scope all the same (a host that reported wrongly), it
   answers `unsupported` and the transport is not entered.

### 1.5 Count

One run of the fixed script; the count is the number of messages in the answer. More than 5,000
messages, a missing or ambiguous mailbox, a timeout or missing consent: the count is unavailable.
So is it while Mail is busy with another search or count: a count does not wait for its turn.

### 1.6 What is not claimed

- That a mailbox holds only what the owner put there. Mail rules, the mail service and other
  devices file mail too.
- That messages in a mailbox nested inside the marker's mailbox are left out (OS04).
- That Mail's conversation view does not make a message appear to be in the mailbox when it is
  not (OS04).
- That a run changes nothing in Mail (the snapshots of N10 and N12 around OS03).

## 2. Classic Outlook

`sammy_mail_outlook::MARKERS` reports neither kind. Any owner scope is `unsupported`: by the
engine, with the provider not entered; and by the provider, with the transport not entered.
`crates/sammy-mail-outlook/src/script.rs` is not edited, and a test pins its hash as S14 does.
The served path stays parked on Windows (#48).

## 3. The native check tool

`examples/apple_mail_native_check.rs` gains one mode:

```text
apple_mail_native_check scoped <account-id> <mailbox>
```

It builds a policy whose owner scope is `container` / `<mailbox>` and whose one binding is that
account and mailbox, and runs the searches of the `once` mode through the engine. It prints, for
each: the outcome code, the number of messages, whether every one was stamped, and the count the
provider gives. It prints fixture labels and codes only. It sets, moves, flags and deletes
nothing; it has no such step. Its exit statuses are those of the other modes.

## 4. Checks on a Mac

The checks are OS01 to OS19 of [research.md](../research.md) §9. Their steps are defined there
and are not repeated or changed here. None has been run. Each is "not observed".

| Ids | For | In one line (the steps are in research.md §9) | Where it is listed |
| --- | --- | --- | --- |
| OS01 | step 1 | record Mail's scripting dictionary and the versions | `docs/verification/macos.md` and `docs/verification/owner-scope.md` |
| OS02 | step 1 | the marker mailbox exists by name, once | both |
| OS03 | step 1 | a mailbox as the marker: only the messages in it are returned | both |
| OS04 | step 1 | nothing else leaks in: a nested mailbox, a conversation | both |
| OS05 to OS12 | step 2 (a flag colour) | flag numbers, `whose`, speed, no change by reading, colours across clients and servers | `owner-scope.md` only |
| OS13 to OS19 | later, or supporting | rules, a marker removed, renamed or doubled, a change during a search, Smart Mailboxes, local mailboxes, headers | `owner-scope.md` only |

**Added for step 1.** OS03 and OS04 are run with the new `scoped` mode of §3 as well as by the
steps of research.md, and between the snapshots of steps N10 and N12 of the macOS checklist, so
that "the run changed nothing in Mail" is observed for the scoped run too. The record states the
number of messages returned, whether each was stamped, the count, and whether the two snapshots
are equal.

OS01 to OS04 gate any claim about step 1. If OS03 fails, the container mapping is withdrawn
before any claim is made. If OS04 fails, the limit is written into README and SECURITY in plain
words, or the mapping is withdrawn.

## 5. What the tests must hold (rows SA01 to SA06, SK01 to SK03)

See [scenario-matrix.md](./scenario-matrix.md). All use the stand-in transports of
`tests/support/apple_stand_in.rs` and `tests/support/outlook_stand_in.rs`. None observes Mail or
Outlook.
