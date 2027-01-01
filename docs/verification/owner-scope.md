# Owner scope: verification record

**Spec**: [`specs/015-owner-scope-filter`](../../specs/015-owner-scope-filter/spec.md)

## 1. Outcome

Built: the `owner_scope` policy member, the core's kind check and recheck before release, the
synthetic store with both kinds of marker and the sentence in both tool descriptions (PR 1); the
owner's `scope` word and the scope and count in each approval, a mailbox as the marker with Apple
Mail and the refusal of what a native provider cannot apply (PR 2).
Commit: no run cited yet for PR 2. **Nothing about the owner scope has been observed with Apple
Mail. Checks OS01 to OS04 have not been run.** The Apple Mail and Outlook code ran against
stand-ins only, on Linux x86_64. Nothing of PR 2 was observed on macOS, Windows or Linux aarch64.

## 2. Labels

- `observed`: a row seen passing in the readiness run of a clean commit.
- `read in code`: a statement taken from the source.
- `stand-in`: a native provider behind its stand-in transport.
- `not observed`: anything that needs a Mac.

A row is never upgraded by reasoning. No row of this record is `observed` yet.

## 3. What an owner scope is

A policy may name one *marker* the owner puts on what an agent may see. The kind `container` is
a mailbox the owner keeps for the purpose; the kind `mark` is something the owner attaches to a
message. With a scope in force only items that carry the marker when Sammy fetches them are
searched or read, as far as the mail source reports it (section 8). Sammy never sets, clears or creates a marker; the owner does that in the mail
application. The core compares the marker as opaque text and knows nothing of mail
applications.

## 4. Results by row

The results are filled in from the readiness run of a clean commit; until then each reads
"no run cited yet". The rows passed in the implementing run on Linux x86_64 from an uncommitted
tree, which is not evidence for a commit.

| Rows | Where | What | Result |
| --- | --- | --- | --- |
| SP01 to SP03 | `tests/policy_file.rs` | the loader | no run cited yet |
| SP04 to SP09 | `crates/sammy-core/tests/scope.rs`; SP04, SP05, SP07 also `tests/policy_file.rs` | the policy clause | no run cited yet |
| SS01 to SS06 | `tests/owner_scope.rs`; SS06 also `tests/store_file.rs` | search | no run cited yet |
| SS07 | `tests/provider_contract.rs` | the shared provider suite, both kinds | no run cited yet |
| SR01 to SR06 | `tests/owner_scope.rs` | read and preview | no run cited yet |
| SC01 to SC06 | `crates/sammy-core/tests/scope.rs`, `tests/owner_scope_faults.rs` | the recheck | no run cited yet |
| SC07 | `tests/owner_scope_faults.rs` | what the recheck cannot catch | no run cited yet |
| ST01, ST02 | `tests/owner_scope.rs` | a marker removed | no run cited yet |
| ST03, ST04, ST06 | `tests/owner_scope.rs`; ST04, ST06 also the core | a scope changed | no run cited yet |
| ST05 | `crates/sammy-core/tests/scope.rs` | a grant under another scope | no run cited yet |
| SF01, SF02, SF07 | `crates/sammy-core/tests/scope.rs`, `tests/owner_scope_faults.rs` | failing closed | no run cited yet |
| SF03, SF08 | `crates/sammy-core/tests/scope.rs` | failing closed | no run cited yet |
| SF04, SF05 | `tests/owner_scope_faults.rs` | failing closed | no run cited yet |
| SF06 | unit test in `crates/sammy-mail-memory` | failing closed | no run cited yet |
| no row: a store with hidden messages shows what one without them shows, at both doors | `tests/owner_scope.rs` | search, read and preview | no run cited yet |
| no row: the hosts the program uses (`MemoryHost`, `AppleMailHost`, `OutlookHost`) | `tests/owner_scope_faults.rs`, `tests/apple_mail_provider.rs`, `tests/outlook_provider.rs` (stand-in) | failing closed | no run cited yet |
| SN01 to SN04, SX01 to SX04 | `tests/owner_scope.rs` | what an agent is told; with what exists | no run cited yet |
| SV01 to SV10 | `tests/owner_scope_view.rs`; SV01 also the core | the owner's view | no run cited yet |
| SA01, SA02, SA04 to SA06 | `tests/apple_mail_provider.rs` (stand-in) | Apple Mail | no run cited yet |
| SA03 | `crates/sammy-mail-apple/tests/script.rs` (S14) | the Apple Mail script's hashes | no run cited yet |
| SA07 | `tests/provider_contract.rs` (stand-in) | the shared provider suite, container kind | no run cited yet |
| SK01, SK02 | `tests/outlook_provider.rs` (stand-in) | Outlook refuses | no run cited yet |
| SK03 | `crates/sammy-mail-outlook/tests/script.rs` | the Outlook script's hashes | no run cited yet |
| VW01 to VW18 | `tests/release_claims.rs` | the compiled program | no run cited yet |

