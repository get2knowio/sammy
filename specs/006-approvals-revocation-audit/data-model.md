# Data Model: Add Local Approvals, Revocation and Audit

**Feature**: `specs/006-approvals-revocation-audit` | **Spec**: [spec.md](./spec.md) | **Contracts**: [contracts/](./contracts/)

The values this feature adds or changes, who creates each, and how one call moves through them.
Values of specs 004 and 005 that are not listed are unchanged.

## 1. Where each value lives

| Package | May depend on | Gains |
| --- | --- | --- |
| `sammy-core` | nothing | `Moment`, `ReadRequest`, `Request`, `MessageBody`, `ReadResult`, `Grant`, `Dispatch`, `ForOwner`, `Preview`, `PreviewError`; two reasons; two provider methods |
| `sammy-mail-memory` | `sammy-core` | bodies in `MemoryStore`; `read`, `preview`; two counters |
| `sammy` (root) | both, `serde`, `serde_json` | `approvals::Registry`, `audit::{Record, AuditLog}`, `clock::{Clock, SystemClock}`, `control::Session`, `owner`, `bodies_file`, the two ports of `Service` |
| `sammy-mcp-probe` | `serde_json` | its own copy of the `mail.read` schemas; shares nothing with the three above |

## 2. Entities

| Entity | Type | Created by | Holds | Trust |
| --- | --- | --- | --- | --- |
| Moment | `sammy_core::Moment` | the host, from its clock | milliseconds | the trusted program tells the core the time |
| Read request | `sammy_core::ReadRequest` | `ReadRequest::from_raw` only | a `MailboxAlias`, a `MessageId` | valid, not authorized |
| Request | `sammy_core::Request` | `Engine::decide` | a search or a read request | valid, not authorized |
| Waiting request | `sammy_core::PendingApproval` | `Engine::decide`, for an ask | operation, `Request`, `Binding`, caller, claims, provenance, the engine's instance and generation | executes nothing |
| Grant | `sammy_core::Grant` | `Engine::approve` only | caller, device and instance, operation, `Request`, `Binding`, rule, revision, generation, expiry | sealed; not copyable; consumed by `Engine::redeem` |
| Dispatch | `sammy_core::Dispatch` | `Engine::begin`, `Engine::redeem` | the request, binding, rule, revision, and a share of the engine's generation counter | sealed; consumed by `run`, which alone creates `Authorized` |
| Owner's lookup authority | `sammy_core::ForOwner<'_, ReadRequest>` | `Engine::preview` and `PendingApproval::preview` only | the request and binding, borrowed | sealed; not an `Authorized` |
| Preview | `sammy_core::Preview` | `Engine::preview` and `PendingApproval::preview` only | one `MessageSummary` | for the owner's display; converts to nothing |
| Body | `sammy_core::MessageBody` | a provider | text cut to 16,384 characters; whether it was cut | untrusted text |
| Read result | `sammy_core::ReadResult` | a provider; released only by `Dispatch::run` | a summary and a body | untrusted text |
| Outcome | `sammy_core::Outcome` | `Dispatch::run` | `Served`, `Read`, `Refused`, `Failed`, `Suppressed` | `Suppressed` holds no result |
| Bodies document | text | the owner's file | identifier and body pairs | synthetic; checked as a whole |
| Clock | `impl clock::Clock` | `main`; a test | `now() -> Moment`, `unix_seconds() -> u64` | the trusted program |
| Caller tag | `service::CallerTag` | `endpoint`, per accepted connection | the connection's ordinal | the service's own count |
| Registry | `approvals::Registry` | `Service::new` | the waiting entries, the attachment flag, the next identifier | holds sealed values; can deny, cannot grant |
| Entry | private to `approvals` | `Registry::register` | an identifier, a state (§3), the display data, the deadline | — |
| Approval identifier | `approvals::ApprovalId` | the registry | a counter, printed `a-<n>` | not a secret |
| Display data | `approvals::Shown` | `Service`, from the pending request and the preview | the members of owner-interface.md §5 | holds message text: no `Debug` of its content, sent only to the owner's port |
| Caller's port | `service::CallerPort<'_>` | `Service::caller_port` | `visible`, `call` | all the MCP layer can reach |
| Owner's port | `service::OwnerPort<'_>` | `Service::owner_port` | `attach`, `detach`, `pending`, `approve`, `deny`, `revoke`, `replace`, `changes` | reached only from `control` |
| Call reply | `service::CallReply` | `Service` | spec 005's variants and `Read(ReadResult)` | what the caller may be told |
| Owner's session | `control::Session` | the owner's listener loop, per connection | the key, whether greeted, an `OwnerPort`, a reload function | unauthenticated until the greeting |
| Key | `endpoint::Key` | `endpoint::random_key` | 32 bytes; printed only by `Key::hex`, into the key file and the greeting | a secret of this run; no `Debug` of its content |
| Audit record | `audit::Record` | `Service`, `control` | the thirteen members of audit-log.md §3, as enums, numbers and owner-written identifiers | no free text by construction |
| Audit log | `audit::AuditLog<W>` | `main` (over the private file); a test (over memory) | a writer behind a lock, the sequence counter, the failed flag | — |

## 3. A waiting entry's states

```text
                    approve (owner)                 take (the asking thread)
   waiting ───────────────────────────► approved ───────────────────────────► removed
      │                                                                          ▲
      │ deny (owner) │ deadline (asker) │ detach │ revoke │ reload               │
      └──────────────┴──────────────────┴────────┴────────┴──► closed(reason) ───┘
                                                                read (the asking thread)
