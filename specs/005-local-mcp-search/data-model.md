# Data Model: Deliver the First Local MCP Search

**Feature**: `specs/005-local-mcp-search` | **Spec**: [spec.md](./spec.md) | **Contracts**: [contracts/](./contracts/)

The values this feature adds, who creates each, and how one request moves through them. The
policy core's own values (`Engine`, `Call`, `Decision`, `Permit`, `Authorized`, `Denial`,
`Disclosure`, `SearchRequest`, `SearchResult`, `MailError`, `Policy`, `Binding`) are those of
`specs/004-policy-engine/data-model.md` and are not changed.

## 1. Where each value lives

| Package | May depend on | Holds |
| --- | --- | --- |
| `sammy-core` (unchanged) | nothing | decisions, the provider trait, the seal |
| `sammy-mail-memory` (new) | `sammy-core` | `StoredMessage`, `MemoryStore`, `StoreError`, `MemoryProvider` |
| `sammy` (root) | both, `serde`, `serde_json` | `Service`, `Host`, the MCP layer, the two loaders, the endpoint, the bridge, the command line |
| `sammy-mcp-probe` (the experiment's workspace) | `serde_json` | the independent client; shares nothing with the three above |

## 2. Entities

| Entity | Type | Created by | Holds | Trust |
| --- | --- | --- | --- | --- |
| Arguments | `cli::Command` | `cli::parse`, from the process arguments | `Serve { endpoint, policy, store, device, exit_when_stdin_closes }` or `Bridge { endpoint }` | the owner's (serve); the client's (bridge), which is why it holds a path and nothing else |
| Store document | text | the owner's file | accounts, aliases, messages | owner configuration; checked as a whole |
| Stored message | `StoredMessage` | `store_file::load`, or a test | account key, mailbox name, a `MessageSummary` | synthetic data |
| Store | `MemoryStore` | `MemoryStore::new` only | the mailbox pairs and the messages | valid by construction: every message lies in a listed pair, identifiers are unique |
| Provider | `MemoryProvider` | `MemoryProvider::new` | a store; a call counter | decides nothing |
| Host | `impl Host` | the composition in `main` | answers `HostState` per call | reported by the adapter; `MemoryHost` is granted and supported |
| Service | `Service<P, H>` | `Service::new(engine, provider, host)` | an `Engine`, a provider, a host | the only place a decision meets a provider |
| Call reply | `CallReply` | `Service::call` only | `Served(SearchResult)`, `NoSuchOperation`, `Invalid(Field)`, `Denied`, `Unsupported`, `PermissionRequired`, `Failed(MailError)` | what the caller may be told; carries no reason, rule or revision |
| Caller | `sammy_core::Caller` | `endpoint`, per accepted connection | `Verified(local_endpoint())` | the connection's verdict |
| Request line | bytes | a client, through the bridge | one JSON-RPC message | untrusted |
| Parsed message | `mcp::wire::Node` (private) | `mcp::wire::parse` | a JSON tree that keeps every member of every object, in order, and numbers as `f64` | untrusted |
| Reply | `mcp::Reply` | `mcp::Server::handle_line` | at most one line; a `CallClass` for a call | fixed text, plus the request `id`, plus (when served) the result |
| Call class | `mcp::CallClass` | the MCP layer, from a `CallReply` | one of nine names | safe to print |
| Diagnostic | `diag::Line` | `diag` only | one variant per line of cli-and-endpoint.md §3 | a closed set; no variant holds free text |
| Endpoint | `endpoint::Listener` | `endpoint::open(path)` | a bound, restricted, checked socket and its path | `cfg(unix)`; elsewhere `open` returns `Unsupported` |

Signatures: [contracts/mcp-surface.md](./contracts/mcp-surface.md) §2,
[contracts/memory-provider.md](./contracts/memory-provider.md) §2 and §4. The service's:

```rust
pub trait Host { fn state(&self) -> HostState; }

pub struct Service<P, H> { /* private: engine, provider, host */ }

impl<P: MailProvider, H: Host> Service<P, H> {
    pub fn new(engine: Engine, provider: P, host: H) -> Self;
    /// The operations this caller may be shown: `Engine::visible_operations`.
    pub fn visible(&self, caller: &Caller) -> Vec<Operation>;
    /// One call: `Engine::decide`, then `Engine::execute` for an allow. `tool` is the name as
    /// sent; an "ask" is `Denied`.
    pub fn call(
        &self,
        caller: &Caller,
        claimed: &ClaimedMetadata,
        tool: &str,
        arguments: &RawArguments,
    ) -> CallReply;
    pub fn provider(&self) -> &P;
}
```

`Service` has no method that replaces the engine's policy.

## 3. One request

```text
client ── line ──▶ bridge ── same bytes ──▶ endpoint (connection ⇒ Caller::Verified)
                                               │
                                     mcp::Server::handle_line(caller, line)
                                               │  wire::parse  (repeated key? shape? metadata?)
                 ┌─────────────────────────────┼──────────────────────────────┐
           server/discover                tools/list                      tools/call
            fixed result          Service::visible(caller)      arguments → RawArguments
                                   ∩ { mail.search }             Service::call(...)
                                                                        │
                                                          Engine::decide(Call)
                                              ┌────────────┬────────────┴───────────┐
                                           Deny(d)       Ask(_)                 Allow(permit)
                                      d.disclosure()    Denied           Engine::execute(permit, &provider)
                                              │            │               │ recheck; build Authorized
                                              │            │      MemoryProvider::search(Authorized)
                                              │            │        scope → filter → sort → limit
                                              └────────────┴───────────────┤
                                                                       CallReply
                                                                           │
                                              mcp::reply  (T1–T9 of the contract) ── line ──▶ … ──▶ client
                                              diag: "sammy: call outcome=<class>"
```

Only the rightmost path reaches the provider, and only with a value the engine built.

## 4. Mapping rules

| From | To | Rule |
| --- | --- | --- |
| JSON string, number, anything else in `arguments` | `RawValue::Text`, `Number`, `Other` | by JSON type only; no coercion |
| A key repeated in `arguments` | `CallReply::Invalid(field)` without asking the core | contracts/mcp-surface.md §5 |
| `Denial::disclosure()` | `CallReply` | `NoSuchOperation`, `Invalid(f)`, `Denied`, `Unsupported`, `PermissionRequired`, one to one |
| `Decision::Ask(_)` | `CallReply::Denied` | research R10 |
| `Outcome::Refused(denial)` | as a `Denial` | a stale permit cannot occur here (R8) but is mapped |
| `Outcome::Failed(error)` | `CallReply::Failed(error)` | the code is chosen when the reply is written |
| `CallReply` | reply line and `CallClass` | contracts/mcp-surface.md §5 |
| `MessageSummary` | a JSON object of four members | identifier, sender name and address (null when absent), subject, received time |

## 5. Validation rules added

| Value | Rule | Source |
| --- | --- | --- |
| Request line | at most 1 048 576 bytes | research R13 |
| Request `id` | a string, or a number with no fractional part | contracts/mcp-surface.md §3 |
| Any object in a request | no repeated key | research R12 |
| Store document | contracts/memory-provider.md §4 | FR-030 |
| `MemoryStore` | unique mailbox pairs; every message in a listed pair; unique identifiers | FR-030 |
| Endpoint | cli-and-endpoint.md §5 | FR-012 |
| Connections | at most 16 at once | research R8 |

Everything about the three arguments is still validated by the core, and only there.

## 6. Lifecycles

**Service process**

```text
arguments ok ─▶ documents accepted ─▶ endpoint bound, restricted, checked ─▶ serving
     │                 │                          │                            │
   64 usage      65 / 66 refused         73 not restricted / exists     stdin ends (with the flag)
                                         69 unsupported target                 │
                                                                    socket removed; "stopped
                                                                    provider_calls=<n>"; 0
```

The policy in force never changes between "serving" and the end.

**Connection**: accepted → lines answered in order → the peer closes its writing end → replies
already due are written → closed. Nothing a peer sends moves the service's state.

**Bridge process**: connect (74 if it cannot) → copy both ways → the client's end closes: half
close, drain, 0 → or the service's end closes first: 74.

## 7. What never holds text that could leak

| Type | Rule |
| --- | --- |
| `diag::Line` | no variant has a `String`, `&str` or path field; the two that vary hold a `CallClass`, a `u64`, or a loader's defect and position |
| `CallReply`, `CallClass`, `StoreError`, `StoreDefect` | plain enums; `Debug` is safe |
| `StoredMessage`, `MemoryStore`, `MemoryProvider`, `Service`, `mcp::wire::Node`, `mcp::Reply` | no derived `Debug`; hand-written, printing counts or nothing |
| `StoreFileError` | `Display` and `Debug` print the defect and a position built from the format's own key names |

The workspace lint `missing_debug_implementations` stays on; the hand-written implementations
are what satisfy it.
