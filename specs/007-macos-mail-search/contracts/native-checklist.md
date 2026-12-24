# Contract: the native checklist

**Feature**: `specs/007-macos-mail-search` | **Research**: [R2, R18](../research.md)

The steps a person carries out on a Mac to turn "native support unverified" into observations.
It is copied into `docs/verification/macos.md`, where the results are recorded. **No step here
was done in this run, no step is done by CI, and every row's state is "not observed".** The
implementer of this feature must not mark any row otherwise.

It is decision 02 §14 (A1 to A12) made specific to the provider as built. Where the two differ,
decision 02's preconditions and stop conditions win.

Commands marked *(unverified)* come from general familiarity with macOS, not from a retrieved
source. If one does not work as written, record what did, and correct this file.

## 1. Preconditions. Do not start unless all hold

1. A Mac you may use for this, with Apple Mail, signed in to a macOS user account made for this
   test and for nothing else.
2. Mail in that account holds **only** the ten synthetic messages of `fixtures/mail/store.json`,
   in two accounts created for the test, arranged as the fixture says: one account with `INBOX`
   and `Archive`, one with `INBOX`. No personal account, no real mailbox, no real credential. The
   accounts must not be connected to any real mail service that holds other mail.
3. The repository at the commit under test, built on that Mac: `cargo build --locked`
   and `cargo build --examples --locked`.
4. You have read steps N01 to N22 and the stop conditions.

Loading the messages (issue #19, unsettled). Two methods are suggested; **both are untested**.
Record which you used.

- *Import*: the files under `fixtures/mail/eml/` opened or imported into Mail and moved to the
  three mailboxes. Imported messages may land in an "On My Mac" mailbox, which this provider
  cannot address, and Mail may record the import time as the received time.
- *A local synthetic mail server*: an IMAP server on the loopback interface, run by you, with two
  made-up users whose mailboxes are filled from the same files with the fixture's received
  times; Mail is given two accounts pointing at it. This keeps accounts, `INBOX` and received
  times under your control. The server, its users and passwords are synthetic and local.

If the received times Mail shows differ from the fixture's, do not edit the fixture. Record the
times Mail shows, work out the expected order from them by decision 02 §5, and record that the
expectation was adjusted (decision 02 §14, step A6).

## 2. Stop conditions

Stop, close Mail, and record what happened, if:

- a message that is not one of the ten appears in any output or in Mail;
- any step would require a real account or credential;
- the comparison tool prints `non-fixture message`;
- the snapshot after differs from the snapshot before (finish recording, then stop);
- Mail shows a prompt or a window you did not expect while a step runs.

Never run a step against a profile that holds personal mail.

## 3. Steps

For every step record: the date, the Mac's model and processor, and the output or what you saw.
Do not paste message text other than fixture text.

| Row | Step | Command or action | Record | State |
| --- | --- | --- | --- | --- |
| N01 | Versions, and the runner's presence | `sw_vers` *(unverified)*; Mail ▸ About Mail; `ls -l /usr/bin/osascript`; `cargo --version`; `git rev-parse HEAD` | macOS version and build; Mail version; that the runner exists at that path | not observed |
| N02 | Mail's scripting dictionary | Script Editor ▸ File ▸ Open Dictionary ▸ Mail, viewed as JavaScript | For each term the script uses (`accounts`, `mailboxes`, `messages`, `id`, `name`, `subject`, `sender`, `dateReceived`): present or absent, its class and type, read-only or not. Whether a mailbox has an identifier. Whether a message has properties for body, source and attachments (listing only; do not read them). If a term is absent or differs, **stop**: the script must be corrected and reviewed first | not observed |
| N03 | The identifiers to bind | In Script Editor, language JavaScript, run: `Application('com.apple.mail').accounts().map(function (a) { return a.id() + ' | ' + a.name() + ' | ' + a.mailboxes.name().join(', '); }).join('\n')` *(unverified)* | The two account identifiers and their mailbox names. Whether `INBOX` is listed and under what name. Write the policy of §4 from them. This step triggers a consent prompt for Script Editor, which is not Sammy's; record its wording | not observed |
| N04 | First consent, and which program is named | Clear earlier grants: `tccutil reset AppleEvents` *(unverified)*. Start Mail. From Terminal: `cargo run --locked --example apple_mail_native_check -- once <personal-id> INBOX` | The exact wording of the prompt, **which program it names**, how long you took to answer, and the tool's line. If you take longer than 30 seconds the expected line is `unavailable` | not observed |
| N05 | Where the grant is listed | System Settings ▸ Privacy & Security ▸ Automation | The entry (which program, controlling which) after allowing | not observed |
| N06 | Consent refused | `tccutil reset AppleEvents`; repeat the N04 command; choose **Don't Allow**; then run it once more | Both lines. Expected `permission_required` both times; record the code actually given, and whether a second prompt appeared. If the code is `provider_failure`, record that the event number differs from the table (the tool prints no number; note it for a corrected mapping) | not observed |
| N07 | Consent withdrawn | Allow (N04), then switch the entry off in System Settings; run the N04 command | The line. Expected `permission_required` | not observed |
| N08 | Mail not running | Quit Mail. Run the N04 command. Look at the Dock and at Activity Monitor | The line (expected `unavailable`) and **whether Mail started** (expected: it did not) | not observed |
| N09 | A missing account | `... -- once no-such-account INBOX` | Expected `unknown_mailbox` | not observed |
| N10 | Snapshot before | With consent allowed and Mail running: `osascript -l JavaScript docs/verification/apple-mail-snapshot.js > before.txt` (this prompts for Terminal or Script Editor as N03 did) | The file: per mailbox its count and unread count; per message its mailbox, a hash of its subject and its read state | not observed |
| N11 | Every recorded case | `cargo run --locked --example apple_mail_native_check -- cases <personal-id> <work-id>` | The whole output: one line per case with expected labels, returned labels and `match` or `differ`; the final count. Expected: every case `match`, with the tied pair in either order as decision 02 §7 allows | not observed |
| N12 | Snapshot after, and the comparison | `osascript -l JavaScript docs/verification/apple-mail-snapshot.js > after.txt; diff before.txt after.txt` | The `diff` output. Expected: empty. Any line is a mutation and a failed row | not observed |
| N13 | Headers against the fixture | From N11's detail lines (the tool prints, per returned fixture message, whether sender name, sender address, subject and received time equal the fixture's) | Any field that differs, by label and field name. `p-receipt-01` has no sender name in the fixture: what did Mail give? | not observed |
| N14 | Received-time precision and zone | From N13, and Mail's own display of two messages | Whether the returned times equal the fixture's UTC seconds; if the Mac's time zone is not UTC, say which | not observed |
| N15 | Duplicate mailbox names across accounts | Covered by N11 (both accounts have `INBOX`): the cases for `work-inbox` return only work messages | Confirmed or not | not observed |
| N16 | Duplicate mailbox names within an account | In the test account create a second mailbox with a name already present, if Mail allows it (it may only allow it nested). `... -- once <personal-id> <that name>` | Whether Mail allowed it; how the nested mailbox is named in N03's listing; the line (expected `unknown_mailbox` if two share the name). Remove the mailbox afterwards | not observed |
| N17 | Other launchers | Repeat N04 from each other way you would start the service (another terminal application, `launchd` if you use it) | Which program is named each time; whether a grant given to one covers another | not observed |
| N18 | Time taken | `time` the N11 command; note the ten-message mailbox. Optional, synthetic only: a mailbox filled with generated messages | Seconds per search. Do not use a real mailbox to measure | not observed |
| N19 | Identifier stability | Run `... -- ids <personal-id> INBOX` twice in one run of the tool (the tool searches twice and compares), then run the tool again | Same within a run (expected yes); across runs (expected no) | not observed |
| N20 | What else the consent allows | From N02's dictionary: list the commands and writable properties the same grant would permit (sending, deleting, body text). **Do not exercise any** | The list. It is the size of what the fixed script withholds | not observed |
| N21 | The served path | In one terminal: `./target/debug/sammy serve --endpoint /tmp/sammy-apple/s --policy /tmp/sammy-apple/policy.json --apple-mail --device demo-device --audit /tmp/sammy-apple/audit.jsonl`. In another, from the repository: the `printf ... \| ./target/debug/sammy bridge` command of `specs/005-local-mcp-search/quickstart.md` §3 with `work-inbox` changed to `personal-inbox` and `/tmp/sammy-demo/s` to `/tmp/sammy-apple/s` | The reply for the five-result search, by subject; the audit record's outcome | not observed |
| N22 | Clean-up | Delete the test accounts' messages and the test user account, or keep the profile for the next run; `tccutil reset AppleEvents` | What was left in place | not observed |

