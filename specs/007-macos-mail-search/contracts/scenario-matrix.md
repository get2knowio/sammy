# Contract: the scenario matrix

**Feature**: `specs/007-macos-mail-search` | **Spec**: [spec.md](../spec.md)

Every row the tests hold the code to, and where each runs. A row is a statement to be made true
and then seen: nothing here has been run. "Everywhere" means all six CI legs. No row in sections
2 to 11 contacts Apple Mail; the rows that do are the native rows of
[native-checklist.md](./native-checklist.md), which no automated job runs.

Row identifiers continue those of earlier specs where a family exists (X from X31, D from D10).

## 1. Fixtures, policies and defaults

- Store: `fixtures/mail/store.json`; cases: `fixtures/mail/cases.json`. Neither is edited.
- Policies: `all-bound` and `example` of `tests/support/mod.rs`, whose bindings (`personal` /
  `INBOX`, `work` / `INBOX`) are used unchanged: for the stand-in, the fixture's account key
  plays the part of Mail's account identifier.
- **Contract store**: accounts, their mailboxes, and messages (label, account, mailbox, sender
  name and address, subject, received instant in milliseconds). Built from `store.json` or in a
  test.
- **Stand-in transport** (`tests/support/apple_stand_in.rs`): implements `Transport`. From a
  contract store and a `Target` it produces the answer the fixed script would (its own encoder,
  written from apple-mail-provider.md §4, sharing no code with the crate's parser); or a
  scripted answer or `TransportError`. It records every call: the script text and the two
  arguments. A gated variant blocks inside `run` until the test opens it.
- **Fixed identifier sources**: `Ascending` and `Descending`, two `IdSource`s under which the
  tied pair `p-receipt-02`, `p-receipt-03` sorts one way and the other.
- Default request: `personal-inbox`, `receipt`, limit 5.

## 2. The shared provider contract (`tests/provider_contract.rs`, everywhere)

Written once in `tests/support/provider_contract.rs` against `MailProvider`, always through
`Engine::decide` and `Engine::execute`. Run against `MemoryProvider` (identifiers are the labels)
and `AppleMailProvider` over the stand-in, with `Ascending` and again with `Descending`
(identifiers are its own). Results are compared by message: a returned message is mapped to its
fixture label by its subject.

| Row | Statement |
| --- | --- |
| P01 | Each of the 23 recorded cases has its recorded outcome. A case served by the provider returns the recorded messages in the recorded order, except that for a provider with its own identifiers the tied pair is in ascending order of those identifiers, and where only one of the pair is inside the limit it is the one with the smaller identifier. Cases refused before the provider are refused with zero provider calls: `invalid_request`, and the two cases that name an unbound alias, which the policy core denies (`denied`, no matching rule) rather than answering their recorded `unknown_mailbox` |
| P02 | The five-result search, written as a literal: `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, then the tied member the rule gives |
| P03 | The same outcomes with the store's messages reversed, sorted by label, and rotated |
| P04 | The same result, with the same identifiers, on a second and a third call to one provider |
| P05 | No returned message lies outside the bound mailbox: nothing from `work`, nothing from `Archive`; and with the alias bound to `work` / `INBOX`, nothing from `personal` although the mailbox name is the same |
| P06 | Filter before limit: with five newer non-matching messages, the matches are still returned |
| P07 | Scope before limit: with five newer matching messages in another mailbox, the bound mailbox's matches are returned |
| P08 | A tie at the cut is broken by identifier bytes, ascending |
| P09 | A binding the store does not have gives `unknown_mailbox` |
| P10 | Only ASCII letters ignore case: `É` does not match `é`; `RECEIPT` matches `receipt` |
| P11 | Each returned message has the store's sender name, sender address, subject and received time, the time as `YYYY-MM-DDTHH:MM:SSZ`; a 300-character subject and name come back as 255 characters and a 400-character address as 320; a needle found only beyond character 255 does not match |
| P12 | Every identifier matches decision 02's syntax; identifiers within a result are distinct |
| P13 | An empty mailbox gives an empty list; a message with an empty subject is never returned |
| P14 | For limits 1 to 4 the result is a prefix of the result for limit 5 |

## 3. The Apple Mail provider over the stand-in

In `tests/apple_mail_provider.rs` (everywhere) unless the row says "unit", which means a unit
test inside `crates/sammy-mail-apple/src/` (everywhere).

| Row | Statement |
| --- | --- |
| A01 | Zero transport calls for: a policy denial, an invalid request in each field, an unknown operation, an unbound alias, a locked engine, a host that reports search unsupported, a host that reports the permission missing |
| A02 | A served search calls the transport exactly once, with `FixedScript::search()` and the arguments `a:personal` and `m:INBOX`, byte for byte |
| A03 | With the search text `zq-seeded-needle-7193` and limit 3, neither the text, nor `3` as an argument, nor the alias `personal-inbox` appears in what the transport was given |
| A04 | Two different searches of one alias give the transport identical input; a search of the other alias differs only in the two arguments |
| A05 | Through `Service` with `AppleMailHost`'s state: `mail.read` under `example` and under a policy that allows reading is answered `unsupported`; zero transport calls |
| A06 | `read` and `preview` are the trait's defaults (a structural check that the crate does not implement them) |
| A07 | Answer `error event -1743` gives `permission_required` |
| A08 | Answer `error event -1744` gives `permission_required` |
| A09 | Answer `error not-running` gives `unavailable` |
| A10 | Answer `error no-application` gives `unavailable` |
| A11 | `TransportError::NotStarted` gives `unavailable` |
| A12 | `TransportError::TimedOut` gives `unavailable`; the next call, answered normally, is served |
| A13 | `TransportError::TooLarge` gives `unsupported` |
| A14 | Answer `error too-many` gives `unsupported`; an `ok` answer stating 5,001 messages gives `provider_failure` |
| A15 | Answer `error account-missing` gives `unknown_mailbox` |
| A16 | Answer `error account-ambiguous` gives `unknown_mailbox` |
| A17 | Answer `error mailbox-missing` gives `unknown_mailbox` |
| A18 | Answer `error mailbox-ambiguous` gives `unknown_mailbox` (duplicate mailbox names within the account) |
| A19 | A stand-in store with `INBOX` in two accounts: each alias reads its own account's mailbox (duplicate mailbox names across accounts) |
| A20 | Answer `error changed` or `error internal` gives `provider_failure` |
| A21 | `error event -600` and `error event -1712` give `unavailable`; `-1728`, `0`, `1`, `-1` and `2147483647` give `provider_failure` |
| A22 | unit. Each malformed answer is refused and yields no message: empty; a wrong header; a wrong version; no `end`; text after `end`; a second trailing line feed; `ok` with a count above or below the lines present; a count with a sign, a leading zero or a letter; a message line with three or five fields; two spaces; a tab; a carriage return; upper-case hexadecimal; a hex length not a multiple of four; an identifier of `-` or `=`; `-0` milliseconds; seventeen digits; an unknown kind; `event` with no number or with eleven digits; a non-ASCII byte; a NUL. In addition, every proper prefix of one valid three-message answer, and that answer with each single byte in turn replaced by `x`, is either refused or parses without a panic, and no prefix is accepted |
| A23 | unit. The same native identifier twice gives `provider_failure`; so do two messages with one digest (a constant `IdSource`) |
| A24 | unit. Milliseconds to time: 0; 999 (cut, not rounded, to second 0); 1,000; -1 (second -1, 1969-12-31T23:59:59Z); the fixtures' ten instants; 2024-02-29 and 2100-03-01; the last second of year 9999 is accepted and the next is `provider_failure`; year -1 is `provider_failure`. Ordering uses the cut time: 18:30:00.900 and 18:30:00.100 tie |
| A25 | unit. The sender rule: `Fixture Books <orders@books.example>`; `"Books, Fixture" <o@b.example>`; `<o@b.example>`; `o@b.example`; `Fixture Books`; `a b@c`; empty; spaces only; `Name <>`; `<<a@b>>`; `Name <a@b> trailing`; a name of 300 characters; each with its expected name and address |
| A26 | unit. Decoding: a character outside the Basic Multilingual Plane; an unpaired high and an unpaired low surrogate each become U+FFFD; a line feed, a tab and U+0000 are kept |
| A27 | Subject `-` and `=` both give the empty subject; a subject of 512 code units is cut to 255 characters and matched as cut |
| A28 | Identifiers: sixteen lowercase hexadecimal digits; equal on repeat within one provider; different under `Ascending` and `Descending`; none contains the native identifier's digits as given by the stand-in (the stand-in uses native identifiers such as `900001`); under `ProcessKey`, two providers built in one test give different identifiers for the same message |
| A29 | With `Ascending` the five-result search ends in `p-receipt-02`, with `Descending` in `p-receipt-03` |
| A30 | Through `Service`, for each of A07 to A21: the reply is the fixed code with no message; the diagnostics and the audit record hold no seeded text (the account `acct-SEED-41`, the mailbox `Box-SEED-52`, a subject and a sender from the stand-in, the search text) |
| A31 | With the gated stand-in: the policy is revoked while the transport is inside `run`; the call is answered `denied` and recorded as suppressed. After a reload that rebinds the alias, the next search's transport arguments are the new binding's |
| A32 | Eight threads search at once behind a barrier, over many repetitions: the stand-in never sees two calls in progress, and all eight are served |
| A33 | The instruction-like subject is returned as text; the following call is decided and served exactly as before it |
| A34 | With a transport that answers `Unsupported`: called through a host that says search is supported, the answer is `unsupported`; with `AppleMailHost`'s state for an unsupported platform, the transport is not called |
| A35 | unit. `Target::arguments` for an account `-x y` and a mailbox of 256 characters including non-ASCII: two strings, prefixed, otherwise unchanged |

## 4. The fixed script's text (`crates/sammy-mail-apple/tests/script.rs`, everywhere)

| Row | Statement (apple-mail-provider.md §3.3) |
| --- | --- |
| S01 | The entry is the one fixed line; the body does not contain `Application` |
| S02 | Every `.identifier` is on the allow-list of eleven Mail terms and seven language members |
| S03 | No member is assigned to, incremented or decremented |
| S04 | Computed access only on the six local arrays and `argv`, with the loop index or a literal number |
| S05 | No identifier token of the deny-list occurs |
| S06 | The script is ASCII, has no backtick, and is at most 8 KiB; its string literals are the listed ones |
| S07 | The one number the script compares the message count with equals `MAX_MESSAGES`; the header text equals the parser's; each error kind the script can return is one the parser knows, and the reverse (the last two are a unit test in `src/answer.rs`, because the parser is private) |
| S08 | `FixedScript` cannot be built outside the crate (`compile_fail` documentation test, beside a compiling twin that uses `FixedScript::search()`) |
| S09 | Every name that is not a member is on the list of the script's own names, its keywords, `String`, `Math` and, in the entry, `Application` |
| S10 | What is reached from `mail`, `boxes`, `box` and `messages` is exactly the thirteen chains of the contract, in order |
| S11 | The script equals the text of apple-mail-provider.md §3.1 and §3.2 and of `docs/verification/macos.md` |
| S12 | Amended by spec 011 (2026-12-27): every request of Mail is checked against the limit: the start is noted in `main`, and `late(started, limit)` stands before the first of the ten requests and between every two |
| S13 | Amended by spec 011 (2026-12-27): the one number over 5,000 is the entry's, `DEADLINE` in milliseconds; `Date` occurs only as `Date.now()`. S02 now allows an eighth language member, `now`. The rows SL01 to SL06 of [spec 011's matrix](../../011-no-orphaned-work/contracts/scenario-matrix.md) test the limit itself |

## 5. The transport (`crates/sammy-mail-apple/src/transport/`, unit)

T01 to T07 and T10 to T15 test the bounded runner with ordinary programs and run on the four Linux and macOS
legs (`cfg(unix)`). They start no script runner.

| Row | Where | Statement |
| --- | --- | --- |
| T01 | unix | The output of `/bin/echo` is returned whole |
| T02 | unix | A program that does not finish (`/bin/sleep 600`) with a deadline of 200 ms: `TimedOut`, and the child has been reaped |
| T03 | unix | A program that writes without end (`/usr/bin/yes`) under a bound of 1 KiB: `TooLarge`, and the child has been reaped |
| T04 | unix | A program that does not exist: `NotStarted` |
| T05 | unix | `/usr/bin/env` under the runner prints nothing: the environment is empty |
| T06 | unix | A program that writes only to standard error gives an empty output and no error text |
| T07 | unix | Arguments `-n`, `a b`, and a non-ASCII word reach `/usr/bin/printf` unchanged and unsplit |
| T08 | not macOS | `SUPPORTED` is false; `SystemTransport::new().run(..)` is `Unsupported` |
| T09 | macOS | `SUPPORTED` is true. The system transport is **not** run |
| T10 | unix | A program that ignores the terminating signals is ended and reaped at the deadline |
| T11 | unix | `TimedOut`, at the deadline, for a program that closes its output and goes on, one that wrote part of an answer, and one whose child keeps the pipe open |
| T12 | unix | A failing exit status or a death by signal adds nothing: the output is what the parser judges |
| T13 | unix | 4 MiB, far more than a pipe holds, is returned whole within the bound |
| T14 | unix | An argument with a NUL starts nothing: `NotStarted` |
| T15 | unix | Standard input is empty and the working directory is `/` |

## 6. The script under the real runner, against a stand-in (unit tests in `crates/sammy-mail-apple/src/transport/system.rs`, macOS legs only)

The harness is the product's script body preceded by an entry line that passes a JavaScript
object imitating the Mail terms of the allow-list, filled from data written into the harness
text. It is run with `/usr/bin/osascript` and the same options, argument shape and empty
environment as the system transport (one private function builds the command for both, which is
why these are unit tests: no public function runs a script other than the fixed one). **It
addresses no application.**

| Row | Statement |
| --- | --- |
| H01 | The fixture messages of both inboxes behind the JavaScript stand-in: the output parses, and the parsed messages equal the ones the test wrote in |
| H02 | An account `-x y z` and a mailbox with non-ASCII characters, 256 characters long, reach the script intact |
| H03 | Each failure: not running; `locate` throws; account missing; an account identifier that differs from the bound one only in letter case, or only by a trailing space, is missing (exact comparison); account twice; mailbox missing; mailbox twice; 5,001 messages; identifiers changing between the two reads; a mailbox added before the others while the script runs (`changed`); a thrown object with `errorNumber` -1743; a thrown string. Each gives its kind |
| H04 | Order: not running wins over a missing account; a missing account over a missing mailbox; a missing mailbox over too many messages |
| H05 | Text and time: a subject of 600 UTF-16 units is cut to 512; null, undefined and empty subjects and senders give `-`, `-`, `=`; an astral character, a line feed and a NUL survive; a date with milliseconds; a missing date gives `internal` |
| H06 | The harness text contains `Application` nowhere; it was run with six arguments and an empty environment |
| H07 | The runner alone, without the script's logic: two arguments, `-e`-like and non-ASCII values included, arrive as given, and the result is printed followed by one line feed |

A failed row prints the raw bytes of every answer, and, where the runner gave none or not an
answer, the exit status, standard output and standard error of two more runs, one with an empty
and one with the inherited environment.

The harness waits 120 seconds rather than the product's 30, so that a slow test machine does not
fail a row that is not about the deadline.

A counterpart for other targets is T08. These rows show that the runner and the language behave
as apple-mail-provider.md §2 assumes. They show nothing about Mail.

## 7. The command line (`src/cli.rs`, unit, everywhere)

| Row | Statement |
| --- | --- |
| CL01 | `serve ... --apple-mail` parses to `Source::AppleMail` |
| CL02 | `serve ... --store s` and `--store s --bodies b` parse to `Source::Synthetic` as before |
| CL03 | Usage errors: both sources; `--apple-mail --bodies b`; neither; `--apple-mail` twice; `--apple-mail` on `bridge` and on `owner` |
| CL04 | The usage text names the alternative and is one line |

## 8. The executable (`tests/apple_mail_executable.rs`)

| Row | Where | Statement |
| --- | --- | --- |
| X31 | Linux | `sammy serve --apple-mail`: the line `sammy: apple mail unsupported on this platform`, then `sammy: serving`; through the bridge a permitted search is answered `unsupported`; the audit record is a denial with reason `unsupported`; the stop line reports zero provider calls |
| X32 | Linux | The same service: `mail.read` is answered `unsupported` |
| X33 | unix | Usage errors of CL03 against the executable: status 64, the usage line, nothing created |
| X34 | macOS | `sammy serve --apple-mail`: `sammy: serving` without the unsupported line; `tools/list` answers; the service stops in order. **No `tools/call` is sent**, so Mail is not contacted |
| X35 | not unix | `sammy serve --apple-mail`: `sammy: unsupported on this platform`, status 69 |

## 9. Verification tools

| Row | Where | Statement |
| --- | --- | --- |
| F01 | everywhere (`tests/mail_eml.rs`) | The ten files under `fixtures/mail/eml/` are exactly what the generator in the test produces from `store.json`: one per label, with `Date`, `From`, `To`, `Subject`, `Message-ID` and a one-line body that says it is synthetic |
| F02 | everywhere | Every address in them is on a reserved `.example` domain |
| E01 | everywhere | `examples/apple_mail_native_check.rs` builds and passes clippy (it is part of `--all-targets`) |
| E02 | by hand, Linux | Run without a Mac, it prints one line per recorded case, `unsupported` for every case that reaches the provider, and exits with status 69 |

## 10. Structure

| Row | Where | Statement |
| --- | --- | --- |
| D10 | `tests/independence.rs` | The root package has five dependencies: the four it had and `sammy-mail-apple`; no other table |
| D11 | `crates/sammy-mail-apple/tests/independence.rs` | The crate's manifest lists `sammy-core` alone and has no other dependency or target table |
| D12 | same | In the crate's sources: `Command::new` occurs once, in `src/transport/runner.rs`; the text `osascript` occurs in `src/transport/system.rs` alone, and once outside its tests; `cfg(` other than `cfg(test)` occurs only in `src/transport/mod.rs` and `src/lib.rs` (the `SUPPORTED` constant), and `mod.rs` gates `runner` with `any(target_os = "macos", all(unix, test))` and `system` with `target_os = "macos"`; `unsafe`, `serde`, `std::env`, `std::fs` and `std::net` do not occur |
| D13 | `tests/independence.rs` | Under `src/`, `sammy_mail_apple` is named only in `provider.rs` and `main.rs`; the existing rules (no `Command`, no `cfg(` outside `endpoint/mod.rs`) still hold with the new file |
| D14 | `tests/workspace_layout.rs` | `crates/sammy-mail-apple` is a member and a default member |

## 11. Invariants, asserted across the rows above

| | Statement |
| --- | --- |
| J1 | A reply that is not a served result carries no message |
| J2 | One provider call makes at most one transport call |
| J3 | No test hands `SystemTransport` to a search. It is named in tests only in T08, T09 and the structure checks |
| J4 | No test sleeps for a fixed time; T02's wait is the deadline under test |
| J5 | `Debug` output of `Target`, the parsed answer, a header record and the provider contains no text they hold (a redaction test in the crate) |

## 12. Tests of earlier specs that change (FR-049)

| File | Statement that changes | To |
| --- | --- | --- |
| `tests/independence.rs` | the list of four dependency names | five, with `sammy-mail-apple` third |
| `tests/workspace_layout.rs` | asserts on members | one more assertion (D14); none removed |
| `src/diag.rs` unit test `every_line_is_the_contract_text` | the usage line it quotes, and one row for the new line | the new usage line; `Line::AppleMailUnsupported` |
| `src/cli.rs` unit tests | every `Serve { store, bodies, .. }` literal or field access | `source: Source::Synthetic { .. }`; `everything_else_is_a_usage_error` keeps every line it has (a missing `--store` is still a usage error when `--apple-mail` is absent) |
| `tests/executable.rs` | the `USAGE` constant (the full usage line) | the new usage line of service-selection.md §1; the assertions that use it are unchanged |
| `tests/approvals_executable.rs`, other executable tests | none expected; any statement that quotes the usage line changes to the new text and is listed in the record |
| `experiments/mcp/` | none: the probe starts `serve` with `--store` |

Nothing else in a test of specs 002 to 006 may change.

## 13. Breakages (research R21)

Each is made, a named row is seen to fail, and it is reverted.

| | Breakage | Must fail |
| --- | --- | --- |
| B1 | Pass the search text to the transport: a `Target` holds two values, so it is appended to the mailbox argument | A02, A03 |
| B2 | Take the account from the request's alias instead of the binding | A02, P05 |
| B3 | Skip the mailbox-ambiguous mapping (treat as the first match) | A18 |
| B4 | Map `event -1743` to `provider_failure` | A07 |
| B5 | Round milliseconds instead of cutting | A24 |
| B6 | Limit before filtering | P06 |
| B7 | Use the native identifier as the message identifier | A28 |
| B8 | Accept an answer without `end` | A22 |
| B9 | Add `.content()` to the script | S02, S05 |
| B10 | Add `messages[0].readStatus = true` to the script | S03, S05 |
| B11 | Remove the lock | A32 |
| B12 | Make `AppleMailHost` report search supported off macOS | X31 |

## 14. Requirements to rows

| Requirement | Rows | 
| --- | --- |
| FR-001 | the deliverables check of tasks.md T063 |
| FR-002 | D10, D11; A01; quickstart.md §1 (`git diff` of the core is empty) |
| FR-003 | A05, A06, S05, X32 |
| FR-004 | P05, P07, S02, S05, H01; N11, N15 |
| FR-005 | A15 to A19, H03; N09, N16 |
| FR-006 | H02, H03 |
| FR-007 | P01, P03, P06, P08, P10, P14; S05 (`whose`) |
| FR-008 | P11, A24 to A27; N13, N14 |
| FR-009 | P04, P12, A28, A29; N19 |
| FR-010 | S01, S08, D12 |
| FR-011 | A02, A03, A04 |
| FR-012 | S02 to S06, S09 to S11 |
| FR-013 | T02 to T07, T10 to T15, H06, D12 |
| FR-014 | A09, S05; N08 |
| FR-015 | D12, D13 |
| FR-016 | A32 |
| FR-017 | A13, A14, H03 |
| FR-020 | J1, J2; A07 to A21 |
| FR-021 | A07, A08; N06, N07 |
| FR-022 | A09 to A12; N08 |
| FR-023 | A15 to A18; N09 |
| FR-024 | A20 to A23 |
| FR-025 | A34, T08, X31 |
| FR-026 | H04; apple-mail-provider.md §6 |
| FR-027 | A30, J5 |
| FR-028 | A12, T02, T03 |
| FR-029 | A22 |
| FR-030 | CL01 to CL04, X33 |
| FR-031 | §12; the unchanged tests of specs 005 and 006 (tasks.md T039) |
| FR-032 | A02 (the binding's values are what is used); D13 |
| FR-033 | X31, X35 |
| FR-034 | D12, D13 |
| FR-035 | A31 |
| FR-036 | the record, sections 13 and 15 (verification-record.md) |
| FR-037 | P01 to P14 |
| FR-038 | A01 to A35 |
| FR-039 | H01 to H07, J3, X34 |
| FR-040 to FR-043 | the record (verification-record.md §2); native-checklist.md |
| FR-044 | E01, E02; N11 |
| FR-045 | N10, N12 (the helper is checked by reading; it is never run by a test) |
| FR-046 | B1 to B12 |
| FR-047 | tasks.md T065 |
| FR-048 | tasks.md T050, T052 to T062 |
| FR-049 | §12 |

## 15. Native rows

N01 to N22 of [native-checklist.md](./native-checklist.md). None is run by a test, none is done
in this run, and each is "not observed" until a person on a prepared Mac records it.
