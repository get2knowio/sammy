# Contract: the public interface of `sammy-core`

**Feature**: `specs/004-policy-engine` | **Spec**: [../spec.md](../spec.md) | **Decisions**: [../research.md](../research.md)

The crate `crates/sammy-core` is the policy core. This file fixes its public surface: what
exists, what is deliberately absent, and what must not compile. Signatures are binding in shape
(names, which values are owned or borrowed, what is public). Bodies, private helpers and the
split of a module into files are the implementer's.

The crate has **no dependency** and does no input or output (FR-006, FR-007).

## 1. Modules

| Module | Holds |
| --- | --- |
| `caller` | `Caller`, `VerifiedCaller`, `Profile`, `ClaimedMetadata` |
| `device` | `DeviceId` |
| `host` | `OsPermission`, `ProviderSupport`, `ProviderCapabilities`, `HostState` |
| `operation` | `Operation` |
| `mail` | `RawArguments`, `RawValue`, `MailboxAlias`, `SubjectNeedle`, `Limit`, `SearchRequest`, `Field`, `InvalidRequest`, `MessageId`, `ReceivedAt`, `Sender`, `MessageSummary`, `SearchResult`, `MailError`, `MailProvider` |
| `policy` | `PolicyDraft`, `BindingDraft`, `RuleDraft`, `Policy`, `PolicyRevision`, `RuleId`, `Effect`, `Rule`, `Binding`, `PolicyError`, `PolicyDefect`, `Location` |
| `decision` | `Decision`, `Denial`, `Reason`, `Disclosure`, `Provenance` |
| `engine` | `Engine`, `Call`, `Permit`, `PendingApproval`, `Authorized`, `Outcome`, `Replacement` |

`Permit`, `PendingApproval` and `Authorized` are defined **in the `engine` module itself** (one
file, no child modules), because their private fields are what seals them and Rust's privacy is
by module. `Decision` names them but cannot construct them.

## 2. Identity, device and host state

```rust
pub enum Caller { Verified(VerifiedCaller), Unknown }

pub struct VerifiedCaller { /* private */ }
impl VerifiedCaller {
    /// Only for the code that accepted a connection on the owner-restricted local endpoint.
    pub fn local_endpoint() -> Self;
    pub fn profile(&self) -> Profile;
}

#[non_exhaustive]
pub enum Profile { Local }

pub struct ClaimedMetadata { /* private */ }
impl ClaimedMetadata {
    pub fn none() -> Self;
    pub fn new(name: Option<String>, version: Option<String>) -> Self;
    pub fn unverified_name(&self) -> Option<&str>;
    pub fn unverified_version(&self) -> Option<&str>;
}

pub struct DeviceId { /* private */ }
impl DeviceId { pub fn parse(text: &str) -> Option<Self>; pub fn as_str(&self) -> &str; }

pub enum OsPermission { Granted, Missing }
pub enum ProviderSupport { Supported, Unsupported }

pub struct ProviderCapabilities { /* private */ }
impl ProviderCapabilities {
    pub fn new(search: ProviderSupport) -> Self;
    /// `Unsupported` for every operation no provider method exists for.
    pub fn support(&self, operation: Operation) -> ProviderSupport;
}

pub struct HostState { pub os_permission: OsPermission, pub capabilities: ProviderCapabilities }
```

Rules:

- There is no conversion, in either direction, between `ClaimedMetadata` and `VerifiedCaller`,
  `Caller` or `Profile`, and none from `&str` or `String` to any of them.
- `Caller`, `VerifiedCaller`, `OsPermission`, `ProviderSupport`, `ProviderCapabilities` and
  `HostState` implement no `Default`.
- `DeviceId` uses the alias grammar with a length of 1 to 64.
- A later remote identity is a new constructor on `VerifiedCaller` and a new `Profile` variant.
  `Caller`, `Call` and `Engine` do not change.

## 3. Operations and arguments

