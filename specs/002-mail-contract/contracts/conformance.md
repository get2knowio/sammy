# Contract: the automated check (`tests/mail_contract.rs`)

**Feature**: `specs/002-mail-contract` | **Date**: 2026-12-23

What the automated check must do for the mail contract to be called deterministic and scoped.
It is one Rust integration test file, run by `cargo test --all-features --locked` on every CI
platform. Reasons are in [../research.md](../research.md), R9 and R10.

## What the file contains

1. **A loader** that reads `fixtures/mail/store.json` and `fixtures/mail/cases.json` (paths built
   from `CARGO_MANIFEST_DIR`), and fails with a clear message on a missing key, an extra key or a
   wrong type.
2. **A reference evaluator**: request validation, then scope, matching, ordering and limit,
   written directly from [mail-search.md](./mail-search.md), sections 1 to 6. It takes the store
   by shared reference and returns either a list of message summaries or an error code.
3. **The checks below**, each a separate `#[test]` function named after its ID.

**The reference evaluator is a test oracle.** It is not the mail provider, not the fake provider
of SP-005, and is not compiled into the `sammy` binary. Nothing in `src/` changes. When SP-005
builds a provider, that provider is run against the same `cases.json`; the oracle stays as an
independent second implementation.

## Checks

| ID | Check | Requirement |
| --- | --- | --- |
| C1 `recorded_cases` | Every case in `cases.json` evaluates to exactly its `expect`: the same IDs in the same order, or the same error code and field. | FR-025, FR-026, FR-027, SC-001, SC-002 |
| C2 `five_result_search` | The case `five-personal-receipts` exists, has limit 5, and returns `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, `p-receipt-02`, the list also being written in the test as a literal, so that an edit to `cases.json` alone cannot change the pass condition. | FR-025, SC-002 |
| C3 `order_independent` | Every case gives the same outcome when the store's messages are presented in at least three other orders: reversed, sorted by ID ascending, and rotated by three places. Orders are fixed, not random. | FR-028, SC-003 |
| C4 `repeatable` | Evaluating every case twice on the same store gives equal outcomes. | FR-028 |
| C5 `order_is_checkable` | In every returned list, each adjacent pair satisfies: earlier entry has a later `received_at`, or the same `received_at` and a smaller `id` by bytes. No ID repeats. | FR-012, FR-028 |
| C6 `scoped` | Every returned ID belongs to a message whose account and mailbox are exactly those bound to the request's alias. | FR-007, FR-029, SC-004 |
| C7 `limit_and_prefix` | Every returned list has at most `limit` entries, and for the receipt search the results for limits 1 to 4 are the leading entries of the result for limit 5. | FR-009, FR-013 |
| C8 `result_fields` | Each returned summary has exactly the keys `id`, `sender`, `subject`, `received_at`; `sender` has exactly `name` and `address`; no `unread`, `role`, `account` or `mailbox` appears; `received_at` has the fixed 20-character form; and each returned `subject` contains the request's substring under the matching rule. | FR-008, FR-010, FR-011, FR-017 |
| C9 `bounds` | On a store built inside the test (not a fixture file): a 300-character subject is returned cut to 255; a substring that occurs only after character 255 does not match; a 256-character substring is accepted and a 257-character one is `invalid_request`; a subject containing `É` matches the substring `É` and not `é`; the substrings `*`, `"`, `'` and `\` match only subjects that contain that character; an empty subject matches nothing and a message with a null sender name and a null sender address is returned with both as null; alias syntax (32 and 33 characters, hyphens at either end, other characters); a missing or wrongly typed argument fails that argument; `5.0` is the limit 5; the validation order; an ambiguous or dangling binding is `unknown_mailbox`; a mailbox nested in the bound one is not searched; tied IDs are ordered by bytes. | FR-006 to FR-010, FR-012, spec edge cases |
| C10 `wrong_rules_change_answers` | For each deliberately wrong variant of the evaluator, at least one recorded case gives a different outcome from the recorded one: (a) alias ignored, all messages searched; (b) mailbox ignored within the account; (c) matching skipped; (d) letter case respected; (e) ties left in stored order; (f) limit ignored; (g) oldest first. | FR-030, SC-004 |
| C11 `fixture_composition` | The store holds exactly: six `personal-receipt` messages in the personal inbox; one `work-receipt` newer than all of them; one `nonmatch` in the personal inbox, newer than all six and not matching `receipt`; one `instruction-subject` in the personal inbox that matches `receipt`; one `sibling-mailbox` message in a mailbox no alias is bound to; and exactly one pair of personal-inbox messages with an identical `received_at`, of which exactly one is in the five-result answer. | FR-022, FR-031 |
| C12 `fixture_hygiene` | IDs are unique and have the MessageId syntax; every `received_at` has the fixed form; every address (accounts and senders) ends in `.example` or `.test`; every alias has the MailboxAlias syntax and binds a mailbox its account lists; every case label is unique; every value in `exercises` is from the allowed list; and each allowed value is used by at least one case. The ID and time format checks are themselves shown to reject malformed values. | FR-023, FR-031, SC-005, SC-008 |
| C13 `store_unchanged` | After all cases have been evaluated, the store value equals a copy taken before. With an evaluator that takes a shared reference this cannot fail; it is kept to state the read-only rule in the suite and says nothing about a native application. | FR-016 (synthetic part only) |

## Rules for the test code

- Standard library plus `serde_json` (development dependency) only. No other crate.
- No `unsafe`, no `unwrap` (the crate warns on `clippy::unwrap_used` and CI denies warnings); use
  `expect` with a message, or return `Result`.
- No platform-specific code, no `#[cfg(target_os)]`, no `#[ignore]`, no network, no environment
  variables other than `CARGO_MANIFEST_DIR`, no clock, no randomness.
- No check may be skipped or weakened to make it pass (constitution VI). A check that fails means
  the fixtures, the expectations or the rules are wrong, and the cause is fixed.
- Failure messages name the case label and the differing IDs. They are synthetic data, so
  printing them is allowed here; this is a test, not Sammy's log.

## What a pass does and does not show

A pass shows that the written rules, applied to the committed fixtures, give the committed
answers, that the answers do not depend on storage order, and that nothing outside the bound
mailbox is returned. It is observed only on the platforms where the test actually ran.

It shows nothing about Apple Mail or Outlook. C13 in particular is not evidence that a native
search leaves unread flags alone.
