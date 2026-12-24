# Contract: `mail.search` and the `MailProvider` it is served by

**Feature**: `specs/002-mail-contract` | **Date**: 2026-12-23

This is the contract that `docs/decisions/02-mail.md` must state (its sections 5 and 6) and that
`fixtures/mail/cases.json` makes checkable. Value shapes and validation rules are in
[../data-model.md](../data-model.md), part A; this file gives the behaviour. Reasons for each
choice are in [../research.md](../research.md), R1 to R7 and R11.

"Character" means one Unicode scalar value.

## 1. Request

`mail.search` takes exactly three arguments, all required.

| Argument | Rule |
| --- | --- |
| `mailbox` | A mailbox alias. |
| `subject_contains` | A literal substring, 1 to 256 characters, no control characters. |
| `limit` | A whole number from 1 to 5, judged by value: `5.0` is 5. |

Any other argument makes the request invalid. No argument names an account, a folder, a path, a
caller or an agent. A request is validated in the order: unknown argument, `mailbox`,
`subject_contains`, `limit`; the first failure is the outcome. A missing argument, or a value of
the wrong type, fails that argument. An invalid request never reaches a provider.

## 2. Scope

The alias is resolved only through the owner's binding to one mailbox of one account. The search
reads that mailbox and nothing else:

- not another mailbox of the same account, including mailboxes nested inside the bound one;
- not another account, even one with a mailbox of the same name;
- not a combined or unified view, a search folder or a smart mailbox.

An alias with no binding, or whose binding identifies no mailbox or more than one, gives
`unknown_mailbox`. The provider never guesses.

## 3. Matching

A message matches when its `subject`, as it will be returned (section 6), contains
`subject_contains` as one contiguous run of characters, where:

- the ASCII letters `A`–`Z` and `a`–`z` are compared without regard to case;
- every other character must be identical;
- no Unicode normalization, case folding or locale rule is applied;
- nothing is removed from or added to either text: no trimming, no reply or forward prefix
  handling, no word splitting.

Only the subject is examined. The body and attachments are neither searched nor fetched.

