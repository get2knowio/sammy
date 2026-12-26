# Data Model: Implement Windows Mail Search

**Feature**: `specs/008-windows-mail-search` | **Spec**: [spec.md](./spec.md) | **Contracts**: [contracts/](./contracts/)

The values this feature adds, who creates each, and how one search moves through them. Values of
specs 004 to 007 that are not listed are unchanged. Type and field names are proposals for the
implementer; the relationships and rules are the contract.

## 1. Where each value lives

| Package | May depend on | Gains |
| --- | --- | --- |
| `sammy-core` | nothing | **nothing**; not edited |
| `sammy-mail-memory` | `sammy-core` | nothing; not edited |
| `sammy-mail-apple` | `sammy-core` | nothing; not edited |
| `sammy-mail-outlook` (new) | `sammy-core` | `OutlookProvider`, `Profile`, `Transport`, `TransportError`, `FixedScript`, `Target`, `SystemTransport`, `SUPPORTED`, `IdSource`, `ProcessKey`, the bounds; privately: the answer parser, normalization, the bounded runner |
| `sammy` (root) | the four above, `serde`, `serde_json` | `provider::{Provider::Outlook, ProviderHost::Outlook, OutlookHost}`, `cli::Source::Outlook`, `diag::Line::OutlookUnsupported`; the example `outlook_native_check` |

## 2. Entities

| Entity | Type | Created by | Holds | Trust |
| --- | --- | --- | --- | --- |
| Binding | `sammy_core::Binding` (unchanged) | the owner's policy | alias; `account` = the store's fingerprint (64 lowercase hex digits); `mailbox` = the folder's `EntryID` text (2 to 256 hex digits) | the owner's own configuration; reaches the provider only inside `Authorized`; its shape is checked by the provider before use |
| Profile | `sammy_mail_outlook::Profile` | `Profile::parse`, from the command line, once | the profile name, 1 to 256 characters | the owner's command line; redacted `Debug`; never printed |
| Fixed script | `FixedScript` | `FixedScript::search()` only | the entry and the body, both `&'static str` | part of the reviewed source; never varies |
| Target | `Target<'a>` | the provider, from its `Profile` and `Authorized::binding()`, after the shape check | the profile, the store value and the folder value, borrowed | the only values that accompany the script, as three environment variables of hexadecimal text; redacted `Debug` |
| Transport | `impl Transport` | `main` (the system transport); a test (a stand-in) | nothing the provider can see | carries bytes; decides nothing |
| Transport error | `TransportError` | a transport | one of four kinds, no text | |
| Answer | private `Answer` | the parser, from the transport's bytes | `Messages(Vec<HeaderRecord>)` or `Failed(Kind)` | untrusted until parsed; parsing is total and strict |
| Failure kind | private `Kind` | the parser | the ten named kinds, or `Hresult(i64)` | a closed set; an unknown kind is a parse failure |
| Header record | private `HeaderRecord` | the parser | native identifier (code units), received milliseconds (`i64`), and subject, sender name, address type and address as optional UTF-16 code units | text from Outlook: untrusted, never formatted, never logged |
| Message summary | `sammy_core::MessageSummary` (unchanged) | the provider, per record | the four fields of decision 02 | untrusted text for the caller |
| Message identifier | `sammy_core::MessageId` (unchanged) | the provider, from `IdSource::digest` | sixteen hexadecimal digits | opaque; valid for this run of the provider |
| Identifier source | `impl IdSource` | `ProcessKey::new()` in `main`; fixed fakes in tests | a key | the key never leaves the process |
| Source | `cli::Source` | `cli::parse` | `Synthetic { store, bodies }`, `AppleMail` or `Outlook { profile }` | the owner's command line |
| Provider | `provider::Provider` | `main` | one of the three providers | |
| Host | `provider::ProviderHost` | `main` | one of the three hosts; `OutlookHost` holds nothing | reports capability and permission to the core before each decision |
| Stand-in store (tests) | in `tests/support/outlook_stand_in.rs` | a test, from a `ContractStore` | per account a fake fingerprint, per mailbox a fake folder identifier, messages with a three-part sender; the open profile; switches for "not running", "new Outlook", "fingerprint twice" | synthetic |
| Native checklist row | a table row in `docs/verification/windows.md` | this feature, as "not observed"; later a person | step, command, expectation, state, and once observed: date, host, versions, result | evidence |
| Release row | a row of spec 010's matrix (VO01 to VO13) | this feature amends VO01 to VO05 and adds VO08 to VO13 | class, statement, state | evidence |

## 3. One search

```text
caller ──tools/call──▶ Service ──HostState (ProviderHost)──▶ Engine::decide
                                                                 │
                         denied / invalid / unsupported / permission ──▶ reply; provider not called
                                                                 │ allowed
                                                        Dispatch::run
                                                                 │ Authorized<SearchRequest>
                                                    OutlookProvider::search
                 binding shape check ──bad──▶ unknown_mailbox (no transport call)
                                                                 │ good
                 lock ─▶ Target(profile, binding) ─▶ Transport::run(FixedScript, Target)
                                                                 │ bytes    (Windows: powershell.exe ─▶ COM ─▶ Outlook)
                                              parse ─▶ Answer ─▶ normalize ─▶ filter ─▶ sort ─▶ limit
                                                                 │
                                       SearchResult or MailError ─▶ Dispatch (generation check) ─▶ reply + audit
```

Today the upper half of this picture runs only where the lower half's Windows branch does not
exist: on Windows the service does not start (issue #48). The path from `Engine::decide` down is
what the native-check example exercises on Windows.

The request's alias, search text and limit are read only after the transport has returned, and
only in Rust.

## 4. Rules

| Rule | Where it is enforced |
| --- | --- |
| The provider runs only with `Authorized` | the core's types (unchanged) |
| Only the profile and the binding's two values accompany the script, as hexadecimal text | `Target` is built in one function; the shape check; O02 to O04, O07 |
| The script cannot vary | `FixedScript` has no constructor; PS15 |
| The script only reads header columns of one table | PS01 to PS17; natively NW11 to NW13 |
| The open profile is the owner's; exactly one store; the folder is in it | the script; O11 to O15; HW05 |
| Outlook is attached to, never started; a prompt is never answered | the script's terms (PS11); natively NW04 to NW06 |
| An answer is all or nothing | the parser; O21, O22 |
| Matching, order, tie-break, limit are decision 02's | the provider, in Rust; P01 to P14 |
| One call at a time; no child outlives a call | the lock; the runner kills and reaps; O31, TR02, TR03, TR10, TR12 |
| No text from Outlook, the profile, the binding or the caller in any `Debug`, error, diagnostic or audit record | types carry no text in errors; J10, O29, X44 |
| Off Windows nothing can be started | `SystemTransport::run` returns `Unsupported`; the runner is not compiled into the product; TR13, D17 |
| On Windows the service does not run | `main.rs`, unchanged; X45, VO10 |

## 5. State

The provider keeps: the transport, the identifier source, the profile, the lock, a call counter.
It keeps no message, no identifier table, no COM object and no record of a prompt between calls.

A native checklist row moves one way: `not observed` → `observed` (with date, host, versions and
result), or to "not observable on this host" with the reason. A row is never deleted, and an
observation that contradicts the expectation is recorded as it was seen.