```rust
pub enum Operation { MailSearch, MailRead, MailSend }
impl Operation {
    pub const ALL: [Operation; 3];
    pub fn parse(name: &str) -> Option<Self>;   // exact: "mail.search", "mail.read", "mail.send"
    pub fn name(self) -> &'static str;
    /// False for the reserved operations `MailRead` and `MailSend`.
    pub fn has_request_contract(self) -> bool;
}

pub enum RawValue { Text(String), Number(f64), Other }

pub struct RawArguments { /* private: at most one value per key */ }
impl RawArguments {
    pub fn new() -> Self;
    /// Returns true if the key was already present; the new value replaces the old.
    pub fn insert(&mut self, key: String, value: RawValue) -> bool;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}

pub struct MailboxAlias { /* private */ }
impl MailboxAlias { pub fn parse(text: &str) -> Option<Self>; pub fn as_str(&self) -> &str; }

pub struct SubjectNeedle { /* private */ }
impl SubjectNeedle { pub fn parse(text: &str) -> Option<Self>; pub fn as_str(&self) -> &str; }

pub struct Limit { /* private */ }
impl Limit {
    pub const MAX: u8 = 5;
    pub fn new(value: u8) -> Option<Self>;
    pub fn from_number(value: f64) -> Option<Self>;   // whole, 1..=5, by value
    pub fn get(self) -> u8;
}

pub enum Field { UnknownField, Mailbox, SubjectContains, Limit }
impl Field { pub fn name(self) -> &'static str; }   // "unknown_field", "mailbox", "subject_contains", "limit"

pub struct InvalidRequest { pub field: Field }

pub struct SearchRequest { /* private */ }
impl SearchRequest {
    pub fn new(mailbox: MailboxAlias, subject_contains: SubjectNeedle, limit: Limit) -> Self;
    pub fn from_raw(arguments: &RawArguments) -> Result<Self, InvalidRequest>;
    pub fn mailbox(&self) -> &MailboxAlias;
    pub fn subject_contains(&self) -> &SubjectNeedle;
    pub fn limit(&self) -> Limit;
}
```

Validation (decision 02 §5, in this order; the first failure is the outcome):

1. Any key other than `mailbox`, `subject_contains`, `limit` → `UnknownField`.
2. `mailbox` absent, not `Text`, or not an alias → `Mailbox`. An alias is 1 to 32 characters from
   `a`–`z`, `0`–`9` and `-`, not beginning or ending with `-`.
3. `subject_contains` absent, not `Text`, shorter than 1 or longer than 256 characters (Unicode
   scalar values), or containing a control character (U+0000–U+001F, U+007F–U+009F) →
   `SubjectContains`. Leading and trailing spaces are kept.
4. `limit` absent, not `Number`, not finite, not a whole number, or outside 1 to 5 → `Limit`.
   `5.0` is 5. Nothing is clamped.

A `SearchRequest` is **valid, not authorized**. Its constructors are public on purpose: nothing
that executes accepts one.

## 4. Policy

```rust
pub struct PolicyDraft {
    pub revision: u64,
    pub profile: String,
    pub bindings: Vec<BindingDraft>,
    pub rules: Vec<RuleDraft>,
}
pub struct BindingDraft { pub alias: String, pub account: String, pub mailbox: String }
pub struct RuleDraft {
    pub id: String,
    pub operation: String,
    pub effect: String,
    pub mailboxes: Option<Vec<String>>,
    pub note: Option<String>,
}

pub struct Policy { /* private */ }
impl Policy {
    pub fn new(draft: PolicyDraft) -> Result<Self, PolicyError>;
    pub fn revision(&self) -> PolicyRevision;
    pub fn profile(&self) -> Profile;
    pub fn bindings(&self) -> &[Binding];
    pub fn rules(&self) -> &[Rule];
}

pub struct PolicyRevision { /* private; >= 1 */ }
pub struct RuleId { /* private */ }
pub enum Effect { Allow, Ask, Deny }
pub struct Rule { /* private; accessors id(), operation(), effect(), mailboxes() -> Option<&[MailboxAlias]>, note() */ }
pub struct Binding { /* private; accessors alias(), account(), mailbox() */ }

pub struct PolicyError { pub defect: PolicyDefect, pub at: Location }
pub enum Location { Document, Binding(usize), Rule(usize) }
```

