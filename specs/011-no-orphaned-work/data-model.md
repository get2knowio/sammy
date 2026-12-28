# Data Model: No Orphaned Work

**Feature**: `specs/011-no-orphaned-work` | **Spec**: [spec.md](./spec.md) | **Contracts**: [contracts/](./contracts/)

Nothing is stored by this feature. It adds one value to each of three closed sets, one small
interface between two parts of the program, and two numbers to the Apple Mail script.

## 1. Where each value lives

| Value | Lives in | Seen by |
| --- | --- | --- |
| Whether a caller's input has ended | the connection's reader, `src/endpoint/mod.rs`, one per connection | the serving thread only, through `Presence` |
| Bytes read ahead of the line being answered | the same reader, at most `LOOKAHEAD_BYTES` beyond what it had when it stopped looking | the same thread |
| The closing reason `caller_gone` | a waiting entry of `src/approvals.rs` | the asking thread; the owner's interface as an event |
| `caller_gone`, `abandoned` | one `call` record of the audit file | the owner |
| The script's limit | a literal on the script's entry line, `crates/sammy-mail-apple/src/script.rs` | the script |
| The script's start time | a local variable of the script | the script |

`sammy-core` holds none of these and is not changed.

## 2. Entities

| Entity | Fields | Rules |
| --- | --- | --- |
| `Presence` (trait, `src/service.rs`) | `gone(&mut self) -> bool` | Never true then false. Asking it does no more than one bounded, non-blocking look at the connection |
| `Present` | none | Always present: in-process callers and every existing test |
| The connection's reader | the stream; bytes held; whether the end was seen | Hands out lines exactly as `read_line` does today, including the bound on a line; implements `Presence` |
| `Closed::CallerGone` | none | Named `caller_gone`. Entered only by the asking thread for its own entry, only from waiting |
| `ReasonCode::CallerGone` | none | Written as `caller_gone`; on `call` records only |
| `OutcomeCode::Abandoned` | none | Written as `abandoned`; only with `caller_gone` |
| `Kind::TimedOut` (`crates/sammy-mail-apple/src/answer.rs`) | none | From the answer `error timed-out`; mapped to `MailError::Unavailable` |

## 3. A waiting entry's states (spec 006 data-model §3, amended)

```text
                 ┌──────────── approve (owner) ────────────► approved ──► taken by the asker
                 │                                              │
 registered ► waiting ── deny / deadline / detach /             └─► check 3: caller gone?
                 │        revoke / policy change ─► closed            ├─ no  ► redeem ► read ► served
                 │                                                    └─ yes ► grant dropped ► abandoned
                 └──── caller gone (check 2, asker only) ─► closed(caller_gone) ► abandoned
```

Every arrow out of "waiting" is taken under the registry's lock, and only one can be taken.

## 4. One asked call

```text
decide ─► Ask
  │
  ├─ check 1: gone? ── yes ─► record: call ask caller_gone abandoned (no number) ─► reply denied
  │
  ├─ preview (one lookup) ─► record: approval_requested a-N ─► register ─► owner sees pending
  │
  ├─ wait, in steps of at most 25 ms:
  │     state approved ───────────────────────────────► grant
  │     state closed (any reason) ────────────────────► record: call … refused ─► reply denied
  │     deadline ─► closed(approval_timeout)
  │     check 2: gone? ─► closed(caller_gone) ─► record: call ask caller_gone abandoned a-N ─► reply denied
  │
  ├─ check 3: gone? ── yes ─► record: call ask caller_gone abandoned a-N ─► reply denied
  │
  └─ redeem ─► provider read ─► last policy recheck ─► record: call … served ─► reply
                                         (no check for the caller from here on)
```

## 5. One run of the script

```text
started = now
check ─► locate, running ─► check ─► accounts ─► check ─► mailbox names ─► check ─► mailbox name
  ─► check ─► ids ─► check ─► subjects ─► check ─► senders ─► check ─► dates ─► check ─► ids
  ─► check ─► mailbox names ─► compare, encode ─► answer
any check: now - started < 0 or > limit ─► answer "error timed-out"
```

## 6. Rules

| Rule | Where enforced |
| --- | --- |
| Only the serving thread reads its connection | `src/endpoint/mod.rs`: one reader per connection, not shared |
| Nothing a caller sent is lost, reordered or repeated by looking ahead | CG33, CG35, CG44 |
| A departure closes only its own caller's request | CG09 |
| No input or output under the engine's, the registry's or the audit's lock for this | review; the probe is made with the lock released |
| `abandoned` implies `caller_gone` | CG20, and every in-process rig when it ends |
| Lines for an interface that takes none do not pile up | CG14 |
| The script's limit equals `DEADLINE` | S13 |
| A check stands before every request of Mail | S12 |

## 7. Bounds

| Bound | Value | Why |
| --- | --- | --- |
| Time to notice a departure while waiting | one step, at most 25 ms, plus one read; required: under 1 s | the wait's existing step |
| Look-ahead | 65,536 bytes | enough for any ordinary client; far below the 1 MiB bound on one line |
| Memory per connection for look-ahead | under 65,536 bytes plus one read's worth | sixteen connections at most |
| The script's limit | 30,000 ms | equal to the runner's deadline |
| One request Mail never answers | not bounded by this feature | contracts/apple-script-limit.md §5 |

## 8. What prints

No new type holds text a caller or a message wrote. `Presence` values and the connection's reader
print nothing of what they hold: the reader's `Debug`, if it has one, is a fixed word.
