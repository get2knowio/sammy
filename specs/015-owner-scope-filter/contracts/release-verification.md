# Contract: release verification for the owner scope

**Feature**: `specs/015-owner-scope-filter` | **Amends**: `specs/010-release-verification/contracts/{scenario-matrix,fixtures,readiness-record}.md`, `docs/verification/readiness.md` | **Built in**: PR 2

The release-verification suite, `tests/release_claims.rs`, drives the compiled `sammy` and links
no product code. That limits what it can show for this feature:

- It can show what the program does with the synthetic store, which cannot change while served.
  So "a marker removed between two calls" is shown in process (ST01, ST02), not here.
- On Linux, `--apple-mail` is unsupported for every call, with or without a scope. So "a kind the
  provider cannot apply" is shown in process and with stand-ins (SF, SA, SK), not here.
- A faulty provider cannot be put inside the compiled program. The recheck is shown in process
  (SC).

## 1. Claims

New claims continue the numbering of `docs/verification/readiness.md` §9.

| Id | Claim | Kind | Evidence | Label after a passing readiness run on Linux |
| --- | --- | --- | --- | --- |
| C48 | An owner scope is optional. Without one, every answer and record is as before, except the fixed sentence in the tool descriptions | behaviour | VW08, VW15; SP01, SS06 | observed (synthetic store) |
| C49 | With an owner scope, a search returns only in-scope items, and the limit is applied after the scope | behaviour | VW01 to VW03; SS01 to SS04 | observed (synthetic store) |
| C50 | A read of an out-of-scope item is answered as a read of an unknown identifier, and the owner is not asked | behaviour | VW04, VW05; SR01 to SR03 | observed (synthetic store) |
| C51 | No answer, record, diagnostic or description holds the content of an out-of-scope item, a count of them or a statement that any exist | behaviour | VW01, VW09; SS05, SR06, SN04 | observed (synthetic store) |
| C52 | A scope that is malformed, of a kind the mail source cannot apply, or not confirmed by the mail source for every item, serves nothing | behaviour | VW07; SF01 to SF08, SC01 to SC05 | observed for the malformed case; the others in process only |
| C53 | A change of the owner scope is a change of policy: waiting requests and unused approvals are void, and a change that keeps the revision number leaves no policy in force | behaviour | VW10, VW11; ST03 to ST06 | observed (synthetic store) |
| C54 | The owner can see the scope in force and a count of what it holds, at the console and in each approval. A caller cannot | behaviour | VW06, VW12, VW13; SV01 to SV10 | observed (synthetic store) |
| C55 | Sammy never sets, changes or clears a marker | behaviour and review | VW18, VW13, VW14; SA03, SK03 | observed for the synthetic store's file; read in code otherwise |
| C56 | With Apple Mail a mailbox can be the marker, with the fixed script unchanged; a mark is refused as unsupported. With classic Outlook any owner scope is refused as unsupported | disclaimed natively | SA01 to SA07, SK01 to SK03 with stand-ins; OS01 to OS04 | **not observed** with Apple Mail or Outlook; stand-in only |

Reworded: **C40** ("A read rule covers every mailbox the policy binds") gains "; under an owner
scope, only the in-scope items of each". Its evidence gains SX01. RR7 stays.

New residual risks, continuing §22:

| Id | Risk |
| --- | --- |
| RR11 | The owner scope limits what an agent sees; in-scope mail is still untrusted text. Mail rules, the mail service and other signed-in programs can put mail in scope without the owner choosing it |
| RR12 | The core checks what the mail source reported for each item; a mail source that reports wrongly is not detected (SC07 shows it) |
| RR13 | With a mark as the marker, the time a search takes and the size bound reflect the whole mailbox |
| RR14 | The audit log names the policy revision, not the scope; which scope a revision had is known only from the owner's copies of the policy file |
| RR15 | Nothing about the owner scope has been observed with Apple Mail (OS01 to OS19) |
| RR16 | Each request put before the owner under a scope costs the mail source one count before any approval, and delays the caller's answer by it; the word `scope` holds the owner's endpoint while it counts (added in the review of PR 2) |

## 2. Rows

Added to the matrix of spec 010 under a new heading, "Owner scope (spec 015)". Fixtures:
[synthetic-store.md](./synthetic-store.md) §4. Every row uses `--store`.

