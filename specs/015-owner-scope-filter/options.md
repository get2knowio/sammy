# Options for the maintainer: an owner scope

**Feature**: `specs/015-owner-scope-filter` | **Evidence**: [research.md](./research.md) | **Draft spec**: [spec.md](./spec.md) | **Date**: 2026-12-29

**Status: awaiting the maintainer's answers.** Nothing was built or run. No Mac was available, so
every statement about Apple Mail is unverified; the checks are in
[research.md §9](./research.md#9-checks-to-run-on-a-real-mac).

## The idea in four lines

- You mark items as "OK for AI", in the application itself. For mail: in Apple Mail.
- You write one line in the policy that says what your marker is. This is the **owner scope**.
- Sammy adds "and it carries the owner's marker" to every request. An agent cannot see anything
  else, whatever it asks for, and cannot tell that anything else exists.
- Sammy only **reads** markers. It never sets, changes or removes one.

Two kinds of marker exist. A **container** is where the item is kept (a mailbox). A **mark** is
something attached to the item (a flag colour).

## What you should know first

1. **Apple Mail has no tags.** There is nothing like a free-form "aiok" tag on a message. The
   nearest things are a mailbox and one of the seven flag colours. (Two copies of Mail's
   scripting dictionary were read; neither has tags, labels or keywords.)
2. **Part of this exists already.** Today's policy ties an agent to named mailboxes. "Only the
   mailbox AI OK" can be written now, with no new code. What is new is the general idea, the
   guarantees around it, the flag colour, and a way for you to see what is in scope.
3. **No marker stops a rule of your own.** If you make a Mail rule that files or flags mail
   automatically, whoever can meet the rule's condition can put mail in scope. This is true of
   every option below.
4. **The scope limits what an agent sees. It does not make that mail safe.** A marked message
   can still contain text written to mislead an agent.

## The options for mail

### A. An "AI OK" mailbox only

| | |
| --- | --- |
| Day to day | You create a mailbox "AI OK" in your mail account. You drag a message into it, or copy it there. On your phone you move it to the same mailbox. |
| The agent sees | Only messages in that mailbox. |
| The agent cannot see | Anything in your inbox or any other mailbox, or that they exist. |
| Weakness | Moving takes the message out of your inbox; copying leaves two. Anything that can file mail there marks it: your own rules, your mail service's filters, any other program or device signed in to the account. A mailbox under "On My Mac" cannot be used (#68). |
| Cost to build | **Small.** The fixed Apple Mail script and its allow-list do **not** change. Work: the policy says which bound mailboxes are the scope and refuses to serve any other; documentation; tests; the owner console shows the scope. |
| To verify on a Mac | Checks OS01 to OS04, OS14, OS15. They can run alongside the checks still owed for spec 007. |

### B. A flag colour only

| | |
| --- | --- |
| Day to day | You pick a colour, say gray, and flag a message with it. It stays where it is. |
| The agent sees | Only gray-flagged messages of the mailboxes you bound. |
| The agent cannot see | Unflagged mail, or mail flagged in another colour. |
| Weakness | **Red cannot be the colour**: a plain "flag" from any mail program counts as red. You lose one colour for your own use. Colours reach your other devices only if your mail server stores them; unknown for yours. Every search still reads the whole mailbox, so it is slower, the 5,000-message limit still applies to the whole mailbox (#67), and the time taken hints at the mailbox's size. Rules and other programs can flag, as in A. |
| Cost to build | **Medium, and all of it unverifiable without a Mac.** The fixed script changes: one new Mail term (`flagIndex`, read only), one more request, one more argument, a filter inside the script. The allow-list rules 2, 10, 11 and 12 change with it, and so do spec 007's contract and the macOS record. |
| To verify on a Mac | Checks OS01, OS05 to OS12. |

### C. Either, chosen in the policy

| | |
| --- | --- |
| Day to day | You say in the policy which marker you use: a mailbox, or a colour. |
| The agent sees | As A or B. |
| Weakness | Those of whichever you choose. Two things to build and to verify. |
| Cost to build | A plus B, plus a choice in the policy file. |

### D. One general policy clause; each provider maps it to its own marker (recommended)

| | |
| --- | --- |
| Day to day | As C. The policy has one clause, the owner scope, with a kind (container or mark) and a value. Apple Mail maps "container" to a mailbox and "mark" to a flag colour. A later files provider would map "mark" to a Finder tag; a calendar provider would map "container" to a calendar. |
| The agent sees | Only marked items, for every resource Sammy ever serves. |
| Weakness | Those of the marker in use. Slightly more design now. The first release on a Mac gives you a mailbox, not a "tag" (see the staging below). |
| Cost to build | The core gains one small, provider-neutral idea (below). Then A's work. Then B's work, when the Mac checks allow. |
| Staging | **Step 1**: the clause in the core; both kinds in the synthetic store, so that every guarantee is tested; Apple Mail supports the container kind (script untouched) and answers `unsupported` to a mark. **Step 2**, after checks OS05 to OS12 pass on a Mac: the flag colour in the Apple script. |

### E. Filter the answer after the provider has returned it

Rejected. The provider cuts a search to five results before Sammy's service sees them. Filtering
afterwards could return nothing although marked messages match, and the short answer would tell
the agent that hidden mail matched. It also brings everything through first. See
[research.md §6.1](./research.md#61-three-places).

### What you can do today, with no change

Bind only an "AI OK" mailbox in the policy (option A without the new guarantees), or keep a
separate mail account for the agent and forward chosen mail to it. The second is a strong
separation but a weak marker: anyone who learns the address can write to it.

## Recommendation

**D, built in the two steps above.**

Reasons:

1. **It is the only route that does not touch the fixed script first.** That script has never run
   against Mail. Step 1 adds a real guarantee without adding unverified script text.
2. **A mailbox is the cleaner marker for the non-leak properties.** Nothing out of scope is ever
   asked of Mail. Speed and the 5,000-message limit depend only on what you marked. A read of an
   unmarked message already cannot be told from a read of a missing one.
3. **It syncs everywhere.** Any IMAP account carries a mailbox to all your devices. Flag colours
   depend on the server.
4. **It is the one idea that carries to other Mac resources.** Calendars, reminder lists, contact
   groups, note folders and photo albums are all containers. Files have tags, a mark.
5. **The flag colour is not lost.** It is the nearest thing to the "aiok tag" you described, and
   step 2 delivers it once it has been seen to work.

**Its main weakness**: on day one, on a Mac, you get "an AI OK mailbox", which is close to what
the policy can already express. The visible gain of step 1 is the guarantee (no rule can reach
outside the scope, fail closed, tested non-leaks) and the owner's view of what is in scope, not a
new gesture. And a mailbox, like any marker, is filled by whatever can file mail into it,
including your own rules.

If you want the flag gesture first and accept changing the unverified script, choose **B first
inside D**: the same clause in the core, with the flag colour as the first Apple marker. The cost
is that nothing about it can be confirmed until the Mac checks are run.

## What changes in the code (for D, step 1 then step 2)

| Where | Step 1 | Step 2 |
| --- | --- | --- |
| `crates/sammy-core/src/policy.rs` | The policy gains an optional owner scope: a kind and an opaque, bounded text. New ways a draft is refused. Zero dependencies kept. | none |
| `crates/sammy-core/src/engine.rs`, `host.rs` | The authorized request carries the scope. A provider declares which kinds it can apply. The engine refuses as `unsupported`, before the provider is asked, when it cannot. The core rechecks a provider's answer before release. | none |
| `crates/sammy-core/src/mail.rs` | A returned message can carry the marker the provider saw (not shown to the agent). | none |
| `specs/004-policy-engine/contracts/policy-document.md`, `src/policy_file.rs`, `fixtures/policy/` | The new optional member, its refusals, an example. Existing files keep loading unchanged. | none |
| `crates/sammy-mail-memory`, `fixtures/mail/store.json`, `cases.json`, `read-cases.json`, `src/store_file.rs` | Synthetic messages can carry a mark. New cases: marked, unmarked, marker removed. | none |
| `crates/sammy-mail-apple` | Rust only: accept a container scope; answer `unsupported` to a mark. **Script unchanged.** | `script.rs`, `tests/script.rs`, spec 007 `contracts/apple-mail-provider.md` §2 to §4 and §7, `docs/verification/macos.md`: the flag index. |
| `crates/sammy-mail-outlook` | Answer `unsupported` when any owner scope is in force. Script unchanged. | none |
| `src/service.rs`, `src/audit.rs`, `src/owner.rs`, `src/control.rs` | The owner console shows the scope in force and, if decided, a count. The approval display says the message is in scope. The audit question of decision 8. | none |
| `src/mcp/` | Tool descriptions, if decision 9 says so. No new argument. No new tool. | none |
| Shared provider test suite | The non-leak cases, run against every provider. | The Apple stand-in gains flags. |
| `README.md`, `SECURITY.md`, `fixtures/policy/README.md`, a new `docs/verification/owner-scope.md` | What the scope does and does not do; checks OS01 to OS19 as "not observed". | Updated after the Mac run. |

## Decisions

**Answered so far.** Decision 2, on 2026-12-29, in the maintainer's words: "mailbox first". Apple Mail's first marker is a mailbox. The flag colour stays a later step that waits on the Mac checks OS05 to OS12. Decision 5, the same day: "optional scope". A policy without an owner scope behaves as today. Decision 6, the same day: "one scope for all agents". One owner scope covers local and remote callers; a narrower one for remote callers or per HTTP client (#114) is not part of the first version. The other eleven, the same day: "Take the recommendations". Each is answered as its Recommendation column says: 1 D; 3 a); 4 b); 7 a); 8 a); 9 a); 10 b); 11 a); 12 a); 13 a); 14 a). Nothing is open.

Each can be answered with its letter.

| # | Question | Options | Recommendation |
| --- | --- | --- | --- |
| 1 | Which design? | A mailbox only · B flag colour only · C either · D one general clause, staged | **D** |
| 2 | Which marker does Apple Mail get first? | a) a mailbox · b) a flag colour · c) both at once | **a)**, then b) after the Mac checks |
| 3 | If a flag colour: which, and who chooses? | a) you name the colour in the policy; red is refused · b) Sammy fixes one colour (gray) | **a)** |
| 4 | Where is the scope enforced? | a) in the provider only, before matching and the limit · b) there, and rechecked by the core before release · c) after the provider (option E) | **b)** |
| 5 | Is a scope required? | a) optional; none means today's behaviour · b) required; a policy without one is refused | **a)** |
| 6 | One scope, or one per profile? | a) one for the whole policy, local and remote alike · b) the remote profile may have its own, narrower one · c) one per HTTP client (with #114) | **a)** now; b) and c) as follow-ups |
| 7 | When the marker cannot be read, or the provider cannot apply that kind? | a) fail closed: the call is refused, nothing unfiltered is ever returned · b) fall back to unfiltered | **a)**. b) is listed only to be refused. |
| 8 | What does the audit log say? | a) nothing new: each record already names the policy revision, and the scope is part of it · b) a new member on each call's record (format version 2) | **a)** for the first version |
| 9 | Is the agent told that a scope exists? | a) yes, one fixed sentence in the tool description, the same whether or not a scope is set · b) no mention | **a)** |
| 10 | What does the owner see? | a) the scope in force, at the console and in each approval · b) that, and a count of items in scope · c) nothing new | **b)** |
| 11 | What is the concept called, and its name in the policy file? | a) "owner scope", member `owner_scope` · b) "scope", member `scope` · c) "AI-OK filter", member `only` | **a)**. "Scope" alone already means several things in the documents. |
| 12 | May Sammy ever set or clear a marker? | a) never · b) through an owner command | **a)** |
| 13 | What is in the first version? | a) step 1 of D: core, synthetic store with both kinds, Apple Mail mailbox, Outlook `unsupported` · b) that plus the flag colour · c) documentation of the "AI OK mailbox" recipe only | **a)** |
| 14 | What is checked on a real Mac first? | a) the mailbox checks OS01 to OS04, with spec 007's outstanding checks · b) the flag checks OS05 to OS12 first · c) nothing before building | **a)**, then b) before step 2 |

## What stays true whatever you choose

- An agent's arguments can never widen, replace or remove the scope. The tools gain no argument.
- A read of an out-of-scope message is answered exactly like a read of a message that does not
  exist, and you are never asked to approve one.
- No answer, error or log line counts or names what was hidden.
- A marker removed before a read means nothing is read. A result already returned is not
  recalled.
- Sammy gains no tool and no script step that changes anything in Mail.
- `crates/sammy-core` keeps zero dependencies and knows no provider.
- Only synthetic mail is used, and nothing is claimed to work on a Mac until it has been seen to.