SA03 and SK03 read the scripts and run neither. VW18 reads the owner console's help from its
source, since the console needs a terminal. The counts of SV02 are the synthetic store's.

## 5. The checks can fail

Each change was made to the uncommitted tree on Linux x86_64 in the implementing run, the rows
were run, and the files were restored and compared by SHA-256.

| Id | The change | Rows that failed | First failing assertion |
| --- | --- | --- | --- |
| B1 | the store applies the scope after the limit | SS02 (also SS05, ST01) | `ss02`, `tests/owner_scope.rs`: the answers differ |
| B2 | the store does not filter a search by the scope; stamps stay honest | SS01, SS05 (also SS02, SS03, SN02, SN04, ST01, ST06) | `ss01`: a served result was expected |
| B3 | the store does not check the scope on a read and stamps the authorized scope | SR01, SR06 (also SR02, SR05, ST01, ST02, SN04, SX01) | `sr01`: the hidden and the unknown identifier answer differently |
| B4 | the same on a preview | SR03 | `sr03`: the owner was asked, so the call did not end |
| B5 | the core's recheck is removed for a search | SC01, SC02, SC03 (core and service) | `sc01`: `Served(SearchResult(2 messages))` |
| B6 | the same for a read | SC04 (core and service) | `sc04`: `Read(ReadResult(<redacted>))` |
| B7 | the same for a preview | SC05 (core and service) | `sc05`: the preview was given |
| B8 | the recheck accepts an answer if any item is stamped | SC02 (also SC03 in the core) | `sc02`: `Served(SearchResult(5 messages))` |
| B9 | the kind check is removed from `decide` | SF01, SF02, SF08 | `sf01`: a mark scope was not refused |
| B10 | the kind check is removed from `redeem` | SF03 | `sf03`: a dispatch was made |
| B11 | check 22 is removed | SP07 (also SP06, SP08) | `sp07`: a binding to `INBOX` loaded |
| B12 | policy equality ignores the scope | SP09, ST04 (core and service) | `sp09`: `policy(mark()) != policy(other)` failed |
| B13 | the loader accepts an unknown member in `owner_scope` | SP03 | `sp03`: `/owner_scope` was not refused |

B14 to B18 were made to the uncommitted tree of PR 2 in the same way.

| Id | The change | Rows that failed | First failing assertion |
| --- | --- | --- | --- |
| B14 | the service counts before it previews | SV05 | `sv05`: two counts where there should be none |
| B15 | the Apple Mail provider lets a mark through | SA02 | `sa02`: `provider_failure` from the core's recheck, not the provider's `unsupported` |
| B16 | the Outlook provider's refusal of a scope is removed | SK02 | `sk02`: `provider_failure` with one transport run, not `unsupported` with none |
| B17 | one character of the Apple Mail script is changed | SA03 (S14), S11 | `s11`: "contract §3.2"; `s14`: the body's hash differs |
| B18 | the store writes a diagnostic line with the subject of the newest message before the scope is applied | VW01 | `vw01`: `ZQ7-OS-` is on standard error |

Also made to fail, having passed when first written: SK03 (one character of the Outlook script)
and SV08 (the word `scope` writes an audit record).

