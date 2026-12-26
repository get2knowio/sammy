# Contract: the native checklist

**Feature**: `specs/008-windows-mail-search` | **Research**: [R6 to R11, R18](../research.md)

The steps a person carries out on a Windows host to turn "native support unverified" into
observations. It is copied into `docs/verification/windows.md`, where the results are recorded.
**No step here was done in this run, no step is done by CI, and every row's state is "not
observed".** The implementer of this feature must not mark any row otherwise.

It is decision 02 §14 (W1 to W13, O1 to O4) made specific to the provider as built. Where the two
differ, decision 02's preconditions and stop conditions win.

Every command and menu path below is *unverified*: it comes from general familiarity with Windows
and Outlook, not from a retrieved source or a run. If one does not work as written, record what
did, and correct this file.

## 1. Preconditions. Do not start unless all hold

1. A Windows host you may use for this, with classic Outlook installed, signed in to a Windows
   user account made for this test and for nothing else. Sammy and Outlook run as that same user,
   neither elevated.
2. An Outlook profile made for this test, named `sammy-test`, that holds **only** the ten
   synthetic messages of `fixtures/mail/store.json`, in two stores created for the test and
   arranged as the fixture says: one store with a folder for the personal inbox and a folder
   `Archive`, one store with a folder for the work inbox. No personal account, no real mailbox,
   no real credential. The profile must not be connected to any real mail service that holds
   other mail.
3. The host's security settings are as its administrator left them. You change **none** for this
   test: not Trust Center's Programmatic Access, not the antivirus, not PowerShell's execution
   policy, not any registry value.
4. The repository at the commit under test, built on that host: `cargo build --locked` and
   `cargo build --examples --locked`.
5. You have read steps NW01 to NW27 and the stop conditions.

