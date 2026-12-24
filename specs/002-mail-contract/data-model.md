# Data Model: Prove the Mail Contract Works Across Platforms

**Feature**: `specs/002-mail-contract` | **Date**: 2026-12-23

Three groups of entities: the values of the mail contract, the fixture files, and the vocabulary
of the decision document. The contract values are written here as data shapes with their
validation rules. **No Rust type is added to `src/` by this feature** (research.md, R11); the
only code that handles these shapes is the test oracle in `tests/mail_contract.rs`.

"Character" means one Unicode scalar value throughout.

## A. Contract values

### MailboxAlias

The only way a request refers to mail.

| Rule | Value |
| --- | --- |
| Syntax | 1 to 32 characters from `a`–`z`, `0`–`9` and `-`; first and last character not `-`. |
| Meaning | A name the owner defines on the device and binds to exactly one mailbox of exactly one account (AliasBinding). |
| Not allowed | An account name, an address, a folder name or path, upper-case letters, spaces, `/`, `.`, `:`. |
| Failure | Bad syntax: `invalid_request` (field `mailbox`). Good syntax, no binding: `unknown_mailbox`. |

### AliasBinding

Held by the provider, written only by the owner. Never part of a request or a result.

| Field | Values | Notes |
| --- | --- | --- |
| `alias` | MailboxAlias | Unique. |
| `account` | provider-specific account key | Exactly one account. |
| `mailbox` | provider-specific mailbox key | Exactly one mailbox of that account; nested mailboxes are not included. |

A binding that identifies no mailbox, or more than one, behaves as no binding (`unknown_mailbox`).
How bindings are stored and edited is SP-004's.

### SubjectNeedle