Not seen to fail in the implementing run: SA04, SA05 (on Linux both kinds read `unsupported` before and
after), SK01, VW03, VW04, VW07, VW08, VW10, VW11, VW13, VW14, VW15 and VW16. Those of VW and
SK01 hold behaviour of PR 1 and passed against the program built from `3de10b0`. VW15's expected
values were also compared with the program built from `b48ce70`, over the store with the marks
removed, which that program would otherwise refuse: it gave the same answers.

The review of PR 2, on the same uncommitted tree, made each of these fail by one change to the
program, on Linux x86_64:

| Row | A change that fails it |
| --- | --- |
| SA04 | a mailbox reported missing or ambiguous is answered as an empty one |
| SA05 | `MARKERS` claims a mark; inverts the platform; the host reports the synthetic store's kinds |
| SK01 | Outlook's `MARKERS` claims a container; the host reports the synthetic store's kinds |
| VW02 | the store applies the limit before the scope |
| VW03 | a search that only hidden messages match fails instead of finding nothing |
| VW04 | a hidden identifier fails with another error than an unknown one |
| VW07 | an unknown kind is taken as a mark; check 22 is removed; a refused reload keeps the old policy |
| VW08 | `tools/list` differs under a scope |
| VW10 | a policy of the same revision is taken as unchanged |
| VW11 | waiting requests are not closed when a policy is installed |
| VW13 | `scope` is accepted as an MCP method |
| VW14 | `mail.search` accepts `owner_scope` |
| VW15 | without a scope the store leaves marked messages out |
| VW16 | under a container scope the store leaves unmarked messages out |
| VW18 | the owner's help gains `flag <id>` (the row did not see it until the review corrected it) |

VW02 and VW03 are one test with VW01, and VW15 one with VW16. A change that fails one fails the
test; which assertion failed was not recorded.

In the review of PR 1, the rows its implementing run had not seen fail were
each made to fail by a change to the program, under the same conditions:

| Row | A change that fails it |
| --- | --- |
| SC06 | a stamped item is refused when there is no scope; the observation is added to the answer |
| SC07 | the recheck refuses every stamp |
| SF04 | the core serves an empty answer when a provider fails under a scope |
| SF05 | the store answers an absent container with no messages |
| SF06 | the store's container check always passes |
| SF07 (core and service) | the kind check is made before the rules are resolved |
| SN02 | `mail.search` accepts `scope`; `mail.read` accepts `marker` |
| SN03 | `tools/list` leaves a tool out under a scope |
| ST03 | waiting requests are not closed when a policy is installed |
| ST05 | `redeem` does not look at the generation |
| ST06 (core and service) | the generation is not looked at after the provider answers |

One change failed no row: the store's `search` and `read` without their call of the container
check (SF06). No policy that loads can reach it, because check 22 refuses the binding first, and
without it the store returns nothing. It is a second line only, and is tested as a function.

## 6. The Apple Mail script is unchanged