A consequence the document must state: a letter outside ASCII matches only itself, so `É` does
not match `é`. That is a limit of the contract, chosen so that every platform gives the same
answer. A second one: the returned subject has at most 255 characters, so a substring of 256
characters is accepted and can never match (issue #18).

## 4. Order and limit

Matching messages are ordered by `received_at`, newest first. Messages with the same
`received_at` are ordered by `id`, ascending, comparing the UTF-8 bytes of the IDs. The first
`limit` messages are returned.

- Fewer matches than `limit`: all are returned.
- No match: an empty list. Not an error.
- There is no offset, no continuation and no count of further matches. A sixth message cannot be
  obtained.

For any `n` below `m`, the result for limit `n` is the first `n` entries of the result for limit
`m` on the same store.

## 5. Read-only

A search changes nothing: not the unread state of any message, not an unread count, not folder
membership, not any other property of any message. An adapter that cannot guarantee this reports
`unsupported`.

## 6. Result

A result is `{ "messages": [ … ] }` with 0 to `limit` entries. Each entry has exactly four
fields:

| Field | Content |
| --- | --- |
| `id` | Opaque message ID (section 7). |
| `sender` | `{ "name": text or null, "address": text or null }`; name cut to 255 characters, address to 320. |
| `subject` | The stored subject cut to 255 characters. May be empty. |
| `received_at` | `YYYY-MM-DDTHH:MM:SSZ`, UTC, whole seconds; the time the store received the message. Finer precision is cut, not rounded, before ordering. |

Nothing else is returned: no body, preview, recipients, attachment information, read state,
folder or account name, native identifier or count.

`subject`, `sender.name` and `sender.address` are untrusted text. They are returned as text and
have no effect on the scope, limit, order or fields of this or any other search, and cannot
authorize anything.

## 7. Message ID

- Syntax: 1 to 128 characters from `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `_`.
- Opaque: nothing about the account, folder, subject, sender or native identifier can be read
  from it.
- Minimum lifetime: the same message has the same ID, and no other message has it, for as long as
  the message stays in the mailbox it was found in and the provider that issued the ID keeps
  running.
- Bound to the alias and the profile it was returned under; independent of any protocol session
  or connection.
- After a move, a deletion, a provider restart or a change of binding, the ID may be invalid.
  Presenting it then gives `unknown_message`, without a reason. It never comes to identify another
  message.
- A provider may keep IDs valid for longer and says so. None may do less.
- An ID grants nothing. Every later use is decided again by the owner's policy.

## 8. Errors

| Code | Condition |
| --- | --- |
| `invalid_request` | An argument fails section 1. Carries the field name (`mailbox`, `subject_contains`, `limit`, `unknown_field`), never the value. |
| `unknown_mailbox` | Section 2. |
| `unsupported` | The adapter cannot perform the search within this contract on this platform or application. No other route is tried. |
| `permission_required` | A native consent the adapter needs is missing, refused or withdrawn. |
| `unavailable` | The mail application is not installed, not running, has no usable profile or did not answer in time. |
| `provider_failure` | Any other native failure. |
| `unknown_message` | Reserved for later operations that take an ID. |

An error is never accompanied by messages. No error carries message content, the search
substring, an account identifier or native diagnostic text. A denial by the owner's policy is not
one of these errors: a denied call does not reach a provider.

## 9. The provider

Illustrative Rust, to be printed in the document as a shape and **not compiled in this feature**.
Names, the choice between synchronous and asynchronous calls, and the module that will hold these
types are for SP-004 and SP-005.

```rust
pub struct SearchRequest {
    pub mailbox: MailboxAlias,          // validated on construction
    pub subject_contains: SubjectNeedle, // validated on construction
    pub limit: Limit,                    // 1..=5
}

pub struct MessageSummary {
    pub id: MessageId,
    pub sender: Sender,                  // name: Option<String>, address: Option<String>
    pub subject: String,
    pub received_at: ReceivedAt,
}

pub struct SearchResult {
    pub messages: Vec<MessageSummary>,
}

pub enum MailError {
    UnknownMailbox,
    Unsupported,
    PermissionRequired,
    Unavailable,
    ProviderFailure,
    UnknownMessage,
}

pub enum Support {
    Supported,
    Unsupported,
}

pub struct Capabilities {
    pub search: Support,
}

pub trait MailProvider {
    fn capabilities(&self) -> Capabilities;
    fn search(&self, request: &SearchRequest) -> Result<SearchResult, MailError>;
}
```

Rules the shape carries:

1. A `SearchRequest` can only be built from valid values, so `invalid_request` arises where raw
   arguments are turned into one, and a provider never sees an invalid request.
2. A provider is handed a request only after the owner's policy has allowed it. A provider does
   not decide access and holds no policy.
3. A provider is given its alias bindings by the owner's configuration, never by a request.
4. Every provider gives the same result for the same store and request, except that tied messages
   are ordered by that provider's own IDs. One that cannot meet a
   rule on its platform reports `Unsupported`; it does not approximate, and it does not reach the
   mail by another route.
5. The trait has no send, delete, move, mark, attachment or script operation.

## 10. Consistency with the trust decision

| `docs/decisions/01-trust.md` | Here |
| --- | --- |
| One shared local profile; callers cannot be told apart | The request carries no caller, client or agent. Bindings and IDs belong to the profile. |
| A model-supplied name selects nothing | The alias is not an account name; it means only what the owner bound it to. |
| The device decides; a denied call never reaches a provider | Policy denial is not a provider error (section 8). |
| Returned text is untrusted | Section 6. |
| MCP 2026-07-28: no protocol session | An ID's lifetime does not refer to a session (section 7). |

## 11. Shape under MCP 2026-07-28 (not decided here)

For SP-003 and SP-005, from the "Tools" page of that revision (research.md, PD1 to PD4): the name
`mail.search` uses only allowed characters; the three arguments fit an `inputSchema` with
`additionalProperties: false`; the result object fits an `outputSchema` and `structuredContent`;
and the errors of section 8 are of the kind that page calls tool execution errors. The mapping
itself is theirs to decide.

## Consumers

| Consumer | What it relies on |
| --- | --- |
| SP-003 MCP interoperability | Sections 1, 6, 8 and 11, for the tool schema used in interoperability tests. |
| SP-004 Policy engine | Sections 1, 2 and 8: what a policy rule about `mail.search` can refer to, and that denial is separate from provider errors. |
| SP-005 First local MCP search | Everything; its fake provider must reproduce every case in `fixtures/mail/cases.json` (ties: section 9, rule 4). |
| SP-007 macOS mail search, SP-008 Windows mail search | Sections 2 to 8, and the probe results in the document. |