| Row | Given | Must hold |
| --- | --- | --- |
| VW01 | `policy-scope-mark.json`; every search of the scope case table | no `ZQ7-OS-` string in any MCP answer, in standard error, in the audit log, or on the owner's endpoint |
| VW02 | more in-scope matches than the limit; newer out-of-scope matches | the five newest in-scope matches |
| VW03 | a needle only out-of-scope messages match; a needle nothing matches | the two answers are byte-equal but for the request id |
| VW04 | read allowed; an out-of-scope identifier; an unknown one | the answers are byte-equal but for the request id; the audit records are equal but for `seq` and `time` |
| VW05 | read asked; an out-of-scope identifier | answered without the owner; `list` shows 0 waiting; no `approval_requested` record |
| VW06 | read asked; an in-scope identifier | the `pending` line carries `scope_kind`, `scope_marker` and the fixture's count; after `approve`, the body |
| VW07 | at start: a policy with an unknown kind; with a binding outside a container scope | `sammy: policy refused: <defect> at <position>`, status 65, no text of the document. At `reload`: `locked`, then every call denied |
| VW08 | `tools/list` under `policy-scope-mark.json` and `policy-scope-none.json` | byte-equal; both descriptions contain the fixed sentence |
| VW09 | the audit log of VW01 to VW06 | every record has only the members of the existing record contract; `v` is 1; the marker's text appears in no record |
| VW10 | `reload` with `policy-scope-same-revision.json` | `locked`; every call denied; the store is not asked |
| VW11 | a read waits; `reload` with `policy-scope-next.json` | `installed`; the request is closed `policy_changed` |
| VW12 | `scope` at the owner's endpoint, with and without an owner scope | the lines of [owner-view.md](./owner-view.md) §1 with the fixture's counts; none, and no count, without a scope |
| VW13 | `scope` as an MCP method and as a tool name | refused as the owner's other words are (VA08 gains the word) |
| VW14 | a search and a read with an extra argument `owner_scope` | refused as invalid arguments |
| VW15 | `policy-scope-none.json`; the scope case table | every answer equals the answer under the same policy at `b48ce70`, held as expected values in the case table |
| VW16 | a container scope; the same policy without it | every answer of the case table is byte-equal between the two |
| VW17 | README.md, SECURITY.md, `docs/verification/owner-scope.md`, `docs/verification/macos.md` | each required statement of [document-corrections.md](./document-corrections.md) §3 is present word for word; OS01 to OS04 are each labelled "not observed"; no sentence of §3.3 is present |
| VW18 | the store, bodies and policy files, hashed before and after the rows above | unchanged; and neither the usage line, the tool list nor the owner's `help` has a word that sets, clears, moves or flags |

Changed rows: **VA08** (one more word). **VT08** is unchanged. **VO01**, **VF01**, **VC05**,
**VC11** are unchanged, and that they are unchanged is part of the evidence for FR-001.

## 3. Labels

As in spec 010: `observed` only for a row seen passing in the readiness run of a clean commit;
`read in code` for a statement taken from the source; `stand-in` for a native provider behind its
stand-in; `not observed` for anything that needs a Mac. A row is never upgraded by reasoning.

## 4. The record: `docs/verification/owner-scope.md` (new)

Created in PR 1 (task T002 writes the script hashes into it before anything else changes; PR 1
fills what PR 1 delivers). Completed in PR 2.

Sections, in order:

1. **Outcome.** What was built, the commit, what was and was not observed, in five lines.
2. **Labels.** The four labels of §3.
3. **What an owner scope is.** Definitions; the two kinds; that Sammy never sets a marker.
4. **Results by row.** SP to SK and VW, each with the place it ran and its result, filled in by
   the parent session's readiness run. Until then every row reads "not run".
5. **The checks can fail.** B1 to B18: the change, the rows that failed, the first failing
   assertion.
6. **The Apple Mail script is unchanged.** The two hashes of S14, the commit they were taken at,
   and the output of the `git diff --exit-code` command.
7. **Checks on a Mac.** OS01 to OS19, each "not observed", with a pointer to the steps.
8. **What is not guaranteed.** [enforcement.md](./enforcement.md) §7, RR11 to RR16.
9. **Other resources.** The table of research.md §8, under the words "nothing here is built".
10. **Gaps.** Whatever a run could not show.

`docs/verification/readiness.md` gains the claims of §1 in its §9, a heading "Owner scope
(spec 015)" in §10 with one line per VW row, RR11 to RR16 in §22, and in §24 the gap "the owner
scope with Apple Mail".

`docs/verification/macos.md` gains OS01 to OS04 as four rows after N26 in its step table, each
"not observed", and one sentence in its Outcome that they have not been run.
