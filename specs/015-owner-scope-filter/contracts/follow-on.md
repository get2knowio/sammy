# Follow-on work

**Feature**: `specs/015-owner-scope-filter`

Nothing here is built by this feature. Each item is a later change with its own pull request.
The issues are **to be filed by the parent session**; this document gives titles only. None has
been filed.

| Id | Proposed issue title | Why it is not in the first version | Needs first |
| --- | --- | --- | --- |
| F1 | Owner scope, step 2: a flag colour as the marker in Apple Mail | it adds reads to the fixed script, which has never run against Mail | OS05 to OS12 observed; #70 for reads |
| F2 | Owner scope per profile or per HTTP client | decision 6: one scope for all agents | #114 |
| F3 | Owner scope for classic Outlook: a category or a folder as the marker | the served path is parked on Windows | #48 |
| F4 | Owner scope for other Mac resources (files, calendars, reminders, contacts, notes, photos) | the request asks that the idea carry over, not that one be built | a provider for the resource |
| F5 | Warn the owner when a mail rule files mail into the owner scope's marker | it needs new reading of the mail application | OS13 observed |
| F6 | Let the audit log tell which owner scope a revision had (a digest of the policy at start and at reload) | decision 8: nothing new in the audit log; it changes the record format | a decision on the format version |
| F7 | Run OS01 to OS04 on a Mac and record them | no Mac was available | the macOS checks spec 007 still owes |
| F8 | Run OS05 to OS19 on a Mac and record them | belongs to step 2 and later | F7 |
| F9 | Owner scope: show the scope and its count in a menu bar or tray application | no such application exists; the console is the first owner interface | the application |
| F10 | Owner scope: let a container scope span more than one mailbox name | check 22 allows one name; a second marker is a wider change to the clause | experience with step 1 |

Related issues that exist and are not settled by this feature: #103 (a read rule covers every
bound mailbox: narrowed under an owner scope, not closed), #67 (the 5,000-message bound and what it reveals), #70 (reads with Apple
Mail), #48 (Windows), #114 (profiles for remote clients).
