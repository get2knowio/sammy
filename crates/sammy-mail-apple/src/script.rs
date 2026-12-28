//! Everything Sammy can ask of Mail is in this file: one entry line, the only text that names an
//! application, and one body. Neither is ever built, altered or added to; the only values that
//! accompany them are the two arguments of a [`Target`](crate::Target).
//!
//! The script has a time limit of its own (spec 011): the entry gives the body the number of
//! milliseconds of [`DEADLINE`](crate::DEADLINE), and before each request of Mail the body asks
//! whether that time has passed. It does not interrupt a request already made: a single request
//! that never returns is ended by the runner alone, while the runner's process lives.
//!
//! **Every Mail term here is unverified.** Mail's scripting dictionary was not available when
//! this was written and the script has never run against Mail
//! (docs/verification/macos.md, steps N02 and N03).
//!
//! `tests/script.rs` holds the text to an allow-list of terms, on every platform. A change to
//! the script is a change to that list and to `contracts/apple-mail-provider.md` §3 together.

use std::fmt;

const ENTRY: &str = "function run(argv) { return main(argv, function () { return Application('com.apple.mail'); }, 30000); }";

const BODY: &str = r"function hex(text) {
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
}";

/// The one script. It cannot be built outside this crate:
///
/// ```
/// let script = sammy_mail_apple::FixedScript::search();
/// assert!(!script.text().is_empty());
/// ```
///
/// ```compile_fail,E0451
/// let script = sammy_mail_apple::FixedScript {
///     entry: "function run() {}",
///     body: "",
/// };
/// ```
pub struct FixedScript {
    entry: &'static str,
    body: &'static str,
}

impl FixedScript {
    /// The script of a search: the only value of this type.
    #[must_use]
    pub const fn search() -> Self {
        Self {
            entry: ENTRY,
            body: BODY,
        }
    }

    /// The line that names the application.
    #[must_use]
    pub const fn entry(&self) -> &'static str {
        self.entry
    }

    /// Everything else: it is given a way to get the application and names none.
    #[must_use]
    pub const fn body(&self) -> &'static str {
        self.body
    }

    /// The entry, a line feed and the body: what the script runner is given.
    #[must_use]
    pub fn text(&self) -> String {
        format!("{}\n{}", self.entry, self.body)
    }
}

impl fmt::Debug for FixedScript {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixedScript")
    }
}
