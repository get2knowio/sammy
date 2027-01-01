# Apple Mail adapter: verification record

**Feature**: `specs/007-macos-mail-search` (prompt SP-007) | **Date**: 2026-12-24 (UTC) |
**Branch**: `007-macos-mail-search`, from `510c31d`, not merged. The results below are of the
working tree on that branch before its first commit.

Implemented and run by an AI coding agent in a Linux container. No person has run anything on a
Mac. All data is synthetic; no inbox, account or credential was used.

## Outcome

**The Apple Mail provider is built and tested against a stand-in. Native support for Apple Mail
is unverified: no step was run against Apple Mail.** No macOS host was available, so no line of
the macOS-only code has been executed.

- **Passed**: on Linux x86_64, format, clippy and 497 tests (1 ignored by design: it writes the
  message files) in the root workspace; 29 tests in `experiments/mcp`; clippy, which only
  type-checks, for `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`.
- **Passed in CI** ([run 51617557306](https://github.com/get2knowio/sammy/actions/runs/51617557306), commit `c0a06de`): all six platform legs, lint and
  the 1.85 check. The macOS-only tests (H01 to H07, T09, X34) ran for the first time there and
  passed on both macOS legs. They drive the system `osascript` against a stand-in that addresses no
  application, so they say nothing about Mail.
- **Missing for the prompt's pass criterion**: every native observation. No search of a real
  Mail mailbox, no consent prompt, no refusal, no proof that reading headers leaves messages
  unread, no check that any Mail scripting term the script uses exists.
- **Next decision**, the maintainer's: keep the `osascript` transport or authorize a native
  binding and a signed application (#65); and who runs the native checklist, on what profile.
  Which program receives the consent (#66) bears on the first.

Added by spec 015 (2027-01-01): Apple Mail accepts a mailbox as the marker of an owner scope,
shown against the stand-in alone. **Nothing about the owner scope has been observed with Apple
Mail. Checks OS01 to OS04 have not been run.**

## Labels

- **observed**: a command was run and its result seen (platform named).
- **documented**: stated by a named source (`specs/007-macos-mail-search/research.md`,
  "Sources"). Those pages were retrieved when the design was written and were not read again
  here.
- **inferred**: concluded from sources or from the code.
- **untested** / **unverified**: not seen by anyone.
- **not observed**: a native checklist row nobody has yet carried out.

A result on Linux says nothing about macOS; a result on a macOS CI leg says nothing about Mail.

## Hosts

| Host | What it is | Used for |
| --- | --- | --- |
| Linux container | Linux 6.18.44, x86_64; rustc 1.97.0, and 1.85.1 for the minimum | everything observed here |
| CI runners | the `lint`, `msrv`, six `test` and experiments jobs | observed, run 51617557306 (see Per platform) |
| macOS host with Apple Mail | none | nothing |

## Prerequisites

| Prerequisite | State found |
| --- | --- |
| Spec 002, the mail contract (decision 02, `fixtures/mail/`) | Present; Apple Mail's coverage there is `open` and `unverified` |
| Spec 005, the served path | Present |
| Spec 006, approvals, revocation, audit | Present |
| A macOS host with a prepared, synthetic Mail profile | **Missing.** Done instead, in the prompt's words: build, run mock tests, give exact remaining steps, and mark native support unverified |

## What was built

| What | Where |
| --- | --- |
| The provider: scope, parser, normalization, matching, ordering, identifiers, outcome mapping | `crates/sammy-mail-apple/` (depends on `sammy-core` alone) |
| The one script | `crates/sammy-mail-apple/src/script.rs` |
| The one process start | `crates/sammy-mail-apple/src/transport/runner.rs`; the program and arguments in `transport/system.rs` (macOS only) |
| Selection: `sammy serve --apple-mail` in place of `--store` | `src/cli.rs`, `src/provider.rs`, `src/main.rs` |
| The shared contract suite | `tests/support/provider_contract.rs`, `tests/provider_contract.rs` |
| Comparison tool for a prepared Mac | `examples/apple_mail_native_check.rs` |
| Read-only before-and-after snapshot (never run) | `docs/verification/apple-mail-snapshot.js` |
| The ten fixtures as message files | `fixtures/mail/eml/`, `tests/mail_eml.rs` |

## How Mail is reached

`/usr/bin/osascript`, started with an empty environment, `/` as its directory, no standard
input, standard error discarded unread, a 30 second deadline and a 32 MiB bound on its output.
Six arguments: `-l`, `JavaScript`, `-e`, the script's text, `a:<account>`, `m:<mailbox>`. The
account and mailbox are the authorized binding's; nothing of the request is passed.

The script, in full (entry line, a line feed, body). Amended by spec 011 (2026-12-27): the script now carries the
30 second limit itself and ends before its next request of Mail once it has passed; it does not
interrupt a request already made. The text below is the new one, and has not been run against
Mail ([spec 011](../../specs/011-no-orphaned-work/)).

```javascript
function run(argv) { return main(argv, function () { return Application('com.apple.mail'); }, 30000); }
function hex(text) {
  var out = '', i, unit;
  for (i = 0; i < text.length; i += 1) {
    unit = text.charCodeAt(i).toString(16);
    out += '0000'.slice(unit.length) + unit;
  }
  return out;
}
function field(value, most) {
  var text;
  if (value === null || value === undefined) { return '-'; }
  text = String(value).slice(0, most);
  if (text.length === 0) { return '='; }
  return hex(text);
}
function answer(rest) { return 'sammy-apple-mail 1\n' + rest + '\nend'; }
function only(list, wanted) {
  var found = -1, i;
  for (i = 0; i < list.length; i += 1) {
    if (String(list[i]) === wanted) {
      if (found !== -1) { return -2; }
      found = i;
    }
  }
  return found;
}
function late(started, limit) {
  var spent = Date.now() - started;
  return spent < 0 || spent > limit;
}
function main(argv, locate, limit) {
  var mail, account, mailbox, at, boxes, box, messages, before, after, subjects, senders, dates, i, ms, out, started;
  try {
    started = Date.now();
    if (argv.length !== 2 || argv[0].slice(0, 2) !== 'a:' || argv[1].slice(0, 2) !== 'm:') {
      return answer('error internal');
    }
    account = argv[0].slice(2);
    mailbox = argv[1].slice(2);
    if (late(started, limit)) { return answer('error timed-out'); }
    try {
      mail = locate();
      if (mail.running() !== true) { return answer('error not-running'); }
    } catch (absent) {
      return answer('error no-application');
    }
    if (late(started, limit)) { return answer('error timed-out'); }
    at = only(mail.accounts.id(), account);
    if (at === -1) { return answer('error account-missing'); }
    if (at === -2) { return answer('error account-ambiguous'); }
    boxes = mail.accounts.byId(account).mailboxes;
    if (late(started, limit)) { return answer('error timed-out'); }
    at = only(boxes.name(), mailbox);
    if (at === -1) { return answer('error mailbox-missing'); }
    if (at === -2) { return answer('error mailbox-ambiguous'); }
    box = boxes.at(at);
    if (late(started, limit)) { return answer('error timed-out'); }
    if (String(box.name()) !== mailbox) { return answer('error changed'); }
    messages = box.messages;
    if (late(started, limit)) { return answer('error timed-out'); }
    before = messages.id();
    if (before.length > 5000) { return answer('error too-many'); }
    if (late(started, limit)) { return answer('error timed-out'); }
    subjects = messages.subject();
    if (late(started, limit)) { return answer('error timed-out'); }
    senders = messages.sender();
    if (late(started, limit)) { return answer('error timed-out'); }
    dates = messages.dateReceived();
    if (late(started, limit)) { return answer('error timed-out'); }
    after = messages.id();
    if (late(started, limit)) { return answer('error timed-out'); }
    if (only(boxes.name(), mailbox) !== at) { return answer('error changed'); }
    if (after.length !== before.length || subjects.length !== before.length ||
        senders.length !== before.length || dates.length !== before.length) {
      return answer('error changed');
    }
    out = 'ok ' + String(before.length);
    for (i = 0; i < before.length; i += 1) {
      if (String(after[i]) !== String(before[i])) { return answer('error changed'); }
      if (dates[i] === null || dates[i] === undefined) { return answer('error internal'); }
      ms = dates[i].getTime();
      if (Math.floor(ms) !== ms) { return answer('error internal'); }
      out += '\n' + hex(String(before[i])) + ' ' + String(ms) + ' ' +
        field(subjects[i], 512) + ' ' + field(senders[i], 1024);
    }
    return answer(out);
  } catch (failure) {
    if (failure !== null && failure !== undefined && typeof failure.errorNumber === 'number' &&
        Math.floor(failure.errorNumber) === failure.errorNumber) {
      return answer('error event ' + String(failure.errorNumber));
    }
    return answer('error internal');
  }
}
```

| Statement | Status |
| --- | --- |
| `osascript` runs JavaScript for Automation; `Application('com.apple.mail')`; a property is read by calling it, also over every element; `at`, `byId` | documented (S2) |
| `running()` exists on applications | documented (S3); that it does not start Mail is inferred (S9, for AppleScript) |
| Arguments after the script reach `run(argv)` | inferred (S1 says so of AppleScript's run handler) |
| `-l` and `-e`; that the returned text is printed to standard output with a line feed | unverified (N9) |
| The runner works with an empty environment, and reads non-ASCII arguments as UTF-8 | unverified; H01, H02, H06 and H07 observe it on the macOS CI legs |
| Mail has `accounts`, `mailboxes`, `messages`, `id`, `name`, `subject`, `sender`, `dateReceived` with these meanings | unverified (N1); step N02 |
| A refused consent arrives as `errorNumber` -1743 (or -1744) | the constant -1743 is documented (S5); the rest unverified; steps N06, N07 |
| -600 means not running, -1712 a timed-out event | documented (S4) |

## Commands run and their results

All observed on the Linux container, 2026-12-24, with `RUSTFLAGS="-D warnings"` unless the
command says otherwise.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --all-targets --all-features --locked -- -D warnings` | clean |
| `cargo test --all-features --locked` | 497 passed, 0 failed, 1 ignored |
| `cargo build --release --locked` | succeeded |
| `cargo build --examples --locked` | succeeded |
| `strings target/release/sammy \| grep -c osascript` | 0: the Linux build holds no path to the script runner |
| `cargo +1.85 check --workspace --all-targets --locked` | succeeded |
| `cargo +1.85 test --all-features --locked` | 497 passed, 0 failed, 1 ignored |
| the same fmt, clippy and test in `experiments/mcp` | clean; 29 passed |
| `cargo clippy --target aarch64-apple-darwin --all-targets --all-features --locked -- -D warnings`, root and `experiments/mcp` | clean. **Type-check and lint only; nothing ran** |
| the same for `x86_64-pc-windows-msvc` | clean. **Type-check and lint only** |
| `cargo test --locked --test provider_contract` | 42 passed (14 rows, three instantiations) |
| `cargo test --locked --test apple_mail_provider` | 22 passed |
| `cargo test --locked -p sammy-mail-apple` | 28 unit, 5 structure, 11 script, 2 documentation tests passed |
| `cargo test --locked --test apple_mail_executable` | 2 passed (X31/X32 and X33, the Linux set) |
| `cargo test --locked --test independence --test workspace_layout --test mail_eml` | passed; `mail_eml` 3 passed, 1 ignored |
| `git diff --exit-code main -- crates/sammy-core crates/sammy-mail-memory .github CHANGELOG.md docs/decisions` | empty |
| `git diff main -- Cargo.toml Cargo.lock` | one workspace member, one path dependency, one path package; no registry package |
| `sammy serve --apple-mail` with one search through `sammy bridge` | `sammy: apple mail unsupported on this platform`, `serving`, `call outcome=unsupported`, `stopped provider_calls=0`; reply `unsupported`; audit record `deny`, `unsupported` |
| `cargo run --locked --example apple_mail_native_check -- cases personal work` | 23 case lines, `11 of 23 match`, status 69 (the 9 invalid and 2 unbound-alias requests match; the 12 that would reach Mail are `unsupported`) |
| the same with `once` and `ids` | `unsupported`, status 69 |

**Also observed, and evidence about Sammy's own code only**: with the gate of `system.rs`
temporarily widened to Linux and its program path pointed at a small Node script that evaluates
the script text and calls `run`, H01 to H07 passed. This was done in a copy of the repository.
This shows the JavaScript, the stand-in and the parser agree under Node. It shows **nothing**
about `osascript`, macOS or Mail.

**Searches for forbidden constructs**, over tracked and new files:

| Search | Found |
| --- | --- |
| `git grep --untracked -nw unsafe -- '*.rs' ':!experiments'`, lines naming the lint `unsafe_code` set aside | only the word in the forbidden-word lists of the four structure tests |
| `git grep --untracked -n "Command::new" -- '*.rs'` | one in the product, `transport/runner.rs`; otherwise the test harness, the structure tests and `experiments/mcp/probe` (unchanged) |
| `git grep --untracked -ln osascript -- . ':!specs'` | `transport/system.rs`, the crate's structure test, `README.md`, the snapshot script and this record |

## Row results

"Linux" means observed passing on the Linux container. The rows are those of
`contracts/scenario-matrix.md`.

| Rows | Where | State |
| --- | --- | --- |
| P01 to P14, in-memory and Apple Mail (ascending and descending identifiers) | `tests/provider_contract.rs` | observed, Linux |
| A01 to A05, A06 to A21, A23, A27 to A34 | `tests/apple_mail_provider.rs` (A23 also in `provider.rs`) | observed, Linux |
| A22, A24, A25, A26, A35 | unit tests in `answer.rs`, `normalize.rs`, `transport/mod.rs` | observed, Linux |
| S01 to S11, and every forbidden addition is found | `tests/script.rs`, `answer.rs` (S07), documentation tests (S08) | observed, Linux |
| T01 to T08, T10 to T15 | `transport/runner.rs`, `transport/mod.rs` | observed, Linux |
| T09 | `transport/mod.rs` | observed in CI on macOS x86_64 and aarch64 |
| H01 to H07 | `transport/system.rs` | observed in CI on macOS x86_64 and aarch64 (stand-in only, not Mail) |
| CL01 to CL04 | `src/cli.rs` | observed, Linux |
| X31, X32, X33 | `tests/apple_mail_executable.rs` | observed, Linux |
| X34, X35 | same | observed in CI: X34 on both macOS legs, X35 on both Windows legs |
| F01, F02 | `tests/mail_eml.rs` | observed, Linux |
| E01, E02 | the example | observed, Linux |
| D10 to D14 | the structure tests | observed, Linux |
| J1 to J5 | across the rows above | observed, Linux |

Amended by spec 011 (2026-12-27), the script's own time limit ([spec 011](../../specs/011-no-orphaned-work/)). Nothing was run against Mail.

| Rows | Where | State |
| --- | --- | --- |
| S01 amended, S12, S13, and the added forbidden additions | `tests/script.rs` | observed, Linux |
| SL01 | `answer.rs` | observed, Linux |
| SL02 | `tests/apple_mail_provider.rs` | observed, Linux |
| SL03 to SL06 | `transport/system.rs` | observed in CI on macOS x86_64 and aarch64, [run 52186037300](https://github.com/get2knowio/sammy/actions/runs/52186037300) on `9ab706b` (under `osascript`, the stand-in only, never Mail) |
| N23 to N25 | §3 | not observed |

What the limit bounds, and what it does not:

| Situation | Bound by the script's limit |
| --- | --- |
| The service is alive | 30 s, by the runner, as before |
| The service has gone; Mail answers each request, slowly | no request is started after 30 s of the script's own time (shown only against stand-ins) |
| The service has gone; Mail never answers one request | **none** |

The script cannot check anything while it is inside a request. What ends a request Mail never
answers is not known from any retrieved source; from familiarity, **unverified**, a request to an
application times out after about two minutes with error `-1712`.

## Breakages

Each was made alone, the named tests failed, and the change was reverted and compared byte for
byte with a copy. All observed on Linux.

| | Breakage | Seen to fail |
| --- | --- | --- |
| B1 | The search text reaches the transport (appended to the mailbox argument, as a `Target` holds two values) | A02, A03, A04 and others |
| B2 | The account is taken from the request's alias | A02 to A04, A19, P05 |
| B3 | An ambiguous mailbox is not refused (answered as empty) | A18, A07 to A21, A30 |
| B4 | `event -1743` not mapped to `permission_required` | A07 (in the A07 to A21 test), A30 |
| B5 | Milliseconds rounded instead of cut | A24 |
| B6 | Limit before filtering | P06, and P01 to P03, P08, P11, P14 |
| B7 | Mail's identifier used as the message identifier | A28, A29 |
| B8 | An answer accepted without `end` | A22 |
| B9 | `messages.content()` added to the script | S02, S05, S06 |
| B10 | `messages[0].readStatus = true` added | S02 to S06 |
| B11 | The lock removed | A32 |
| B12 | Search reported supported off macOS | X31 |

### Found by the adversarial review

Before the review these changes to the script made **no** test fail; each now does. The rule
named is one that judges the change by itself; S11, the comparison with the reviewed text, fails
for all of them.

| Change to the script | Fails now |
| --- | --- |
| A property written through `(box.name) = ..`, `(box.name)++`, `({ length: box.name } = ..)`, `<<=`, `>>=`, `&&=`, `\|\|=` | S03 |
| A property written by `for (box.name in ..)` or `for (box.name of ..)` | S09 |
| A name nobody listed: `Reflect`, `Ref()`, `unescape(..)` | S09 |
| `mail.messages.subject()`, `mail.accounts.mailboxes.messages.subject()`, another account's mailbox by position, `list = box` | S10 |
| The message bound disabled, the running check turned round, the first of two equal names taken, the last identifier comparison removed | S11 |
| The mailbox's name no longer read back | S10, S11 |

The review also found that the script could answer from another mailbox: it addresses the mailbox
by position, and a mailbox added or removed after the name was read back moved that position, with
every later list agreeing. The names are now read again after the last header (H03, seen to fail
under Node without it).

## Per platform

Read from each job's log in [run 51617557306](https://github.com/get2knowio/sammy/actions/runs/51617557306) on commit `c0a06de`, 2026-12-24
(task T065). Each test leg runs clippy, the root tests, the release build, and the
`experiments/mcp` clippy and tests; counts are root plus prototype. One test is ignored by design
on every leg (it writes the message files).

| Job | Result | Tests | Notes |
| --- | --- | --- | --- |
| Lint (fmt + clippy) | passed | | |
| Minimum Rust (1.85) | passed | | check only |
| Test, Linux x86_64 | passed | 526 passed, 0 failed | |
| Test, Linux aarch64 | passed | 526 passed, 0 failed | |
| Test, macOS aarch64 | passed | 533 passed, 0 failed | H01 to H07, T09 and X34 passed |
| Test, macOS x86_64 | passed | 533 passed, 0 failed | H01 to H07, T09 and X34 passed |
| Test, Windows x86_64 | passed | 486 passed, 0 failed | X35 passed: the served path reports unsupported |
| Test, Windows aarch64 | passed | 486 passed, 0 failed | X35 passed: the served path reports unsupported |

What the macOS legs show: with an empty environment, the system `osascript` accepted
`-l JavaScript -e <script>` with two arguments, passed non-ASCII arguments intact, and printed the
result with a line feed (H02, H07), on the hosted runners' macOS version only. What they do not
show: anything about Mail. No leg starts or addresses Mail, and every native row stays "not
observed".

The first run on this branch (commit `81bf6f8`) failed to compile on every leg: clippy in Rust
1.101 reported three needless `format!` calls in a test that the local 1.97 toolchain did not.
Commit `c0a06de` removed them.

## What the macOS legs will and will not show

They will compile, lint and test the macOS-only code, run the runner's tests, and run the
script's body under the real `/usr/bin/osascript` against a JavaScript stand-in that addresses
no application. They do not start, address or script Mail, and will show nothing about Mail's
dictionary, scope, consent, identifiers, dates or read state.

## Which program receives the OS grant

**Not known, and probably not `sammy`.** Documented: the consent concerns programs that send
Apple events. Unverified: that macOS attributes it to the "responsible" process, so that a
service started from a terminal asks in the terminal's name and the grant covers every program
started there; that a `launchd` service differs; that `tccutil reset AppleEvents` clears it. No
source retrieved for the design settles this. Rows N04, N05 and N17 observe it; #66.

## The native checklist

No step was done in this run, no step is done by CI, and **every row is "not observed"**. It is
decision 02 section 14 made specific to the provider as built; where the two differ, decision
02's preconditions and stop conditions win. Commands marked *(unverified)* come from general
familiarity with macOS, not from a retrieved source.

### 1. Preconditions. Do not start unless all hold

1. A Mac you may use for this, with Apple Mail, signed in to a macOS user account made for this
   test and for nothing else.
2. Mail in that account holds **only** the ten synthetic messages of `fixtures/mail/store.json`,
   in two accounts created for the test, arranged as the fixture says: one account with `INBOX`
   and `Archive`, one with `INBOX`. No personal account, no real mailbox, no real credential. The
   accounts must not be connected to any real mail service that holds other mail.
3. The repository at the commit under test, built on that Mac: `cargo build --locked`
   and `cargo build --examples --locked`.
4. You have read steps N01 to N25 and the stop conditions.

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

### 2. Stop conditions

Stop, close Mail, and record what happened, if:

- a message that is not one of the ten appears in any output or in Mail;
- any step would require a real account or credential;
- the comparison tool prints `non-fixture message`;
- the snapshot after differs from the snapshot before (finish recording, then stop);
- Mail shows a prompt or a window you did not expect while a step runs.

Never run a step against a profile that holds personal mail.

### 3. Steps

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
| N23 | Spec 011: Mail suspended, the starter alive. Synthetic profile only; run N23 to N25 **before** N22, with the snapshot of N10 taken again before them and compared as N12 after | With Mail running: `kill -STOP "$(pgrep -x Mail)"` *(unverified)*; the N04 command; wait for its line; `kill -CONT "$(pgrep -x Mail)"` *(unverified)*; `ps -axo pid,etime,command \| grep '[o]sascript'` *(unverified)* | The line (expected `unavailable` at about 30 s) and whether `osascript` is gone afterwards. The snapshot comparison | not observed |
| N24 | Spec 011: Mail suspended, the starter killed | As N23, but start the N04 command, kill the comparison tool two seconds later, leave Mail suspended, and run the `ps` line every ten seconds for five minutes; then `kill -CONT` | Whether `osascript` ends by itself, after how many seconds, and what it would have answered if that can be seen. **This is the observation the feature cannot make here** | not observed |
| N25 | Spec 011: an orderly stop during a search | With Mail running normally, start the service of N21 with `--exit-when-stdin-closes` added, send the search of N21 and end the service's standard input at once; then run the `ps` line *(unverified)* | Whether `osascript` remains, and for how long | not observed |
| N26 | Spec 013: a revocation while Mail is answering. Synthetic profile only, with a large synthetic mailbox; run **before** N22 | Start the service of N21 with `--control /tmp/sammy-apple/o`, attach `sammy owner --control /tmp/sammy-apple/o` in a third terminal, under a policy that allows search; send a search that matches many messages and give `revoke` from the owner's interface while Mail is answering | The reply, the call's record in the audit file (expected `suppressed` if the revocation landed during the call), and whether Mail showed anything. Part of #13 | not observed |
| OS01 | Spec 015: Mail's scripting dictionary, for an owner scope ([research §9](../../specs/015-owner-scope-filter/research.md)). Synthetic profile only, as all four | Script Editor ▸ File ▸ Open Dictionary ▸ Mail | The macOS and Mail versions. Confirm or correct: `message` has `flag index`, `flagged status`, `background color`, `all headers`, `mailbox`; `rule` has `move message`, `copy message`, `mark flag index`; no class or property mentions tags, keywords, labels or Smart Mailboxes | not observed |
| OS02 | Spec 015: the marker mailbox exists by name, once | In the test IMAP account create a mailbox "AI OK" on the server, not "On My Mac"; run the listing of N03 *(unverified)* | The name as Mail gives it, and how a mailbox created inside another is named | not observed |
| OS03 | Spec 015: a mailbox as the marker returns only the messages in it. Take the snapshot of N10 first | Move one synthetic message into "AI OK" and copy a second in, by hand. `cargo run --locked --example apple_mail_native_check -- once <account-id> "AI OK"`, then `... -- scoped <account-id> "AI OK"`; then compare the snapshot as N12 | Both lines: the number of messages returned, whether each was stamped, the count (expected two messages). Whether the moved message's identifier changed and whether the copy has its own. Whether the two snapshots are equal | not observed |
| OS04 | Spec 015: nothing else leaks in. Between the same two snapshots | Create a mailbox inside "AI OK" and put a third message there. Make two synthetic messages one conversation, with only one of them in "AI OK". Repeat the two commands of OS03 | The same. Expected: still two. If more, write the limit into README and SECURITY in plain words, or withdraw the mapping | not observed |
| N22 | Clean-up | Delete the test accounts' messages and the test user account, or keep the profile for the next run; `tccutil reset AppleEvents` | What was left in place | not observed |

### 4. The policy for these steps

The repository's `fixtures/policy/example-owner-policy.json` with its one `account` value
(`personal`) replaced by the personal account's identifier that N03 printed, saved outside the
repository as `/tmp/sammy-apple/policy.json` (`mkdir -m 700 /tmp/sammy-apple` first). The comparison tool does
not read a policy file: it builds the `all-bound` policy from the two identifiers on its command
line.

### 5. What the comparison tool prints

`examples/apple_mail_native_check.rs`. It contacts Mail only through `Engine` and
`AppleMailProvider<SystemTransport>`, so every query it makes is one the product would make.

| Mode | Arguments | Output |
| --- | --- | --- |
| `cases` | `<personal-id> <work-id>` | Per case of `fixtures/mail/cases.json`: `case <name>: expected <labels or code>; returned <labels or code>; match\|differ`, followed, for each fixture message returned for the first time, by `<label>: sender-name ok\|differs, sender-address ok\|differs, subject ok, received ok\|differs`. Last line: `<n> of 23 match`. Exit 0 only if all match, else 1 |
| `once` | `<account> <mailbox>` | One search for `receipt` with limit 5 under a policy that binds one alias to the two values given: `returned <n> message(s)` or the error code (exit 1). No labels are printed |
| `ids` | `<account> <mailbox>` | The same search twice with one provider: `stable within run: yes|no` |
| `scoped` | `<account> <mailbox>` | Spec 015: the search of `once` under an owner scope whose marker is the mailbox, and the provider's count: `scoped: <served or error code>; <n> message(s); every one stamped: yes\|no\|-; count <n or error code>` (exit 1 if not served). It sets, moves, flags and deletes nothing |

The two cases that name an unbound alias are denied by the policy core before any provider:
`returned denied` counts as a match for their recorded `unknown_mailbox`. Where the tied pair is
expected, `cases` first makes one extra search to learn the order of this run's identifiers
(decision 02 §7). Wrong arguments print a usage line (status 64).

A returned message whose subject is not a fixture subject ends the run at once with
`non-fixture message: stopping` and status 2; its text is not printed. On a platform other than
macOS every call that the core allows is answered `unsupported`, and the tool exits 69.

### 6. Recording

Each row filled in becomes: the state `observed`, the date, the host line (model, macOS version
and build, Mail version), the commit, and the result in a sentence. A row whose result differs
from the expectation stays in the table as observed, with what happened; it is not rewritten to
fit. The outcome line of the record changes from "unverified" only when N01 to N15 are observed
and N06, N08, N09, N11 and N12 gave their expected results; otherwise it says which did not.

## Scope and its limits

- **What is enforced by Sammy**: the script is a constant, held by a test to an allow-list of
  read terms; the arguments are the authorized binding's account and mailbox; one account and
  one mailbox are resolved exactly or nothing is read; filtering, ordering and the limit are
  applied in Rust; the answer is parsed strictly; one call at a time, with a deadline and a
  bound.
- **What is not**: the consent macOS grants is far wider than the script (sending, deleting and
  body text are probably reachable with it; N20). The allow-list is reviewed text, not a
  sandbox.
- A mailbox over 5,000 messages is `unsupported` (#67). Every search reads the headers of the
  whole bound mailbox.
- Mailboxes that belong to no account cannot be bound, and the owner has no command that lists
  identifiers (#68).
- Identifiers last only for one run of the service (#17).
- The OS permission is reported as granted and consent is found at dispatch; the first prompt
  runs against the 30 second deadline (#69).
- If the service ends during a search, nothing but the script itself ends the script runner:
  from spec 011 it starts no further request after 30 s, but one request Mail never answers is
  not bounded (#72). *Amended by spec 011 (2026-12-27).*
- Between the check that Mail is running and the first question, Mail may be quit; that question
  may then start Mail (inferred, unverified).
- One call to Mail at a time, so queued calls can each wait the whole deadline (#53).
- `mail.read` is `unsupported` (#70).

## Requirements

"Passing row" means observed on Linux; the macOS-only tests were observed in CI only (run 51617557306).

| Requirement | Shown by | State |
| --- | --- | --- |
| FR-001 | the files listed in "What was built" | done, in this record |
| FR-002 | D10, D11; A01; quickstart.md §1 (`git diff` of the core is empty) | passing rows |
| FR-003 | A05, A06, S05, X32 | passing rows |
| FR-004 | P05, P07, S02, S05, H01; N11, N15 | passing rows; N11, N15 not observed; H rows not yet run |
| FR-005 | A15 to A19, H03; N09, N16 | passing rows; N09, N16 not observed; H rows not yet run |
| FR-006 | H02, H03 | passing rows; H rows not yet run |
| FR-007 | P01, P03, P06, P08, P10, P14; S05 (`whose`) | passing rows |
| FR-008 | P11, A24 to A27; N13, N14 | passing rows; N13, N14 not observed |
| FR-009 | P04, P12, A28, A29; N19 | passing rows; N19 not observed |
| FR-010 | S01, S08, D12 | passing rows |
| FR-011 | A02, A03, A04 | passing rows |
| FR-012 | S02 to S06, S09 to S11 | passing rows |
| FR-013 | T02 to T07, T10 to T15, H06, D12 | passing rows; H rows not yet run |
| FR-014 | A09, S05; N08 | passing rows; N08 not observed |
| FR-015 | D12, D13 | passing rows |
| FR-016 | A32 | passing rows |
| FR-017 | A13, A14, H03 | passing rows; H rows not yet run |
| FR-020 | J1, J2; A07 to A21 | passing rows |
| FR-021 | A07, A08; N06, N07 | passing rows; N06, N07 not observed |
| FR-022 | A09 to A12; N08 | passing rows; N08 not observed |
| FR-023 | A15 to A18; N09 | passing rows; N09 not observed |
| FR-024 | A20 to A23 | passing rows |
| FR-025 | A34, T08, X31 | passing rows |
| FR-026 | H04; apple-mail-provider.md §6 | passing rows; H rows not yet run |
| FR-027 | A30, J5 | passing rows |
| FR-028 | A12, T02, T03 | passing rows |
| FR-029 | A22 | passing rows |
| FR-030 | CL01 to CL04, X33 | passing rows |
| FR-031 | §12; the unchanged tests of specs 005 and 006 (tasks.md T039) | passing rows |
| FR-032 | A02 (the binding's values are what is used); D13 | passing rows |
| FR-033 | X31, X35 | passing rows; X35 **not yet run** (not Unix) |
| FR-034 | D12, D13 | passing rows |
| FR-035 | A31 | passing rows |
| FR-036 | "How Mail is reached", "Which program receives the OS grant", "Scope and its limits" | done, in this record |
| FR-037 | P01 to P14 | passing rows |
| FR-038 | A01 to A35 | passing rows |
| FR-039 | H01 to H07, J3, X34 | H01 to H07 and X34 **not yet run** (macOS CI); J3 passing |
| FR-040 to FR-043 | the record (the record contract §2); native-checklist.md | done, in this record |
| FR-044 | E01, E02; N11 | passing rows E01, E02; N11 not observed |
| FR-045 | N10, N12 (the helper is checked by reading; it is never run by a test) | checked by reading and parsed by Node; **never run**; N10, N12 not observed |
| FR-046 | B1 to B12 | passing rows |
| FR-047 | tasks.md T065 | done: see Per platform |
| FR-048 | tasks.md T050, T052 to T062 | done, in this record and the issues below |
| FR-049 | §12 | passing rows |

## Tests of earlier specs that changed

| File | Change |
| --- | --- |
| `tests/independence.rs` | the root's dependency names are five, with `sammy-mail-apple` third, and the test is renamed to say so; one test added (D13) |
| `tests/workspace_layout.rs` | one assertion added (D14) |
| `src/cli.rs` unit tests | `Serve` literals use `source`; a CL01 assertion, CL03 lines and a CL04 test added; no line removed |
| `src/diag.rs` unit test | the quoted usage line is the new one; one row for the new diagnostic |
| `tests/executable.rs` | the `USAGE` constant is the new usage line |

Amended by spec 011 (2026-12-27): `tests/script.rs` S01 expects the entry line with the limit; its lists gained the names the
limit needs, and S12 and S13 were added.

No test was weakened, skipped or removed. `tests/support/mod.rs` and `tests/harness/` are
unchanged; `experiments/mcp/` is unchanged.

## Deviations from the design

- `tests/script.rs` S07: the script has other numbers above 100 (512, 1024), so the check reads
  the one comparison with the message count. S07's header and error-kind half is a unit test in
  `answer.rs`, because the parser is private.
- The two cases that name an unbound alias are answered `denied` by the policy core, not
  `unknown_mailbox` (no rule covers an alias nothing binds). The contract suite, the comparison
  tool, the scenario matrix and the checklist say so.
- B1 as written (a third argument) cannot be made; see the table of breakages.
- The macOS harness waits 120 seconds, not the product's 30.
- `src/diag.rs`'s unit test also quotes the usage line; it was missing from the list of earlier
  tests that change.
- The checklist's description of the tool's output, and the quickstart's line count, were
  corrected to what the tool prints.

## Skipped checks

- Every native row, N01 to N22: no Mac, no Apple Mail, no profile. Amended by spec 011 (2026-12-27): N23 to N25 are added
  and not observed either, so N01 to N25.
- The snapshot script: never run (only parsed by Node for syntax).
- Loading the `.eml` files into any mail program: never tried (#19).
- The gate that task T005 asks for right after the crate was set up was not run as a separate
  step, and the full gate was not run after every phase. The full gates above ran on the
  finished tree.
- The design asks for every test to be seen failing before its code. That was seen for the
  script test, the crate's structure test, the contract suite and the Apple Mail rows. The unit
  tests of the parser, normalization, identifiers, runner and command line, and the executable
  and message-file tests, were written together with their code. The breakages above show the
  access-control checks can fail.

## Issues

Commented on: #6, #13, #17, #19, #20, #21, #23, #24, #49, #53, #63. Opened: #65 (the
transport), #66 (which program holds the consent), #67 (large mailboxes), #68 (listing
identifiers, local mailboxes), #69 (host permission and first prompt), #70 (`mail.read`), #72
(stopping the service during a search).
**#13 stays open**, and nothing was closed.

Amended by spec 011 (2026-12-27): #72 is settled in part by the script's own limit; #105 (opened with spec 011) records that
the classic Outlook script has no such limit.

No deferral marker is left: this search, which excludes this record because it quotes the
pattern, printed nothing.

```bash
git grep --untracked -nE "TODO|FIXME|XXX|unimplemented!|todo!" -- \
  crates/sammy-mail-apple src tests examples fixtures docs/verification ':!docs/verification/macos.md'
```

## The next decision

1. **Transport and consent** (#65, #66): keep `osascript` and one fixed script, or authorize a
   native binding and a signed application.
2. **Who runs the native checklist**, on which Mac and which synthetic profile. Until N01 to N15
   are observed, native support stays unverified.
