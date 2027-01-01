# Contract: the Apple Mail provider

**Feature**: `specs/007-macos-mail-search` | **Research**: [R1 to R15](../research.md)

What the crate `sammy-mail-apple` offers, what it sends to the system's script runner, what it
accepts back, and what it answers. **Nothing here has been run against Apple Mail.** Every Mail
term below is unverified (research N1); the native steps N02 and N03 confirm or correct them
before any native row is recorded, and a correction changes §3 and the allow-list of §3.3
together, in one reviewed change.

*Changed by spec 015 (2027-01-01):* under an owner scope the provider accepts a mailbox as the
marker and refuses a mark, and it counts for the owner's view. See
[spec 015, contracts/native-providers.md](../../015-owner-scope-filter/contracts/native-providers.md).
The script of §3 is not changed.

## 1. The crate

`crates/sammy-mail-apple/`, package `sammy-mail-apple`, depending on `sammy-core` by path and on
nothing else. No `[dev-dependencies]`, no `[target.*]` table, no build script.

| Item | Kind | Notes |
| --- | --- | --- |
| `AppleMailProvider<T, I = ProcessKey>` | struct | `new(transport: T, ids: I)`; `calls() -> u64` (times `search` was entered). Implements `sammy_core::MailProvider` for `T: Transport, I: IdSource`: `search` as §7; `read` and `preview` keep the trait's defaults (`Unsupported`). `Send + Sync` when `T` and `I` are. |
| `Transport` | trait | `fn run(&self, script: &FixedScript, target: &Target<'_>) -> Result<Vec<u8>, TransportError>` |
| `FixedScript` | struct | No public constructor. `FixedScript::search()` is the only value. `entry() -> &'static str`, `body() -> &'static str`, `text() -> String` (entry, a line feed, body). |
| `Target<'a>` | struct | `account() -> &'a str`, `mailbox() -> &'a str`; `arguments() -> [String; 2]` gives `a:<account>` and `m:<mailbox>`. Built only by the provider, from `Authorized::binding()`. Its `Debug` prints a placeholder. |
| `TransportError` | enum | `Unsupported`, `NotStarted`, `TimedOut`, `TooLarge`. Holds no text. |
| `SystemTransport` | struct | `new()`; the real transport (§2). Exists on every target; off macOS `run` returns `Err(Unsupported)` and starts nothing. |
| `SUPPORTED` | `const bool` | `true` exactly when compiled for `target_os = "macos"`. |
| `IdSource` | trait | `fn digest(&self, account: &str, mailbox: &str, native: &str) -> u64` |
| `ProcessKey` | struct | `new()`: an `IdSource` keyed at random for this process (`std::hash::RandomState`). |
| `MAX_MESSAGES`, `MAX_ANSWER_BYTES`, `DEADLINE` | consts | §8 |

No type that can hold text from Mail, from a binding or from a caller derives `Debug` or
implements `Display` with that text.

## 2. The system transport (macOS only)

`src/transport/system.rs`, compiled only for `target_os = "macos"`, holds the program's path
and the argument list. It calls the bounded runner of `src/transport/runner.rs`, which knows
nothing of Mail and holds the workspace's only `Command::new`. The runner is compiled for macOS,
and for other Unix targets only in the crate's own unit tests
(`cfg(any(target_os = "macos", all(unix, test)))`), so that Linux can test the deadline and the
bound; neither module is public, and no public function runs a script other than
`FixedScript::search()`.

| Aspect | Value |
| --- | --- |
| Program | `/usr/bin/osascript`, a constant. Never looked up on a search path. |
| Arguments, in order | `-l`, `JavaScript`, `-e`, the script's text, `a:<account>`, `m:<mailbox>`. Six arguments, always. Each is one process argument; no shell is involved. |
| Environment | Empty (`env_clear`). |
| Working directory | `/` |
| Standard input | Closed (null). |
| Standard output | A pipe, read by one thread up to `MAX_ANSWER_BYTES` + 1. |
| Standard error | Discarded (null). Never read, logged or returned. |
| Deadline | `DEADLINE` from the start. On expiry the child is killed and reaped: `TimedOut`. |
| Over the bound | The child is killed and reaped: `TooLarge`. |
| Cannot be started | `NotStarted`. |
| Exit status | Not used. The answer is self-delimiting (§4). The child is always reaped. |
| Concurrency | The provider holds a lock for the whole call (§7), so at most one child exists. |

