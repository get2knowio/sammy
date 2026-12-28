# Research: No Orphaned Work

**Feature**: `specs/011-no-orphaned-work` | **Spec**: [spec.md](./spec.md) | **Date**: 2026-12-27

Everything here was produced in a Linux container. **Nothing was run on macOS or Windows, against
Apple Mail, or against Outlook.** No build and no test was run for this document: it is a design,
read from the code at commit `cce040a` (branch `011-no-orphaned-work`).

## How to read the labels

| Label | Meaning |
| --- | --- |
| read | Read in this repository's code or documents at `cce040a`, at the cited file and line. |
| observed earlier | Recorded as observed in an issue or a verification record, with its date. Not repeated here. |
| unverified, from familiarity | Recalled from general familiarity with the operating system, the language or the application. **No source was retrieved for it.** It is a hypothesis for a test or a native step, not a fact. |
| design | A choice made here. It has not been built or run. |

Apple's developer documentation, and any other host the environment does not allow, was **not
fetched and not worked around**. Every statement about JavaScript for Automation, Apple Events and
Mail in this document is therefore "unverified, from familiarity" unless it cites this
repository's own text, which is itself unverified against Mail (`docs/verification/macos.md`).

## What was read

- Issues #89, #72 (with its one comment) and #78, through the GitHub API, on 2026-12-27. #89 has no comments.
- `AGENTS.md`, `README.md`, `SECURITY.md`, `.specify/memory/constitution.md`.
- `src/approvals.rs`, `src/service.rs`, `src/audit.rs`, `src/control.rs`, `src/owner.rs`, `src/bridge.rs`, `src/main.rs`, `src/mcp/mod.rs`, `src/endpoint/mod.rs`, `src/endpoint/unix.rs`.
- `tests/approvals_executable.rs`, `tests/harness/process.rs`, `tests/audit_log.rs`, `tests/readiness/audit.rs`, parts of `tests/release_claims.rs`.
- `crates/sammy-mail-apple/src/script.rs`, `src/transport/{mod,runner,system}.rs`, `src/provider.rs`, `src/answer.rs`, `tests/script.rs`; `tests/support/apple_stand_in.rs`.
- `experiments/remote/device/src/bridge.rs`, `experiments/remote/e2e/tests/{cancel,hostile_gateway,devices,pairing}.rs`, `experiments/remote/README.md`.
- Specs 005, 006, 007, 009 and 010: the contracts and research sections cited below. `docs/verification/{approvals,remote,macos,readiness}.md`.

## The code as it is

### The waiting request

| Fact | Where | Label |
| --- | --- | --- |
| A waiting request is an entry in one `Mutex`; its states are waiting, approved, closed | `src/approvals.rs:130-140` | read |
| Five closing reasons: `denied_by_owner`, `approval_timeout`, `approval_unavailable`, `revoked`, `policy_changed` | `src/approvals.rs:55-80` | read |
| `Inner::close` changes a waiting entry to closed and queues the owner's event; it is a no-op on an entry that is not waiting | `src/approvals.rs:152-162` | read |
| `Registry::wait` blocks the asking thread, waking at least every 25 ms (`STEP`) to read the clock; it looks at the state and the deadline and **at nothing else** | `src/approvals.rs:27`, `:273-299` | read |
| `Registry::approve` and `deny` answer false, which the owner hears as `not_pending`, for an entry that is not waiting | `src/approvals.rs:304-361`; `src/control.rs:165` | read |
| The asked call: preview, register, `wait`, then `redeem` and `run` | `src/service.rs:393-488` | read |
| After `wait` returns a grant, nothing is checked but the audit flag, the engine and the host state | `src/service.rs:455-487` | read |
| The owner's `sammy owner` shows a `closed` line only for five listed reasons; any other is a service that misbehaves | `src/owner.rs:255-270` | read |

### The connection

