# Contract: the commands, the owner's endpoint and the owner's interface

**Feature**: `specs/006-approvals-revocation-audit` | **Spec**: [../spec.md](../spec.md) FR-013 to FR-020, FR-030, FR-035, FR-036 | **Research**: R6 to R12, R17

It extends `specs/005-local-mcp-search/contracts/cli-and-endpoint.md`; what that file says about
`serve`, `bridge` and the MCP endpoint, and this one does not mention, is unchanged.

## 1. Commands

```text
sammy serve --endpoint <path> --policy <file> --store <file> --device <id> --audit <file>
            [--bodies <file>] [--control <path>] [--approval-wait <seconds>] [--exit-when-stdin-closes]
sammy bridge --endpoint <path>
sammy owner --control <path>
```

- `--audit` is required. `--bodies`, `--control` and `--approval-wait` are optional, each at most once.
- `--approval-wait` is a whole number of seconds from 1 to 600, in decimal digits only; anything else is a usage error. Default 45.
- `--control` must differ from `--endpoint`, else a usage error.
- `owner` takes `--control` and nothing else. There is no option that carries an answer, names an approval or turns off the terminal check.
- As before: no environment variable, configuration file or default location is read.

There is no other command.

## 2. Exit statuses

| Status | Meaning | Command |
| --- | --- | --- |
| 0 | Orderly end; for `owner`, after `quit` or the end of its input | all |
| 64 | Usage error | all |
| 65 | The policy, the store or the bodies document was refused | `serve` |
| 66 | The policy, store or bodies file could not be read, or is larger than 1 MiB | `serve` |
| 69 | Unsupported on this platform | all |
| 73 | An endpoint, the key file or the audit file could not be created, already exists, or is not restricted | `serve` |
| 74 | The service could not be reached, or its connection ended early | `bridge`, `owner` |
| 77 | An owner terminal is required; or the service did not accept the key | `owner` |

## 3. Diagnostics

Added to the closed set of spec 005 (`diag::Line`). Each is one fixed line on standard error.

| Line | When |
| --- | --- |
| the usage line, now naming the options and the third command of §1 | status 64 |
| `sammy: bodies file cannot be read` | status 66 |
| `sammy: bodies refused: <defect> at <position>` | status 65; a defect name and a position, no text of the document |
| `sammy: audit file cannot be opened` | status 73 |
| `sammy: audit file not restricted` | status 73: an existing audit file is not a regular file of the owner's with no group or other permission |
| `sammy: control endpoint path exists` | status 73: the path or its key file exists |
| `sammy: control endpoint not restricted` | status 73 |
| `sammy: control endpoint cannot be created` | status 73: the endpoint, or the key file, or the random source |
| `sammy: audit write failed` | once, when a record could not be written; calls are refused from then on |
| `sammy: owner terminal required` | `owner`, status 77, before anything is opened |
| `sammy: owner key refused` | `owner`, status 77: the key file could not be read, or the service closed the connection at the greeting |
| `sammy: call outcome=<class>` | as before; `<class>` may now also be `unknown_message` |

`sammy: serving` is written after the MCP endpoint, the owner's endpoint (if asked for), the key
file and the audit file are all in place, and before any connection is accepted.
`sammy: stopped provider_calls=<n>` is unchanged; `<n>` counts searches and reads the provider
was asked for, not previews.

The owner's command writes its display to its **standard output** (§6); those lines are not
diagnostics and are not in the closed set, because they show message text to the owner.

## 4. Start-up order of `serve`

1. Unsupported platform → status 69. Nothing is opened.
2. Policy, store, then bodies: read and loaded, as spec 005 does. Nothing is opened before all are accepted.
3. The audit file: opened by `endpoint::private_append` ([audit-log.md](./audit-log.md) §2).
4. The MCP endpoint: `endpoint::open`.
5. With `--control`: the owner's endpoint by `endpoint::open`; then 32 bytes from `endpoint::random_key`; then the key file by `endpoint::private_new` at the path of the owner's endpoint with `.key` appended to its file name, holding 64 lowercase hexadecimal characters and a line feed.
6. A `service_started` audit record; then `sammy: serving`.

