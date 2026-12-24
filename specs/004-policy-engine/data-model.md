# Data Model: Build the Rust Policy Engine

**Feature**: `specs/004-policy-engine` | **Spec**: [spec.md](./spec.md) | **Contracts**: [contracts/](./contracts/)

The values the engine works with, who may create each, and how they move. Signatures are in
[contracts/core-api.md](./contracts/core-api.md); this file is the map.

## 1. Entities

| Entity | Type | Created by | Holds | Trust |
| --- | --- | --- | --- | --- |
| Caller | `Caller` | the transport adapter (SP-005) | `Verified(VerifiedCaller)` or `Unknown` | the connection's verdict; never caller text |
| Verified caller | `VerifiedCaller` | `local_endpoint()` | a private origin; maps to a `Profile` | trusted program only |
| Profile | `Profile` | derived from a verified caller | `Local` | — |
| Claimed metadata | `ClaimedMetadata` | the adapter, from what the client said | unverified name and version | untrusted; display only |
| Device | `DeviceId` | the host, at start-up | a validated identifier | owner configuration |
| Host state | `HostState` | the host, per call | `OsPermission`, `ProviderCapabilities` | reported by the adapter |
| Operation | `Operation` | `Operation::parse` | one of three | closed set |
| Raw arguments | `RawArguments` | the adapter | one `RawValue` per key | untrusted |
| Validated request | `SearchRequest` | `from_raw` or `new` | `MailboxAlias`, `SubjectNeedle`, `Limit` | valid, **not authorized** |
| Policy draft | `PolicyDraft` | the file loader, or any code | plain strings and lists | untrusted |
| Policy | `Policy` | `Policy::new` only | revision, profile, bindings, rules | valid by construction |
| Rule | `Rule` | `Policy::new` | id, operation, effect, optional alias scope, optional note | — |
| Binding | `Binding` | `Policy::new` | alias, account, mailbox | opaque to the engine |
| Engine | `Engine` | the host | device, policy state, generation, instance identity | the decision point |
| Decision | `Decision` | `Engine::decide` only | `Allow(Permit)`, `Ask(PendingApproval)`, `Deny(Denial)` | — |
| Provenance | `Provenance` | the engine | device, revision, rule | for the device's records |
| Denial | `Denial` | the engine | `Reason`, provenance | the reason stays on the device |
| Disclosure | `Disclosure` | `Reason::disclosure` | one of five classes | what a caller may be told |
| Permit | `Permit` | `Engine::decide` only | request, binding, provenance, engine identity, generation | authority to dispatch once |
| Pending approval | `PendingApproval` | `Engine::decide` only | request, provenance, engine identity, generation, caller and claimed metadata | executes nothing |
| Authorized request | `Authorized<'call, R>` | `Engine::execute` only | borrowed request, binding, rule, revision | the only thing a provider accepts |
| Result | `SearchResult` | a provider | at most `limit` `MessageSummary` values | provider text is data |
| Provider error | `MailError` | a provider | one of six codes | distinct from a denial |
| Outcome | `Outcome` | `Engine::execute` | `Served`, `Refused(Denial)`, `Failed(MailError)` | — |

## 2. Validation rules

| Value | Rule | Source |
| --- | --- | --- |
| `MailboxAlias` | 1–32 of `a`–`z`, `0`–`9`, `-`; no leading or trailing `-` | decision 02 §5 |
| `SubjectNeedle` | 1–256 characters; no control character; spaces kept | decision 02 §5 |
| `Limit` | whole number 1–5 by value; never clamped | decision 02 §5 |
| `RuleId`, `DeviceId` | alias grammar, 1–64 | research R9, R13 |
| `PolicyRevision` | ≥ 1 | FR-016 |
| `MessageId` | 1–128 of `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `_` | decision 02 §6 |
| `ReceivedAt` | `YYYY-MM-DDTHH:MM:SSZ`, valid ranges | decision 02 §6 |
| subject, sender name / address in a result | cut to 255 / 320 characters | decision 02 §6 |
| Policy as a whole | [contracts/policy-document.md](./contracts/policy-document.md) §4 | FR-018 |

## 3. Engine state

```text
                 replace(valid, higher revision)
        ┌──────────────────────────────────────────┐
        ▼                                          │
   ┌──────────┐  replace(Err | same-or-lower,  ┌────────┐
   │ In force │ ─────── different content) ──▶ │ Locked │ ◀── Engine::locked
   │ (policy) │                                │ (last) │
   └──────────┘ ◀── replace(valid, higher; or  └────────┘
     ▲      │        identical to the last)
     └──────┘
   replace(identical) = Unchanged (generation kept)
```

Every transition except `Unchanged` advances the generation. A permit or pending approval is
current only while (engine identity, generation) equal the ones it recorded.

## 4. Life of a call

```text
RawArguments ──from_raw──▶ SearchRequest ──decide──▶ Permit ──execute──▶ Authorized<'call> ──▶ provider
 (untrusted)               (valid)          │        (sealed)   │         (sealed, borrowed)
                                            │                   └─ recheck engine + generation;
                                            ├──▶ PendingApproval   refuse with policy_changed
                                            │    (sealed; no path onward in this feature)
                                            └──▶ Denial (reason, provenance → disclosure)
```

No arrow leads from `RawArguments`, `SearchRequest` or `PendingApproval` to the provider.

## 5. What prints

| May appear in `Debug`/`Display`/errors | Never appears |
| --- | --- |
| reason codes, field names, operation names, effects, rule identifiers, device identifier, revisions, defect names, positions, counts of results | an alias from a request or policy, a search substring, raw argument keys or values, claimed name or version, account and mailbox targets, notes, message identifiers, subjects, senders, addresses, times |
