# Contract: a waiting request whose caller has gone

**Feature**: `specs/011-no-orphaned-work` | **Spec**: [../spec.md](../spec.md) FR-004 to FR-020 | **Research**: R1 to R7

This contract amends three contracts of spec 006 (`owner-interface.md`, `audit-log.md`,
`mail-read.md`) and one of spec 005 (`cli-and-endpoint.md`). Where they differ from this file
after this feature, this file is right and they are corrected
([document-corrections.md](./document-corrections.md)).

## 1. When a caller is gone

| Aspect | Rule |
| --- | --- |
| The signal | A read of the caller's connection returns the end of input, or fails with anything but "would block" or "interrupted". Nothing else |
| Who reads it | The thread that serves the connection, through `service::Presence`. The service and the MCP layer name no socket |
| It is final | Once gone, a caller is gone for the rest of its connection |
| A caller that ended its input but still reads | Gone. It is answered `denied` if the reply can be written |
| Other callers | Unaffected. Nothing one caller sends can mark another as gone |
| Without a connection | In-process callers (`handle_line`, `CallerPort::call`) are always present. Tests supply their own `Presence` |
| Look-ahead | To see the end of input the service reads ahead what the caller has already sent, up to `LOOKAHEAD_BYTES` = 65,536 bytes, and keeps it in order for the lines that follow. With more than that unread, it does not look further: a departure is then not noticed while the request waits, nor by check 3, and an approval reads (§7) |
| A look that cannot be made | If the connection cannot be set to look without waiting, or cannot be set back, it has failed: the caller is gone, and nothing is read for it |
| Targets without the endpoint | Nothing is served; the stub needs no probe |

## 2. The three checks

For a call the policy asks the owner about (`Decision::Ask`), in order:

| # | When | If the caller is gone |
| --- | --- | --- |
| 1 | After the decision and after the existing test for an attached owner's interface, before the preview lookup and before anything is registered | No preview, no number, no `approval_requested` record, nothing shown to the owner. Reply `denied`. Record §4 row A. With no interface attached the call is refused with `approval_unavailable` as before, whether or not the caller is there (spec 006 Q11, unchanged) |
| 2 | While the request waits: on every step of the wait, at most 25 ms apart | The request is closed with `caller_gone` (§3). Reply `denied`. Record §4 row B |
| 3 | After the wait has returned a grant and the audit flag has been checked, before the engine is taken to redeem | The grant is dropped unused. No redemption, no provider call. Reply `denied`. Record §4 row C |

Calls the policy allows or denies outright are not changed: they do not wait.

**After check 3 nothing more is asked.** A caller that leaves while the grant is redeemed, the
message read, the record written or the reply written gets the message read once; the record says
`served`. The reply's write then fails and ends that connection only.

**The guarantee.** Once the end of a caller's input has reached the service's socket, with no
more than the look-ahead bound sent behind the request, no approval of that caller's waiting
request leads to a provider read.

## 3. The registry

| Aspect | Rule |
| --- | --- |
| New closing reason | `Closed::CallerGone`, named `caller_gone` |
| Who closes | Only the asking thread, for its own entry, in `Registry::wait` |
| How | The presence is asked with the registry's lock released. If gone, the lock is taken and the entry is closed **only if it is still waiting**. An entry already approved, denied, timed out, revoked or closed for a policy change keeps that state |
| Exactly one | Of an approval and a closing for departure, exactly one finds the entry waiting. If the closing: `approve` and `deny` return false (`not_pending`). If the approval: the owner hears `ok`, and check 3 follows |
| Lock order | Unchanged: engine, registry, audit. No input or output is done under any of them for this |
| Deadline | Unchanged. If the deadline and the departure fall in the same step, the deadline is looked at first, as today; either reason may be the one recorded, never both |
| Waiting list | A closed entry is not in `Registry::waiting()`, so `list` does not show it |

## 4. The audit records

The record's thirteen members, their order, the 512-byte bound and `"v":1` are unchanged.
Two values are added: `reason` `caller_gone` and `outcome` `abandoned`.