A failure at any step removes what the earlier steps created (never the audit file) and ends
with the status of §2. On an orderly stop the service removes the two sockets and the key file,
writes `service_stopped`, and then the stop line.

`endpoint::private_new` creates a file that must not exist, with mode `0600`.
`endpoint::private_append` opens for appending a file that either does not exist (created
`0600`) or is a regular file, not reached through a link, with no group or other permission bit
and the owner of its directory. On targets without `cfg(unix)` all three functions answer
`EndpointError::Unsupported`.

## 5. The owner's endpoint

*Changed by spec 015 (2027-01-01):* the words gain `scope`, the lines from the service gain the
`mailbox` and `{"ok":"scope",…}` lines, and the `pending` object gains `scope_kind`,
`scope_marker` and `scope_count`, 22 members in all. See
[spec 015, contracts/owner-view.md](../../015-owner-scope-filter/contracts/owner-view.md). The
text below is spec 006's.

One line per message, each ended by a line feed, UTF-8. At most 4 connections are open at once;
one more is closed without a reply. A line from the owner's side longer than 256 bytes closes
the connection.

### From the owner's side: words

Exactly one space between words, no leading or trailing space, lowercase.

| Line | Meaning |
| --- | --- |
| `hello 1 <key>` | must be the first line; `<key>` is the 64 characters of the key file |
| `list` | send every waiting request again |
| `approve <id>` | approve the waiting request `<id>` |
| `deny <id>` | deny it |
| `revoke` | leave no policy in force |
| `reload` | read the policy file named at start again |

`<id>` is `a-` followed by 1 to 10 decimal digits with no leading zero.

Before a valid `hello`: any first line that is not `hello 1 <the key>` closes the connection.
Nothing is sent, nothing changes, and one `owner_rejected` audit record is written. The key is
compared over its whole length whatever the first difference.

After it: a line that is not one of the five commands gets `{"error":"invalid"}` and changes
nothing. A second `hello` is such a line.

### From the service: JSON lines

Each is one JSON object with exactly the members shown.

| Line | When |
| --- | --- |
| `{"ok":"hello","device":<id>,"wait_s":<n>}` | the greeting was accepted and this interface is now attached |
| `{"error":"busy"}`, then the connection is closed | the key was right and another interface is attached |
| `{"pending":{…}}` | a request starts waiting; and once per waiting request in answer to `list` |
| `{"closed":{"id":<id>,"why":<reason>}}` | a waiting request stops waiting; `<reason>` is `approved`, `denied_by_owner`, `approval_timeout`, `revoked`, `policy_changed` or `caller_gone` (Amended by spec 011 (2026-12-27): the sixth, [spec 011](../../011-no-orphaned-work/)) |
| `{"ok":"list","count":<n>}` | after the `pending` lines of a `list` |
| `{"ok":"approve","id":<id>}`, `{"ok":"deny","id":<id>}` | the answer was applied |
| `{"error":"not_pending"}` | `approve` or `deny` named a request that is not waiting: unknown, answered, timed out or closed |
| `{"ok":"revoke"}` | no policy is in force |
| `{"ok":"reload","result":<r>}` | `<r>` is `installed`, `unchanged` or `locked`; `locked` covers an unreadable, refused, stale or conflicting file and repeats nothing of it |
| `{"error":"invalid"}` | an unknown line |

The `pending` object has exactly these members; a member that does not apply is `null`:

| Member | Content | Source |
| --- | --- | --- |
| `id` | `a-<n>` | the service |
| `operation` | `mail.read` or `mail.search` | the core |
| `caller` | `local-<n>` | the service (the connection's pseudonym) |
| `verified` | `local endpoint, shared local profile` | a fixed text for the one verified origin |
| `claimed_name`, `claimed_version` | what the client said it is | the caller: unverified |
| `device` | the device identifier | the owner, at start |
| `alias` | the mailbox alias | the caller, validated |
| `account`, `mailbox` | what the alias is bound to | the owner's policy |
| `rule`, `revision` | the rule that asks and the policy revision | the owner's policy |
| `message_id`, `sender_name`, `sender_address`, `subject`, `received_at` | for a read: the preview | the provider |
| `search_text`, `limit` | for a search | the caller, validated |

This is the only place outside a served reply where message text leaves the service. It is sent
only to an attached interface.

When the attached interface's connection ends, every waiting request is closed as
`approval_unavailable` and the service is unattached until another interface greets it.

The service side is `control::Session`, built from an `OwnerPort`, the key and a reload
function: `handle_line(&mut self, line: &[u8]) -> Step`, where `Step` is the lines to send and
whether to close; and `events(&mut self) -> Vec<String>`, the `pending` and `closed` lines that
became due since the last call. It knows no socket. The loop in `src/endpoint/mod.rs` feeds it, and learns that events are due
from `OwnerPort::changes`, which blocks until the registry's state has changed or a short bound
has passed.

## 6. The owner's command

*Changed by spec 015 (2027-01-01):* the owner can type `scope` (`help` lists it after
`reload`), and each approval gains an `owner scope:` line after its `rule` line. See
[spec 015, contracts/owner-view.md](../../015-owner-scope-filter/contracts/owner-view.md) §5.

`sammy owner --control <path>`:

1. On a target without an endpoint: `sammy: unsupported on this platform`, status 69.
2. If standard input is not a terminal: `sammy: owner terminal required`, status 77. Nothing has been read or opened.
3. Reads the key file (at most 65 bytes; exactly 64 hexadecimal characters and an optional line feed), else `sammy: owner key refused`, status 77.
4. Connects, else `sammy: service not reachable`, status 74. Sends the greeting. If the connection closes before a reply: `sammy: owner key refused`, status 77. If the reply is `busy`: prints `another owner interface is attached`, status 74.
5. Then `owner::run(input, output, stream)`: one thread prints what the service sends; the calling thread reads what the owner types. It ends with status 0 on `quit` or the end of input, and with `sammy: service connection closed` and status 74 if the service's end closes first.

Steps 1 and 2 are in `main`; `owner::run` is a library function over any `BufRead`, any `Write`
and the stream, and contains no terminal check, so that tests can drive it. `tests/independence.rs`
asserts that `IsTerminal` is named in `src/main.rs` and that `owner::run` is called from nowhere
else under `src/`.

### What the owner types

`list`, `approve <id>`, `deny <id>`, `revoke`, `reload`, `quit`, `help`. Surrounding spaces are
ignored. Anything else prints `not a command; type help` and sends nothing. `help` prints the
seven words. `quit` and `help` are not sent.

### What the owner sees

For a `pending` line of a read:

```text
approval a-3  mail.read
  caller    local-2  (verified: local endpoint, shared local profile)
  claims    name "…"  version "…"  (unverified, written by the caller)
  device    demo-device
  mailbox   personal-inbox -> account "personal", mailbox "INBOX"
  rule      read-asks-each-time  (policy revision 1)
  message   p-receipt-06  received 2026-11-15T16:45:10Z
  from      "Fixture Books" <"orders@books.example">
  subject   "Your RECEIPT from Fixture Books"
  answer    approve a-3 | deny a-3   (waits 45 s)
```

For a search the `message`, `from` and `subject` lines are replaced by
`  search    text "…"  limit 5`. A `null` value is shown as `(none)`.

When the greeting is accepted: `attached to <device>; requests wait <n> s`.

Other lines: `closed a-3: <reason>`; `approved a-3`; `denied a-3`; `not waiting`;
`revoked: no policy in force`; `reload: installed|unchanged|no policy in force`; `<n> waiting`.

### Inert text

Every value between double quotes above is `owner::inert(text)`:

- a character is kept if it is an ASCII letter or digit, a space, an ASCII punctuation character other than `"` and `\`, or `char::is_alphanumeric`;
- except that the two letters drawn as a double quote (U+02BA, U+02EE) are not kept, nor are a space which follows a space and the letters that show as blank (U+115F, U+1160, U+3164, U+FFA0, U+13441, U+13442): without this a value could make its own run of spaces, which the last sentence of this section rules out;
- every other character is written as `\u{H}` with its scalar value in lowercase hexadecimal;
- the result is cut to 320 characters, and `...` is appended when it was cut.

Values not between quotes (`id`, `caller`, `device`, `alias`, `rule`, `message_id`,
`received_at`, numbers) are printed only if they match their own grammar; otherwise the line
shows `(invalid)`. A line the service sent that is not one of §5's objects prints
`(unreadable line from the service)`.

So no value can contain a line break, an escape character, a direction override, a quote that
closes its field, or two spaces followed by a label.

What this does not rule out: letters of scripts written from right to left are kept, and a
terminal that reorders such text can show two neighbouring values (a sender's name and address)
in the other order.

## 7. Waiting

`Service` on `Decision::Ask(pending)`:

1. No interface attached → reply `denied`; reason `approval_unavailable`. No preview.
2. For a read: `PendingApproval::preview`, with no lock held. `UnknownMessage` → reply `unknown_message`; another provider error → that error; a refusal → `denied`. Nobody is asked.
3. Holding the engine from here to the registration: if the policy has changed since the decision → reply `denied`, reason `policy_changed`, and nobody is asked. Register the request; the interface receives `pending`. Audit `approval_requested`.
4. Wait until answered, closed, or the clock reaches the deadline (`--approval-wait`).
5. Approved → if an audit record could not be written meanwhile, `denied` without a provider call; else `Engine::redeem` with the same call and the clock's time → `Dispatch::run` → reply. Anything else → `denied`.

Amended by spec 011 (2026-12-27): the service asks three times whether the caller's input has ended: before step 2 (nobody is
asked), at each step of the wait in step 4 (the request is closed with `caller_gone`), and in
step 5 after the approval, before `Engine::redeem` (the grant is dropped). In all three the call
is recorded `caller_gone` / `abandoned`, no message is read, and the reply, if anyone could still
receive one, is `denied` ([spec 011](../../011-no-orphaned-work/)).

The registry: `approvals::Registry`, with `attach`, `detach`, `register`, `wait`, `approve`,
`deny`, `close_all(reason)`, `waiting()`. `approve` calls `Engine::approve` while holding the
registry's lock and stores the grant in the entry; only `wait`, on the thread that registered
the entry, takes it out. All of an entry's transitions happen under that lock.

## 8. What MCP cannot do

No MCP method, tool, argument or metadata value reaches `OwnerPort`. `mcp::Server` is built from
`CallerPort`, which has `visible` and `call` only. The MCP endpoint still offers
`server/discover`, `tools/list` and `tools/call`; every other method is "Method not found";
`approve`, `deny`, `revoke`, `reload`, `list` and `hello` sent as methods are answered so, and as
tool names are answered as an unknown tool.

## 9. Limits, stated

- A process of the owner's account can read the key file, connect, and answer (#6).
- That a second account is refused at either endpoint is not checked automatically (#4).
- The terminal check assumes a client cannot give the program it launches a terminal (#7).
- A killed service leaves both sockets and the key file; the next start refuses the paths until the owner removes them (#49).
- A connection to the owner's endpoint that sends nothing holds one of four places (#53).
- Windows: unsupported (#48).
- Amended by spec 011 (2026-12-27): a caller that leaves after the last check of §7 still gets the message read once, and the
  record says `served` (compare #78).
- Amended by spec 011 (2026-12-27): the service notices a caller's departure by reading ahead on its connection, at most
  65,536 bytes; a caller that sent more than that behind its request is not noticed, and an
  approval of that request reads the message once.
- Amended by spec 011 (2026-12-27): a request whose caller left before its `pending` line was sent gets neither that line nor a
  `closed` line. Nothing limits how fast a caller can ask and leave (#107).
- Amended by spec 011 (2026-12-27): a caller cannot withdraw one request and stay connected: a `notifications/cancelled`
  message is not acted on (#106).