The prefixes `a:` and `m:` exist so that a binding value beginning with `-` cannot be read by the
runner as an option, and so that the script can check it was given what it expects.

**Unverified** (research N9): the options `-l` and `-e`; that arguments after `-e <text>` reach a
JavaScript `run`; that the function's return value is written to standard output followed by a
line feed; that the runner works with an empty environment. Rows H01 to H07 observe these on the
macOS CI legs without Mail; N01 observes them on the native host.

## 3. The fixed script

### 3.1 Entry (the only text that names an application)

Amended by spec 011 (2026-12-27): the entry gives the body a third value, the script's time limit in milliseconds, and
the body below holds the check ([spec 011](../../011-no-orphaned-work/)).

```javascript
function run(argv) { return main(argv, function () { return Application('com.apple.mail'); }, 30000); }
```

### 3.2 Body (never run against Mail)

```javascript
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

What it asks Mail, in order, and nothing else: whether it is running (no event; documented for
AppleScript S9, inferred for JavaScript); the identifiers of the accounts; the names of the
mailboxes of the one account; the name of the one mailbox; the identifiers, subjects, senders and
received dates of that mailbox's messages; the identifiers again; the names of the account's
mailboxes again.

The last question is there because the mailbox is addressed by its position in the account. If
mailboxes are added, removed or reordered while the script runs, the same position may come to
mean another mailbox, and every list would then agree with the others while coming from outside
the scope. The answer is given only if the bound name is still found once, at the same position,
after the last header was read; otherwise it is `changed`.

Amended by spec 011 (2026-12-27): the body has a time limit of its own. `main` notes the start, and before each of its
ten requests of Mail asks `late(started, limit)`; if the time has passed, or the clock stands
before the start, it answers `error timed-out` and makes no further request. The limit is read
between requests only: **a request Mail never answers is not interrupted by it**, and is ended by
the runner alone, while the runner's process lives. Nothing about this has been run against Mail
([spec 011](../../011-no-orphaned-work/)).

The body is correct only if the cuts are safe: 512 UTF-16 units hold at least the first 255
characters of a subject; 1,024 units hold a 255-character name, a 320-character address and their
punctuation in all but pathological senders (a longer sender is split after the cut; stated as a
limit).

### 3.3 Structure rules (enforced by rows S01 to S13 on every platform)

Rules are applied to identifier tokens, not substrings (`sender` contains `send`).

1. The entry is exactly the line of §3.1. The body does not contain `Application`.
2. Every `.identifier` in the entry and the body is one of the **Mail terms** `accounts`,
   `mailboxes`, `messages`, `id`, `name`, `subject`, `sender`, `dateReceived`, `running`, `byId`,
   `at`, or one of the **language members** `length`, `slice`, `charCodeAt`, `toString`,
   `getTime`, `errorNumber`, `floor`.
3. No member is assigned to: no `.identifier` or `]` is followed by an assignment operator (`=`
   that is not part of `==`, `===`, `!==`, `<=` or `>=`; `+=`; `-=`) or by `++` or `--`, and none
   is preceded by `++` or `--` (setting a property "sends the set event", S2). Local variables
   are assigned by name. The rule is checked the other way round, so that no spelling of an
   assignment escapes it: every assignment operator directly follows a bare local name, and `++`
   and `--` do not occur at all. That refuses `(a.b) = 1`, `({ x: a.b } = y)`, `a.b <<= 1` and
   `a.b ||= 1`; `for (a.b in c)` is refused by rule 9.
4. Computed member access (`x[...]`) occurs only on the local arrays `list`, `before`, `after`,
   `subjects`, `senders`, `dates` and on `argv`, and only with the loop index `i` or a literal
   number.
5. None of these identifier tokens occurs: `content`, `source`, `attachment`, `attachments`,
   `mailAttachments`, `readStatus`, `flaggedStatus`, `deletedStatus`, `junkMailStatus`, `push`,
   `make`, `delete`, `move`, `duplicate`, `send`, `open`, `activate`, `launch`,
   `quit`, `whose`, `inbox`, `ObjC`, `$`, `Library`, `includeStandardAdditions`,
   `doShellScript`, `eval`, `Function`, `require`, `import`, `Path`, `currentApplication`,
   `delay`, `this`, `new`, `with`.
6. The only string literals are those of §3.1 and §3.2.
7. The script is ASCII, has no backtick, and is at most 8 KiB.
8. `FixedScript` cannot be constructed outside the crate (a `compile_fail` documentation test).
9. Every name that is not a member is on a list of the script's own functions and variables, the
   language's keywords it uses, `String`, `Math` and, in the entry alone, `Application`.
10. What is reached from `mail`, `boxes`, `box` and `messages` is exactly this, in this order:
    `mail.running`, `mail.accounts.id`, `mail.accounts.byId.mailboxes`, `boxes.name`, `boxes.at`,
    `box.name`, `box.messages`, `messages.id`, `messages.subject`, `messages.sender`,
    `messages.dateReceived`, `messages.id`, `boxes.name`. An application-wide list of messages
    or another account's mailboxes would use only listed terms, so rule 2 alone does not stop it.
11. The script is, character for character, the text of §3.1 and §3.2 and of
    `docs/verification/macos.md`: a change to it is a change to what was reviewed.
12. There are ten requests of Mail (`running`, `id`, `name`, `subject`, `sender` and
    `dateReceived`, each as a call). `main` notes `started = Date.now()`, and after it the
    statement `if (late(started, limit)) { return answer('error timed-out'); }` stands before the
    first request and between every two.
13. The only number over 5,000 is the entry's limit, and it is `DEADLINE` in milliseconds.
    `Date` occurs only as `Date.now()`.

Amended by spec 011 (2026-12-27): rules 12 and 13 are new. Rules 2, 6 and 9 also allow what the limit needs: the
language member `now`; the literal `error timed-out`; the names `Date`, `late`, `limit`, `spent`
and `started`.

## 4. The answer

ASCII. Lines are separated by one line feed (U+000A). One trailing line feed after `end` is
accepted; nothing else may follow. At most `MAX_ANSWER_BYTES`.

```text
sammy-apple-mail 1
ok <n>
<id> <ms> <subject> <sender>        (exactly n lines)
end
```

or

```text
sammy-apple-mail 1
error <kind>
end
```

| Element | Form |
| --- | --- |
| `<n>` | Decimal, no sign, no leading zero except `0` itself, at most `MAX_MESSAGES`. |
| `<id>` | Hex text (below), 1 to 64 code units. Mail's identifier for the message, as text. |
| `<ms>` | Optional `-`, then 1 to 16 decimal digits, no leading zero except `0` itself; `-0` is refused. Milliseconds since 1970-01-01T00:00:00Z. |
| `<subject>` | `-` (absent), `=` (empty) or hex text of 1 to 512 code units. |
| `<sender>` | `-`, `=` or hex text of 1 to 1,024 code units. |
| hex text | Groups of four lowercase hexadecimal digits, one group per UTF-16 code unit, no separator. |
| `<kind>` | `not-running`, `no-application`, `account-missing`, `account-ambiguous`, `mailbox-missing`, `mailbox-ambiguous`, `too-many`, `changed`, `internal`, `timed-out` (Amended by spec 011 (2026-12-27)), or `event ` followed by an optional `-` and 1 to 10 decimal digits. |

The four fields of a message line are separated by exactly one space. The parser accepts exactly
this grammar. Anything else (another header, a missing `end`, a wrong count, an upper-case digit,
a stray space, a carriage return, an unknown kind, bytes after the end) is `ProviderFailure`, and
no message of the answer is used. The parser never panics and allocates no more than the answer's
size allows.

## 5. Normalization (platform-neutral Rust)

| Field | Rule |
| --- | --- |
| Text decoding | UTF-16 code units to characters; an unpaired surrogate becomes U+FFFD. Nothing is trimmed, case-folded or normalized. Control characters are kept as Mail gave them (issue #24 is open). |
| `subject` | Absent or empty gives the empty text. Then `MessageSummary::new` cuts it to 255 characters. |
| `sender` | Absent or empty: no name, no address. Otherwise, with `t` the text with leading and trailing U+0020 removed: (1) if `t` ends with `>` and has a `<` before it, the address is what lies between the last `<` and the final `>`, and the name is what precedes that `<`, with surrounding spaces removed and then one pair of surrounding `"` removed if both are present; (2) else if `t` contains `@` and no U+0020, it is the address and there is no name; (3) else it is the name and there is no address. An empty name or address is null. `Sender::new` then cuts the name to 255 and the address to 320 characters. |
| `received_at` | `floor(ms / 1000)` seconds, formatted as `YYYY-MM-DDTHH:MM:SSZ` in the proleptic Gregorian calendar. Cut, never rounded. A year outside 0000 to 9999 is `ProviderFailure`. |
| `id` | `digest(account, mailbox, native)` as 16 lowercase hexadecimal digits. `ProcessKey` hashes the three texts, each preceded by its length, with a key drawn once per process. |