| Fact | Where | Label |
| --- | --- | --- |
| One thread per connection reads a line, answers it, writes the reply, then reads the next | `src/endpoint/mod.rs:177-200` | read |
| While `handle_line` is inside the wait, **nothing reads the socket**: the end of the caller's input is not seen until the call returns | `src/endpoint/mod.rs:184-185`; `src/mcp/mod.rs:206-207`; `src/service.rs:455` | read |
| A failed write of the reply ends the connection, after the call's record is written | `src/endpoint/mod.rs:186-198`; `src/service.rs:297-301` | read |
| The MCP layer "knows no socket, thread, file or process" | `src/mcp/mod.rs:1-3` | read |
| `src/endpoint/mod.rs` is the only file under `src/` that chooses code by target; the stream is `UnixStream` on Unix and a stub elsewhere | `src/endpoint/mod.rs:28`, `:46-64`; `src/endpoint/unix.rs:20` | read |
| `sammy bridge`, when its standard input ends, shuts down the writing half of its socket and goes on copying replies | `src/bridge.rs:59-69`; `src/endpoint/unix.rs:131-135`; spec 005 `contracts/cli-and-endpoint.md` §7 step 4 | read |
| The root package depends on `serde` and `serde_json` and the four workspace crates only; `unsafe_code = "forbid"` for the workspace | `Cargo.toml` | read |

**So the defect of #89 is exactly this** (read, and observed earlier on 2026-12-26 on Linux
x86_64): the thread that would notice the caller's departure is the one that is waiting for the
owner. It takes the grant, redeems it, reads, writes the `served` record, and only then fails to
write the reply.

### What tests and documents assert today

| Fact | Where | Label |
| --- | --- | --- |
| X29 kills the bridge of a waiting read and asserts that `approve` answers `ok` and the owner is told `approved` | `tests/approvals_executable.rs:517-531` | read |
| Spec 006 research R7: "a grant left in it is dropped unused" | `specs/006-approvals-revocation-audit/research.md:249-250` | read; **wrong** |
| Spec 006 FR-026: an approval for a disconnected caller "MUST read nothing that is released" | `specs/006-approvals-revocation-audit/spec.md:310` | read; holds to the letter, as #89 says |
| The audit contract is compiled into a test, which holds `ReasonCode` against it | `tests/audit_log.rs:29`, `:492` | read |
| The readiness suite has its own closed lists of outcomes and reasons | `tests/readiness/audit.rs:27`, `:37` | read |
| Spec 006's quickstart sends a read with `printf … \| sammy bridge` and says "The command waits" | `specs/006-approvals-revocation-audit/quickstart.md:80-88` | read |
| The remote connector keeps the bridge's input open until the reply is read, "its end would say that nobody waits", and kills the bridge when the exchange is dropped | `experiments/remote/device/src/bridge.rs:46`, `:55-61` | read |
| Seven prototype rows assert the old behaviour and say so | `experiments/remote/e2e/tests/cancel.rs:1-5`, `:46-93`; `hostile_gateway.rs:4`, `:329`, `:389`; `devices.rs:173`, `:225`; `pairing.rs:226`; `docs/verification/remote.md:324`, `:349`, `:352`, `:362`, `:364`, `:531`, `:609` | read |
| Spec 009's own scenario matrix already states the expected behaviour for those rows (`approve` answers `not_pending`, `provider_calls=0`) | `specs/009-paired-remote-device/contracts/scenario-matrix.md:108`, `:112`, `:123`, `:125` | read |

### The Apple Mail script