| Row | Case | Records, in order |
| --- | --- | --- |
| A | gone before the owner was asked | `call`: `decision` `ask`, `reason` `caller_gone`, `outcome` `abandoned`, `approval` null, `rule` and `revision` of the asking rule |
| B | gone while waiting | `approval_requested` (`a-N`), as today; then `call`: `decision` `ask`, `reason` `caller_gone`, `outcome` `abandoned`, `approval` `a-N`. No `approval_answered` |
| C | approved, then found gone before the read | `approval_requested`; `approval_answered` `approved` (`a-N`), as today; then `call`: `decision` `ask`, `reason` `caller_gone`, `outcome` `abandoned`, `approval` `a-N` |

`abandoned` is used with `caller_gone` and with nothing else. `caller_gone` is used on a `call`
record and nowhere else.

**What `served` means, said once here and in spec 006's contract:** the result was released by the
core towards the caller's connection, after the record was written. It does not say that the
caller received it. Sammy records no delivery: a reply handed to the operating system can still be
lost with its reader, so a record of it would claim more than is known.

**Growth within a version.** From this feature the contract says: the sets of `reason` and
`outcome` values may gain members without a change of `v`; members, order and existing meanings
do not change.

If the record of an abandoned call cannot be written, spec 006's failure rule applies as it is.

## 5. The owner's interface

| Line | When |
| --- | --- |
| `{"closed":{"id":"a-N","why":"caller_gone"}}` | check 2 closed the request and the interface had been told of it, by its `pending` line or in answer to `list` |
| nothing | check 2 closed the request before the interface had been told of it. Both lines are dropped, so that callers that come and go do not pile up lines for an interface that takes none. The audit file has the request |
| `{"error":"not_pending"}` | `approve` or `deny` names it afterwards |
| `{"closed":{"id":"a-N","why":"approved"}}` | row C: the approval was accepted first. Nothing further is sent for that request; that it was then abandoned is in the audit file only |

`sammy owner` prints `closed a-N: caller_gone`. Its closed list of reasons (spec 006
`owner-interface.md` §5) gains `caller_gone`; any other value is still a service that misbehaves.

Nothing is shown to the owner for row A.

## 6. What the caller is told, and the diagnostics

| Aspect | Rule |
| --- | --- |
| Reply | The existing `denied` result, byte for byte as for every other denial (spec 006 Q14). No new code, no reason |
| Diagnostic on standard error | The existing `call` line with `denied`. The closed set of diagnostics is unchanged |
| A reply that cannot be written | Ends that connection only, as today |

## 7. Not covered

| Case | What happens | Tracked |
| --- | --- | --- |
| The caller cancels with an MCP notification, or stops waiting, and keeps its connection | The request waits until the owner answers or `--approval-wait` ends; an approval reads | #106 |
| More than 65,536 bytes were sent behind the waiting request before the caller left | As above: an approval reads, once, recorded `served` | stated here |
| One caller asks and leaves again and again | Each request is closed and none can be approved, but nothing limits how many are put in front of the owner, or their audit records | #107 |
| The caller leaves after check 3 | Read once; recorded `served` | stated here and in the README |
| A provider call already running when the caller leaves | It finishes; its result is dropped at the write | #72 for the service's stop |

## 8. Code shape (for the plan; not a public interface)

```rust
// src/service.rs
pub trait Presence { fn gone(&mut self) -> bool; }
pub struct Present;                       // gone() is always false
impl CallerPort<'_, P, H> {
    pub fn call(...) -> CallReply;                              // unchanged; uses Present
    pub fn call_watching(..., presence: &mut dyn Presence) -> CallReply;
}
// src/mcp/mod.rs
impl Server<'_, P, H> {
    pub fn handle_line(&self, caller: &Caller, line: &[u8]) -> Reply;      // unchanged
    pub fn handle_line_watching(&self, caller: &Caller, line: &[u8],
                                presence: &mut dyn Presence) -> Reply;
}
// src/approvals.rs
pub enum Closed { ..., CallerGone }
impl Registry { pub fn wait(&self, id, clock, presence: &mut dyn Presence) -> Result<Grant, Closed>; }
// src/audit.rs
ReasonCode::CallerGone => "caller_gone";  OutcomeCode::Abandoned => "abandoned";
// src/endpoint/mod.rs
pub const LOOKAHEAD_BYTES: usize = 65_536;   // and the connection's reader, which is the Presence
```

Names may differ where the code reads better; the behaviour of §1 to §6 may not.
