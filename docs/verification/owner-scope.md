# Owner scope: verification record

**Spec**: [`specs/015-owner-scope-filter`](../../specs/015-owner-scope-filter/spec.md)

## 1. Outcome

Built (PR 1 of spec 015): the `owner_scope` policy member, the core's kind check and recheck
before release, the synthetic store with both kinds of marker, and the sentence in both tool
descriptions. Not built (PR 2): the owner's view of the scope and any marker support in a native
provider, so every search of Apple Mail or classic Outlook under a scope is refused as
`unsupported`. The policy itself loads.
Commit: no run cited yet. Nothing was observed on macOS, Windows or Linux aarch64, and nothing
was observed with Apple Mail or Outlook.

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

SV, SA, SK and VW: not built yet (PR 2).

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

B14 to B18: not built yet (PR 2).

In the review of the same uncommitted tree, the rows the implementing run had not seen fail were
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

The test that holds these values (row SA03, SK03) belongs to PR 2 and is not built yet.

## 7. Checks on a Mac

Not built yet (PR 2). No check of this feature has been run on a Mac.

## 8. What is not guaranteed

- That a provider's stamp is true. The core compares what the provider reports and cannot see
  what it did not look at (row SC07).
- That a faulty provider hides what it should. If one returns an item out of scope, the caller
  gets `provider_failure` and not `unknown_message`, and so can tell that something is there.
- Anything about timing. With a mark, a search reads the whole mailbox, so its duration follows
  how much mail the mailbox holds, marked or not.
- That in-scope mail is safe to act on. It is untrusted text, as before.
- That mail in the marker is mail the owner chose. A rule, the mail service or another signed-in
  program can file mail there.
- Anything about a result that was returned before a marker was removed or a scope changed.
- Anything about Apple Mail until OS01 to OS04 are observed.

## 9. Other resources

Not built yet (PR 2). Nothing here is built for any other resource.

## 10. Gaps

- No readiness run of a clean commit is cited.
- Nothing was run on macOS, Windows or Linux aarch64. The tree was type-checked and linted for
  `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`.
- The owner console does not show the scope in force.

## 11. The readiness run on the reviewed commit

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

The release-verification suite has no row for the owner scope yet: rows VW01 to VW18 come with
the second build. The rows of this document ran inside the root workspace's 937 tests; the
logs were read for totals only.

A separate adversarial review made 71 deliberate changes to the product, one at a time. Three
were not caught: two remove a check that policy loading makes unreachable (section 5), and one
was a change no fixture could show. Not observed here: macOS, Windows, Linux aarch64, Apple
Mail, Outlook, a real agent, and the `sammy-http` program with a scope (the endpoint it
forwards to was tested).

## 12. Per platform, from CI on pull request 131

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