| Fact | Where | Label |
| --- | --- | --- |
| The script is one entry line and one body, both constants; the only values that accompany it are the two arguments of a target | `crates/sammy-mail-apple/src/script.rs:1-3`, `:14-94` | read |
| The body makes ten requests of Mail, in a fixed order: `running`, the accounts' `id`, the mailboxes' `name`, the mailbox's `name`, the messages' `id`, `subject`, `sender`, `dateReceived`, `id` again, the mailboxes' `name` again | `script.rs:52-72`; `tests/script.rs` row S10 | read |
| The deadline is 30 s, kept by the thread that started `/usr/bin/osascript`; on expiry it kills and reaps the child | `crates/sammy-mail-apple/src/lib.rs:56`; `transport/runner.rs:47-98`; `transport/system.rs:15-38` | read |
| Nothing ends the child if that thread's process ends: the standard library's child handle does not kill on drop | `transport/runner.rs:38-43`; issue #72 | read; **not observed** |
| The runner's timeout becomes `unavailable`; so do the script's `not-running`, `no-application`, and events `-600` and `-1712` | `crates/sammy-mail-apple/src/provider.rs:57`, `:70`, `:75` | read |
| The text is held to an allow-list: Mail terms, language members, names, literals, denied tokens; `new`, `delay`, `this`, `ObjC`, `$` are denied | `crates/sammy-mail-apple/tests/script.rs:9-164` | read |
| The text must equal, character for character, the blocks in spec 007's contract and in the macOS record (S11) | `tests/script.rs` `s11_the_script_is_the_reviewed_text` | read |
| On macOS, the body is run by `osascript` against a stand-in written in the same language, which addresses no application (rows H01 to H07) | `transport/system.rs:40-121`; `docs/verification/macos.md:231` | read; observed earlier in CI, stand-in only |
| "Every Mail term here is unverified … the script has never run against Mail" | `script.rs:5-7` | read |

## Decisions

### R1. The signal is the end of the caller's input — Review, and the maintainer's to confirm

**Decision (design).** The service treats a caller as gone when a read of its connection returns
the end of input, or fails. It has no other signal.

**Why not something finer.** A caller that has shut down only its writing half (what
`sammy bridge` does when its standard input ends) and a caller whose process has died look the
same to a read: both return the end of input. Telling them apart needs one of:

| Way | Why not |
| --- | --- |
| `poll` for a hang-up | Not in the standard library. It needs `unsafe` or a new dependency; and what macOS reports for a half-closed Unix socket is unverified, from familiarity |
| Reading the peer's credentials or process | Not in the stable standard library; Linux-only otherwise |
| Writing a byte to see whether it fails | It would put a byte in the caller's stream that the protocol does not have |
| Writing zero bytes to see whether it fails | Whether a zero-length write reaches the socket layer and fails for a closed peer is unverified, from familiarity, on Linux and on macOS alike. A decision about the owner's approval should not rest on it |
| A message from the bridge saying "input ended, still reading" | The bridge "does not add or drop a byte" and decides nothing (`src/bridge.rs:1-7`; `tests/independence.rs`) |

**What it costs.** A caller that ends its input while its request waits for the owner is treated
as gone although it may still be reading. The documented case is spec 006's quickstart, which
pipes one line into the bridge and waits (`quickstart.md:80-88`). That line is corrected to keep
the input open. No automated test was found that ends the bridge's input before a waiting read is
answered: `through_bridge` and the `Bridge` helper send, read the reply, then finish
(`tests/harness/process.rs:265-280`; `tests/approvals_executable.rs:231-241`). The implementer
must confirm that by running the suite, and must not weaken a test that turns out to depend on it:
such a test is changed to keep its input open, and the change is recorded.

**Considered during implementation and rejected (2026-12-27): a bridge that delays its half-close
until every request it forwarded is answered.** It would have kept `printf … | sammy bridge`
working. Two reasons against. First, when a client exits or crashes without killing the bridge it
started, the end of the bridge's standard input is the only signal there is; a bridge that waited
would keep the request approvable and the message would be read for nobody, the defect this
feature removes. The bridge cannot tell that case from a one-shot pipe. Second, it would have to
parse JSON-RPC to know which lines expect a reply, which its contract and
`tests/independence.rs` forbid, and a line that gets no reply would leave it waiting for ever.

