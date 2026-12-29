# Contract: scenario matrix

**Feature**: `specs/015-owner-scope-filter`

Every row is one test, or one case of a table-driven test, named after the row. Row prefixes are
local to this spec, except `VW`, which is added to the release-verification matrix of spec 010.
`OS` is kept for the checks on a Mac and is used for nothing else.

**Where a row runs**

| Mark | Meaning |
| --- | --- |
| core | `crates/sammy-core/tests/scope.rs` or a unit test of the core; no I/O |
| file | `tests/policy_file.rs`, `tests/store_file.rs` |
| svc | an in-process service with the synthetic store: `tests/owner_scope.rs`, `tests/owner_scope_faults.rs`, `tests/owner_scope_view.rs` |
| stand-in | a native provider behind its stand-in transport: `tests/apple_mail_provider.rs`, `tests/outlook_provider.rs`, the provider crates' own tests |
| exe | `tests/release_claims.rs`: the compiled `sammy` only |
| Mac | by hand on a Mac; not observed |

## 1. The policy clause (PR 1)

Defined in [policy-owner-scope.md](./policy-owner-scope.md) §6: SP01 to SP09. SP01 to SP03 run as
`file`; SP04 to SP09 as `core`, and SP04, SP05, SP07 also as `file` through the loader.

## 2. Search (PR 1)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| SS01 | svc | `policy-mark.json`; a search many messages match | only messages marked `ai-ok` are returned |
| SS02 | svc | seven in-scope matches, three newer out-of-scope matches, limit 5 | the five newest in-scope matches, in order |
| SS03 | svc | a needle only out-of-scope messages match | the answer's bytes equal those of a needle nothing matches |
| SS04 | svc | `policy-container.json`, and the same policy without a scope | every case's answer is byte-equal between the two |
| SS05 | svc | every case of `fixtures/scope/cases.json` | no `QX4-` string in any MCP answer, audit record, diagnostic or line on the owner's endpoint |
| SS06 | svc, file | no scope; the store of `fixtures/mail/` | the existing case table passes unchanged; no summary carries an observation; a store without `marks` equals the store built before |
| SS07 | svc | the shared provider suite of [enforcement.md](./enforcement.md) §6 | the synthetic store passes it for both kinds |

## 3. Read and preview (PR 1)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| SR01 | svc | read allowed; an out-of-scope identifier, one from another mailbox, one that names nothing | the three answers are byte-equal |
| SR02 | svc | the same three calls | the three audit records are equal but for `seq` and `time`; the provider's counters rise equally |
| SR03 | svc | read asked; the same three identifiers | each is answered at once; no `approval_requested` record; nothing on the owner's endpoint; the three answers and records are equal as in SR01 and SR02 |
| SR04 | svc | read asked; an in-scope identifier | the owner is asked; after `approve` the body is returned |
| SR05 | svc | mark scope, two bound mailboxes, read allowed | a marked message of either mailbox is read; an unmarked one of either is `unknown_message` |
| SR06 | svc | every case of `read-cases.json` | no `QX4-` string on any surface, bodies included |

## 4. The core's recheck (PR 1)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| SC01 | core, svc | a search; the provider ignores the scope | `provider_failure`; no message released; the audit record is the existing one for a failed call |
| SC02 | core, svc | a search; one item of five has no observation | the whole answer is refused |
| SC03 | core, svc | a search; items stamped with another marker; with the other kind | refused, both |
| SC04 | core, svc | a read; no observation; a wrong one | `provider_failure`; no body released |
| SC05 | core, svc | a preview; the same | `PreviewError::Failed(ProviderFailure)`; the owner is not asked |
| SC06 | core, svc | no scope; items stamped or not | released as today; no MCP answer has a member for the observation |
| SC07 | svc | `Faulty::Lies` | the out-of-scope item **is** released. The test passes and its name says what it records: the recheck cannot catch a false stamp |

## 5. Changes over time (PR 1)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| ST01 | svc | `Swapping`; search returns an item; the switch removes its mark; read | `unknown_message` |
| ST02 | svc | `Swapping`; a read waits; the switch removes the mark; `approve` | `unknown_message`; no body in any answer; recorded as a failed call |
| ST03 | svc | a read waits; `policy-mark-next.json` is installed | the request is closed `policy_changed`; the caller is answered as for any policy change |
| ST04 | core, svc | `policy-mark-same-revision.json` is offered | `locked`; every call is denied; zero provider calls |
| ST05 | core | a grant; a policy with another scope installed; `redeem` | refused as `policy_changed`; the provider is not called |
| ST06 | core, svc | the provider is held inside a call; a policy with another scope is installed; the provider is released | `Suppressed`; nothing is returned to the caller |

