# Contract: the in-memory provider and its store

**Feature**: `specs/005-local-mcp-search` | **Spec**: [../spec.md](../spec.md) FR-027 to FR-033 | **Research**: R6, R7, R19

## 1. The crate

`crates/sammy-mail-memory`, package `sammy-mail-memory`, a library and a member and default
member of the root workspace. Package fields and lints are inherited from the workspace, as
`crates/sammy-core` does.

```toml
[dependencies]
sammy-core = { path = "../sammy-core" }
```

That is the whole dependency list. There is no `[dev-dependencies]`, `[build-dependencies]` or
`[target.*]` table. `crates/sammy-mail-memory/tests/independence.rs` asserts this, and asserts
that no source file of the crate names `serde`, `rmcp`, `tokio`, `mcp`, `std::fs`, `std::net`,
`std::process`, `std::env`, `unsafe` or a target `cfg`.

The crate reads no file and no text format, opens nothing, and holds no policy.

## 2. Public surface

```rust
/// One message as the store holds it: where it lies, and the four fields a search may return.
/// It has no body and no read state: there is nothing else to leak.
#[derive(Clone, PartialEq, Eq)]
pub struct StoredMessage { /* private: account, mailbox, summary */ }

impl StoredMessage {
    pub fn new(account: String, mailbox: String, summary: MessageSummary) -> Self;
    pub fn account(&self) -> &str;
    pub fn mailbox(&self) -> &str;
    pub fn summary(&self) -> &MessageSummary;
}

/// A synthetic mail store: the mailboxes that exist, and their messages.
#[derive(Clone, PartialEq, Eq)]
pub struct MemoryStore { /* private */ }

impl MemoryStore {
    /// `mailboxes` are (account, mailbox) pairs. Refuses a repeated pair, a message in a pair
    /// that is not listed, and two messages with one identifier.
    pub fn new(
        mailboxes: Vec<(String, String)>,
        messages: Vec<StoredMessage>,
    ) -> Result<Self, StoreError>;
    pub fn mailboxes(&self) -> &[(String, String)];
    pub fn messages(&self) -> &[StoredMessage];
}

/// Why a store was refused, and the index of the offending entry. Holds no text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreError {
    RepeatedMailbox { index: usize },
    MessageOutsideMailboxes { index: usize },
    RepeatedMessageId { index: usize },
}

/// The fake mail provider. Deterministic; changes nothing; counts its calls.
pub struct MemoryProvider { /* private: store, calls: AtomicU64 */ }

impl MemoryProvider {
    pub fn new(store: MemoryStore) -> Self;
    /// How many times `search` has been entered.
    pub fn calls(&self) -> u64;
    pub fn store(&self) -> &MemoryStore;
}

impl MailProvider for MemoryProvider { /* §3 */ }
```

- `MemoryProvider` is `Send + Sync`; a doc-test asserts it. It has no interior mutability but
  the counter.
- No type here derives `Debug` if it holds text. `StoredMessage`, `MemoryStore` and
  `MemoryProvider` have hand-written `Debug` that prints counts only, as the core's
  `SearchResult` does.
- Nothing here can build an `Authorized`: `search` can be reached only through
  `Engine::execute`.

## 3. `search`

Given `Authorized<'_, SearchRequest>`, in this order:

1. Count the call.
2. **Scope.** Take `request.binding()`. If the store has no mailbox pair equal to
   (`binding.account()`, `binding.mailbox()`), character for character, return
   `Err(MailError::UnknownMailbox)`. The alias text is not consulted.
3. **Filter.** Keep the messages whose account and mailbox equal that pair **and** whose subject
   contains `request.request().subject_contains()` as one contiguous run of characters, where
   ASCII letters are compared without regard to case and every other character must be
   identical. Nothing is trimmed, normalized or treated as a wildcard.
4. **Order.** Sort what is kept by `received_at` descending, then by `id` ascending, comparing
   the UTF-8 bytes of each.
5. **Limit.** Keep the first `limit`.
6. Return clones of those summaries. The store is not modified.

Filtering comes before ordering and limiting. A provider that took the newest `limit` messages
and then filtered would return too few, or the wrong ones; rows G1 to G3 of
[scenario-matrix.md](./scenario-matrix.md) §3 exist to fail if it did.

It never returns `Unsupported`, `PermissionRequired`, `Unavailable`, `ProviderFailure` or
`UnknownMessage`. Identifiers are the store's own (the fixture labels): decision 02 §7.

## 4. The store document

Read by `src/store_file.rs` in the root package, never by the crate above.

```rust
pub mod store_file {
    pub const MAX_BYTES: usize = 1 << 20;
    /// Reads and checks a store document. It takes text: nothing here opens a file.
    pub fn load(text: &str) -> Result<MemoryStore, StoreFileError>;
    pub struct StoreFileError { pub defect: StoreDefect, pub at: Position }
    pub enum StoreDefect { /* the rows below */ }
    pub enum Position { Whole, Text { line: usize, column: usize }, Path(String) }
}
```

The format is that of `fixtures/mail/store.json` as `fixtures/mail/README.md` defines it:

```text
{ "schema": 1, "accounts": [ { key, address, mailboxes: [text] } ],
  "aliases": [ { alias, account, mailbox } ],
  "messages": [ { id, account, mailbox, sender: { name: text|null, address: text|null },
                  subject, received_at, unread: boolean, role } ] }
```

Checks, in this order; the first failure is the error and nothing is loaded:

| Defect | Condition | Position |
| --- | --- | --- |
| `TooLarge` | more than `MAX_BYTES` | whole |
| `NotWellFormed` | not one JSON value | line and column; the parser's message is discarded |
| `WrongType` | an object, list, text, boolean or whole number is expected and something else is found | path |
| `DuplicateKey` | an object repeats a key | path of the object |
| `UnknownField` | an object has a key the format does not define | path of the object |
| `MissingField` | a defined key is absent | path of the key |
| `UnsupportedSchema` | `schema` is not 1 | `/schema` |
| `BadMessageId` | `MessageId::parse` refuses an `id` | path |
| `BadReceivedAt` | `ReceivedAt::parse` refuses a `received_at` | path |
| `Inconsistent` | `MemoryStore::new` refuses: a repeated (account, mailbox), a message outside the listed mailboxes, a repeated identifier | path of the entry |

What is kept: for each account, its `key` and each of its `mailboxes`, as the pairs; for each
message, `account`, `mailbox`, and a `MessageSummary` built from `id`, `sender`, `subject` and
`received_at`.

What is checked for shape and then dropped: `aliases` (the owner's bindings are in the policy),
an account's `address`, a message's `unread` and `role`. None of them reaches the provider.

`Display` and `Debug` of `StoreFileError` print the defect's name and the position only. A path
is built from the format's own key names and list indexes, so it holds no text of the document.

## 5. Conformance

`tests/memory_provider.rs`, in the root package, holds the provider to decision 02 through the
engine: scenario-matrix.md §3. In short: the 23 recorded cases, the same three groups and counts
as `tests/policy_fixture_conformance.rs` (12 served with the recorded identifiers in order, 9
`invalid_request` on the recorded field, 2 policy denials with no provider call), the
`unknown_mailbox` answer, the filter-before-limit rows, repeatability, and an unchanged store.