**Why it is defensible.** An MCP client ends a session over standard input and output by closing
the server's input (unverified, from familiarity with the MCP lifecycle text; the repository's
decision 03 does not quote it). The remote prototype's connector was already written to this rule
(`experiments/remote/device/src/bridge.rs:55-56`). And the maintainer's own wording of the
decision names "connection EOF on the local socket while waiting".

### R2. Who looks, and when: a presence the waiting thread asks for

**Decision (design).** `src/service.rs` gains a small trait:

```rust
/// Whether the caller of one call is still there. Only the code that holds the connection
/// can know; the service only asks.
pub trait Presence {
    /// True once the caller's input has ended or its connection has failed. It never
    /// becomes false again.
    fn gone(&mut self) -> bool;
}
```

and a value `Present` whose `gone` is always false. `CallerPort::call` and
`mcp::Server::handle_line` keep their signatures and use `Present`; each gains a sibling
(`call_watching`, `handle_line_watching`) that takes `&mut dyn Presence`. The many in-process
tests that call `handle_line` are untouched; the MCP layer still names no socket.

`endpoint::connection` is the only caller of `handle_line_watching`. It replaces its `BufReader`
by a small reader of its own that holds the bytes read ahead and whether the input has ended, and
implements `Presence` for it:

- `gone()`: if the end was already seen, true. If more than `LOOKAHEAD_BYTES` (65,536) are
  already held unread, false without reading. Otherwise set the socket non-blocking, read what is
  there into the held bytes (stopping at the bound), and set it blocking again. A read of zero
  bytes, or an error other than "would block" or "interrupted", marks the end.
- Lines are then taken from the held bytes first, so nothing a caller sent is lost or reordered,
  and the bound on a line (`MAX_LINE_BYTES`) and the discarding of an over-long line's rest are
  kept as `read_line` has them today (`src/endpoint/mod.rs:313-336`).

The same thread reads, probes and writes, so the non-blocking mode is never seen by another
thread. The stub for targets without the endpoint needs no probe: nothing is served there.

**Alternatives.** A second thread per connection that only reads: it needs a bounded queue, a
shared flag and a join, for the same result. A read timeout instead of non-blocking mode: the same
with a wait added. Both were set aside as larger.

### R3. Three places the presence is asked — the mechanism for #89

**Decision (design).** In `Service::ask` (`src/service.rs:393-488`):

1. **Before the owner is asked** (before the preview at `:406`): if `gone()`, the call ends with
   `caller_gone` / `abandoned`. No preview, no number, no `approval_requested` record.
2. **While waiting.** `Registry::wait` gains the presence. On each step of at most 25 ms it
   releases the lock as it does today, asks `gone()` **outside the lock**, and if true takes the
   lock and calls `Inner::close(id, Closed::CallerGone)`. `close` is already a no-op unless the
   entry is waiting (`src/approvals.rs:152-162`), so if the owner's approval got there first the
   entry is approved and stays so.
3. **After an approval, before the read** (between `:467` and `:468`): if `gone()`, the grant is
   dropped and the call ends with `caller_gone` / `abandoned`. No `redeem`, no provider call.

`Closed` gains `CallerGone`, named `caller_gone`; `reason_of` maps it to a new
`ReasonCode::CallerGone`; a new `OutcomeCode::Abandoned` is set by a new `Note::abandoned`.

**Why no race lets both win.** The state of an entry changes only under the registry's lock
(`src/approvals.rs:1-11`). "Approved" and "closed" are two values of one field, so of an approval
and a closing exactly one finds the entry waiting. If the closing wins, `approve` returns false
and the owner hears `not_pending`. If the approval wins, the owner hears `ok` and the asking
thread wakes with the grant; check 3 then finds the caller gone, because the end of input is
already in the socket, and reads nothing. The probe itself is made outside the lock, so the
registry still does no input or output and the lock order (engine, registry, audit) is unchanged.

**The guarantee, stated exactly.** Once the end of a caller's input has reached the service's
socket (and the caller sent no more than the look-ahead bound behind its request), no approval of
that caller's waiting request leads to a provider read, whatever the order of the owner's answer
and the service's noticing.