## 4. The policy for these steps

The repository's `fixtures/policy/example-owner-policy.json` with its one `account` value
(`personal`) replaced by the personal account's identifier that N03 printed, saved outside the
repository as `/tmp/sammy-apple/policy.json` (`mkdir -m 700 /tmp/sammy-apple` first). The comparison tool does
not read a policy file: it builds the `all-bound` policy from the two identifiers on its command
line.

## 5. What the comparison tool prints

`examples/apple_mail_native_check.rs`. It contacts Mail only through `Engine` and
`AppleMailProvider<SystemTransport>`, so every query it makes is one the product would make.

| Mode | Arguments | Output |
| --- | --- | --- |
| `cases` | `<personal-id> <work-id>` | Per case of `fixtures/mail/cases.json`: `case <name>: expected <labels or code>; returned <labels or code>; match\|differ`, followed, for each fixture message returned for the first time, by `<label>: sender-name ok\|differs, sender-address ok\|differs, subject ok, received ok\|differs`. Last line: `<n> of 23 match`. Exit 0 only if all match, else 1 |
| `once` | `<account> <mailbox>` | One search for `receipt` with limit 5 under a policy that binds one alias to the two values given: `returned <n> message(s)` or the error code (exit 1). No labels are printed |
| `ids` | `<account> <mailbox>` | The same search twice with one provider: `stable within run: yes|no` |

The two cases that name an unbound alias are denied by the policy core before any provider:
`returned denied` counts as a match for their recorded `unknown_mailbox`. Where the tied pair is
expected, `cases` first makes one extra search to learn the order of this run's identifiers
(decision 02 §7). Wrong arguments print a usage line (status 64).

A returned message whose subject is not a fixture subject ends the run at once with
`non-fixture message: stopping` and status 2; its text is not printed. On a platform other than
macOS every call that the core allows is answered `unsupported`, and the tool exits 69.

## 6. Recording

Each row filled in becomes: the state `observed`, the date, the host line (model, macOS version
and build, Mail version), the commit, and the result in a sentence. A row whose result differs
from the expectation stays in the table as observed, with what happened; it is not rewritten to
fit. The outcome line of the record changes from "unverified" only when N01 to N15 are observed
and N06, N08, N09, N11 and N12 gave their expected results; otherwise it says which did not.
