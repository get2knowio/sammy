# Contract: the core's grants, dispatch and seal

**Feature**: `specs/006-approvals-revocation-audit` | **Spec**: [../spec.md](../spec.md) FR-021 to FR-024, FR-027, FR-031, FR-032, FR-050 | **Research**: R3, R4, R5, R11, R15

What `crates/sammy-core` gains. It extends `specs/004-policy-engine/contracts/core-api.md`; what
that file says and this one does not mention is unchanged. The crate still has no dependency,
reads no clock, starts no thread and does no input or output; `tests/independence.rs` of the
crate is not edited and must pass.

## 1. Time

```rust
// crates/sammy-core/src/clock.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment(u64);
impl Moment {
    pub const fn from_millis(millis: u64) -> Self;
    pub const fn as_millis(self) -> u64;
}
```

A count of milliseconds on a clock the host chooses. The core compares and adds; it never asks
what time it is. Addition saturates.

## 2. Requests

```rust
pub enum Request { Search(SearchRequest), Read(ReadRequest) }   // Clone, PartialEq, Eq; Debug prints "Request(<redacted>)"
impl Request {
    pub fn operation(&self) -> Operation;
    pub fn mailbox(&self) -> &MailboxAlias;
}
```

`PendingApproval::request()` returns `&Request`. `PendingApproval` gains
`binding() -> &Binding`: the account and mailbox the alias was bound to when the call was
decided.

## 3. Approval

```rust
impl Engine {
    pub fn approve(&self, pending: PendingApproval, now: Moment) -> Result<Grant, Denial>;
}
```

- Refuses with `Reason::PolicyChanged` unless `self.is_current(&pending)`.
- Otherwise returns a grant that expires at `now + Grant::LIFETIME_MS`.
- Calls no provider. Takes the pending approval by value: one pending request, at most one grant.

```rust
pub struct Grant { /* private */ }
impl Grant {
    pub const LIFETIME_MS: u64 = 30_000;
    pub fn operation(&self) -> Operation;
    pub fn provenance(&self) -> &Provenance;
    pub fn expires_at(&self) -> Moment;
}
```

A grant holds, privately: the `Caller`; the engine's instance and its `DeviceId`; the operation;
the `Request` (the normalized arguments; for a read, the message); the `Binding` (account and
mailbox); the `RuleId`; the `PolicyRevision`; the generation; the expiry. It has no `Clone`,
`Copy`, `Default`, `From`, public field or public constructor. Its `Debug` prints the operation
and the provenance and nothing else.

## 4. Redemption

```rust
impl Engine {
    pub fn redeem(&self, grant: Grant, call: Call<'_>, now: Moment) -> Result<Dispatch, Denial>;
}
```

Checks, in this order; the first failure is the denial, and no provider is called:

| # | Check | Reason on failure | Disclosure |
| --- | --- | --- | --- |
| 1 | the grant's instance is this engine's, and its generation is the current one | `PolicyChanged` | `Denied` |
| 2 | `now < grant.expires_at()` | `GrantExpired` | `Denied` |
| 3 | `call.caller` equals the grant's caller; `Operation::parse(call.operation)` is the grant's operation; `call.arguments` validate to a request equal to the grant's | `GrantMismatch` | `Denied` |
| 4 | `call.host.capabilities.support(operation)` is `Supported` | `Unsupported` | `Unsupported` |
| 5 | `call.host.os_permission` is `Granted` | `PermissionRequired` | `PermissionRequired` |

`call.claimed` is not read. The grant is consumed whatever the outcome.

`Reason` gains `GrantExpired` (code `grant_expired`) and `GrantMismatch` (code `grant_mismatch`).

## 5. Dispatch

```rust
impl Engine {
    pub fn begin(&self, permit: Permit) -> Result<Dispatch, Denial>;       // refuses with PolicyChanged unless live
    pub fn execute<P: MailProvider + ?Sized>(&self, permit: Permit, provider: &P) -> Outcome;  // begin, then run
    pub fn lock(&mut self) -> Replacement;                                   // always Replacement::Locked
}

pub struct Dispatch { /* private */ }
impl Dispatch {
    pub fn operation(&self) -> Operation;
    pub fn provenance(&self) -> &Provenance;
    pub fn run<P: MailProvider + ?Sized>(self, provider: &P) -> Outcome;
}

pub enum Outcome {
    Served(SearchResult),
    Read(ReadResult),
    Refused(Denial),      // the provider was not called
    Failed(MailError),    // the provider was called and failed; nothing is released
    Suppressed(Denial),   // the provider was called; its result was discarded
}
```