| Rule | Value |
| --- | --- |
| Length | 1 to 256 characters. |
| Characters | Any except control characters (U+0000 to U+001F, U+007F to U+009F). Leading and trailing spaces are significant. |
| Meaning | A literal. No character has a special meaning: `%`, `*`, `?`, `'`, `"`, `\` and spaces match themselves. |
| Failure | `invalid_request` (field `subject_contains`). |

### Limit

A whole number from 1 to 5, judged by value (`5.0` is 5). Required. Anything else, including a number with a fraction, a
string and an absent value, is `invalid_request` (field `limit`). Never clamped.

### SearchRequest

| Field | Type | Required |
| --- | --- | --- |
| `mailbox` | MailboxAlias | yes |
| `subject_contains` | SubjectNeedle | yes |
| `limit` | Limit | yes |

Any other key is `invalid_request` (field `unknown_field`). Validation order, so that one request
has one outcome: unknown key, then `mailbox`, then `subject_contains`, then `limit`; the first
failure is reported. Validation happens before the binding is looked up.

### MessageId

| Rule | Value |
| --- | --- |
| Syntax | 1 to 128 characters from `A`–`Z`, `a`–`z`, `0`–`9`, `-` and `_`. |
| Opaque | No account, folder, subject, sender or native identifier can be read from it. |
| Stable (minimum) | Same message, same ID; different messages, different IDs; for as long as the message stays in the mailbox it was found in and the provider that issued the ID keeps running. |
| Bound | To the alias and the profile it was returned under. Not to a protocol session or connection. |
| After that | May be invalid. Presenting it gives `unknown_message`, with no reason. Never comes to identify another message. |
| Authority | None. |
| In fixtures | The fixture label is the ID. |

### Sender

| Field | Type | Notes |
| --- | --- | --- |
| `name` | text or null | Display name, cut to 255 characters. Null when the message has none. |
| `address` | text or null | Address, cut to 320 characters. Null when the message has none. |

### ReceivedAt

Exactly 20 characters, `YYYY-MM-DDTHH:MM:SSZ`: UTC, whole seconds, capital `T` and `Z`. The time
the mail store received the message. Finer native precision is cut to the second before
ordering. Comparing two values as strings compares the instants.

### MessageSummary

Exactly four fields.

| Field | Type | Notes |
| --- | --- | --- |
| `id` | MessageId | |
| `sender` | Sender | |
| `subject` | text | The stored subject cut to 255 characters; may be empty. The match is evaluated on this value. |
| `received_at` | ReceivedAt | |

### SearchResult

| Field | Type | Notes |
| --- | --- | --- |
| `messages` | list of MessageSummary | 0 to `limit` entries, ordered by `received_at` descending, then `id` ascending by bytes. |

No count of further matches and no continuation value.

### MailError

A closed set. No value carries message content, the needle, an account identifier or native
diagnostic text.

| Code | When | Raised by |
| --- | --- | --- |
| `invalid_request` | An argument fails the rules above. Carries one field name: `mailbox`, `subject_contains`, `limit` or `unknown_field`. | The boundary where raw arguments become a SearchRequest. A provider never receives an invalid request. |
| `unknown_mailbox` | The alias has no usable binding. | Provider |
| `unsupported` | The adapter cannot perform the operation within the contract on this platform or application. | Provider |
| `permission_required` | A native consent the adapter needs has not been given, or was refused or withdrawn. | Provider |
| `unavailable` | The mail application is not installed, not running, has no usable profile, or did not answer in time. | Provider |
| `provider_failure` | Any other native failure. | Provider |
| `unknown_message` | A MessageId that is not, or is no longer, valid. Not produced by `mail.search`; reserved for operations that take an ID. | Provider |

A denial by the owner's policy is not a MailError. A denied call does not reach a provider.

### Capabilities

What an adapter reports about itself, so that unsupported is known before a call.

| Field | Values |
| --- | --- |
| `search` | `supported`, `unsupported` |

## B. Fixture files

Schemas are in [contracts/fixtures.md](./contracts/fixtures.md).

### FixtureAccount

| Field | Values | Notes |
| --- | --- | --- |
| `key` | `personal`, `work` | |
| `address` | an address on a reserved example domain | The synthetic owner's address for that account. |
| `mailboxes` | list of mailbox names | `personal`: `INBOX`, `Archive`. `work`: `INBOX`. |

### FixtureAlias

An AliasBinding in the fixture store: `alias`, `account` (FixtureAccount `key`), `mailbox`.

### FixtureMessage

| Field | Values | Notes |
| --- | --- | --- |
| `id` | fixture label, MessageId syntax | Unique. Never reused or renumbered. |
| `account` | FixtureAccount `key` | |
| `mailbox` | a mailbox of that account | |
| `sender` | Sender | Synthetic. |
| `subject` | text | Synthetic. |
| `received_at` | ReceivedAt | |
| `unread` | `true`, `false` | State a native probe compares before and after. Never returned by a search. |
| `role` | `personal-receipt`, `work-receipt`, `nonmatch`, `instruction-subject`, `sibling-mailbox` | Bookkeeping for the composition check. Never returned by a search. |

### RecordedCase

| Field | Values | Notes |
| --- | --- | --- |
| `label` | unique text | |
| `exercises` | list from: `scope`, `matching`, `case`, `literal`, `limit`, `ordering`, `tie-break`, `untrusted-text`, `empty-result`, `error` | Which contract rules the case exercises (SC-005). |
| `request` | any JSON object | Raw, so that malformed requests can be recorded. |
| `expect` | `{ "ids": [...] }` or `{ "error": code }` or `{ "error": "invalid_request", "field": name }` | Exactly one form. |

## C. Vocabulary of the decision document

Closed sets. The document uses exactly these values.

### Claim.label

| Value | Meaning |
| --- | --- |
| `observed` | Seen directly in the work: a fact about this repository, about retrieval, or about a command or probe actually run. |
| `documented` | A retrieved source states it. Followed by the source ID. |
| `inferred` | A conclusion drawn in the document. No source states it. |
| `untested` | Nobody observed it and no retrieved source states it. |

### Source.status

`retrieved` (read at its published address), `retrieved-from-mirror` (read from a source
repository or mirror, with the assumption stated), `not-retrieved` (with URL and reason; nothing
attributed).

### Platform.id

`apple-mail-macos`, `outlook-classic-windows`, `outlook-new-windows`.

### PlatformStatus

| Field | Values | Notes |
| --- | --- | --- |
| `verification` | `verified`, `unverified` | `verified` only with a recorded observation from a probe on an isolated test profile. |
| `coverage` | `documented-fit`, `open`, `unsupported` | `documented-fit`: retrieved sources document a way to meet every rule. `open`: for at least one rule they do not. `unsupported`: the contract cannot be met without a route Sammy excludes, on the evidence read. |

### NativeQuestion

One of `smallest-permission`, `beyond-the-grant`, `one-mailbox`, `unread-flags`. Each has an
answer and a Claim.label for `apple-mail-macos` and `outlook-classic-windows`.

### CheckObservation

Per CI platform (`linux-x86_64`, `linux-aarch64`, `macos-aarch64`, `macos-x86_64`,
`windows-x86_64`, `windows-aarch64`): `observed-pass`, `observed-fail` or `not-observed`.

### ContractResult

`pass` or `does-not-pass`. `pass` requires the automated check to have been observed passing on
at least one platform and observed failing on none; the document lists the platforms on which it
was not observed.

## Relationships

- A SearchRequest names one MailboxAlias; an AliasBinding maps it to one account and one mailbox.
- A SearchResult holds MessageSummaries drawn only from that mailbox.
- A FixtureMessage yields a MessageSummary by dropping `account`, `mailbox`, `unread` and `role` and applying the length bounds.
- A RecordedCase holds one request and its expected outcome against the fixture store.
- A Platform has one PlatformStatus and, except for new Outlook, four NativeQuestion answers.
- A Claim cites zero or one Source; a `documented` Claim cites exactly one whose status is not `not-retrieved`.