The same native identifier twice in one answer, or two messages with one digest, is
`ProviderFailure`.

## 6. Outcomes

| What happened | `MailError` | Source of the mapping |
| --- | --- | --- |
| `TransportError::Unsupported` | `Unsupported` | decision 02 §12 |
| `TransportError::NotStarted` | `Unavailable` | decision 02 §5 ("not installed ... no usable profile") |
| `TransportError::TimedOut` | `Unavailable` | decision 02 §5 ("did not answer in time") |
| `TransportError::TooLarge`, kind `too-many` | `Unsupported` | decision 02 §12 (matching and ordering cannot be met) |
| kind `not-running`, `no-application` | `Unavailable` | decision 02 §5 |
| kind `timed-out` | `Unavailable` | as `TransportError::TimedOut`. Amended by spec 011 (2026-12-27) |
| kind `event -1743` | `PermissionRequired` | S5 (the constant); that Mail's refusal arrives as this number is unverified |
| kind `event -1744` | `PermissionRequired` | unverified (N10) |
| kind `event -600`, `event -1712` | `Unavailable` | S4 |
| kind `account-missing`, `account-ambiguous`, `mailbox-missing`, `mailbox-ambiguous` | `UnknownMailbox` | decision 02 §5 ("identifies no mailbox or more than one") |
| kind `changed`, `internal`, any other `event` number | `ProviderFailure` | decision 02 §5 |
| An answer outside §4, a duplicate, a year out of range | `ProviderFailure` | |
| A poisoned lock | `ProviderFailure` | |

