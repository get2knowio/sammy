// VERIFICATION ONLY. Not part of the product and never run by it. UNTESTED: it has never been
// run, and every Mail term in it is unverified.
//
// Run it only against a test profile whose Mail holds nothing but the synthetic messages of
// fixtures/mail/store.json (specs/007-macos-mail-search/contracts/native-checklist.md §1):
//
//     osascript -l JavaScript docs/verification/apple-mail-snapshot.js > before.txt
//
// It only reads. It prints, per mailbox of every account, its message count and unread count,
// and per message a hash of its subject and whether it is read, so that two snapshots taken
// around a search can be compared with diff. It assigns nothing to any object of Mail.

// FNV-1a, 32 bit: enough to see that a message moved or changed, without printing its text.
function digest(text) {
  var hash = 0x811c9dc5;
  var i;
  for (i = 0; i < text.length; i += 1) {
    hash = Math.imul(hash ^ text.charCodeAt(i), 0x01000193);
  }
  return ('00000000' + (hash >>> 0).toString(16)).slice(-8);
}

function run() {
  var mail = Application('com.apple.mail');
  if (mail.running() !== true) {
    return 'mail is not running';
  }
  var lines = [];
  var accounts = mail.accounts();
  accounts.forEach(function (account) {
    account.mailboxes().forEach(function (box) {
      var place = account.name() + ' / ' + box.name();
      var subjects = box.messages.subject();
      var read = box.messages.readStatus();
      lines.push(place + ': ' + subjects.length + ' message(s), ' + box.unreadCount() + ' unread');
      subjects
        .map(function (subject, i) {
          return place + ': ' + digest(String(subject)) + ' ' + (read[i] ? 'read' : 'unread');
        })
        .sort()
        .forEach(function (line) {
          lines.push(line);
        });
    });
  });
  return lines.join('\n');
}