## 6. Failing closed (PR 1)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| SF01 | core, svc | a scope whose kind the host reports unsupported; a search the rules allow | `unsupported`; the provider's counters are 0; the audit record is the existing `deny` / `unsupported` / `refused` |
| SF02 | core, svc | the same; a read allowed; a read asked | `unsupported`; nobody is asked |
| SF03 | core | a grant made while the kind was supported; at `redeem` the host reports it unsupported | refused as `unsupported`; the provider is not called |
| SF04 | svc | `Faulty::FailsReading` | `provider_failure`; no item returned |
| SF05 | svc | container scope; the store has no such mailbox | `unknown_mailbox`, equal to a binding to a missing mailbox today |
| SF06 | unit (store) | the store's scope helper, a container marker that is not the binding's mailbox | `unknown_mailbox` |
| SF07 | core, svc | a scope of an unsupported kind; a tool the rules do not grant; a call the rules deny | answered as today (unknown tool; `denied`), not `unsupported`; `tools/list` is unchanged |
| SF08 | core | a host that says nothing about markers (`ProviderCapabilities::new`) and any scope | `unsupported` |

## 7. What an agent is told (PR 1)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| SN01 | svc | `tools/list` | both descriptions equal the texts of [document-corrections.md](./document-corrections.md) §1 |
| SN02 | svc | a call with an extra argument `owner_scope`, `scope`, `marker` or `kind` | refused as invalid arguments, as any unknown argument; the schemas are unchanged |
| SN03 | svc | `policy-mark.json` and `policy-none.json` | the `tools/list` answers are byte-equal |
| SN04 | svc | every record written during SS and SR rows | each has exactly the members a record has at `b48ce70`; `v` is 1; no reason, error or outcome code is new; no record contains the marker's text |

## 8. With what exists (PR 1)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| SX01 | svc | #103: mark scope, read rule, two bound mailboxes | as SR05; and without the scope the same rule reads the unmarked message (today's behaviour, unchanged) |
| SX02 | svc | one policy, mark scope, the same rules in `rules` and `remote`; a local and a remote caller | the same call gets the same answer |
| SX03 | svc | a read waits under a scope; the caller's input ends | closed `caller_gone`, recorded `abandoned`, as today |
| SX04 | svc | a remote caller over its bound | refused as today; zero provider calls of any kind |

## 9. The owner's view (PR 2)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| SV01 | svc | `scope`; a policy with no owner scope | the closing line with `kind` and `marker` `null`; no `mailbox` line; zero provider calls |
| SV02 | svc | `scope`; `policy-mark.json` | kind, marker; one `mailbox` line per binding with the fixture's known counts |
| SV03 | svc | a read waits, with and without a scope | the `pending` object has exactly 22 members; the three new ones are set, or `null` |
| SV04 | svc | the provider's `count` fails | the owner is asked with `scope_count` `null`; the caller's exchange is byte-equal to one where the count succeeded |
| SV05 | svc | read asked; an out-of-scope identifier; an unknown one | zero `count` calls |
| SV06 | svc | `scope` as an MCP method; as a tool name | refused as `approve` is; no MCP answer in the whole file contains a count member |
| SV07 | svc | a marker with a control-like sequence, quotes and 256 characters | shown inert by the console, by the existing rule |
| SV08 | svc | `scope` twice; one approval | no audit record for the word or for a count |
| SV09 | svc | 64 bindings; a provider that takes long; the test clock | counts stop after 30 seconds; the rest are `not_counted` |
| SV10 | svc | `scope` after `revoke` | `revision` `null`; no `mailbox` line; zero provider calls |

## 10. Native providers, with stand-ins (PR 2)