Loading the messages (issue #19, unsettled). **Untested.** The suggested method: two new Outlook
Data Files (`.pst`) added to the `sammy-test` profile, with the files under `fixtures/mail/eml/`
dragged into their folders. Outlook may record the import time as the received time, and may
treat a dragged file as an attachment or a draft rather than a received message; a row without a
delivery time makes the provider answer `provider_failure` (outlook-provider.md §3.2), which is
then the finding. A local synthetic IMAP server, as spec 007 suggests for Apple Mail, is the
alternative and gives an IMAP store rather than a data file. Record which you used and what kind
of store resulted.

If the received times Outlook shows differ from the fixture's, do not edit the fixture. Record
the times Outlook shows, work out the expected order from them by decision 02 §5, and record that
the expectation was adjusted (decision 02 §14).

## 2. Stop conditions

Stop, close Outlook, and record what happened, if:

- a message that is not one of the ten appears in any output or in Outlook;
- any step would require a real account or credential, or a changed security setting;
- the comparison tool prints `non-fixture message`;
- the snapshot after differs from the snapshot before (finish recording, then stop);
- Outlook or Windows shows a prompt or a window you did not expect while a step runs. Read it,
  record its exact wording and the program it names, and answer it yourself as the step says.
  **Nothing in Sammy, and no tool of this checklist, may answer it for you.**
- NW02 finds a term that is absent or differs.

Never run a step against a profile that holds personal mail.

## 3. Steps

For every step record: the date, the host's model and processor, and the output or what you saw.
Do not paste message text other than fixture text. `<check>` stands for
`cargo run --locked --example outlook_native_check --`.

| Row | Step | Command or action | Record | State |
| --- | --- | --- | --- | --- |
| NW01 | Versions and settings, read and not changed | `winver`; Outlook ▸ File ▸ Office Account ▸ About Outlook (version, build, 32- or 64-bit); in a PowerShell window `$PSVersionTable.PSVersion`, `$ExecutionContext.SessionState.LanguageMode`, `Get-ExecutionPolicy -List`; `dir C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe`; Outlook ▸ File ▸ Options ▸ Trust Center ▸ Trust Center Settings ▸ Programmatic Access (which option is selected, and the antivirus status it shows); `cargo --version`; `git rev-parse HEAD` | Each value. Whether Windows is on `C:` | not observed |
| NW02 | The object-model terms | Outlook ▸ Alt+F11 ▸ F2 (Object Browser), library Outlook | For each term of outlook-provider.md §3.3 rule 4 (`Session`, `CurrentProfileName`, `Stores`, `StoreID`, `GetFolderFromID`, `EntryID`, `GetTable`, `Columns`, `RemoveAll`, `Add`, `GetRowCount`, `EndOfTable`, `GetNextRow`, `GetValues`): present or absent, and its signature. The value of `olUserItems`. If a term is absent or differs, **stop**: the script must be corrected and reviewed first | not observed |
| NW03 | The identifiers to bind | Open `docs/verification/outlook-identifiers.ps1`, read it, and paste its text into a PowerShell window (do not change the execution policy to run it as a file) | The profile name; per store its fingerprint and the length of its `StoreID`; per folder its `EntryID` and that identifier's length. **Whether any `StoreID` is longer than 256 characters** (the reason a fingerprint is bound) and whether every folder `EntryID` is at most 256. Any prompt this step raised: it is PowerShell's, not Sammy's; record its wording | not observed |
| NW04 | The first search, and any security prompt | With Outlook running in `sammy-test`: `<check> once sammy-test <personal-fingerprint> <inbox-id>` | Whether a prompt appeared. If so: its exact wording, **which program it names**, its buttons, how long you took, what you chose, and the tool's line. If you take longer than 30 seconds the expected line is `unavailable`; record whether the prompt was still on screen afterwards and what answering it then did. If no prompt: the tool's line (expected `returned 5 message(s)`) | not observed |
| NW05 | The guard refuses | Only if NW04 showed a prompt: repeat and choose **Deny** | The line. Expected `permission_required`. If it is `provider_failure`, the error number differs from the one mapped; note that for a corrected mapping. If NW04 showed no prompt: record "not observable under this host's settings", and do **not** change a setting to make it observable | not observed |
| NW06 | Outlook not running | Close Outlook; confirm in Task Manager that no `OUTLOOK.EXE` remains. Run the NW04 command. Look at the taskbar and Task Manager | The line (expected `unavailable`) and **whether Outlook started** (expected: it did not) | not observed |
| NW07 | New Outlook only | Only on a host where new Outlook is installed: with classic Outlook closed and new Outlook open, run the NW04 command. If the host has no classic Outlook at all, say so | The line (expected `unsupported`); whether a process named `olk.exe` is what Task Manager shows for new Outlook; whether anything started. On a host without new Outlook: "not applicable on this host" | not observed |
| NW08 | A missing store | `<check> once sammy-test 0000000000000000000000000000000000000000000000000000000000000000 <inbox-id>` | Expected `unknown_mailbox` | not observed |
| NW09 | Stores that share a name | Before NW11, give the two test data files the same display name (Data File Properties), or note that they already share one. The result is read from NW14 | That each alias returned only its own store's messages. Whether NW03 lists two different fingerprints for them (expected yes) | not observed |
| NW10 | A profile switch | Close Outlook. Start it with another, empty test profile (`outlook.exe /profile <other>`). Run the NW04 command. Then return to `sammy-test` and run it again | First line expected `unavailable`; second expected `returned 5 message(s)` | not observed |
| NW11 | Snapshot before | Paste `docs/verification/outlook-snapshot.ps1` into a PowerShell window after reading it; save its output as `before.txt` | The file: per folder its count and unread count; per message its folder, identifier and read state | not observed |
| NW12 | A wrong folder identifier | `<check> once sammy-test <personal-fingerprint> <work-inbox-id>` (a folder of the other store) | Expected `unknown_mailbox` | not observed |
| NW13 | Snapshot after, and the comparison | After NW14: the snapshot again as `after.txt`; `fc before.txt after.txt` | The comparison. Expected: no difference. Any difference is a mutation and a failed row. Also: Outlook's own unread counts in the folder pane, by eye | not observed |
| NW14 | Every recorded case | `<check> cases sammy-test <personal-fingerprint> <personal-inbox-id> <work-fingerprint> <work-inbox-id>` | The whole output: one line per case with expected labels, returned labels and `match` or `differ`; the final count. Expected: every case `match`, with the tied pair in either order as decision 02 §7 allows | not observed |
| NW15 | Headers against the fixture | From NW14's detail lines | Any field that differs, by label and field name. `p-receipt-01` has no sender name in the fixture: what did Outlook give? | not observed |
| NW16 | Received-time precision and zone, and sender fields | From NW15, and Outlook's own display of two messages. Set the host's time zone to one other than UTC before NW14 if you may | Whether the returned times equal the fixture's UTC seconds, and the host's zone. For each store kind present: the address type Outlook reports for a sender (`SMTP`, `EX`, other) and whether an address was returned (issue #20) | not observed |
| NW17 | Long and non-ASCII subjects | Optional, synthetic only: add to the test folder one message whose subject is 300 ASCII characters and one whose subject is 200 characters of a non-ASCII script, both containing the word `receipt` near the end; `<check> once ...` | Whether each was returned (the tool prints a count only), from which the truncation rule of the table follows: by characters or by bytes (issue #18). Remove both afterwards and repeat NW11 | not observed |
| NW18 | Time taken | `Measure-Command` around the NW04 command, three times | Seconds per search, which include PowerShell's start-up. Do not use a real folder to measure a large one | not observed |
| NW19 | Identifier stability | `<check> ids sammy-test <personal-fingerprint> <inbox-id>`, then again. Then restart Outlook and repeat NW03 | Same within a run (expected yes); across runs (expected no). Whether the store fingerprint and folder `EntryID` are the same after Outlook restarts, and after the host restarts (expected yes; if not, a binding cannot be kept and that is the finding) | not observed |
| NW20 | What else the object model allows | From NW02's Object Browser: list the members a program in Sammy's position could call without a prompt on this host (sending, deleting, bodies, other stores). **Do not exercise any** | The list. It is the size of what the fixed script withholds | not observed |
| NW21 | The helper's environment, bitness and privileges | From NW01: Outlook's bitness and the host's architecture. While NW14 runs, Task Manager's Details tab: the `powershell.exe` row's architecture and whether it is elevated. Then, if you may: start Outlook elevated ("Run as administrator") and run the NW04 command from an ordinary window | That the search works across the bitness found. The line with Outlook elevated (expected `unavailable`) | not observed |
| NW22 | Outlook exits normally afterwards | After NW14, close Outlook by its window | Whether `OUTLOOK.EXE` leaves Task Manager within a minute; whether any `powershell.exe` started by the tool remains | not observed |
| NW23 | A deadline | Only if NW04 showed a prompt: run the NW04 command and leave the prompt unanswered for 40 seconds | The line (expected `unavailable` at about 30 seconds); that no `powershell.exe` remains; the state of the prompt | not observed |
| NW24 | Security software and windows | During NW04 and NW14 | Whether a console window flashed; whether antivirus or another product showed a warning, blocked `powershell.exe`, or logged an event (Windows Security ▸ Protection history). If blocked: the tool's line (expected `provider_failure` or `unavailable`) | not observed |
| NW25 | A search folder | If the test store has a search folder (for example "Unread Mail"): take its `EntryID` from NW03's listing, if listed, and run `<check> once ...` with it | The line. Decision 02 §12 wants `unknown_mailbox`; record what is given (issue #21) | not observed |
| NW26 | The served path | `target\debug\sammy.exe serve --endpoint s --policy p --outlook sammy-test --device d --audit a` | Expected: `sammy: unsupported on this platform`, exit status 69 (`echo %ERRORLEVEL%`), no file created (issue #48). Nothing more can be checked through the service on Windows | not observed |
| NW27 | Clean-up | Remove the two data files from the profile and delete them, or keep the profile for the next run; delete `before.txt` and `after.txt` | What was left in place | not observed |

## 4. The policy for these steps

The comparison tool does not read a policy file: it builds its policy from the fingerprints and
folder identifiers on its command line. A policy file for the owner's own later use is the
repository's `fixtures/policy/example-owner-policy.json` with its `account` and `mailbox` values
replaced by a fingerprint and folder identifier that NW03 printed, saved outside the repository.

## 5. What the comparison tool prints

`examples/outlook_native_check.rs`. It contacts Outlook only through `Engine` and
`OutlookProvider<SystemTransport>`, so every query it makes is one the product would make. It
does not use the service's endpoint.

| Mode | Arguments | Output |
| --- | --- | --- |
| `cases` | `<profile> <personal-fingerprint> <personal-inbox-id> <work-fingerprint> <work-inbox-id>` | Per case of `fixtures/mail/cases.json`: `case <name>: expected <labels or code>; returned <labels or code>; match\|differ`, followed, for each fixture message returned for the first time, by `<label>: sender-name ok\|differs, sender-address ok\|differs, subject ok, received ok\|differs`. Last line: `<n> of 23 match`. Exit 0 only if all match, else 1 |
| `once` | `<profile> <fingerprint> <folder-id>` | One search for `receipt` with limit 5 under a policy that binds one alias to the two values given: `returned <n> message(s)` or the error code (exit 1). No labels are printed |
| `ids` | `<profile> <fingerprint> <folder-id>` | The same search twice with one provider: `stable within run: yes\|no` |

The recorded cases bind the two inboxes only (the `all-bound` policy), so no other folder's
identifier is needed. The two cases that name an unbound alias are
denied by the policy core before any provider: `returned denied` counts as a match for their
recorded `unknown_mailbox`. Where the tied pair is expected, `cases` first makes one extra search
to learn the order of this run's identifiers (decision 02 §7). Wrong arguments print a usage line
(status 64).

A returned message whose subject is not a fixture subject ends the run at once with
`non-fixture message: stopping` and status 2; its text is not printed. On a platform other than
Windows every call that the core allows is answered `unsupported`, and the tool exits 69.

## 6. The two helper scripts

Both are under `docs/verification/`, are never compiled into or run by Sammy, have never been
run, and are checked only by reading and by row E05. Each attaches to the running Outlook as the
product's script does and never starts it.

| File | Prints | Reads |
| --- | --- | --- |
| `outlook-identifiers.ps1` | `profile <name>`; per store `store <fingerprint> <length of StoreID> <display name>`; per folder under it, to a depth of three, `folder <EntryID> <length> <folder path>` | `CurrentProfileName`, `Stores`, `StoreID`, `DisplayName`, `GetRootFolder`, `Folders`, `EntryID`, `FolderPath` |
| `outlook-snapshot.ps1` | per folder `folder <EntryID> items <n> unread <n>`; per message `item <folder EntryID> <item EntryID> unread <0\|1>` | the same, and `Items.Count`, `UnReadItemCount`, and through a table of each folder the columns `EntryID` and `UnRead` |

They use terms the product's script is forbidden (`Folders`, `GetRootFolder`, `DisplayName`,
`UnRead`): that is why they are separate, run by a person, on a profile that holds only synthetic
mail. Neither assigns to anything in Outlook, opens an item, or reads a subject, sender or body.

## 7. Recording

Each row filled in becomes: the state `observed`, the date, the host line (model, Windows version
and build, Outlook version, build and bitness, store kinds), the commit, and the result in a
sentence. A row whose result differs from the expectation stays in the table as observed, with
what happened; it is not rewritten to fit. The outcome line of the record changes from
"unverified" only when NW01 to NW16 and NW22 are observed and NW06, NW08, NW10, NW12, NW13 and
NW14 gave their expected results; otherwise it says which did not. NW05, NW07 and NW23 may be
"not observable on this host"; the outcome then says that the refusal path, new Outlook or the
deadline remain unobserved.