`Policy::new` is the only way to obtain a `Policy`. `Policy` implements `PartialEq` (the engine
needs "identical", which means equal in every part: revision, profile, bindings, rules in order,
and notes) and `Clone` (a policy is not authority; holding one authorizes nothing without
an engine built by the host). The defects, their order and their locations are in
[policy-document.md](./policy-document.md) §4.

## 5. Decisions

```rust
pub enum Decision { Allow(Permit), Ask(PendingApproval), Deny(Denial) }

pub struct Denial { /* private; accessors reason(), provenance(), disclosure() */ }

pub struct Provenance { /* private; accessors device() -> &DeviceId, revision() -> Option<PolicyRevision>, rule() -> Option<&RuleId> */ }

pub enum Reason {
    UnknownCaller, PolicyUnavailable, UnknownOperation, OperationNotGranted, OperationDenied,
    OperationUnavailable, InvalidRequest(Field), DeniedByRule, NoMatchingRule, Unsupported,
    PermissionRequired, PolicyChanged,
}
impl Reason { pub fn code(&self) -> &'static str; pub fn disclosure(&self) -> Disclosure; }

pub enum Disclosure { NoSuchOperation, InvalidRequest(Field), Denied, Unsupported, PermissionRequired }
```

`Decision` has exactly three variants. `Permit` and `PendingApproval` also expose
`provenance()`. The order of checks, the precedence rule, the mapping from `Reason` to
`Disclosure` and every row the tests must hold are in [decision-matrix.md](./decision-matrix.md).

## 6. The engine and the provider

```rust
pub struct Call<'a> {
    pub caller: &'a Caller,
    pub claimed: &'a ClaimedMetadata,
    pub operation: &'a str,
    pub arguments: &'a RawArguments,
    pub host: &'a HostState,
}

pub struct Engine { /* private */ }
impl Engine {
    pub fn new(device: DeviceId, policy: Policy) -> Self;
    /// An engine with no policy in force: it denies every call.
    pub fn locked(device: DeviceId) -> Self;
    pub fn device(&self) -> &DeviceId;
    pub fn revision(&self) -> Option<PolicyRevision>;      // None while locked
    pub fn bindings(&self) -> &[Binding];                   // empty while locked
    pub fn replace<E>(&mut self, candidate: Result<Policy, E>) -> Replacement;
    pub fn visible_operations(&self, caller: &Caller) -> Vec<Operation>;
    pub fn decide(&self, call: Call<'_>) -> Decision;
    pub fn execute<P: MailProvider + ?Sized>(&self, permit: Permit, provider: &P) -> Outcome;
    pub fn is_current(&self, pending: &PendingApproval) -> bool;
}

pub enum Replacement { Installed(PolicyRevision), Unchanged, Locked }

pub enum Outcome { Served(SearchResult), Refused(Denial), Failed(MailError) }

pub struct Permit { /* private; accessors operation(), provenance() */ }
pub struct PendingApproval {
    /* private; accessors operation(), request() -> &SearchRequest, caller() -> &Caller,
       claimed() -> &ClaimedMetadata, provenance() */
}
pub struct Authorized<'call, R> { /* private; accessors request() -> &R, binding() -> &Binding, rule() -> &RuleId, revision() -> PolicyRevision */ }

pub trait MailProvider {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError>;
}

pub enum MailError { UnknownMailbox, Unsupported, PermissionRequired, Unavailable, ProviderFailure, UnknownMessage }

pub struct SearchResult { /* private; new(Vec<MessageSummary>), messages() -> &[MessageSummary] */ }
pub struct MessageSummary { /* private; new(id, sender, subject, received_at); four accessors */ }
pub struct Sender { /* private; new(name: Option<String>, address: Option<String>); two accessors */ }
pub struct MessageId { /* private; parse(&str) -> Option<Self>; as_str() */ }
pub struct ReceivedAt { /* private; parse(&str) -> Option<Self>; as_str() */ }
```

Behaviour:

- **`decide`** applies the order of [decision-matrix.md](./decision-matrix.md) §1. It never calls
  a provider and never reads `claimed`. It is a pure function of the call, the engine's policy
  state and the host state.
- **`execute`** consumes the permit. It returns `Refused` with reason `PolicyChanged`, without
  calling the provider, unless the permit was issued by this engine and the engine's generation is
  the one the permit records. Otherwise it builds the `Authorized` value, calls `search` once, and
  returns `Served` or `Failed`. A result with more messages than the authorized limit is
  `Failed(ProviderFailure)` and is not released.
