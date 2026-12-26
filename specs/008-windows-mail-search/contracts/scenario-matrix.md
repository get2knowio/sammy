# Contract: the scenario matrix

**Feature**: `specs/008-windows-mail-search` | **Spec**: [spec.md](../spec.md)

Every row the tests hold the code to, and where each runs. A row is a statement to be made true
and then seen: nothing here has been run. "Everywhere" means all six CI legs. No row in sections
2 to 12 contacts Outlook; the rows that do are the native rows of
[native-checklist.md](./native-checklist.md), which no automated job runs.

Row families: P is spec 007's shared suite, unchanged. O, PS, TR, HW and BW are new. CL, X, E, D
and J continue the numbering of spec 007 (CL from CL05, X from X41, E from E03, D from D15, J
from J6). VO rows are spec 010's.

## 1. Fixtures, policies and defaults

- Store: `fixtures/mail/store.json`; cases: `fixtures/mail/cases.json`. Neither is edited.
- **Stand-in transport** (`tests/support/outlook_stand_in.rs`): implements
  `sammy_mail_outlook::Transport`. It holds a profile name, a contract store, and for each
  account and mailbox of that store a fake fingerprint and a fake folder identifier made by its
  own fixed rule (`fingerprint(name)`: 64 lowercase hexadecimal digits; `folder_id(account,
  mailbox)`: upper-case hexadecimal digits), which are what the policies of these tests bind.
  From a `Target` it produces the answer the fixed script would (its own encoder, written from
  outlook-provider.md §4, sharing no code with the crate's parser), following the script's order
  of checks; or a scripted answer or `TransportError`. It records every call: the script text
  and the three variables. A gated variant blocks inside `run` until the test opens it. It can
  be told that Outlook is not running, that new Outlook is, that another profile is open, and to
  hold one fingerprint twice. It does not compute SHA-256.
- **Sender fields**: a stand-in message has a name, an address type and an address. Fixture
  messages get type `SMTP`.
- **Fixed identifier sources**: `Ascending` and `Descending`, as in spec 007.
- Policies: built by the tests from the stand-in's fingerprints and folder identifiers; the
  profile is `rc-profile` unless the row says otherwise.
- Default request: `personal-inbox`, `receipt`, limit 5.

## 2. The shared provider contract (`tests/provider_contract.rs`, everywhere)

Rows P01 to P14 of spec 007's matrix, with their statements and expectations unchanged, run
against `OutlookProvider` over the stand-in with `Ascending` and again with `Descending`
(`outlook_ascending`, `outlook_descending`), beside the existing `memory`, `apple_mail_ascending`
and `apple_mail_descending`.

| Row | Statement |
| --- | --- |
| P00 | The suite's policies are built through `ProviderUnderTest::binding(account, mailbox) -> (String, String)`, whose default returns the names unchanged. The memory and Apple Mail implementations do not override it, and every row passes for them with the expectations it had. No row's statement, expectation or comparison is edited |
| P01 to P14 | As spec 007, for the Outlook provider. P09's "binding the store does not have" is, for this provider, a well-formed fingerprint that matches no store |

## 3. The Outlook provider over the stand-in

In `tests/outlook_provider.rs` (everywhere) unless the row says "unit", which means a unit test
inside `crates/sammy-mail-outlook/src/` (everywhere).

| Row | Statement |
| --- | --- |
| O01 | Zero transport calls for: a policy denial, an invalid request in each field, an unknown operation, an unbound alias, a locked engine, a host that reports search unsupported, a host that reports the permission missing |
| O02 | A served search calls the transport exactly once, with `FixedScript::search()` and the three variables `SAMMY_OUTLOOK_PROFILE` (the hex text of `rc-profile`), `SAMMY_OUTLOOK_STORE` and `SAMMY_OUTLOOK_FOLDER` (the binding's two values), byte for byte |
| O03 | With the search text `zq-seeded-needle-7193` and limit 3: neither the text, nor its hex text, nor `3` as a value, nor the alias appears in the script or in any variable name or value |
| O04 | Two different searches of one alias give the transport identical input; a search of the other alias differs only in the store and folder values. Every value handed over consists of the characters `0-9a-fA-F` only |
| O05 | Through `Service` with `OutlookHost`'s state: `mail.read` under `example`'s shape and under a policy that allows reading is answered `unsupported`; zero transport calls |
| O06 | `read` and `preview` are the trait's defaults (a structural check that the crate does not implement them) |
| O07 | A binding whose account is: 63 digits; 65 digits; 64 digits with one upper-case; 64 characters with one `g`; a display name. Or whose mailbox is: empty of digits (`zz`); one digit; holds a space; holds a `'`; 256 hexadecimal digits (accepted). Each refused form gives `unknown_mailbox` with zero transport calls |
| O08 | **Missing Outlook.** Answer `error not-running` gives `unavailable`; `TransportError::NotStarted` gives `unavailable` |
| O09 | **New Outlook only.** Answer `error new-outlook` gives `unsupported`. Through `Service`, the audit record is an allowed call that failed with `unsupported` |
| O10 | Answer `error not-reachable` gives `unavailable` |
| O11 | **A profile switch.** With the stand-in's open profile changed to `other`: `unavailable`, and the stand-in reports that no store was looked at. Changed back: the next search is served with the same identifiers as before the switch. A profile that differs only in letter case, or by a trailing space, is another profile |
| O12 | **Ambiguous stores.** The stand-in holds the bound fingerprint twice: `unknown_mailbox`. Answer `error store-ambiguous` gives `unknown_mailbox` |
| O13 | Answer `error store-missing` gives `unknown_mailbox`; a well-formed fingerprint the stand-in does not hold gives the same |
| O14 | Two stand-in stores with the same display name, each with a folder named `Inbox`: each alias reads its own store's folder, and no message of the other store is returned |
| O15 | Answer `error folder-missing` gives `unknown_mailbox`; a folder identifier that belongs to the other store gives the same; one that differs from the stored one only in letter case gives the same |
| O16 | Answer `error hresult -2147221246` gives `permission_required` |
| O17 | `error hresult` with `0`, `1`, `-1`, `-2147467259`, `-2147024891`, `2147483647` and `-2147483648` gives `provider_failure` |
| O18 | `TransportError::TimedOut` gives `unavailable`; the next call, answered normally, is served |
| O19 | `TransportError::TooLarge` gives `unsupported`; answer `error too-many` gives `unsupported`; an `ok` answer stating 5,001 messages gives `provider_failure` |
| O20 | Answer `error changed` or `error internal` gives `provider_failure` |
| O21 | unit. Each malformed answer is refused and yields no message: empty; a byte-order mark; a wrong header; a wrong version; a carriage return anywhere; no `end`; text after `end`; a second trailing line feed; `ok` with a count above or below the lines present; a count with a sign, a leading zero or a letter; a message line with five or seven fields; two spaces; a tab; an identifier of zero or 513 units; hex text of a length not divisible by four, with an upper-case digit, or with `g`; `<ms>` of `-0`, `+1`, `01`, 17 digits or empty; a subject, name, type or address over its bound; an unknown error kind; `hresult` with no number, eleven digits or a letter; a non-ASCII byte. The parser does not panic on any prefix of a valid answer or on any single-byte change of one |
| O22 | unit. The same native identifier twice gives `provider_failure`; so do two messages with one digest (a constant `IdSource`) |
| O23 | unit. Milliseconds to time: 0; 999 (cut to second 0); 1,000; -1 (1969-12-31T23:59:59Z); the fixtures' ten instants; 2024-02-29 and 2100-03-01; the last second of year 9999 is accepted and the next is `provider_failure`; year -1 is `provider_failure`. Ordering uses the cut time |
| O24 | unit. The sender rule, for (name, type, address): (`Fixture Books`, `SMTP`, `orders@books.example`) gives both; (`Fixture Books`, `EX`, `/o=Org/cn=x`) gives the name and a null address; (`Fixture Books`, `smtp`, `a@b.example`) a null address (exact comparison); (absent, `SMTP`, `a@b.example`) a null name and the address; (`Name`, `SMTP`, empty) and (`Name`, `SMTP`, absent) a null address; (`Name`, absent, `a@b.example`) a null address; all absent gives both null; an empty name is null; a name of 300 characters is cut to 255 and an address of 400 to 320 |
| O25 | unit. Decoding: a character outside the Basic Multilingual Plane; an unpaired high and an unpaired low surrogate each become U+FFFD; a line feed, a tab and U+0000 are kept |
| O26 | Subject `-` and `=` both give the empty subject; a subject of 512 code units is cut to 255 characters and matched as cut |
| O27 | Identifiers: sixteen lowercase hexadecimal digits; equal on repeat within one provider; different under `Ascending` and `Descending`; none contains the native identifier as the stand-in gave it, nor a run of 12 or more of its digits; under `ProcessKey`, two providers built in one test give different identifiers for the same message; the same native identifier in two folders gives two identifiers |
| O28 | With `Ascending` the five-result search ends in `p-receipt-02`, with `Descending` in `p-receipt-03` |
| O29 | Through `Service`, for each of O08 to O20: the reply is the fixed code with no message; the diagnostics and the audit record hold no seeded text (the profile `Prof-SEED-63`, the fingerprint and folder identifier of the binding, a subject and a sender from the stand-in, the search text) |
| O30 | With the gated stand-in: the policy is revoked while the transport is inside `run`; the call is answered `denied` and recorded as suppressed. After a reload that rebinds the alias, the next search's store and folder values are the new binding's |
| O31 | Eight threads search at once behind a barrier, over many repetitions: the stand-in never sees two calls in progress, and all eight are served |
| O32 | The instruction-like subject is returned as text; the following call is decided and served exactly as before it |
| O33 | With a transport that answers `Unsupported`: called through a host that says search is supported, the answer is `unsupported`; with `OutlookHost`'s state for an unsupported platform, the transport is not called |
| O34 | unit. `Profile::parse`: empty, 257 characters, a tab, a line feed, U+007F and U+0085 are refused; 256 characters, spaces, non-ASCII and an astral character are accepted. `Target::variables` for the profile `Ünï 😀 x`: the hex text of its UTF-16 units; the three names are the contract's |
| O35 | The order of outlook-provider.md §6, by the stand-in told several things at once: not running wins over another profile; another profile over a missing store; a missing store over a missing folder; a missing folder over too many messages |

## 4. The fixed script's text (`crates/sammy-mail-outlook/tests/script.rs`, everywhere)

PS01 to PS15 are rules 1 to 15 of outlook-provider.md §3.3, one row per rule, each with at least
one negative test: the check is run on a copy of the script with a forbidden addition and must
fail. Additions used: `$folder.Items`; `$table.Restrict('x')`; `$row.Body`; `$folder.UnRead =
0`; `$x | Out-Null`; `Get-Process`; `& 'calc'`; a double-quoted string; a backtick;
`[System.Activator]`; `[System.IO.File]`; `$env:PATH`; `$session.Folders`;
`$session.GetDefaultFolder(6)`; `$folder.GetTable($wantFolder, 0)`; a seventh `Columns.Add`;
`$app.Quit()`; `New-Object`; a comment.

| Row | Statement |
| --- | --- |
| PS16 | The one number the script compares the row count with equals `MAX_MESSAGES`; the header text equals the parser's; each error kind the script can return is one the parser knows, and the reverse; the three `$env:` names equal the names `Target::variables` gives (unit tests where the parser is private) |
| PS17 | The lexer of the test accounts for every character of the script: nothing is skipped as unknown |

## 5. The bounded runner (`crates/sammy-mail-outlook/src/transport/runner.rs`, unit)

The runner takes the program, the arguments, the environment, the working directory, the deadline
and the bound. These rows use ordinary programs and start no script host.

| Row | Where | Statement |
| --- | --- | --- |
| TR01 | unix | The output of `/bin/echo` is returned whole |
| TR02 | unix | `/bin/sleep 600` with a deadline of 200 ms: `TimedOut`, and the child has been reaped |
| TR03 | unix | `/usr/bin/yes` under a bound of 1 KiB: `TooLarge`, and the child has been reaped |
| TR04 | every | A program that does not exist: `NotStarted` |
| TR05 | unix | `/usr/bin/env` under the runner prints exactly the variables it was given, and nothing of the test's own environment |
| TR06 | unix | A program that writes only to standard error gives an empty output |
| TR07 | unix | A program whose child keeps the pipe open, and one that ignores termination, are ended at the deadline |
| TR08 | unix | 4 MiB is returned whole within the bound; a failing exit status adds nothing |
| TR09 | Windows | `C:\Windows\System32\cmd.exe /d /c echo sammy` is returned (with its line ending) |
| TR10 | Windows | `C:\Windows\System32\waitfor.exe sammynever /t 600` with a deadline of 500 ms: `TimedOut`, and the child has been reaped |
| TR11 | Windows | `cmd.exe /d /c set` prints the variables given and none of the test's own (apart from those `cmd.exe` adds itself, which the test lists) |
| TR12 | Windows | An endless writer (`cmd.exe /d /c` looping `echo`) under a bound of 1 KiB: `TooLarge`, reaped |
| TR13 | not Windows | `SUPPORTED` is false; `SystemTransport::new().run(..)` is `Unsupported` and starts nothing |
| TR14 | Windows | `SUPPORTED` is true. The system transport is **not** run with the product's script |

## 6. The script under the real PowerShell, against a stand-in (unit tests in `crates/sammy-mail-outlook/src/transport/system.rs`, Windows legs only)

The harness is the product's script body preceded by an entry that defines `Classic`, `Modern`
and `Locate` over PowerShell objects written into the harness text, which imitate the Outlook
terms of the allow-list. It is run with the same program, options, fixed environment and runner
as the system transport (one private function builds the command for both, which is why these
are unit tests). **It addresses no application**, and its text contains none of `Outlook.`,
`GetActiveObject`, `GetProcessesByName`, `ComObject`.

| Row | Statement |
| --- | --- |
| HW01 | PowerShell starts at the fixed path with the fixed environment, and a harness that only writes a fixed answer returns exactly those bytes: no byte-order mark, no carriage return, nothing before or after |
| HW02 | The fixture messages of both inboxes behind the PowerShell stand-in: the output parses with the product's parser, and the parsed messages equal the ones the test wrote in |
| HW03 | The three values arrive through the environment: a profile of 256 characters with non-ASCII and an astral character, as hex text, compares equal to the stand-in's profile |
| HW04 | `Digest`: the fingerprints of the empty text, `abc` and a 300-character text with a non-ASCII character equal the published SHA-256 values written in the test |
| HW05 | Each failure: classic not running; not running with `olk` present; `Locate` throws; `Locate` returns null; another profile, including one that differs in letter case only; store missing; one fingerprint twice; `GetFolderFromID` throws; it returns a folder with another `EntryID`, one differing only in letter case, and one of another store; 5,001 rows; `GetRowCount` differing after the read; more rows than counted; a row of five values; a row without a date; `Columns.Add` throwing an error with HRESULT `-2147221246`, and with another; a missing variable. Each gives its kind |
| HW06 | Order: not running wins over another profile; another profile over a missing store; a missing store over a missing folder; a missing folder over too many rows |
| HW07 | Text and time: a subject of 600 UTF-16 units is cut to 512; null and empty subjects and sender fields give `-` and `=`; an astral character, a line feed and a NUL survive; a date with milliseconds; a date before 1970 (negative, cut toward the earlier second by the parser's rule) |
| HW08 | The harness was run with six arguments and exactly the six environment variables; under a host culture that writes numbers with other digits or separators the output is unchanged (the harness sets the thread's culture where it can; otherwise recorded as not exercised) |

A failed row prints the raw bytes of every answer and, where there was none, the exit status,
standard output and standard error of two more runs, one with the fixed and one with the
inherited environment. The harness waits 120 seconds rather than the product's 30.

**If PowerShell is not at the fixed path on a Windows leg, or cannot run a command string
there**, HW01 fails with that stated; the rows are then reported as not observed in the record,
with the leg and the cause, and are not removed or skipped silently.

These rows show that the script host and the language behave as outlook-provider.md §2 and §3
assume. They show nothing about Outlook.

## 7. The command line (`src/cli.rs`, unit, everywhere)

| Row | Statement |
| --- | --- |
| CL05 | `serve ... --outlook rc-profile` parses to `Source::Outlook` with that profile; a profile that begins with `--` is taken as the value |
| CL06 | `--store`, `--store --bodies` and `--apple-mail` parse as before |
| CL07 | Usage errors: `--outlook p --store s`; `--outlook p --bodies b`; `--outlook p --apple-mail`; none of the three; `--outlook` twice; `--outlook` last with no value; an empty profile; 257 characters; a control character; `--outlook p` on `bridge` and on `owner` |
| CL08 | The usage text names the three alternatives and is one line |

## 8. The executable (`tests/outlook_executable.rs`)

| Row | Where | Statement |
| --- | --- | --- |
| X41 | unix | `sammy serve --outlook rc-profile`: the line `sammy: outlook unsupported on this platform`, then `sammy: serving`; through the bridge a permitted search is answered `unsupported`; the audit record is a denial with reason `unsupported`; the stop line reports zero provider calls |
| X42 | unix | The same service: `mail.read` is answered `unsupported` |
| X43 | unix | Usage errors of CL07 against the executable: status 64, the usage line, nothing created |
| X44 | unix | The profile `Prof-SEED-63` appears in no diagnostic line and nowhere in the audit file |
| X45 | not unix | `sammy serve --outlook rc-profile`: `sammy: unsupported on this platform`, status 69, nothing created |

## 9. Verification tools

| Row | Where | Statement |
| --- | --- | --- |
| E03 | everywhere | `examples/outlook_native_check.rs` builds and passes clippy (it is part of `--all-targets`) |
| E04 | by hand, Linux | Run off Windows, it prints one line per recorded case, `unsupported` for every case that reaches the provider, and exits with status 69 |
| E05 | everywhere (`tests/outlook_tools.rs`) | The two helper scripts under `docs/verification/` are ASCII; contain none of `Send`, `Delete`, `Move`, `Save`, `Display`, `Body`, `Attachments`, `MarkAsRead`, `SendKeys`, `Set-ExecutionPolicy`, `Registry`, and no assignment to an Outlook member; and each begins with a comment saying it is read-only, not part of the product and never run by Sammy |

## 10. Structure

| Row | Where | Statement |
| --- | --- | --- |
| D15 | `tests/independence.rs` | The root package has six dependencies: the five it had and `sammy-mail-outlook`; no other table |
| D16 | `crates/sammy-mail-outlook/tests/independence.rs` | The crate's manifest lists `sammy-core` alone and has no other dependency or target table |
| D17 | same | In the crate's sources: `Command::new` occurs once, in `src/transport/runner.rs`; the text `powershell` occurs in `src/transport/system.rs` alone; `cfg(` other than `cfg(test)` occurs only in `src/transport/mod.rs` and `src/lib.rs`; no `unsafe`, `std::env`, `std::fs`, `std::net`; `mod.rs` gates `system` on Windows and `runner` on Windows or tests |
| D18 | `tests/independence.rs` | Under `src/`, `sammy_mail_outlook` is named only in `provider.rs` and `main.rs`; the existing rules (no `Command`, no `cfg(` outside `endpoint/mod.rs`, no environment read) still hold |
| D19 | `tests/workspace_layout.rs` | `crates/sammy-mail-outlook` is a member and a default member |
| D20 | `tests/independence.rs` | Across the workspace's product sources, `Command::new` occurs exactly twice: once in each native provider crate's `transport/runner.rs` |
| D21 | `crates/sammy-mail-outlook/tests/independence.rs` | The crate's sources do not name `sammy_mail_apple`. (That `crates/sammy-mail-apple` is unchanged by this feature is the `git diff` of quickstart.md §1, a command recorded in the record, not a test) |

## 11. Invariants, asserted across the rows above

| | Statement |
| --- | --- |
| J6 | A reply that is not a served result carries no message |
| J7 | One provider call makes at most one transport call |
| J8 | No test hands `SystemTransport` the product's script on Windows. It is named in tests only in TR13, TR14 and the structure checks; the HW rows run the harness text through the private command builder |
| J9 | No test sleeps for a fixed time; TR02 and TR10 wait for the deadline under test |
| J10 | `Debug` output of `Profile`, `Target`, the parsed answer, a header record and the provider contains no text they hold |

## 12. Tests and contracts of earlier specs that change (FR-043, FR-059)

| File | Statement that changes | To |
| --- | --- | --- |
| `tests/support/provider_contract.rs` | the trait and the place where the suite takes its engine | the `binding` hook with an identity default (P00); policies built through it. No row changes |
| `tests/provider_contract.rs` | none removed | two more instantiations |
| `tests/independence.rs` | the list of five dependency names; the "named only in" rule | six names; the rule also covers `sammy_mail_outlook`; D20 added |
| `tests/workspace_layout.rs` | none removed | D19 added |
| `src/diag.rs` unit test `every_line_is_the_contract_text` | the usage line it quotes; one row for the new line | the new usage line; `Line::OutlookUnsupported` |
| `src/cli.rs` unit tests | the assertion on the usage alternative | the three-source alternative; every existing usage-error line is kept |
| `tests/executable.rs`, `tests/apple_mail_executable.rs:88` | the usage line or fragment they quote | the new text; assertions unchanged |
| `tests/readiness/expect.rs` | `USAGE` | the new usage line |
| `tests/readiness/service.rs` | `Config` | gains `Ol` |
| `tests/release_claims.rs` | VC05's `LOCKED` list (found by running it) | one more locked package, `sammy-mail-outlook`, and a second file that may start a program, its `runner.rs`; the row's text in spec 010's matrix says so |
| `tests/release_claims.rs` | VO01/VF01's expectation; VP07's command list; the Apple-Mail-off-macOS module | three sources; `serve --outlook` added (VO10); the module's assertions also run in `OL` on Unix (VO08, VO09); VO11 to VO13 rows added to `rows()` |
| `specs/010-release-verification/contracts/scenario-matrix.md`, `verdict-rules.md` | the statements of service-selection.md §7 | as stated there |
| `docs/verification/readiness.md`, `readiness-transcript.txt` | the cited run, the OL area, the VO table, "Spec 008: not built" | regenerated from a run on the finished tree |

Nothing else in a test of specs 002 to 007 or 010 may change. Any further statement that turns
out to quote the usage line changes to the new text and is listed in the record.

## 13. Breakages (research R21)

Each is made, a named row is seen to fail, and it is reverted.

| | Breakage | Must fail |
| --- | --- | --- |
| BW1 | Put the search text into a fourth variable | O03, O04 |
| BW2 | Take the store from the request's alias instead of the binding | O02, P05 |
| BW3 | Skip the shape check of the binding | O07 |
| BW4 | Map `store-ambiguous` to a served result of the first match (in the stand-in's twin: the provider treats the kind as `ok 0`) | O12 |
| BW5 | Map `profile-mismatch` to `provider_failure` | O11 |
| BW6 | Map `new-outlook` to `unavailable` | O09 |
| BW7 | Map `hresult -2147221246` to `provider_failure` | O16 |
| BW8 | Round milliseconds instead of cutting | O23 |
| BW9 | Limit before filtering | P06 |
| BW10 | Use the native identifier as the message identifier | O27 |
| BW11 | Accept an answer without `end` | O21 |
| BW12 | Return the address whatever its type | O24 |
| BW13 | Add `$folder.Items` to the script | PS04, PS11 |
| BW14 | Replace the empty filter with `$wantFolder` | PS13 |
| BW15 | Remove the lock | O31 |
| BW16 | Make `OutlookHost` report search supported everywhere | X41 |
| BW17 | Print the profile in the unsupported line | X44 |

## 14. Requirements to rows

| Requirement | Rows |
| --- | --- |
| FR-001 | the deliverables check of tasks.md (Phase 9) |
| FR-002 | D15, D16, D21; O01; quickstart.md §1 (`git diff` of the core is empty) |
| FR-003 | O05, O06, PS11, PS12, X42 |
| FR-004 | P05, P07, O14, PS12, PS13, HW02; NW09, NW11 |
| FR-005 | O11 to O15, HW05; NW08 to NW10 |
| FR-006 | O11, O15, HW05 |
| FR-007 | P01, P03, P06, P08, P10, P14; PS11, PS13 |
| FR-008 | P11, O23 to O26; NW14 to NW17 |
| FR-009 | P04, P12, O27, O28; NW19 |
| FR-010 | PS01, PS14, PS15, D17 |
| FR-011 | O02, O03, O04, O07, HW03 |
| FR-012 | PS01 to PS17 |
| FR-013 | TR01 to TR12, HW01, HW08, D17; NW21 |
| FR-014 | O08, O09, PS11, HW05; NW06, NW07 |
| FR-015 | PS11, O16, O18; NW04, NW05 |
| FR-016 | D17, D20 |
| FR-017 | O19, HW05 |
| FR-018 | O31, TR02, TR03, TR10, TR12; NW22 |
| FR-019 | the record, section "The script host" (verification-record.md §2); NW21, NW24 |
| FR-020 | J6, J7; O08 to O20 |
| FR-021 | O16; NW05 |
| FR-022 | O08, O10, O11, O18; NW06, NW10 |
| FR-023 | O12, O13, O15; NW08, NW09 |
| FR-024 | O20, O21, O22 |
| FR-025 | O09, O33, TR13, X41 |
| FR-026 | O35, HW06; outlook-provider.md §6 |
| FR-027 | O29, J10, X44 |
| FR-028 | O18, TR02, TR10 |
| FR-029 | O21 |
| FR-030 | CL05 to CL08, X43 |
| FR-031 | CL06; §12; the unchanged tests of specs 005 to 007 |
| FR-032 | O02; D18 |
| FR-033 | X44, O29 |
| FR-034 | X41, X42; VO08, VO09 |
| FR-035 | X45; VO10 |
| FR-036 | D17, D18 |
| FR-037 | O30 |
| FR-038 | the record (verification-record.md §2, "What the host reports", "The served path") |
| FR-040 | P00, P01 to P14 |
| FR-041 | O01 to O35 |
| FR-042 | HW01 to HW08, TR09 to TR12, J8 |
| FR-043 | §12 |
| FR-050 to FR-053 | the record (verification-record.md); native-checklist.md |
| FR-054 | E03, E04; NW14 |
| FR-055 | E05; NW03, NW11, NW13 (the helpers are checked by reading and by E05; they are never run by a test) |
| FR-056 | BW1 to BW17 |
| FR-057 | tasks.md, final phase |
| FR-058 | tasks.md, the issues phase |
| FR-059 | VO01, VO08 to VO13; §12 |

## 15. Native rows

NW01 to NW27 of [native-checklist.md](./native-checklist.md). None is run by a test, none is done
in this run, and each is "not observed" until a person on a prepared Windows host records it.