Taken at commit `b48ce70` (the tree of `f7f3277`, which adds only plan documents to it),
before any other change of this feature. Each value is the SHA-256 of the bytes of the text as
the provider hands it to its transport (`FixedScript` in the provider's `src/script.rs`).

| Text | SHA-256 |
| --- | --- |
| Apple Mail script, the entry line | `3a22463837eb2ba469e594136b7d7fb3211992a0e6ea872a12bdcc70636033bc` |
| Apple Mail script, the body | `4e4f5373454ddf6a2f264aa0e448f1ab204ffd53a0372be79af1979caa0e47c6` |
| Apple Mail script, the whole text handed over (entry, line feed, body) | `bc05533f26c5cd4863b22b6c43605cd3d3b80a4ae825e0e2ac248c5237dc5cfc` |
| Outlook script, the whole text handed over | `9bbaad4d6cb85c187e7d011253fd366f20e7b4ff806e7abcf0c328df1441f3f9` |

The Outlook entry (three lines) is `05388cf8199e0838f50f614a09f3be67e6e3b1be2ef0e24d63d28850b176f7f3`
and its body `92604711a17bbb198f631f975bacd12bff24ad87c0590c2e6dfb9c57b7cbdb99`.

S14 of spec 007 (`crates/sammy-mail-apple/tests/script.rs`, row SA03) holds the three Apple Mail
values, and `crates/sammy-mail-outlook/tests/script.rs` (row SK03) the three of Outlook.

On the tree of PR 2, uncommitted:

```text
$ git diff --exit-code b48ce70 -- crates/sammy-mail-apple/src/script.rs crates/sammy-mail-outlook/src/script.rs; echo $?
0
```

## 7. Checks on a Mac

The steps are [research.md](../../specs/015-owner-scope-filter/research.md) §9; OS01 to OS04 are
also rows of [macos.md](macos.md), with the `scoped` mode of the comparison tool added to OS03
and OS04. None has been run. OS01 to OS04 gate any claim about a mailbox as the marker.

| Id | What | For | State |
| --- | --- | --- | --- |
| OS01 | Mail's scripting dictionary and the versions | step 1 | not observed |
| OS02 | the marker mailbox exists by name, once | step 1 | not observed |
| OS03 | a mailbox as the marker: only the messages in it are returned | step 1 | not observed |
| OS04 | nothing else leaks in: a nested mailbox, a conversation | step 1 | not observed |
| OS05 | flag numbers | step 2, a flag colour | not observed |
| OS06 | the list of flag numbers lines up with the list of messages | step 2 | not observed |
| OS07 | `whose` on a flag number | step 2 | not observed |
| OS08 | speed on a large synthetic mailbox | step 2 | not observed |
| OS09 | reading changes nothing | step 2 | not observed |
| OS10 | colours across mail programs | step 2 | not observed |
| OS11 | colours on the server | step 2 | not observed |
| OS12 | a server without keywords | step 2 | not observed |
| OS13 | a mail rule can mark | later | not observed |
| OS14 | a marker removed | later | not observed |
| OS15 | the marker's mailbox renamed or doubled | later | not observed |
| OS16 | a change during a search | later | not observed |
| OS17 | a Smart Mailbox | later | not observed |
| OS18 | "On My Mac" | later | not observed |
| OS19 | a header is no marker | later | not observed |

## 8. What is not guaranteed

- That a provider's stamp is true. The core compares what the provider reports and cannot see
  what it did not look at (row SC07).
- That a faulty provider hides what it should. If one returns an item out of scope, the caller
  gets `provider_failure` and not `unknown_message`, and so can tell that something is there.
- Anything about timing. With a mark, a search reads the whole mailbox, so its duration follows
  how much mail the mailbox holds, marked or not. Under a rule that asks, the answer to a request
  is later by the time of its count, whether or not the owner approves: with a provider made to
  count for 0, 300 and 900 ms, a caller that was denied at once was answered after under 1, 301
  and 901 ms (in process, a stand-in, not a claim about Mail).
- That nothing happens in the mail source before an approval. Each request put before the owner
  under a scope costs one count: 200 searches by one local caller, each denied, caused 200 counts;
  a remote client causes at most 6 a minute. With Apple Mail a count is a whole run of the script.
- That the owner's console answers at once. While `scope` counts, `revoke` and new requests wait,
  with Apple Mail up to about 60 seconds. That figure is read in code and was not observed.
- That mailboxes of one name are told apart by the marker. It is a name alone, so a policy that
  binds that name in two accounts has both in scope.
- That in-scope mail is safe to act on. It is untrusted text, as before.
- That mail in the marker is mail the owner chose. A rule, the mail service or another signed-in
  program can file mail there.
- Anything about a result that was returned before a marker was removed or a scope changed.
- Anything about Apple Mail until OS01 to OS04 are observed.
- What the owner's count says a moment later: it is what the mail source counted when asked.
- That the residual risks RR11 to RR16 of [readiness.md](readiness.md) §22 are closed; they are
  not.

## 9. Other resources

Copied from [research.md](../../specs/015-owner-scope-filter/research.md) §8, where the sources
it names are listed. **Nothing here is built.** Everything in the table is from familiarity and
unverified, except where a source is named.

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

## 10. Gaps

- No readiness run of a clean commit is cited.
- Nothing was run on macOS, Windows or Linux aarch64. The tree was type-checked and linted for
  `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`.
- `sammy owner` with a scope was exercised through the library and the owner's endpoint, not by
  a person at a terminal.
- The native check tool's `scoped` mode has run only where it reaches no Mail.

## 11. The readiness run on the reviewed commit

Of PR 1. It predates PR 2 and shows nothing about it.

`sh docs/verification/readiness.sh <evidence>` on the clean commit `1bba6de`, Linux x86_64,
2027-01-01. It exited 0.

| Part | Result |
| --- | --- |
| Release-verification suite | 106 passed, 0 failed, 2 ignored (the two trace checks, which the script then runs) |
| Root workspace | 65 test binaries, 937 passed, 0 failed, 3 ignored |
| `http/` | 58 passed, 0 failed |
| `experiments/mcp` | 29 passed, 0 failed |
| Row records | 200, none other than pass |
| Trace of `sammy` | 286 judged processes, 0 findings |
| Trace of the `http/` suite | 306 judged processes (107 `sammy-http`), 0 findings |

At that commit the release-verification suite had no row for the owner scope: rows VW01 to VW18
came with the second build. The rows of this document ran inside the root workspace's 937 tests; the
logs were read for totals only.

A separate adversarial review made 71 deliberate changes to the product, one at a time. Three
were not caught: two remove a check that policy loading makes unreachable (section 5), and one
was a change no fixture could show. Not observed here: macOS, Windows, Linux aarch64, Apple
Mail, Outlook, a real agent, and the `sammy-http` program with a scope (the endpoint it
forwards to was tested).

## 12. Per platform, from CI on pull request 131

Of PR 1 alone.

On `c60d807`, every job on its first attempt:

| Leg | The four workspaces summed |
| --- | --- |
| Linux x86_64 | 1122 passed, 0 failed, 3 ignored |
| Linux aarch64 | 1122 passed, 0 failed, 3 ignored |
| macOS x86_64 | 1120 passed, 0 failed, 1 ignored |
| macOS aarch64 | 1120 passed, 0 failed, 1 ignored |
| Windows x86_64 | 778 passed, 0 failed, 1 ignored |
| Windows aarch64 | 778 passed, 0 failed, 1 ignored |

Both Trace jobs, the supply-chain check, the minimum-Rust checks and lint passed. The logs were
read for totals only; a passing row is covered by "0 failed" on its leg. On Windows the tests
that need the Unix socket doors are not built, so the rows that go through the service did not
run there; the core's rows did. Still not observed: Apple Mail, Outlook, a real agent.

## 13. The readiness run on the second build's reviewed commit

`sh docs/verification/readiness.sh <evidence>` on the clean commit `56631ba`, Linux x86_64,
2027-01-01. It exited 0.

| Part | Result |
| --- | --- |
| Release-verification suite | 119 passed, 0 failed, 2 ignored (the two trace checks, which the script then runs) |
| Root workspace | 66 test binaries, 990 passed, 0 failed, 3 ignored |
| `http/` | 58 passed, 0 failed |
| `experiments/mcp` | 29 passed, 0 failed |
| Row records | 218, none other than pass; rows VW01 to VW18 are among them |
| Trace of `sammy` | 325 judged processes, 0 findings |
| Trace of the `http/` suite | 306 judged processes (107 `sammy-http`), 0 findings |

This is the run the VW rows may cite for Linux x86_64. A separate adversarial review made 62
deliberate changes to the product, one at a time; after the tests it added, each is caught.
It found and fixed two defects: a count waited behind callers' Mail work without bound, and
the console dropped a `scope` answer when input ended.

Not observed: macOS, Windows, Linux aarch64, Apple Mail, Outlook, a person using the `scope`
word at a terminal, a real agent. The Apple Mail code ran against a stand-in only.