- **`replace`** follows research R15. Every outcome other than `Unchanged` advances the
  generation.
- **`visible_operations`** returns, in the order of `Operation::ALL`, the operations for which a
  call by this caller would pass checks 1 to 4. It is empty for `Caller::Unknown` and while locked.
- **`is_current`** is true while the pending approval's engine and generation match. Nothing in
  this feature consumes a `PendingApproval`.
- **`Authorized::binding`** is the account and mailbox of the request's alias in the policy that
  allowed it. A provider searches that and keeps no copy of the bindings, so it cannot search a
  mailbox an alias used to mean.
- **Engine identity** comes from a process-wide counter; no clock, randomness or address is used.
- **Results.** `MessageSummary::new` cuts the subject and the sender name to 255 characters and
  the address to 320. `MessageId::parse` accepts 1 to 128 characters from `A`–`Z`, `a`–`z`,
  `0`–`9`, `-`, `_`. `ReceivedAt::parse` accepts exactly `YYYY-MM-DDTHH:MM:SSZ` with valid ranges.
- **The trait** has one method. It has no send, delete, move, mark, attachment, script,
  capability or status method, and gains none in this feature.

Deliberately absent, everywhere in the crate: `Clone`, `Copy`, `Default`, `From`, `Into`,
`PartialEq` and any public constructor for `Permit`, `PendingApproval` and `Authorized`; any
function from `PendingApproval` to `Permit`, `Authorized` or `Outcome`; any function from
`SearchRequest` or `RawArguments` to `Authorized`; any parameter through which provider text,
a tool description or claimed metadata reaches `decide`'s logic; `unsafe`; `unwrap`, `expect` or
`panic!` outside tests; any `std::fs`, `std::env`, `std::net`, `std::process` or `std::time` use.

## 7. What must not compile

Each row is a `compile_fail` documentation test placed on the type named, containing **exactly
one** forbidden construct, annotated with the expected error code, and immediately preceded by an
ordinary documentation test that is the same program without that construct (its twin). The code
in the last column was observed in planning for the rows marked O10 (research), and is an
expectation for the others; the verification record states what implementation observed for each.

| ID | On | Forbidden program | Expected error |
| --- | --- | --- | --- |
| CF-1 | `Authorized` | Building one with a struct literal | E0451 (O10) |
| CF-2 | `Authorized` | `Default::default()` as an `Authorized` | E0277 (O10) |
| CF-3 | `Authorized` | Converting a `&SearchRequest` with `From`/`Into` | E0277 (O10) |
| CF-4 | `Authorized` | Calling `.clone()` on one inside a provider | E0599 (O10) |
| CF-5 | `Authorized` | A provider storing the one it was given in a field that outlives the call | E0521 (O10) |
| CF-6 | `MailProvider` | Calling `search` with a bare `SearchRequest` | E0308 (O10) |
| CF-7 | `MailProvider` | Calling `search` with `&RawArguments` | E0308 |
| CF-8 | `Permit` | Building one with a struct literal | E0451 (O10) |
| CF-9 | `Permit` | Calling `.clone()` on one, to dispatch twice | E0599 |
| CF-10 | `PendingApproval` | Passing one to `Engine::execute` | E0308 |
| CF-11 | `VerifiedCaller` | Converting `ClaimedMetadata` into a `VerifiedCaller` or `Caller` | E0277 |
| CF-12 | `Policy` | Building one with a struct literal, without `Policy::new` | E0451 |

Four further type distinctions are shown the same way on `Call` (FR-009), one construct each:
passing a `&str` where a `MailboxAlias` is expected, a `u8` where a `Limit` is expected, an
`OsPermission` where a `ProviderSupport` is expected, and a `DeviceId` where a `Caller` is
expected (CF-13 to CF-16, each expected E0308).

## 8. Stability

Nothing here is a stable public API in the semantic-versioning sense: the package is not
published. SP-005 and SP-006 may extend it. They must not weaken §6's "deliberately absent" list
or §7 without a decision recorded under `docs/decisions/`.