| Row | Runs | Given | Must hold |
| --- | --- | --- | --- |
| SA01 | stand-in | Apple Mail; a container scope; the same policy without it | the transport receives the same script and the same two arguments; the answers are equal but for the stamp; every item is stamped |
| SA02 | stand-in | Apple Mail; a mark scope | engine: `unsupported`, provider calls 0. Provider entered through a host that reports wrongly: `unsupported`, transport calls 0 |
| SA03 | unit | S14 | the script's two hashes equal the constants taken at `b48ce70` |
| SA04 | stand-in | a container scope; the transport reports the mailbox missing; ambiguous | `unknown_mailbox`, both |
| SA05 | unit | `MARKERS` and `AppleMailHost` | container supported exactly where the provider is; mark never |
| SA06 | stand-in | `count` | one transport run; the number of messages; above the bound, unavailable |
| SA07 | stand-in | the shared provider suite, container kind, search cases | passes |
| SK01 | stand-in | Outlook; a container scope; a mark scope | engine: `unsupported`, provider calls 0 |
| SK02 | stand-in | Outlook entered through a host that reports wrongly | `unsupported`, transport calls 0 |
| SK03 | unit | the Outlook script's hash | equals the constant taken at `b48ce70` |

## 11. The compiled program (PR 2)

VW01 to VW18: [release-verification.md](./release-verification.md) §2.

## 12. On a Mac

OS01 to OS19: [native-providers.md](./native-providers.md) §4. Not observed.

## 13. The checks can fail

Each breakage is made by hand in a scratch copy, the named rows are run and seen to fail, and the
change is thrown away. The record ([release-verification.md](./release-verification.md) §4) gets
one line per breakage: the change, the rows that failed, the first failing assertion. A breakage
that fails no row is a gap, and is fixed before the pull request.

| Id | PR | The change | Rows that must fail |
| --- | --- | --- | --- |
| B1 | 1 | the store applies the scope after the limit | SS02 |
| B2 | 1 | the store does not filter a search by the scope (stamps stay honest) | SS01, SS05 |
| B3 | 1 | the store does not check the scope on a read and stamps the authorized scope | SR01, SR06 |
| B4 | 1 | the same on a preview | SR03 |
| B5 | 1 | the core's recheck is removed for a search | SC01, SC02, SC03 |
| B6 | 1 | the same for a read | SC04 |
| B7 | 1 | the same for a preview | SC05 |
| B8 | 1 | the recheck accepts an answer if **any** item is stamped | SC02 |
| B9 | 1 | the kind check is removed from `decide` | SF01, SF02, SF08 |
| B10 | 1 | the kind check is removed from `redeem` | SF03 |
| B11 | 1 | check 22 is removed | SP07 |
| B12 | 1 | policy equality ignores the scope | SP09, ST04 |
| B13 | 1 | the loader accepts an unknown member in `owner_scope` | SP03 |
| B14 | 2 | an approval's count is made before the preview | SV05 |
| B15 | 2 | the Apple Mail provider's own refusal of a mark is removed | SA02 |
| B16 | 2 | the Outlook provider's own refusal is removed | SK02 |
| B17 | 2 | one byte of the Apple Mail script is changed | SA03 (and S11) |
| B18 | 2 | a diagnostic line is made to print the subject of the first message considered | VW01 |

## 14. Platforms

