# Research: an owner scope that Sammy adds to every agent request

**Feature**: `specs/015-owner-scope-filter` | **Date**: 2026-12-29 | **Options**: [options.md](./options.md) | **Draft spec**: [spec.md](./spec.md)

**Nothing was built or run for this document.** No Mac was available. No mail application, mail
account or mail server was touched. Every statement about how Apple Mail behaves is unverified
until the numbered checks in [section 9](#9-checks-to-run-on-a-real-mac) are run, on a throwaway
account with synthetic mail.

## 1. The request, and one name for the idea

The maintainer's words: "research options to have Sammy support a built-in filter so that agent
requests are augmented with a filter. For example, when an agent searches email, Sammy would add
an "and" clause and an "aiok" or similar tag so that regardless of the agent's criteria it would
be scoped to only those emails with that tag. Similar for other Mac constructs."

This document calls the idea the **owner scope**.

> **Owner scope**: a limit that the owner writes in the policy and that Sammy itself adds to
> every request, with "and". An agent sees an item only if the owner has marked that item as
> allowed for AI. Nothing an agent sends can widen it or switch it off.

Two more words are used throughout:

- **Marker**: what the owner does to an item, in the application itself, to put it in scope. A
  marker is one of two kinds. A **container** marker is where the item is kept (a mailbox, a
  calendar, a folder). A **mark** is something attached to the item (a flag colour, a Finder
  tag).
- **In scope**: the item carries the owner's marker at the moment Sammy looks.

Terms defined on first use:

| Term | Meaning |
| --- | --- |
| IMAP | The usual protocol by which a mail program keeps mail on a server, so that all of the owner's devices see the same mailboxes and the same flags. |
| Mailbox | A folder of mail. "Inbox" is one. |
| Flag | A small mark on a message. IMAP has a few standard ones (seen, answered, flagged). Apple Mail's "flag" can also have one of seven colours. |
| IMAP keyword | A free-form flag that a mail program may store on the server next to the standard ones, for example `$Forwarded`. |
| Smart Mailbox | A saved search that Apple Mail shows like a mailbox. It holds no mail of its own. |
| Scripting dictionary | The list of things an application lets a script ask of it. Apple Mail's is a file inside the application. |
| `whose` clause | A filter that a script hands to the application, so that the application picks the matching items itself ("the messages whose flag is green"). |
| JXA | JavaScript for Automation, the language of Sammy's one Apple Mail script. |

## 2. How to read the labels

Every fact below carries one of three labels.

| Label | Meaning |
| --- | --- |
| **repo** | Read in this repository at commit `09b52c7` (branch `015-owner-scope-filter`, equal to `main`). |
| **retrieved** | Fetched in this session. The address and what was fetched are in section 3. A retrieved document says what its author wrote. It is not an observation of Mail. |
| **familiarity** | From general familiarity with macOS and mail. **Unverified.** Not to be relied on until the matching check of section 9 is run. |

## 3. Sources

### 3.1 Retrieved

The first sixteen hexadecimal digits of each file's SHA-256 are given, so that a later reader can
tell whether the same bytes were read.

| # | What | Address | SHA-256 (start) | What it is |
| --- | --- | --- | --- | --- |
| W1 | A copy of Apple Mail's scripting dictionary (`Mail.sdef`) | `https://raw.githubusercontent.com/dariuscorvus/apple-platform-mcp/main/Documentation/Mail.sdef` | `111b9291c5023541` | A copy of Apple's file, placed in a third party's repository. 56,952 bytes. **The Mail version it was taken from is not stated.** |
| W2 | A second copy of the same dictionary | `https://raw.githubusercontent.com/JXA-userland/JXA/master/packages/@jxa/types/tools/sdefs/Mail.sdef` | `f6e78a7a589500d0` | Another third party's copy, 56,895 bytes, from another Mail version (three small differences from W1, none in the terms used here). |
| W3 | `FlagKeyword.swift`, Apple's `swift-nio-imap` | `https://raw.githubusercontent.com/apple/swift-nio-imap/main/Sources/NIOIMAPCore/Grammar/Flag/FlagKeyword.swift` | `9f25b8a03b223935` | Apple's open-source IMAP library. Source code and its comments. |
| W4 | `FlaggedState.swift`, same library | `https://raw.githubusercontent.com/apple/swift-nio-imap/main/Sources/NIOIMAPCore/Grammar/Flag/FlaggedState.swift` | `63f2b3a863691c42` | As W3. |
| W5 | Apple developer documentation, `URLResourceKey.tagNamesKey` | `https://developer.apple.com/tutorials/data/documentation/foundation/urlresourcekey/tagnameskey.json` | `0c0a6dd3c9952dab` | The data form of the page, as specs 002 and 007 fetched other pages. |
| W6 | Apple developer documentation, `EKCalendar` | `https://developer.apple.com/tutorials/data/documentation/eventkit/ekcalendar.json` | `31c40b371b16be2b` | As W5. |

A GitHub code search for files named `Mail.sdef` listed about fifteen repositories holding a
copy. Only W1 and W2 were fetched.

**This corrects an earlier record.** Specs 002 and 007 say of Mail's dictionary that "no web copy
is known" (source N1 there). Third-party copies exist. They are copies of unknown version, kept by
people who are not Apple, so they do not replace check N02 of `docs/verification/macos.md`
(opening the dictionary on the Mac under test). They do allow a first cross-check. All eight Mail
terms of today's script appear in W1: `accounts`, `mailboxes`, `messages`, `id`, `name`,
`subject`, `sender` and `date received` (which JXA would spell `dateReceived`).

### 3.2 Not retrieved

| # | What | Why |
| --- | --- | --- |
| X1 | Apple's Mail User Guide (`support.apple.com`): flags, rules, Smart Mailboxes, what syncs | The host is refused by this session's network policy (one attempt, HTTP 403 from the proxy). Not worked around. |
| X2 | RFC 9051 (IMAP) and RFC 9979 (flag colours as IMAP keywords), `www.rfc-editor.org` | Refused in the same way. Not worked around. RFC 9979 is known here only through W4's comments, which cite it. |
| X3 | Apple's pages for the Spotlight attribute `kMDItemUserTags` and `NSMetadataItemUserTagsKey` | The two addresses tried answered "not found" (HTTP 404). |
| X4 | Scripting dictionaries of Calendar, Reminders, Contacts, Notes, Photos, Messages, Safari and Finder | Not fetched. Section 8 is from familiarity. |
| X5 | Any observation of Apple Mail, of an IMAP server, or of a second device | No Mac, no mail server and no second device exist in this environment. |

### 3.3 Read in this repository

`AGENTS.md`, `README.md`, `SECURITY.md`, `.specify/memory/constitution.md`,
`docs/decisions/01-trust.md` to `03-mcp.md`, `docs/verification/macos.md`, the specs 004 to 007,
011 and 012 with their contracts, `fixtures/policy/`, `fixtures/mail/store.json`,
`crates/sammy-core/src/{policy,engine,mail,decision}.rs`,
`crates/sammy-mail-apple/src/script.rs`, `src/service.rs`, `src/audit.rs`, and issues #19, #23,
#24, #48, #67, #68, #70, #103, #106 and #114 through the GitHub API.

## 4. What the code does today

These facts shape every option. All are **repo**.

1. **The policy already limits where mail is read from.** A policy binds a short name (an
   "alias") to one account and one mailbox. A search rule names the aliases it covers. An agent
   names an alias, never an account or mailbox. So "the agent may only search the mailbox called
   AI OK" can be written today, with no new code.
2. **A read rule covers every bound mailbox** (spec 006, `contracts/mail-read.md` §2; issue
   #103).
3. **The Apple Mail script fetches every header of the bound mailbox.** It asks Mail for four
   lists (identifiers, subjects, senders, dates) of all messages in the one mailbox. Sammy then
   matches the subject, orders and cuts to the limit in Rust (spec 007 research R4). The search
   text never reaches Mail.
4. **The script is one fixed text, held to an allow-list** (spec 007 contract §3.3, rules 1 to
   13, tested as rows S01 to S13). Rule 5 forbids, among others, the words `whose`,
   `flaggedStatus`, `readStatus`, `move`, `duplicate` and `delete`. Rule 10 fixes the exact
   sequence of things asked of Mail. Rule 11 requires the text to be identical in three places.
5. **A mailbox of more than 5,000 messages is answered `unsupported`** (issue #67).
6. **The script has never been run against Mail.** Every Mail term in it is unverified.
   `mail.read` is not built for Apple Mail (issue #70).
7. **A read of an unknown identifier already tells the caller nothing.** The provider looks an
   identifier up only in the bound mailbox. "In another mailbox", "in another account" and
   "nowhere" all give `unknown_message` (mail-read contract §4).
8. **When a read needs approval, Sammy first looks the message up to show it to the owner.** If
   that lookup fails, the owner is not asked and the caller gets the provider's error at once
   (`src/service.rs`, the `PreviewFailed` branch).
9. **The core checks a provider's answer before releasing it.** `Dispatch::run` refuses a search
   answer longer than the limit, and a read answer for another message.
10. **A search result has no total.** It is a list of at most five messages. Nothing says how
    many more matched.
11. **The audit log has a fixed set of members** and holds no message content, sender, subject,
    search text or message identifier. Spec 011 (FR-018) required that its members and format
    version not change.
12. **The synthetic store** (`fixtures/mail/store.json`) has accounts, mailboxes and messages. It
    has no flag and no marker of any kind today.

## 5. Ways an owner can mark a message in Apple Mail

For each candidate: what the owner does, whether a script can read it, whether Mail can filter on
it, whether it follows the owner to other devices, whether it can be applied automatically, **who
else can cause it to be applied**, and what it costs in speed.

The last-but-one question matters most. A marker that someone other than the owner can cause to
be applied does not limit anything.

### 5.1 A dedicated mailbox ("AI OK")

| Question | Answer | Label |
| --- | --- | --- |
| What the owner does | Creates a mailbox, for example "AI OK", in the mail account. Drags a message into it, or copies it there (holding Option while dragging). | familiarity |
| Can a script read it | Yes, and it is what today's script already does: it addresses one account and one mailbox by name and reads that mailbox's messages. A mailbox has `name`, and messages as elements (W1, class `mailbox`). **No change to the script.** | repo, retrieved |
| Can Mail filter at the source | No filter is needed. Only that mailbox is asked for. Messages elsewhere are never fetched. | repo |
| Follows the owner's devices | A mailbox kept on an IMAP server appears on every device, and a message filed there from a phone is there on the Mac. A mailbox under "On My Mac" exists on that Mac only, and today's script cannot address it at all (spec 007 research R7; issue #68). | familiarity; repo for the last sentence |
| Automatic | A Mail rule can move or copy matching mail to a mailbox. The dictionary's `rule` class has `move message` and `copy message` (W1). | retrieved |
| Who else can put a message there | Not a sender, directly: a message does not choose its mailbox. But: (a) a Mail rule or a server-side filter of the owner's whose condition a sender can meet (a word in the subject, a forged "From"); (b) any other program or device signed in to the account, which can copy or move mail; (c) anyone the mailbox is shared with or delegated to; (d) with some providers, a special address that files on arrival. | familiarity |
| Speed | Better than today. Only the small mailbox is read. The 5,000-message bound and the search time depend on what is in scope, not on the size of the inbox. | repo (by reading the script) |
| Other costs | Moving takes the message out of the inbox. Copying leaves two messages, which then live separately. A message is in one mailbox at a time (some services present labels as mailboxes, so that one message appears in several; not relied on). | familiarity |

Unverified details that matter: that the mailbox appears by that exact name in the account's
list; how a nested mailbox is named; that a mailbox's messages do not include those of mailboxes
inside it; that a conversation view does not pull related messages in (checks OS02 to OS04).

### 5.2 A flag colour

| Question | Answer | Label |
| --- | --- | --- |
| What the owner does | Chooses a flag colour for the message, from the menu or the toolbar. Mail has seven colours. | familiarity |
| Can a script read it | The dictionary's `message` class has `flag index`: "The flag on the message, or -1 if the message is not flagged", an integer. It also has `flagged status`, a boolean. Both are writable in the dictionary, which is why Sammy's script may only ever read them. JXA would spell the first `flagIndex`. | retrieved (W1) |
| Which number is which colour | Not in the dictionary. Probably 0 red, 1 orange, 2 yellow, 3 green, 4 blue, 5 purple, 6 gray. That order equals the three-bit colour table in Apple's IMAP library (W4), which is an inference, not an observation. | inferred from W4; check OS05 |
| Can Mail filter at the source | In principle a `whose` clause can select "messages whose flag index is 6". Whether Mail's JXA accepts it, and how fast it is on a large mailbox, is unknown. It is commonly reported as slow. Rule 5 of the script's allow-list forbids `whose` today. The alternative is to read one more list (the flag index of every message) and drop the rest inside the script. | familiarity; repo for the rule |
| Follows the owner's devices | "Flagged" is a standard IMAP flag and syncs. The colour is carried by three IMAP keywords, `$MailFlagBit0`, `$MailFlagBit1` and `$MailFlagBit2` (W3, W4, citing RFC 9979). A server that stores no keywords cannot carry the colour. What Mail does then (keeps it locally, or loses it) is unknown. | retrieved for the keywords; familiarity for the rest |
| Automatic | A Mail rule can flag with a colour: the `rule` class has `mark flagged` and `mark flag index` (W1). | retrieved |
| Who else can set it | Not a sender, directly: flags are not part of a message. But: (a) a Mail rule or server-side filter whose condition a sender can meet; (b) any other program or device signed in to the account. (c) **Red is special.** W4 says the pattern with no colour bits set is red, "including messages flagged by clients that predate or ignore RFC 9979". So a plain "flag" from any mail program is, to Mail, a red flag. **Red must never be the marker.** | retrieved for (c); familiarity for (a), (b) |
| Speed | Worse than a mailbox. Every search reads the whole mailbox's flags (one more list), or relies on `whose`. The 5,000-message bound and the time taken follow the size of the whole mailbox. | repo (by reading the script) |
| Other costs | It takes one of seven colours away from the owner's own use. Owners already use flags to mean "do this later". A flag stays when the message is moved. | familiarity |

### 5.3 The other candidates

| Candidate | Finding | Label |
| --- | --- | --- |
| Free-form tags in Mail | Mail has none. Neither copy of the dictionary contains the words "tag", "label", "keyword" or "category". | retrieved (W1, W2: zero matches); familiarity for the user interface |
| IMAP keywords | Mail's dictionary exposes none. Mail uses a few itself (the flag-colour bits above; a junk keyword surfaces only as `junk mail status`). A marker Sammy cannot read cannot be used. | retrieved (absence in W1, W2) |
| Smart Mailbox | Not in the dictionary: no class or property mentions it. Decision 02 already treats an alias bound to one as `unknown_mailbox`. It would also be a poor marker: it is a saved search, so its content is chosen by its conditions, and a sender can meet conditions. | retrieved (absence); repo |
| A Mail rule | Not a marker. It is a way of applying 5.1 or 5.2 without the owner's hand. It is the main route for **marker spoofing** (section 7). Rules run on the Mac while Mail is open; a mail service may have rules of its own. | familiarity |
| A message's background colour | The dictionary has `background color` on a message and `color message` on a rule. The owner has no ordinary way to set it by hand, and it is believed to stay on the one Mac. Not suitable. | retrieved for the terms; familiarity for the rest |
| A separate mail account | The owner forwards or redirects chosen mail to an account kept for the agent, and binds only that account. **This works today with no change.** It is a strong separation, but a poor marker: any sender who learns the address can put mail in it, unless the owner's service refuses outside mail. A forwarded message also shows the owner as its sender. | repo for "works today"; familiarity |
| A header the owner's own server adds | The dictionary has `all headers` and header elements on a message, so a script could read one. But a sender can write the same header into a message, unless the server removes it from incoming mail. Reading all headers also brings recipients and routing data into the script, which today reads four fields only. Not suitable for a first version. | retrieved for the terms; familiarity |
| Finder tags | They apply to files in the Finder. Mail shows no tags on messages and offers none. Not applicable. | familiarity |

### 5.4 The synthetic store and classic Outlook

- **Synthetic store** (all automated tests). Trivial. A container marker is a mailbox, which the
  store already has. A mark needs one new optional member on a message (for example a list of
  marks). The store's format is this project's own. **repo**.
- **Classic Outlook** (Windows, parked: issue #48 leaves it unreachable). Outlook has
  **categories**: named colours an owner assigns to an item, several per item. They are the
  closest thing to the "tag" in the request. Believed true and unverified: an item's categories
  are readable as text; a rule can assign one; they sync with Exchange accounts and not with
  IMAP accounts; a folder is the container alternative, as on the Mac. **familiarity.** Nothing
  is proposed for Outlook beyond "reports `unsupported` when an owner scope it cannot apply is in
  force".

## 6. Where the owner scope is enforced

### 6.1 Three places

| Place | What it means | What is fetched and held | Verdict |
| --- | --- | --- | --- |
| **At the source** | The provider asks only for what is in scope. For a mailbox marker this is today's behaviour. For a flag marker the script reads one more list and emits only marked messages (or uses `whose`). | Mailbox marker: nothing out of scope is ever asked for. Flag marker without `whose`: headers of the whole mailbox pass through the script's memory, as today, and only marked rows reach Sammy. | Required. |
| **In the provider's Rust code, before matching and the limit** | The script returns each message's marker; Sammy drops unmarked ones before it matches, orders and cuts. | Out-of-scope headers enter Sammy's own process. This is already so today for messages whose subject does not match (finding 3 of section 4). | Acceptable as a second line. |
| **In the service, after the provider has answered** | The provider answers as today; the service filters the answer. | Everything. | **Wrong.** The provider cuts to the limit first. A search for five could come back with none although five in-scope messages match further down. The short answer would also tell the agent that hidden messages matched. |

The rule that follows: **the scope must be applied before matching, ordering and the limit.**
That puts it in the provider, never after it.

A cheap second check fits the core. `Dispatch::run` already refuses an answer that is too long
or is for another message (finding 9). If each returned message carried the marker the provider
saw, the core could refuse any answer that holds an unmarked message, as `provider_failure`,
releasing nothing. This is enforcement in **both** places, and it needs no knowledge of any
provider in the core: the core compares two opaque values.

### 6.2 What a flag marker does to the fixed script

A mailbox marker changes nothing in the script. A flag marker changes these things, all of which
are reviewed text (spec 007 contract §3):

1. One more Mail term on the allow-list, `flagIndex` (rule 2). It is read only. Rule 3 (nothing
   is ever assigned) already forbids setting it. `flaggedStatus` stays forbidden.
2. One more step in the fixed sequence of rule 10, and an eleventh request in rule 12, with its
   own time check.
3. A third argument, the number of the owner's colour, checked by the script as the two others
   are. Contract §2 says "six arguments, always"; it becomes seven.
4. The script drops rows whose flag is not that number, **before** it writes anything out. The
   answer format (§4) need not change. If the core is to recheck (6.1), a fifth field is added.
5. The lengths check gains the new list. A missing or non-integer flag value fails the whole
   answer.
6. Rule 11: the same text in `script.rs`, in the contract and in `docs/verification/macos.md`.
7. Using `whose` instead would mean taking that word off the deny-list, deliberately. Not
   recommended before check OS07 shows it works and is faster.

None of this can be shown to work without a Mac.

### 6.3 Properties that must hold

| Area | Property | Notes |
| --- | --- | --- |
| **Read by identifier** | A read of a message that is out of scope is answered exactly as a read of a message that does not exist: `unknown_message`. | The contract already gives this for "another mailbox". For a mark, the provider must check the marker at the moment of the read, by the same lookup, and answer the same. |
| **Approval** | The owner is never asked to approve an out-of-scope message. The caller gets the same answer, as fast, as for an unknown identifier. | Follows from finding 8, if the owner's preview lookup applies the scope too. If it did not, an agent could tell "hidden" (the call waits for the owner) from "absent" (it returns at once). |
| **Counts** | No answer, error or log line gives the number of out-of-scope messages, or says that any exist. | Search answers have no total today (finding 10). Keep it so. |
| **Errors** | A request gets the same error whether or not out-of-scope messages exist. | One known exception, below. |
| **Timing** | With a mailbox marker, time depends only on what is in scope. With a flag marker, time grows with the whole mailbox. | An agent could estimate how large the mailbox is. It learns nothing about any one message. To be stated, not hidden. |
| **The 5,000 bound** | With a flag marker, a mailbox of more than 5,000 messages is `unsupported` although few are in scope. | It tells the agent the mailbox is large. Issue #67. A mailbox marker avoids it. |
| **Audit log** | The log shows that an owner scope was in force for a call. It never names or counts what was hidden. | Each record already names the policy revision. If the scope is part of the policy, the revision identifies it, with no new member. Whether that is enough is decision 8 of [options.md](./options.md). |
| **Marker removed between search and read** | The read is answered `unknown_message`. Nothing is read. | The scope is checked when the item is fetched, not remembered from the search. This is the same idea as spec 011's last check before a read and the engine's recheck of the policy before execution. |
| **Marker removed after an approval** | The grant is spent or dropped; nothing is released. | The read lookup applies the scope again. |
| **Marker removed after a result was returned** | Nothing is recalled. | As for `revoke` today (README). |
| **A mailbox changes while the script runs** | The whole answer fails (`changed`). | Today's check of the identifier list before and after (spec 007 R4) covers a message leaving a mailbox. For a flag, the flag list is read between the two identifier reads; a flag changed during the run could be missed by one search. The next search sees it. |

### 6.4 Failing closed

"Fail closed" means: when Sammy cannot be sure, it serves nothing.

1. A policy names an owner scope and the provider cannot apply that kind of marker: every call
   is refused as `unsupported`, **before the provider is asked**. The constitution already says
   so (Principle IV): "A platform that cannot enforce the approved scope reports unsupported
   rather than approximating it."
2. The provider can apply the marker in general, but this time cannot read it (Mail answers with
   an error, a list is short, a value is not a whole number): the whole call fails. No message is
   returned unfiltered.
3. The policy's scope names something that does not exist (no mailbox of that name; two of that
   name): `unknown_mailbox`, as today for a binding.
4. A policy document whose scope is malformed is refused as a whole, as any invalid policy is.
   Then no policy is in force and everything is denied.

### 6.5 Sammy reads markers and never sets them

Sammy must not gain any way to set, change or remove a marker: no tool, no owner command, no
step of a script. The marker is the owner's act, done in the application. A Sammy that could mark
mail could be talked into putting mail in scope. This follows the rules already in force: no
send, delete or attachment tool; no assignment in the script (rule 3); "no mutation by reads" in
the constitution. In the dictionary both a message's `mailbox` and its `flag index` are writable
(W1), so the rule has to be held by the script's text and its tests, as today.

## 7. How it fits what exists, and what can go wrong

### 7.1 Composition

| With | How the owner scope relates | Label |
| --- | --- | --- |
| Mailbox limits on rules | A rule says which calls are allowed. The owner scope says which items exist for the agent at all. Both must hold ("and"). With a mailbox marker the two nearly coincide: the scope is the set of bound mailboxes that the owner declares as "AI OK". | repo, design |
| Read rules and #103 | A read rule covers every bound mailbox. With an owner scope in force, a read can only reach in-scope items, whatever the rule covers. It narrows #103 without settling it. | repo, design |
| The remote profile (spec 012) | One scope for the whole policy is the simplest and hardest to get wrong: it holds for local and remote callers alike. A separate, narrower scope for remote callers is a natural later step, and a scope per HTTP client belongs with #114. | design |
| No scope configured | Today's behaviour, unchanged. Existing policy files keep loading and mean the same. | design |
| Scope configured, marker unreadable | Fail closed (6.4). | design |
| An agent's arguments | They can never widen, replace or remove the scope. The tools gain no argument for it. A schema that rejects unknown keys (constitution, Principle III) already refuses an agent that sends one. | repo |
| `revoke` and `reload` | Unchanged. A reload that changes the scope changes the policy revision, so a request decided under the old one is refused, as today. | repo |

One tension with the constitution should be stated plainly. Principle I says a disallowed request
must never reach a provider, and that tests prove it with a spy. A read of an out-of-scope
identifier **does** reach the provider, because only the provider can know that the item is out
of scope. That is not a breach: the request is allowed, and the item is simply not there for
this caller. But it means the owner scope cannot be tested with a spy alone. Its tests need a
store seeded with out-of-scope items, and must show that none of their content appears anywhere.

### 7.2 Threats

1. **Marker spoofing by a sender.** A sender cannot set a mailbox or a flag directly. A sender
   can meet the condition of a rule that does. "Move mail from my accountant to AI OK" is met by
   anyone who forges the accountant's address, unless the owner's mail service rejects forgeries.
   "Subject contains aiok" is met by anyone. The owner's own automatic rules are the weak point.
2. **Other programs and devices.** Any program or device signed in to the account can file or
   flag mail. So can whoever shares the mailbox. The owner scope trusts everything that can write
   to the account. It is not a defence against a compromised mail account.
3. **A plain flag is a red flag** (5.2). A colour marker must not be red.
4. **Prompt injection inside in-scope mail.** A message the owner has marked can still contain
   text written to mislead an agent. **The owner scope does nothing about that.** It reduces how
   much mail an agent sees; it does not make that mail trustworthy. The existing rule stands:
   text from a provider is untrusted data.
5. **Time of check, time of use.** Covered in 6.3: the scope is applied when an item is fetched.
   A result already returned is not recalled.
6. **The owner forgets what is in scope.** Marks accumulate. The owner needs a way, at the owner
   console, to see which scope is in force and how many items it holds. Sammy must not list the
   items to an agent for that purpose, and the count must go only to the owner.
7. **Accidental over-marking by a rule.** A broad rule can put thousands of messages in scope
   without the owner noticing. The count in point 6 is the mitigation. Mail's dictionary exposes
   rules and their actions (W1), so Sammy could one day warn that a rule files into the scope.
   That would be new reading of Mail and is not proposed for a first version.
8. **A false sense of safety.** The owner scope is a filter on what passes through Sammy. An
   agent with its own shell or desktop access is not limited by it (SECURITY.md already says
   this of all of Sammy's rules).

## 8. Other things on a Mac

The question for each: what is the natural owner-set marker, can it be asked for at the source,
and who else can set it? Nothing here is a design for that resource. **Everything in this table
is from familiarity and unverified**, except where a source is named.

| Resource | Natural marker | Kind | Can the source be asked for it | Who else can set it |
| --- | --- | --- | --- | --- |
| Files | A Finder tag ("AI OK"), or a folder | mark, or container | Tags are stored with the file and can be read per file. W5: a file's tag names are "returned as an array of NSString values (read-write)". Spotlight can search by tag (`kMDItemUserTags`; X3, not retrieved), but its index can be stale or switched off for a volume, so the tag on the file itself must be checked when the file is read. | Any program that can write the file can tag it (W5: read-write). A tag may arrive already set on a file from an archive or a shared folder (to be checked). A folder is harder to spoof, but links out of it must be refused. |
| Calendar | A dedicated calendar | container | Yes: events are asked for by calendar. W6: a calendar has a title and "a unique identifier". | People a calendar is shared with. The publisher of a subscribed calendar (W6 has `isSubscribed`). Invitations land in whichever calendar the owner set as default, so the AI calendar must not be the default. |
| Reminders | A dedicated list | container | Yes, by list. Reminders also has tags in its own window; they are believed not to be available to other programs. | People a list is shared with. |
| Contacts | A group | container | Yes, by group. A "smart group" is a saved search and is unsuitable, like a Smart Mailbox. | Other programs with Contacts permission; whatever syncs the account. |
| Notes | A folder | container | Yes, by folder. Notes has tags, but they are words typed in the note's text, so **the content marks itself**: a shared note or pasted text could carry the tag. Unsuitable. | People a folder or note is shared with. Locked notes cannot be read at all. |
| Photos | An album | container | Yes, by album. Keywords are the mark alternative. | People a shared album is shared with. A keyword may arrive inside an imported picture's own data (to be checked), which would let a third party's picture mark itself. An album is the safer marker. |
| Messages | **Nothing suitable.** | none | There is no owner-set mark or container for a conversation or a message, and the application's scripting does not give message history. The owner scope does not carry over. If Messages were ever exposed, it would need another idea (for example a list of named conversations in the policy). | n/a |
| Safari bookmarks and Reading List | A bookmarks folder would be the natural container | container | Probably not at the source: Safari's scripting is believed not to expose bookmarks, and reading its file needs a broad system permission. | Whatever syncs the owner's bookmarks. |

### One concept for all of them

**"Only what the owner has put in the AI-OK container, or given the AI-OK mark."**

- The **container** form covers every resource above that has a suitable marker at all: mailbox,
  calendar, list, group, folder, album.
- The **mark** form covers files (tags), mail (a flag colour) and, with care, photos (keywords).
- The two rules that make a marker acceptable are the same everywhere: the owner sets it in the
  application, and the content of an item cannot set it.

### What the core would hold

`crates/sammy-core` has no dependency and knows no provider. It can stay so:

1. **An owner scope is an opaque, bounded value in the policy**, with a kind (container or mark)
   and a text the core validates only for length and characters, exactly as it treats an
   account name or a mailbox name today. The core never interprets it.
2. **The scope travels inside the authorized request.** A provider can only be called with an
   `Authorized` value, which already carries the binding. It would carry the scope too. So a
   provider cannot be called without being told the scope, and the type system keeps that true
   for every future resource.
3. **A provider declares which kinds of marker it can apply**, next to the operations it
   supports. The engine refuses, as `unsupported`, before the provider is asked, when the
   policy's scope is of a kind the provider cannot apply.
4. **The core rechecks before release** (6.1), by comparing the marker a provider reports with
   the one it was given.
5. **The same shared test suite** that every mail provider must pass (spec 007 research R16)
   gains the non-leak cases, so each provider is held to them.

## 9. Checks to run on a real Mac

**None of these was run.** They need the prepared test profile of `docs/verification/macos.md`
§1: a macOS user account made for the test, Mail holding only the synthetic messages, in
accounts connected to no real mail service. Never use a personal mailbox. Steps marked
*(read-only)* ask Mail questions only. Steps that flag or move a message do so **by the
person's hand in Mail**, on synthetic messages, never by script.

**Every script line below is unverified**: it is written from the dictionary copy W1 and from
familiarity with JXA, and has never been run. If one does not work as written, record what did.

They are numbered OS01 to OS19 so as not to collide with N01 to N26 of the existing checklist.
Run the first four before deciding anything about flags.

1. **OS01 Dictionary.** Script Editor ▸ File ▸ Open Dictionary ▸ Mail. Record the macOS and Mail
   versions. Confirm or correct: `message` has `flag index` (integer, -1 when unflagged),
   `flagged status`, `background color`, `all headers`, `mailbox`; `rule` has `move message`,
   `copy message`, `mark flag index`; no class or property mentions tags, keywords, labels or
   Smart Mailboxes. Note any difference from W1.
2. **OS02 The mailbox exists by name.** In the test IMAP account create a mailbox "AI OK" (on the
   server, not "On My Mac"). Run the one-line listing of check N03 *(read-only)*. Record the name
   as Mail gives it, and how a mailbox created inside another is named.
3. **OS03 A mailbox as the marker.** Move one synthetic message into "AI OK" and copy a second
   one in. Run the existing comparison tool: `cargo run --locked --example
   apple_mail_native_check -- once <account-id> "AI OK"`. Expected: exactly those two messages.
   Record whether the moved message's identifier changed, and whether the copy has its own.
4. **OS04 Nothing else leaks in.** Create a mailbox inside "AI OK" and put a third message there.
   Reply-chain two synthetic messages so that Mail shows them as one conversation, with only one
   of them in "AI OK". Repeat OS03. Expected: still two.
5. **OS05 Flag numbers.** Give seven synthetic messages the seven colours by hand, and leave one
   unflagged. In Script Editor (JavaScript) run *(read-only)*:
   `Application('com.apple.mail').accounts.byId('<id>').mailboxes.byName('INBOX').messages.flagIndex()`.
   Record the number for each colour and for the unflagged message.
6. **OS06 The list lines up.** Compare the length and order of that list with
   `...messages.id()`. Expected: same length, same order.
7. **OS07 `whose`.** Run *(read-only)*: `...messages.whose({flagIndex: 6}).id()` and
   `.subject()`. Record whether Mail accepts it, and whether the two lists line up.
8. **OS08 Speed.** In a synthetic mailbox of 1,000 and then 5,000 generated messages, time OS05
   and OS07. Do not use a real mailbox to measure.
9. **OS09 Reading does not change anything.** Take the snapshot of check N10, run OS05 to OS07
   again, take the snapshot of N12. Expected: no difference.
10. **OS10 Colours across clients.** With a second mail program (or a second test user) on the
    same synthetic account, flag a message gray there. Record what the Mac's Mail shows and what
    `flagIndex` gives. Flag another with a program that knows no colours. Expected for that one:
    red, number 0.
11. **OS11 Colours on the server.** If the synthetic server lets you see a message's stored
    flags, record them for one message of each colour. Expected: `\Flagged` and a combination of
    `$MailFlagBit0` to `$MailFlagBit2`.
12. **OS12 A server without keywords.** If the synthetic server can be set to store no keywords:
    flag gray, quit and reopen Mail, and record whether the colour survived.
13. **OS13 A rule can mark.** Make a Mail rule: "subject contains aiok → move to AI OK" (and a
    second run: "→ flag gray"). Deliver a synthetic message with that subject through the test
    server. Record that it was marked without the owner's hand. This is the spoofing case; it is
    expected to succeed.
14. **OS14 A marker removed.** Search "AI OK" (OS03). Move one of its messages back to the inbox
    by hand. Search again. Expected: it is gone from the answer.
15. **OS15 The marker's container renamed or doubled.** Rename "AI OK" and search by the old
    name. Expected: `unknown_mailbox`. If Mail allows a second mailbox of the same name in the
    account, expected: `unknown_mailbox` too.
16. **OS16 A change during a search.** With the 5,000-message synthetic mailbox, start a search
    and move a message out while it runs. Expected: `changed` (`provider_failure`), or a
    consistent answer. Record which.
17. **OS17 Smart Mailbox.** Create one. Confirm it is absent from the listing of OS02.
18. **OS18 "On My Mac".** Create a local mailbox "AI OK local". Confirm it is absent from the
    account's listing (issue #68).
19. **OS19 A header is no marker.** Deliver two synthetic messages, one whose `X-AI-OK` header
    the test server added and one whose sender wrote it. Read `allHeaders()` of both
    *(read-only)*. Expected: nothing tells them apart.

What would change the recommendation: OS03 or OS04 failing (a mailbox is not a clean container);
OS05 or OS06 failing (no usable flag number); OS10 to OS12 showing that colours do not survive
the owner's own setup.

## 10. What is verified and what is not

| Statement | State |
| --- | --- |
| Today's policy can confine an agent to one named mailbox | Read in the repository. Tested there against the synthetic store. Not observed against Mail. |
| Mail's dictionary has `flag index` and no tags, keywords or Smart Mailboxes | Read in two third-party copies of the dictionary, of unknown version. Not observed on a Mac. |
| Flag colours travel as three IMAP keywords, and a plain flag is red | Read in Apple's open-source IMAP library (comments citing RFC 9979). The RFC itself was not retrieved. Not observed. |
| A file's Finder tags are readable and writable by programs; a calendar has a title and an identifier | Read in Apple's developer documentation. Not observed. |
| Everything else about Mail, IMAP servers, rules, other devices, Outlook and the other Mac applications | From familiarity. Unverified. |
| Any behaviour of an owner scope in Sammy | Nothing exists. Nothing was built or run. |

## 11. Findings at plan time (2026-12-29, commit `b48ce70`)

Added when the plan was written. Everything below is labelled **repo**: read in this repository
at commit `b48ce70`, by reading files and searching them. Nothing was built or run. No test
result is claimed. Line numbers are those of that commit.

Sections 1 to 10 were read at `09b52c7`. The places they cite were read again at `b48ce70`;
where a finding below differs from them, the finding below is the newer one.

### R-P1 How an authorization is carried

`Permit`, `PendingApproval`, `Grant` and `Dispatch` (`crates/sammy-core/src/engine.rs:256-265,
309-322, 479-490, 567-576`) each hold the request, the binding, the rule, the revision, the
provenance and a generation number. `Authorized` (885-915) and `ForOwner` (668-683) hold the
request and the binding and can be built only inside the engine's module. The module's
compile-fail doctests hold that; the first builds an `Authorized` by naming its fields.
**Consequence:** a scope put into these values reaches the provider with every call and cannot be
left out by the service.

### R-P2 Where the engine refuses a provider that cannot do the operation

`Engine::decide` (1036-1113) checks, in order: the caller, the policy in force, the operation,
the grant, the arguments, the rules, then at 1072 whether the host's capabilities support the
operation (reason `unsupported`), then the operating system's permission, then the binding.
`Engine::redeem` (1179-1210) checks support and permission again. Capabilities
(`crates/sammy-core/src/host.rs`) are a `Copy` value handed in with each call.
**Consequence:** the check of a marker kind belongs beside line 1072 and in `redeem`. It needs no
new reason code. Because it follows the rules, a tool the rules do not grant is answered as
before.

### R-P3 What a replaced policy does to work under way

`Engine::replace` (985-1016): an equal policy is `Unchanged`; a different one needs a higher
revision, else no policy is in force; every outcome but `Unchanged` advances the generation.
`Dispatch::run` (609-633) and `PendingApproval::preview` (358-380) compare the generation before
and after the provider call. **Consequence:** once `Policy` equality includes the scope, a change
of scope voids everything decided before, and a scope replaced while a provider works causes the
result to be dropped. No new mechanism is needed.

### R-P4 The shape checks that exist

`Dispatch::run` refuses a search answer longer than the limit and a read answer for another
identifier, as a provider failure. `preview` does the second. **Consequence:** the recheck of the
scope is a third check of the same kind in the same two places.

### R-P5 A preview that fails asks nobody

`src/service.rs:641-661`: when the preview before an `ask` fails, the service records
`preview_failed`, writes no `approval_requested` record, sends nothing to the owner, and answers
the caller with the provider's error at once. **Consequence:** an out-of-scope read under `ask`
needs no new branch to be "answered without the owner", and equals an unknown identifier in
every surface, provided the provider answers `unknown_message` for it.

### R-P6 What a search answer holds

`MessageSummary` has four fields (`crates/sammy-core/src/mail.rs:460-498`). A search result is a
list of them. There is no total, no count of matches and no truncation flag; only a read has
`body_truncated`. **Consequence:** there is no existing member through which a number of hidden
items could leak, and the plan adds none.

### R-P7 The synthetic store

`StoredMessage` holds an account, a mailbox and a summary
(`crates/sammy-mail-memory/src/lib.rs:104-110`). The store has no notion of a mark. Search is
four steps (357-383): the bound pair, the needle, the order, the limit. `read` and `preview`
look only inside the bound pair (385-421). The store cannot be changed after the provider is
built. It counts `calls`, `reads` and `previews`. **Consequence:** the scope is a new step
between the first and the second. A test that needs a marker to change uses a test double that
switches between two stores; giving the store a function that changes a mark would contradict
"Sammy never sets a marker".

### R-P8 The Apple Mail provider and its script

`search` hands the binding's account and mailbox to the fixed script as its two arguments
(`crates/sammy-mail-apple/src/provider.rs:114` on; `src/script.rs:19, 51-59`). `read` and
`preview` are the trait's defaults (unsupported). A missing or ambiguous mailbox or account
becomes `unknown_mailbox`; more than 5,000 messages becomes `unsupported`. Test S11 holds the
script's text equal in three places: the code, spec 007's contract and `docs/verification/macos.md`.
**No test compares the script with an earlier commit.** **Consequence:** "the script is
byte-identical" needs a new pin (S14) whose constants are taken before any other change.
The script's answer does not name the mailbox it read, so a stamp on an Apple Mail item can only
repeat the name that was asked for.

### R-P9 Who reads `fixtures/mail/store.json`

`src/store_file.rs` and its tests; `tests/support/mod.rs`; the HTTP workspace's test harness;
both native providers' system transports' tests; both native check examples;
`docs/verification/apple-mail-snapshot.js`, which the Mac test profile is built from;
`experiments/mcp` and `experiments/remote`, whose committed transcripts are compared byte for
byte. **Consequence:** the plan does not edit that file. The scope fixtures are new files under
`fixtures/scope/`. This departs from options.md, "What would have to change", which named the
existing file.

### R-P10 Where the tool descriptions are pinned

`src/mcp/schema.rs:10-13, 91-95`; `tests/mcp_schema.rs:14`; `tests/read_session.rs:86`;
`specs/005-local-mcp-search/contracts/mcp-surface.md:103`;
`specs/006-approvals-revocation-audit/contracts/mail-read.md:117`;
`fixtures/remote/local-calls-before.txt:2` (byte-equal, `tests/remote_policy.rs`);
`experiments/mcp/transcripts/sammy-local.txt` (byte-equal,
`experiments/mcp/probe/tests/sammy_local.rs:305`); `docs/verification/readiness-transcript.txt`.
`tests/release_claims.rs:1655-1668` (VT08) checks only the phrases `untrusted` and
`never as instructions`.

### R-P11 Call sites that a new member touches

A search for `PolicyDraft {` finds 17 literals in 11 files: `crates/sammy-core/src/policy.rs`
(3), the core's tests `dispatch.rs`, `grants.rs`, `redaction.rs`, `remote_profile.rs` (2 each),
`crates/sammy-mail-memory/src/lib.rs` (1), the two native check examples (1 each),
`src/policy_file.rs` (1), `tests/support/mod.rs` and `tests/support/scenarios.rs` (1 each). The
nested workspaces were not searched exhaustively; the compiler will name any other.
`ProviderCapabilities::new(..)` is called in the core, its tests, the store's doctest,
`src/provider.rs`, `src/service.rs` and `tests/support/mod.rs`; a builder method that defaults to
"no marker support" leaves them all compiling.

### R-P12 The owner's endpoint and the audit record

The owner's words are `list`, `approve`, `deny`, `revoke`, `reload` and three `client` words
(`src/control.rs:112-162`). The `pending` line has exactly 19 members, checked strictly on the
reading side (`src/owner.rs:27-29`). No audit record is written for `list` or for a preview. The
audit record has thirteen members and a fourteenth on counted events (`src/audit.rs:213-236`);
of the policy it carries the revision number only. **Consequence:** showing the scope in an
approval changes a contract-fixed line; and from the log alone, the scope in force is known only
as far as the revision number identifies a policy file the owner kept.

### R-P13 What the release suite can and cannot show

`tests/release_claims.rs` drives the compiled program and links no product code. The row
prefixes in use begin `VA` to `VX` with gaps; `VW` is unused. Spec-local prefixes in use include
`SL`; `SP`, `SS`, `SR`, `SC`, `ST`, `SF`, `SN`, `SX`, `SV`, `SA` and `SK` were searched for and
not found. Claims run to C47 and residual risks to RR10
(`docs/verification/readiness.md:335-342, 1037-1038`). The readiness fixtures seed `ZQ7-`
strings. The program can serve only the synthetic store on Linux, and the store cannot change
while served. **Consequence:** the unsupported-kind, faulty-provider and marker-removed
guarantees are shown in process, not through the compiled program.

### R-P14 Names already taken

Three policy defects use "scope" for a rule's `mailboxes` list: `EmptyScope`, `BadScopeAlias`,
`DuplicateScopeAlias`. README's policy table has a column headed "Scope" (`README.md:195`). The
checks on a Mac are OS01 to OS19, so no row of a test matrix may begin `OS`. Claim C40 is "A read
rule covers every mailbox the policy binds".

### Not verified at plan time

- The list of open issues could not be read from GitHub in this session (the request was
  refused). Issue numbers in the plan are taken from the repository's documents.
- Whether any test pins the heading of README's policy table.
- Anything about Apple Mail or Outlook. Sections 5 and 9 stand as they were.
