# Data Model: Implement macOS Mail Search

**Feature**: `specs/007-macos-mail-search` | **Spec**: [spec.md](./spec.md) | **Contracts**: [contracts/](./contracts/)

The values this feature adds, who creates each, and how one search moves through them. Values of
specs 004 to 006 that are not listed are unchanged. Type and field names are proposals for the
implementer; the relationships and rules are the contract.

## 1. Where each value lives

| Package | May depend on | Gains |
| --- | --- | --- |
| `sammy-core` | nothing | **nothing**; not edited |
| `sammy-mail-memory` | `sammy-core` | nothing; not edited |
| `sammy-mail-apple` (new) | `sammy-core` | `AppleMailProvider`, `Transport`, `TransportError`, `FixedScript`, `Target`, `SystemTransport`, `SUPPORTED`, `IdSource`, `ProcessKey`, the bounds; privately: the answer parser, normalization, the bounded runner |
| `sammy` (root) | the three above, `serde`, `serde_json` | `provider::{Provider, ProviderHost, AppleMailHost}`, `cli::Source`, `diag::Line::AppleMailUnsupported`; the example `apple_mail_native_check` |

## 2. Entities

| Entity | Type | Created by | Holds | Trust |
| --- | --- | --- | --- | --- |
| Binding | `sammy_core::Binding` (unchanged) | the owner's policy | alias; `account` = Mail's account identifier; `mailbox` = the mailbox's name in that account | the owner's own configuration; reaches the provider only inside `Authorized` |
| Fixed script | `sammy_mail_apple::FixedScript` | `FixedScript::search()` only; no public constructor | the entry line and the body, both `&'static str` | part of the reviewed source; never varies |
| Target | `sammy_mail_apple::Target<'a>` | the provider, from `Authorized::binding()` | the account and the mailbox, borrowed | the only values that accompany the script; redacted `Debug` |
| Transport | `impl Transport` | `main` (the system transport); a test (a stand-in) | nothing the provider can see | carries bytes; decides nothing |
| Transport error | `TransportError` | a transport | one of four kinds, no text | — |
| Answer | private `Answer` | the parser, from the transport's bytes | `Messages(Vec<HeaderRecord>)` or `Failed(Kind)` | untrusted until parsed; parsing is total and strict |
| Failure kind | private `Kind` | the parser | the nine named kinds, or `Event(i64)` | a closed set; an unknown kind is a parse failure |
| Header record | private `HeaderRecord` | the parser | native identifier (text), received milliseconds (`i64`), subject and sender as optional UTF-16 code units | text from Mail: untrusted, never formatted, never logged |
| Message summary | `sammy_core::MessageSummary` (unchanged) | the provider, per record | the four fields of decision 02 | untrusted text for the caller |
| Message identifier | `sammy_core::MessageId` (unchanged) | the provider, from `IdSource::digest` | sixteen hexadecimal digits | opaque; valid for this run of the provider |
| Identifier source | `impl IdSource` | `ProcessKey::new()` in `main`; fixed fakes in tests | a key | the key never leaves the process |
| Source | `cli::Source` | `cli::parse` | `Synthetic { store, bodies }` or `AppleMail` | the owner's command line |
| Provider | `provider::Provider` | `main` | one of the two providers | — |
| Host | `provider::ProviderHost` | `main` | one of the two hosts; `AppleMailHost` holds nothing | reports capability and permission to the core before each decision |
| Contract store (tests) | `ContractStore` in `tests/support/provider_contract.rs` | a test, from `store.json` or by hand | accounts, mailboxes, messages with labels | synthetic |
| Native checklist row | a table row in `docs/verification/macos.md` | this feature, as "not observed"; later a person | step, command, expectation, state, and once observed: date, host, versions, result | evidence |

## 3. One search

```text
caller ──tools/call──▶ Service ──HostState (ProviderHost)──▶ Engine::decide
                                                                 │
                         denied / invalid / unsupported / permission ──▶ reply; provider not called
                                                                 │ allowed
                                                        Dispatch::run
                                                                 │ Authorized<SearchRequest>
                                                    AppleMailProvider::search
                                    lock ─▶ Target(binding) ─▶ Transport::run(FixedScript, Target)
                                                                 │ bytes            (macOS: osascript ─▶ Mail)
                                              parse ─▶ Answer ─▶ normalize ─▶ filter ─▶ sort ─▶ limit
                                                                 │
                                       SearchResult or MailError ─▶ Dispatch (generation check) ─▶ reply + audit
```

The request's alias, search text and limit are read only after the transport has returned, and
only in Rust.

## 4. Rules

| Rule | Where it is enforced |
| --- | --- |
| The provider runs only with `Authorized` | the core's types (unchanged) |
| Only the binding's two values accompany the script | `Target` is built in one function from `Authorized::binding()`; A02 to A04 |
| The script cannot vary | `FixedScript` has no constructor; S08 |
| The script only reads headers | S01 to S11; natively N10 to N12 |
| Exactly one account and one mailbox | the script (`only`); A15 to A19; H03 |
| An answer is all or nothing | the parser; A22, A23 |
| Matching, order, tie-break, limit are decision 02's | the provider, in Rust; P01 to P14 |
| One call at a time; no child outlives a call | the lock; the runner kills and reaps; A32, T02, T03 |
| No text from Mail, the binding or the caller in any `Debug`, error, diagnostic or audit record | types carry no text in errors; J5, A30 |
| Off macOS nothing can be started | `SystemTransport::run` returns `Unsupported`; the runner is not compiled into the product; T08, D12 |

## 5. State

The provider keeps: the transport, the identifier source, the lock, a call counter. It keeps no
message, no identifier table and no record of consent between calls.

A native checklist row moves one way: `not observed` → `observed` (with date, host, versions and
result). A row is never deleted, and an observation that contradicts the expectation is recorded
as it was seen.
