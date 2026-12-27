# Contract: the Apple Mail script's own time limit

**Feature**: `specs/011-no-orphaned-work` | **Spec**: [../spec.md](../spec.md) FR-021 to FR-029 | **Research**: R8 to R11

This contract amends spec 007's `contracts/apple-mail-provider.md` (§3, §4, §6, §8) and
`contracts/scenario-matrix.md`. Row S11 holds the script's text equal, character for character, to
the blocks in spec 007's contract and in `docs/verification/macos.md`; those blocks are replaced
in the same change as `crates/sammy-mail-apple/src/script.rs`.

**Nothing in this file has been run.** Every Mail term in the script is unverified, as before.
`Date.now()` under the system's script runner is unverified, from familiarity, until the macOS CI
legs run the new rows against the stand-in.

## 1. The rule

| Aspect | Rule |
| --- | --- |
| The limit | 30,000 ms: `DEADLINE` of `crates/sammy-mail-apple/src/lib.rs`, as a literal on the entry line. A test holds the two equal |
| Counted from | The script's own start: the first statement of `main` |
| Checked | Before `locate()` and `running`, and before each of the nine further requests of Mail: ten checks |
| Past the limit | No further request. The answer is `error timed-out` |
| Clock gone backwards | To before the start: the same as past the limit. A step back that stays after the start is not seen, and lengthens the limit by that step |
| After the last request | Not checked: what was gathered is returned |
| Where it comes from | Compiled in. Not an argument, not the environment, not the policy, not a caller |
| What it is not | A bound on one request Mail never answers (§5) |

## 2. The text (proposed; the reviewed text is what lands in spec 007's contract)

Entry, in place of the present one:

```javascript
function run(argv) { return main(argv, function () { return Application('com.apple.mail'); }, 30000); }
```

A new function in the body, before `main`:

```javascript
function late(started, limit) {
  var spent = Date.now() - started;
  return spent < 0 || spent > limit;
}
```

`main` takes `limit` as a third parameter, declares `started` with its other variables, sets
`started = Date.now();` as the first statement inside its outer `try`, and has

```javascript
if (late(started, limit)) { return answer('error timed-out'); }
```

on a line of its own before each of these, in the present order:

| # | Before | Present line of `script.rs` |
| --- | --- | --- |
| 1 | `mail = locate();` and `mail.running()` (one check, outside the inner `try`) | 50 to 55 |
| 2 | `mail.accounts.id()` | 56 |
| 3 | `boxes.name()` | 60 |
| 4 | `box.name()` | 64 |
| 5 | `messages.id()` (first) | 66 |
| 6 | `messages.subject()` | 68 |
| 7 | `messages.sender()` | 69 |
| 8 | `messages.dateReceived()` | 70 |
| 9 | `messages.id()` (second) | 71 |
| 10 | `boxes.name()` (second) | 72 |

Nothing else in the body changes. The script stays ASCII, without comments, under 8 KiB.

## 3. The allow-list (`crates/sammy-mail-apple/tests/script.rs`)

| List or rule | Change | Reason |
| --- | --- | --- |
| `NAMES` | add `Date`, `late`, `limit`, `spent`, `started` | the time, and the script's own names. The rule that every listed name is used stays |
| `LANGUAGE_MEMBERS` | add `now` | `Date.now()` |
| `LITERALS` | add `error timed-out` | the new kind |
| `MAIL_TERMS`, `INDEXED`, `DENIED`, `MARKS` | unchanged | the limit asks Mail nothing and indexes nothing; `new`, `delay`, `this`, `ObjC`, `$` stay denied |
| S01 | the expected entry line gains `, 30000` | §2 |
| S10 | unchanged: the same ten requests in the same order | the limit must not change what Mail is asked |
| **S12 (new)** | Between the start of `main` and the first request of Mail, and between every two consecutive requests of Mail, the tokens `late ( started , limit )` occur, inside an `if` whose body returns `answer('error timed-out')` | a check left out is found |
| **S13 (new)** | The number on the entry line equals `DEADLINE.as_millis()`; no other number in the script is over 5000; `Date` is followed only by `.now()`; `now` follows only `Date.` | the two limits cannot drift; `Date` is used for nothing else |
| the forbidden additions | add: the script with any one check removed (S12); `new Date()` (S05); `Date.parse(out)` (S02 or S13); a second number over 5000 (S13) | the rules can fail |
| S11 | unchanged in code; the two documents are updated | the reviewed text is what runs |

## 4. The answer and the provider

| Aspect | Rule |
| --- | --- |
| New kind | `timed-out`, the tenth named kind of spec 007's contract §4 (`error event <n>` stays the numbered form) |
| Parser | `answer.rs`: `("timed-out", Kind::TimedOut)`. Anything near it (`timed-out `, `timedout`, `timed_out`) stays malformed |
| Provider | `Kind::TimedOut` gives `MailError::Unavailable`, as `TransportError::TimedOut` and `event -1712` do |
| The caller | `unavailable`, exactly as today for a slow Mail |
| While the service lives | The runner's deadline started earlier, so it normally ends the run first. Either way the caller is told `unavailable` |

## 5. What it bounds, and what it does not

| Situation | Bound by this feature | Label |
| --- | --- | --- |
| The service is alive | 30 s, by the runner, as before | read |
| The service has gone; Mail answers each request, slowly | no request is started after 30 s of the script's own time | design; SL03, SL05 and SL06 are to show it against a slow stand-in on the macOS CI legs (not yet observed), and nothing shows it against Mail |
| The service has gone; Mail never answers one request | **none** | read from the script's shape |

The script runs one step at a time. It cannot check anything while it is inside a request.
What ends a request Mail never answers is not known from any retrieved source. From familiarity,
**unverified**: a request to an application times out by itself after about two minutes with
error `-1712`, which the body already turns into `error event -1712` and the provider into
`unavailable`. Native steps N23 to N25 are there to observe it.

No explicit timeout is set on the requests: no spelling for one is known from a retrieved source,
and an unverified term is not added to the script.

## 6. Tests

| Where | What | Runs on |
| --- | --- | --- |
| `crates/sammy-mail-apple/tests/script.rs` | S01, S02, S05, S06, S09, S10, S11 with the new text; S12; S13; the forbidden additions | every platform |
| `crates/sammy-mail-apple/src/answer.rs` | `timed-out` parses; near-misses are malformed | every platform |
| `tests/apple_mail_provider.rs` with `tests/support/apple_stand_in.rs` | an answer `error timed-out` gives `unavailable`; the provider asks once | every platform |
| `crates/sammy-mail-apple/src/transport/system.rs` (H rows) | the real body, a test entry line with a short limit, a stand-in that is slow: `error timed-out`, ended by itself long before the runner's patience; a prompt stand-in with the short limit answers as before; a stand-in that is slow only at its last request returns its messages | macOS legs only |
| the contract suite and every earlier A, B, D, H row | unchanged results | as before |

**Not run anywhere in this feature:** the script against Mail.

## 7. The classic Outlook script

Unchanged. #105.