`Dispatch::run`:

1. If the generation it shares with its engine is no longer the one it was begun under: `Refused` with `PolicyChanged`. The provider is not called.
2. Builds `Authorized` from its own fields and calls `search` or `read`.
3. A provider error is `Failed`. A search result longer than the limit, or a read result whose identifier is not the one asked for, is `Failed(MailError::ProviderFailure)`.
4. If the shared generation has changed since step 1: `Suppressed` with `PolicyChanged`. The result is dropped.
5. Otherwise `Served` or `Read`.

`Dispatch` borrows nothing from the engine, so `run` may be called with no lock on the engine
held. The engine and everything it issues share one generation counter by reference; `replace`
(for every outcome but `Unchanged`) and `lock` advance it. `Dispatch` has no `Clone`, `Copy`,
`Default`, `From`, public field or public constructor; it is created only by `begin` and
`redeem`. `Authorized` is created only inside `run`.

`lock` leaves no policy in force and remembers the last one, exactly as `replace` does for a
failed load.

## 6. Preview

```rust
impl Engine {
    pub fn preview<P: MailProvider + ?Sized>(&self, pending: &PendingApproval, provider: &P)
        -> Result<Preview, PreviewError>;
}
impl PendingApproval {
    pub fn preview<P: MailProvider + ?Sized>(&self, provider: &P) -> Result<Preview, PreviewError>;
}
pub enum PreviewError { Refused(Denial), NotARead, Failed(MailError) }
pub struct ForOwner<'call, R> { /* private; request() and binding(), as Authorized */ }
pub struct Preview { /* private */ }
impl Preview { pub fn message(&self) -> &MessageSummary; }
```

- `Refused(PolicyChanged)` unless the pending request is current. `NotARead` for a pending search; no provider call.
- Otherwise calls `MailProvider::preview` with a `ForOwner` built from the pending request and its binding. A summary whose identifier is not the one asked for is `Failed(ProviderFailure)`.
- `ForOwner` is not `Authorized` and converts to and from nothing. `Preview` converts to nothing; it is not a `SearchResult` or a `ReadResult`.
- The pending request is borrowed, not consumed: it can still be approved.
- `PendingApproval::preview` is the same lookup for a host that holds no lock on the engine: the pending request shares the engine's generation counter, as `Dispatch` does. Both recheck after the provider returns and answer `Refused(PolicyChanged)`, dropping what was found, if the policy changed meanwhile. *(Added in review: with `Engine::preview` alone, a provider whose preview hung held up a revocation, against FR-028.)*

## 7. What the seal guarantees, and the checks

Each is a documentation test in `engine.rs`: a program that compiles, and beside it the same
program changed so that it must not, with the expected error code. The sixteen checks of spec
004 (CF-1 to CF-16) stay as they are.

| ID | Must not compile | Error |
| --- | --- | --- |
| CF-17 | writing a `Grant` as a struct literal | E0451 |
| CF-18 | `grant.clone()` | E0599 |
| CF-19 | `engine.redeem(pending, …)`: a pending approval is not a grant | E0308 |
| CF-20 | using a `Grant` after `redeem` took it | E0382 |
| CF-21 | writing a `Dispatch` as a struct literal | E0451 |
| CF-22 | `dispatch.clone()` | E0599 |
| CF-23 | `provider.read(for_owner)`: the owner's lookup authority is not a read authority | E0308 |
| CF-24 | converting a `Preview` into a `ReadResult` | E0277 |
| CF-25 | reading a message out of `Outcome::Suppressed` (it holds a `Denial`) | E0308 |
| CF-26 | `Moment` from a bare integer without `from_millis` (`let m: Moment = 5;`) | E0308 |

What the guarantee does not cover is unchanged from the crate's documentation: whoever builds an
`Engine` chooses its policy, whoever calls `VerifiedCaller::local_endpoint` declares a caller
verified, and whoever passes `now` tells the core the time. All three are the trusted program.

## 8. Redaction

`ReadRequest`, `Request`, `MessageBody`, `ReadResult`, `Preview`, `ForOwner`, `Grant` and
`Dispatch` print nothing a caller or a provider supplied. `crates/sammy-core/tests/redaction.rs`
gains each of them with the marker in every text position.