**Detection time.** At most one step of the wait (25 ms) plus the time of one read, while the
request waits. The spec's bound of 1 second (SC-003) leaves room for a loaded CI host.

**Considered and set aside: letting `approve` itself ask.** If the presence were shared with the
owner's thread, `approve` could answer `not_pending` whenever the caller had gone, and the owner
would never see `ok` for a request nobody waits for. It needs the connection's reader behind a
lock of its own, held in the registry's entry and read from another thread under the registry's
lock: a fourth lock in the order and input under a lock. The owner's `ok` followed by an
`abandoned` record is accurate and harmless; this was judged not worth it. The maintainer may
decide otherwise.

### R4. The residual window — compare #78

**Read from the design; not observed.** After check 3 the service redeems the grant, calls the
provider, writes the `call` record with `served`, and writes the reply. A caller that leaves in
that interval gets the message read once, and the record says `served`. With the in-memory
provider the interval is short; no native provider reads a body yet (#70, #84).

This is the same kind of statement as #78 makes about revocation: there is a last check, and what
happens after it is not undone. Two things are **not** done about it, deliberately:

- **No record of delivery.** The `call` record is written before the reply
  (`src/service.rs:297-301`; audit contract §4), and that order is what lets a failed record deny
  the call. A record written after the write could say only that the bytes were handed to the
  operating system, which does not show that anyone read them. So `served` means, and the
  contract will say, "released by the core towards the caller's connection", not "delivered".
- **No check after the provider returns.** It would need a word for "read but not released for
  lack of a caller", and it narrows the window without closing it.

### R5. The audit words — `caller_gone`, `abandoned`; the version stays 1

**Decision (design).** See the spec's second clarification. The contract of spec 006
(`contracts/audit-log.md`) is the one the code is tested against (`tests/audit_log.rs:29`), so it
is amended in place and marked: §3's `outcome` values, §6's table (a row
`ask | caller_gone | abandoned`, and the note for the approved-then-abandoned order). The readiness
suite's lists (`tests/readiness/audit.rs:27`, `:37`) gain the two words.

`served` gains one sentence saying what it does not mean (R4).

A reader of version 1 written before this feature never saw the two words. The contract says from
now on that the sets of `reason` and `outcome` values may grow within a version and that members,
order and meanings do not change. The alternative, version 2, would change every line any run
writes and every recorded example for no gain to a reader.

### R6. What the owner sees

**Decision (design).** `{"closed":{"id":"a-N","why":"caller_gone"}}` on the owner's endpoint;
`sammy owner` prints `closed a-N: caller_gone`. `src/owner.rs:258-266` accepts a closed list of
reasons and must gain the sixth, or it would treat the line as a misbehaving service. The diagnostic
on standard error for the call stays `denied` (`CallClass::Denied`): the closed set of diagnostics
is unchanged, and it says what the caller would have been told.

### R7. What is not covered, and where it is tracked

| Not covered | Why | Where |
| --- | --- | --- |
| A caller that cancels with an MCP notification, or stops waiting, but keeps its connection | No end of input; needs reading and matching identifiers during the wait | #106 |
| A caller that sent more than 65,536 bytes behind its waiting request and then left | The end of input is behind unread data; not noticed, and an approval reads | stated in the contract; no issue: a limit, not deferred work |
| A provider call already running when its caller leaves | `MailProvider` has no way to be told | #72 stays the place for an orderly stop; bounded for Apple Mail by R8 |
| Whether the reply was delivered | R4 | stated in the contract |

### R8. The script's limit: a start time, a limit, and a check before every request

**Decision (design).** The entry line passes the limit to the body; the body notes the time at its
start and checks before each of its ten requests of Mail.

```javascript
function run(argv) { return main(argv, function () { return Application('com.apple.mail'); }, 30000); }
```

and in the body (the exact text is in [contracts/apple-script-limit.md](./contracts/apple-script-limit.md)):

```javascript
function late(started, limit) {
  var spent = Date.now() - started;
  return spent < 0 || spent > limit;
}
```

with `started = Date.now();` as the first statement of `main`'s `try`, and
`if (late(started, limit)) { return answer('error timed-out'); }` before each request.

**Why the limit is on the entry line.** The macOS tests replace the entry line with one that names
no application (`transport/system.rs:61-63`). With the limit there, the same replacement lets a
test give a short limit to the real body, and the product's value stays a compiled-in literal that
a test compares with `DEADLINE` (`lib.rs:56`). No new argument reaches `osascript`: the script's
arguments stay the two values of the target (`transport/mod.rs:61-66`).

**Why 30 s, equal to the service's.** The script starts counting after the runner does, so while
the service lives the runner's deadline comes first and a caller is told exactly what it is told
today. The script's limit is the bound only when the runner's keeper has gone.

**What the allow-list gains, deliberately** (each is a change to `tests/script.rs` and to spec
007's contract §3.3 together):

| List | Addition | Reason |
| --- | --- | --- |
| `NAMES` | `Date` | the only source of the time without a library |
| `NAMES` | `late`, `limit`, `started`, `spent` | the script's own function, parameter and variables |
| `LANGUAGE_MEMBERS` | `now` | `Date.now()`; no `new` is needed, and `new` stays denied |
| `LITERALS` | `error timed-out` | the new kind |
| numbers | `30000` on the entry line | the limit; a rule holds it equal to `DEADLINE` |
| a new rule, S12 | a call of `late(started, limit)` stands between the start and the first request of Mail, and between every two consecutive requests | so that leaving a check out is found |
| a new rule, S13 | the entry line's number equals `DEADLINE` in milliseconds, and no other number in the script exceeds 5000 | so that the two limits cannot drift |

`delay`, `this`, `new`, `ObjC`, `$` and every other denied token stay denied. Nothing is added to
`MAIL_TERMS`: the limit asks Mail nothing.

**The clock.** `Date.now()` is the wall clock (unverified, from familiarity: the language has no
steady clock without a library, and the libraries are denied). A step backwards would lengthen the
limit, so a negative difference ends the script. A step forwards ends it early; the caller is told
`unavailable`.

**`Date.now()` in the script runner.** That `osascript -l JavaScript` accepts it is unverified,
from familiarity. The stand-in of the macOS tests already uses `new Date(ms)`
(`transport/system.rs:86`), which was observed in CI to run, and the body already calls
`getTime()` on what Mail returns (`script.rs:81`). The new macOS rows will show it directly,
against the stand-in.

### R9. What a check inside the script cannot do

**Stated plainly.** The script runs one step at a time. While it is inside one request of Mail it
executes nothing else, so no check can run until that request returns or throws. The limit
therefore bounds **how many further requests are started**, not the length of one.

| Case | With the limit | Label |
| --- | --- | --- |
| Mail is slow at every request (a large mailbox) | the script stops at the first check after 30 s | design; shown against a slow stand-in on the macOS legs only |
| Mail answers one request after a long time | the script waits for that request, then stops at the next check | design |
| Mail never answers one request | the script waits for whatever ends that request | **not bounded by this feature** |

**What ends a single unanswered request.** Unverified, from familiarity, all of it: a request sent
to an application has a timeout of its own, by default about two minutes; when it passes, the
sender gets error `-1712`. If that holds for `osascript` running this script, the body's `catch`
turns it into `error event -1712` (`script.rs:87-91`), the script ends, and the whole is bounded by
about two minutes plus the script's own checks. The provider already maps `-1712` to `unavailable`
(`provider.rs:75`), and spec 007 recorded the number as unverified. **No source was retrieved for
the default, for whether it applies here, or for whether a suspended Mail produces it.**

**Considered and not used: an explicit timeout on the requests.** AppleScript has a
`with timeout` block. Whether JavaScript for Automation has a way to set a timeout on a request,
and how it is written, is not known to this document from any source; a recalled spelling would be
an unverified term added to the one script Mail is given, in the one place where a wrong guess
changes what is asked of Mail. It is left for after the native steps (R10) show what the default
does, and belongs with the transport decision (#65).

**Considered and not possible within the rules.** Ending the child when the service dies: the
standard library does not offer "kill on parent's death" without `unsafe`; the script cannot read
a pipe from its starter without the libraries the allow-list denies; a wrapper program would be a
shell or a second script.

### R10. What the native checklist must observe

Three steps are added to `docs/verification/macos.md` §3, run before N22 (clean-up), each "not observed". *Corrected 2026-12-27 while building: this said "after N22"*:

| Step | What | Records |
| --- | --- | --- |
| N23 | Suspend Mail (`kill -STOP` its process; synthetic profile only), run one search with the comparison tool, wait for its line, resume Mail (`kill -CONT`) | the line (expected `unavailable` at about 30 s); whether `osascript` is gone afterwards |
| N24 | As N23, but kill the comparison tool two seconds after starting it, leaving Mail suspended; watch `osascript` with `ps` every ten seconds for five minutes; then resume Mail | whether `osascript` ends by itself, after how many seconds, and what it would have answered if that can be seen; **this is the observation the feature cannot make** |
| N25 | With Mail running normally and `sammy serve --apple-mail --exit-when-stdin-closes`: start a search and end the service at once | whether `osascript` remains, and for how long |

`kill -STOP`, `kill -CONT` and `ps` as written are unverified on macOS in this run, like the
checklist's other commands. Suspending Mail changes no message; N10 and N12's snapshot comparison
is repeated around these steps.

### R11. The classic Outlook script: out of scope, #105

See the spec's fifth clarification. The Outlook adapter's runner has the same shape (spec 008
research R10; the comment on #72). The service does not start on Windows (#48), so the helper is
started only by a person's verification tool. Filed as #105.

### R12. The remote prototype

The connector needs **no change**: it already keeps the bridge's input open and kills the bridge
when the exchange ends (`experiments/remote/device/src/bridge.rs:46`, `:55-61`). What changes is
the seven tests, which were written to pass against the old behaviour, and the record.

| Row | Test | Asserts today | Asserts after |
| --- | --- | --- | --- |
| RC02 | `cancel.rs:46` | one waiting after the cancel; `approve` accepted; the service read once | none waiting; `approve` is `not_pending`; the read count excludes it |
| RC03 | `cancel.rs:68` | one waiting after the deadline; `deny` accepted | none waiting; `deny` is `not_pending` |
| RG09 | `hostile_gateway.rs:329` | one waiting; approved; `provider_calls` 1 | closed; `not_pending`; `provider_calls` 0 |
| RG13 | `hostile_gateway.rs:389` | as RG09 | as RG09 |
| RD05 | `devices.rs:173` | the old request approved and read | closed; nothing read for it |
| RD07 | `devices.rs:225` | one waiting; approved | closed; `not_pending` |
| RP09 | `pairing.rs:226` | one waiting after each hostile frame | closed for the link's loss after each; never approved; `provider_calls` 0 |

Each of these is what spec 009's own matrix already says (`scenario-matrix.md:60`, `:108`, `:112`,
`:123`, `:125`); the matrix needs no change. `rg13_a_reply_is_not_sent_once_the_pairing_is_gone`
(`hostile_gateway.rs:408`) is **unchanged**: there no cancel arrives, the connector's bridge stays
open, the service is right to read, and the connector's last check discards the reply. It is the
remote form of R4's window, and it is the connector's to keep.

The helper `Owner` of the prototype's harness needs a way to hear `not_pending` and a `closed`
line with `caller_gone` (to be confirmed in `experiments/remote/e2e/src/harness.rs`).

The record `docs/verification/remote.md` keeps its 2026-12-26 results as observed then, and gains
a dated section with the results of the new run. Its rows "differs (#89)" are re-stated only for
the legs actually observed again.

### R13. The release verification

Spec 010's suite pins claims to rows and fails on a row nobody names. The additions:

| Addition | Where |
| --- | --- |
| Claim C41: "A request whose caller has gone is closed: it leaves the owner's list, a later answer is `not_pending`, nothing is read, and the audit record says `abandoned`" (asserted) | `specs/010-release-verification/contracts/scenario-matrix.md`; `tests/release_claims.rs`; `docs/verification/readiness.md` §9 |
| Rows VA17 (kill the bridge; closed; `not_pending`; nothing read), VA18 (approval raced with the kill, repeated), VA19 (a caller whose input has ended is not shown to the owner) | the same; `readiness.md` §10 |
| Row VL10: the audit lines of VA17, with `caller_gone` and `abandoned` | the same; `tests/readiness/audit.rs` lists |
| Residual risk RR10: the window after the last check (R4), and the limits of R7 | `readiness.md` §22 |
| Row VN14: "the Apple Mail script's own time limit": text rules and the Rust stand-in observed; the macOS stand-in rows by CI; **native not observed** | `readiness.md` Apple Mail rows; claim C29's row list |
| Gap G16: the native observation of the limit (N23 to N25) | `readiness.md` §24 |
| The issue lists: #89 settled; #72 settled in part; #105, #106 referenced | `readiness.md` §23 |

The usage line is unchanged (no option is added), so VO01 and VF01 are untouched. The exact row
identifiers are fixed here; if the suite's own rules require different numbering, the implementer
keeps the meaning and records the difference.

The record must cite a run of `sh docs/verification/readiness.sh` on the clean commit. That run is
made by the parent session after committing; until then the record says so and cites no run for
the new rows.

### R14. Showing the checks can fail

Four breakages, each made in a scratch copy, observed and reverted, as earlier specs did:

| Breakage | Expected to fail |
| --- | --- |
| BK1: `Registry::wait` does not ask the presence | the kill-then-approve rows (in process and through the executable) |
| BK2: the check after the approval is removed | the race row: a read is counted |
| BK3: the check before asking is removed | the row for a caller already gone: a preview is counted and the owner is asked |
| BK4: one `late` check is removed from the script | S12 |

### R15. No workflow change; no CHANGELOG edit

CI already runs fmt, clippy, tests and a release build on six legs and the minimum-toolchain check.
No new job is needed. The pull request's title (`fix(approvals): …` or `feat`) is what
release-please writes from.

## Issues

| Issue | What this feature does |
| --- | --- |
| #89 | Settles it: the first "done when". The pull request closes it |
| #72 | Settles the killed-service half by the script's limit, with R9's limit stated; leaves the orderly stop and the single unanswered request. A comment says so; the maintainer decides whether it stays open |
| #78 | Not changed. R4 is written to the same pattern, and the audit contract's new sentence about `served` can carry #78's as well if the maintainer wants |
| #105 | Filed 2026-12-27: the Outlook script's own limit |
| #106 | Filed 2026-12-27: cancellation without a closed connection |
| #51 | Referenced: no real MCP client has shown how it ends its input |
| #65, #13 | Referenced: the transport decision and the native verification, where R9 and R10 land |

## Assumptions the maintainer should review

1. **End of input means gone** (R1), including for a caller that would still read. It changes one documented manual command.
2. **The owner can be told `ok` for a request that is then abandoned** (R3), rather than `approve` itself asking.
3. **`served` is not made to mean "delivered"**, and no delivery record is added (R4).
4. **Version 1 of the audit format gains two values** (R5).
5. **The script's limit equals the service's deadline and uses the wall clock** (R8).
6. **No explicit timeout is put on the script's requests**, so one request Mail never answers is bounded only by whatever the system does, which is unverified (R9).
7. **Outlook is left as it is** (R11, #105).