```

- Every arrow is taken under the registry's one lock.
- `approve` calls `Engine::approve(pending, clock.now())` inside that lock; if the engine refuses (the policy changed a moment before), the entry becomes `closed(policy_changed)` and the owner is told `not_pending`.
- Only the thread that registered an entry removes it. An entry is never handed to another call.
- Reasons: `denied_by_owner`, `approval_timeout`, `approval_unavailable`, `revoked`, `policy_changed`,
  `caller_gone`.
  *Amended by spec 011 (2026-12-27): `caller_gone` is the sixth, entered by the asking thread when its caller's input has
  ended while the entry waits ([spec 011](../../011-no-orphaned-work/)).*

## 4. One call

```text
line ─► mcp::Server (CallerPort, CallerTag)
          └─► Service::call
                ├─ audit failed?  ───────────────────────────────► denied (no record can be written)
                ├─ engine.read():  decide
                │     Deny ─────────────────────────────────────► reply from the disclosure
                │     Allow(permit) ─► begin ─► Dispatch
                │     Ask(pending)  ─► attached? no ────────────► denied (approval_unavailable)
                ├─ (ask) no lock held: preview (reads only) ────► unknown_message / provider error
                ├─ (ask) engine.read(): still current? no ──────► denied (policy_changed)
                │                      register ─► ApprovalId
                ├─ (ask) wait on the registry ─► closed(reason) ─► denied
                │                            └─► Grant
                ├─ (ask) engine.read(): redeem(grant, the same call, clock.now()) ─► Dispatch | denied
                ├─ no lock held: Dispatch::run(provider) ─► Outcome
                ├─ audit: one `call` record ─► could not be written ─► denied, result dropped
                └─► CallReply
```

Owner actions arrive on another thread through `OwnerPort`: `approve`/`deny` touch the registry;
`revoke` and `replace` take the engine's write lock, change it, close the registry's entries,
then release it, so that a request decided under the new policy is not closed with the old ones. Lock order: engine, then registry, then audit.

## 5. Validation rules

| Value | Rule | Failure |
| --- | --- | --- |
| `mail.read` arguments | mail-read.md §1 | `invalid_request` with one field |
| Bodies document | at most 1 MiB; one JSON object; exactly `schema` (1) and `bodies`; each entry exactly `id` and `body`; no repeated key; each `id` a message of the store, at most once | refused as a whole: `bodies refused: <defect> at <position>` |
| `--approval-wait` | decimal digits; 1 to 600 | usage error |
| Owner's line | owner-interface.md §5 | closed (before the greeting) or `invalid` (after) |
| Approval identifier | `a-` and 1 to 10 digits, no leading zero | `invalid` |
| Key file | exactly 64 lowercase hexadecimal characters and an optional line feed | `owner key refused` |
| Audit file | absent, or a regular owner-only file | `audit file not restricted` / `cannot be opened` |

## 6. Bounds

| What | Bound |
| --- | --- |
| Body returned | 16,384 characters |
| Grant lifetime | 30,000 ms (`Grant::LIFETIME_MS`) |
| Wait for the owner | 1 to 600 s; default 45 |
| Requests waiting at once | 16 (spec 005's connection bound) |
| Owner's interfaces attached | 1; connections to the owner's endpoint: 4 |
| Owner's line | 256 bytes |
| Audit record | 512 bytes |
| Text shown to the owner, per value | 320 characters after escaping |

## 7. What prints

No type that can hold caller-supplied or provider-supplied text derives `Debug`. Added to spec
005's list, each with a hand-written `Debug` that prints a fixed placeholder: `ReadRequest`,
`Request`, `MessageBody`, `ReadResult`, `Preview`, `ForOwner`, `Grant`, `Dispatch`,
`approvals::Shown`, `endpoint::Key`, `control::Session`. `audit::Record` may derive `Debug`: it
holds no such text. `diag::Line` gains only variants without text.