`UnknownMessage` is never produced.

**Order when several apply** (the first is the answer; proposed for issue #23): not macOS;
runner cannot be started; Mail absent or not running; consent; account; mailbox; over the bound;
any other failure. A deadline or an oversized answer ends the call wherever it is.

## 7. One search

1. Count the call.
2. Take the lock (one call at a time).
3. Build the `Target` from `Authorized::binding()`. Nothing of `Authorized::request()` is read
   before step 5.
4. `transport.run(FixedScript::search(), &target)`; map a transport error (§6).
5. Parse (§4); map an error answer (§6).
6. Normalize every message (§5) into a `MessageSummary`.
7. Keep those whose `subject()`, as cut, contains `subject_contains` with ASCII letters compared
   without regard to case.
8. Sort by `received_at` descending, then `id` ascending by bytes.
9. Keep the first `limit`. Return.

The provider reads no clock, file or environment variable, holds no policy and keeps no message
after returning.

## 8. Bounds

| Name | Value | Why |
| --- | --- | --- |
| `MAX_MESSAGES` | 5,000 | A guess; tuned after N18. The same number is in the script. |
| `MAX_ANSWER_BYTES` | 32 MiB (33,554,432) | 5,000 lines of at most about 6.4 KiB |
| `DEADLINE` | 30 seconds | Research R14. Amended by spec 011 (2026-12-27): the script carries the same number (§3.3, rule 13) |
| Script arguments | 2, each at most 2 + 256 characters | `MAX_TARGET` of the policy core |

## 9. The host

`AppleMailHost` (in the root package, `src/provider.rs`):

| Field | Value |
| --- | --- |
| `capabilities.search` | `Supported` if `sammy_mail_apple::SUPPORTED`, else `Unsupported` |
| `capabilities.read` | `Unsupported` |
| `os_permission` | `Granted`, always. A refused consent is found at dispatch and returned by the provider as `PermissionRequired` (research R10). |
