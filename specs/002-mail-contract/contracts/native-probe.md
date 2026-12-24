# Contract: the native probe procedure

**Feature**: `specs/002-mail-contract` | **Date**: 2026-12-23

What `docs/decisions/02-mail.md` (section 14) must give a person who has a prepared host, so that
an unverified platform can later be verified. **Nothing here was run.** No macOS or Windows host
and no authorized test profile existed when this was planned. No probe script is committed by
this feature (research.md, R12).

A probe is disposable and read-only: it is run by hand, once, and leaves nothing installed.

## Preconditions (all platforms)

The person running the probe confirms each of these in writing in the probe record before
starting. If any cannot be confirmed, the probe is not run.

1. The host is one they are authorized to use for this purpose.
2. The mail application runs under an **isolated test profile** created for the probe: a separate
   operating-system user account, or on Windows a separate Outlook profile, in which no personal
   or work account has ever been configured.
3. The profile holds only the synthetic messages of `fixtures/mail/store.json`, in two synthetic
   accounts (or two local stores standing in for accounts) that are not connected to any mail
   server that holds real mail.
4. No real credential is entered at any step.
5. The mail application is not sending or receiving during the probe.

## Stop conditions

Stop immediately, record what happened, and do not continue, if: a message that is not a fixture
is visible; the application asks to send, delete or move anything; a consent prompt names a
permission wider than the one under test and cannot be declined; or a step would require a real
account.

## What a probe must never do

Send, delete, move, flag or mark a message, or open a message window; change an application or operating-system security setting (in particular
Outlook's Programmatic Access setting), other than giving and withdrawing the consent under test
(steps A4 and A12); install software that stays on the host; or touch any
profile other than the test profile.

No step moves a message. The contract lets an ID become invalid when a message leaves its
mailbox, so stability across a move does not need to be probed.

Menu and setting names in the "Do" columns below are written from general familiarity with the
applications, not from a retrieved source, except Outlook's Trust Center and Programmatic Access
setting (research.md, OD3 and OD4). The person running the probe follows what the host actually shows and
records the names seen.

## Step 0, both platforms: loading the fixtures

How to place ten messages with chosen received times into two accounts of a mail application is
**not known** (untested). The probe record states the method used and whether each message's
received time in the application equals its `received_at` in the fixture. If the times cannot be
set, the probe records that, continues with the application's own times, and adjusts the expected
order by hand in the record.

## Apple Mail on macOS

| Step | Do | Record |
| --- | --- | --- |
| A1 | Note the macOS version and the Mail version (Mail, About Mail). | Both version strings. |
| A2 | Read Mail's scripting dictionary on the host (Script Editor, File, Open Dictionary, Mail). | Whether a message has a subject, a sender, a received date, a read state and an identifier; the terms used; whether mailboxes belong to accounts; any command that would change state. This replaces source N1. |
| A3 | From a small signed test program or Script Editor, ask Mail for the name of each account. | Whether macOS shows a consent prompt, its exact wording, which application it names as sender and receiver, and where the consent is then listed in System Settings. |
| A4 | Decline the consent once and repeat A3. | The error returned. Then grant it. |
| A5 | Record the unread state and unread count of every message and mailbox, as shown by Mail. | The before-state. |
| A6 | Ask for the messages of the personal account's inbox whose subject contains `receipt`, reading only subject, sender, received date and identifier. | The messages returned, in the order returned; whether any message from the work account or from Archive appears; whether the request could be expressed against one mailbox only; time taken. |
| A7 | Repeat A6 with `RECEIPT FROM`, `%receipt%`, `re: receipt` and `#441`. | For each, the messages returned. Shows letter case, literal characters and prefix handling of the native filter. |
| A8 | Record the unread state and counts again. | Any difference from A5. |
| A9 | Record the precision of the received date and its time zone. | Whether seconds are present; whether the value is local or UTC. |
| A10 | Read the identifier of one message twice, then quit and restart Mail and read it again. | Whether the identifier is stable across reads and across a restart. |
| A11 | With the same consent in place, list what else the scripting interface would allow the same process to do (from A2), without doing it. | The "beyond the grant" list: other accounts, other mailboxes, bodies, sending, deleting. |
| A12 | Withdraw the consent in System Settings and repeat A3. | The error returned. |

## Classic Outlook on Windows

| Step | Do | Record |
| --- | --- | --- |
| W1 | Note the Windows version, the Outlook version and build (File, Office Account), and whether it is classic Outlook. Note the antivirus state reported by Windows Security and the Programmatic Access setting shown in the Trust Center. Do not change either. | All five. |
| W2 | From a separate process running as the test user, obtain the Outlook `Application` object. | Whether Outlook shows a prompt; whether it started Outlook or attached to the running one; which profile is in use. |
| W3 | Enumerate the stores of the profile and, for each account, its delivery store and inbox. | Whether each account's inbox can be reached separately from the other's. |
| W4 | Record the unread state of every message and the unread count of each folder, as shown by Outlook. | The before-state. |
| W5 | On the personal inbox folder only, obtain a table filtered for subjects containing `receipt`, with the default columns. | The rows returned and their order; whether any row belongs to another folder or store; time taken. |
| W6 | Repeat W5 with `RECEIPT FROM`, `%receipt%`, `re: receipt` and `#441`. | For each, the rows returned. Shows letter case of the substring filter, literal characters, and the documented "RE: " handling. |
| W7 | Add the received time as a column, once by its built-in name and once by namespace reference. | Whether a security prompt appears for adding a column; the value and time zone returned each way; the precision. |
| W8 | Add the sender name and sender address as columns; separately, read them from one item object. | For each way: whether a security prompt appears, its wording, and what Deny returns. |
| W9 | Sort the table by received time, descending. | Whether the two messages received at the same instant come out in a repeatable order across three runs. |
| W10 | Record the unread state and counts again. | Any difference from W4, after table access and after the item access of W8. |
| W11 | Read the subject of a message whose subject is longer than 255 characters, with ASCII text and with non-ASCII text (two extra synthetic messages added for this step only). | The length returned by a table in each case. |
| W12 | Read the entry ID of one message twice; restart Outlook and read it again. | Whether it is stable across reads and a restart. |
| W13 | List what else the object model would allow the same process to do, without doing it. | The "beyond the grant" list: other stores, other folders, bodies, sending. |

## New Outlook on Windows

| Step | Do | Record |
| --- | --- | --- |
| O1 | On a host where new Outlook is the mail client in use, note its version and whether classic Outlook is also installed. | Both. |
| O2 | From a separate process, try to obtain the Outlook `Application` object. | The exact result: an object, an error (with its code), or classic Outlook starting instead. |
| O3 | If an object is returned, record which application it belongs to, and stop. Do not go on to read mail through it without the classic Outlook preconditions. | Which process served the request. |
| O4 | Record how a process can tell which Outlook is installed and which is the default mail client. | The method, for the adapter's `unsupported` decision. |

## The probe record

One record per platform, added to `docs/decisions/02-mail.md` (or, once it exists, to the
platform's file under `docs/verification/`) by a later pull request: date, who ran it, the
preconditions confirmed, each step's recorded result, and each claim relabelled from `untested` to
`observed` only where the step was actually carried out. A platform becomes `verified` only when
every step of its table has a recorded result.