| Rows | Linux | macOS | Windows |
| --- | --- | --- | --- |
| SP, SS, SR, SC, ST, SF, SN, SX, SV | run | run in CI | compiled and run in CI where the service is supported; otherwise compiled |
| SA | run (stand-in) | run (stand-in) | run (stand-in) |
| SK | run (stand-in) | run (stand-in) | run (stand-in) |
| VW | run | run in CI | not run: the served path is unsupported (#48) |
| OS | n/a | not observed | n/a |

"Run in CI" is a statement about what the workflow does. A result is claimed only from a run the
parent session has seen (tasks.md, the parent session's phase).

## 15. Requirements to rows

| Requirement of spec.md | Rows or evidence |
| --- | --- |
| FR-001 no tool, no argument | SN02, VW13, VW14; VO01 unchanged |
| FR-002 Sammy only reads markers | VW18; SA03, SK03 (the scripts are unchanged); no function in a shipped provider sets a mark (review, and [synthetic-store.md](./synthetic-store.md) §2) |
| FR-003 applied to every call by the device's policy; nothing from a caller widens it | SS01, SR01, SN02, SX02 |
| FR-004 the core stays free of dependencies and of mail knowledge | `crates/sammy-core/tests/independence.rs`, extended to hold that `scope.rs` names no mail word; unchanged otherwise |
| FR-005 optional; existing documents keep their meaning | SP01, SS06, VW15 |
| FR-006 one name | the search of [document-corrections.md](./document-corrections.md) §3.3 |
| FR-007 platform code behind target configuration; every platform builds | the two cross-target clippy gates; SA05 |
| FR-010 one scope: a kind and a bounded marker | SP02, SP04, SP05 |
| FR-011 applies to every rule; an allow cannot reach outside | SP07, SR05, SX01 |
| FR-012 local and remote alike | SX02 |
| FR-013 a malformed scope refuses the whole document | SP03 to SP08, VW07 |
| FR-014 a change of scope is a change of policy | SP09, ST03 to ST06, VW10, VW11 |
| FR-020 search: scope before matching, ordering and the limit | SS01 to SS04, SS07, VW02, VW03 |
| FR-021 a read of an out-of-scope item equals a read of nothing | SR01, SR02, VW04 |
| FR-022 the owner is not asked for an out-of-scope item | SR03, VW05 |
| FR-023 checked at each fetch | ST01, ST02 |
| FR-024 no surface holds hidden content, a count of it, or a statement that it exists | SS05, SR06, SN04, VW01, VW09 |
| FR-025 the same error whether or not hidden items exist | SS03, SR01, SR03 |
| FR-026 nothing returned is recalled; the documents say so | Doc: SECURITY.md "What a result reveals once returned", unchanged and still true; [enforcement.md](./enforcement.md) §5.4 |
| FR-027 in-scope text stays untrusted; being in scope authorizes nothing | SR04 (an in-scope read under `ask` still asks); VT08 unchanged; the first required statement |
| FR-028 one fixed sentence, the same with or without a scope | SN01, SN03, VW08 |
| FR-030 a provider cannot be called without the scope | the compile-fail doctests of the engine (CF-1 and those beside it), with the new field; SC06 |
| FR-031 a provider states its kinds; an unsupported kind is refused before the provider | SF01 to SF03, SF07, SF08, SA02, SK01 |
| FR-032 a marker that cannot be read fails the whole call | SF04 |
| FR-033 the core refuses an answer with an item not reported in scope | SC01 to SC05 |
| FR-034 never by filtering a finished answer | SS02; B1 |
| FR-035 a marker absent or ambiguous at the source refuses the call | SF05, SF06, SA04 |
| FR-040 the owner sees the scope, or that none is set, and a count | SV01, SV02, SV10, VW12 |
| FR-041 through the owner's interface only | SV04 to SV06, SV08, VW13 |
| FR-042 an approval says the message is in scope | SV03, VW06 |
| FR-043 the audit log | SN04, SV08, VW09. **Met only through the revision number**; the limit is stated in [document-corrections.md](./document-corrections.md) §3.1 and in plan.md, "Where the decisions and the code disagree" |
| FR-050 the synthetic store holds both kinds | SS01 to SS07, [synthetic-store.md](./synthetic-store.md) |
| FR-051 Apple Mail: container with the script unchanged; mark unsupported | SA01 to SA07; Mac: OS01 to OS04, not observed |
| FR-052 the documents state what timing and the size bound reveal | Doc: [document-corrections.md](./document-corrections.md) §3.1 |
| FR-053 the flag colour, when it is added | not in this version; follow-on F1 |
| FR-054 Outlook: unsupported; script unchanged | SK01 to SK03 |
| FR-055 a read-only operation changes nothing | synthetic store: VW18. Apple Mail: unverified; OS03 between the snapshots of N10 and N12 |
| FR-060 the scope is expressed without reference to mail | `scope.rs` and the independence test (FR-004) |
| FR-061 the documents list the marker for other resources and say nothing is built | Doc: `docs/verification/owner-scope.md`, a section taken from research.md §8 |
| FR-070 each named requirement has an automated test, refused cases included, with seeded text | this table; SS05, SR06 |
| FR-071 the non-leak cases are in the suite every provider is held to | SS07, SA07 |
| FR-072 synthetic data only | [synthetic-store.md](./synthetic-store.md) §6; review |
| FR-073 the record lists the Mac checks as not observed | VW17; `docs/verification/owner-scope.md` |
| FR-074 each check is shown able to fail | B1 to B18 |
| FR-075 everything deferred is a tracked issue; the changelog is not edited | [follow-on.md](./follow-on.md): the parent session files the issues; `git diff` shows `CHANGELOG.md` untouched |

Task T003 checks this table against the text of each requirement before any code is written.
