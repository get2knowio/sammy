# Quickstart: Validating the Mail Contract

**Feature**: `specs/002-mail-contract` | **Date**: 2026-12-23

How a reviewer checks that `docs/decisions/02-mail.md` and `fixtures/mail/` meet the spec. The
contract is in [contracts/mail-search.md](./contracts/mail-search.md), the fixtures in
[contracts/fixtures.md](./contracts/fixtures.md), the checks in
[contracts/conformance.md](./contracts/conformance.md), the document's structure in
[contracts/decision-document.md](./contracts/decision-document.md) and the vocabulary in
[data-model.md](./data-model.md).

## Prerequisites

- A checkout of the `002-mail-contract` branch with the deliverables written.
- A shell with `git` and `grep`, and the repository's Rust toolchain.
- No account, credential or mail application. If a step seems to need one, stop: that is outside
  this feature. The native probes of section 14 of the document are not part of this quickstart.

Run every command from the repository root.

## 1. The deliverables exist and nothing else changed

```bash
test -f docs/decisions/02-mail.md && echo document
ls fixtures/mail
git diff --name-only 001-trust-boundary...HEAD
```

Expected: `document`; then `README.md`, `cases.json` and `store.json`. The third command, run
after the change is committed, lists only `docs/decisions/02-mail.md`, the three fixture files,
`tests/mail_contract.rs`, `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, files under
`specs/002-mail-contract/`, and the review's corrections to `README.md`,
`specs/prompts/README.md` and `specs/prompts/SP-003-mcp-interoperability.md`. It lists nothing under `src/` and nothing under `.github/` (SC-010).
The base is `001-trust-boundary` because this branch is built on it; once that branch is merged,
compare with `main`.

## 2. The automated check passes, and can fail

```bash
cargo test --all-features --locked --test mail_contract
```

Expected: thirteen tests, all passing, named after C1 to C13 of the conformance contract. Record
the platform this was run on; a pass is observed only there.

Then show that the check is live. Each of these must make the run fail; undo each afterwards
(`git checkout -- fixtures/mail`):

1. In `fixtures/mail/store.json`, change the `received_at` of `p-receipt-03` to one second later.
2. In `fixtures/mail/cases.json`, swap two IDs in the expected list of `five-personal-receipts`.
3. In `fixtures/mail/store.json`, change the `mailbox` of `p-archive-01` to `INBOX`.

Expected: the first fails at least `five_result_search` and `fixture_composition` (the tie is
gone and the other tied message is returned); the second fails at least `recorded_cases`; the
third fails at least `recorded_cases` and `fixture_composition` (a newer match enters the inbox).

## 3. The five-result answer, by hand

Open `fixtures/mail/README.md` and the inventory table. Without running anything, apply the
rules of section 5 of the document to the request "alias `personal-inbox`, substring `receipt`,
limit 5" and write down five labels. Compare with section 7 of the document and with
`cases.json`.

Expected: `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, `p-receipt-02`
(SC-001, SC-002).

## 4. Structure of the document

```bash
grep -n '^## ' docs/decisions/02-mail.md
grep -c '^```rust' docs/decisions/02-mail.md
```

Expected: seventeen sections in the order of the document contract; one Rust block, marked as
illustrative and not compiled.

## 5. Labels, sources and platform status

```bash
grep -n -i -E 'not[- ]retrieved' docs/decisions/02-mail.md
grep -n -E '\b(verified|unverified)\b' docs/decisions/02-mail.md
grep -n -E '\b(observed-pass|observed-fail|not-observed)\b' docs/decisions/02-mail.md
grep -n -i -E 'graph|imap|cloud' docs/decisions/02-mail.md
```

Check by reading:

- Every source not retrieved has a URL or a statement that none is known, and a reason, and no
  `documented` claim cites it.
- No platform is `verified` without a probe record in section 14.
- No CI platform is `observed-pass` without the command output in section 17.
- Each of Apple Mail, classic Outlook and new Outlook has its three lists (observed, documented,
  untested) in section 13, and Apple Mail and classic Outlook each answer the four native
  questions with a label.
- Any mention of a cloud service says it is not used.

## 6. No blanks, no deferrals, no real data

```bash
grep -n -E '\|\s*\|' docs/decisions/02-mail.md fixtures/mail/README.md
grep -n -i -E '\b(todo|tbd|fixme|xxx)\b' docs/decisions/02-mail.md fixtures/mail/README.md tests/mail_contract.rs
grep -n -o -h -E '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' docs/decisions/02-mail.md fixtures/mail | sort -u
```

Expected: the first finds no empty table cell (a header separator row is not one). The second
finds nothing. Every address the third prints ends in `.example` or `.test` (SC-008).

## 7. Read-through against the success criteria

| Check | Criterion |
| --- | --- |
| For three recorded cases chosen at random, do you get the recorded outcome by hand? | SC-001 |
| Does section 7 map each contract rule to a case or check that exercises it? | SC-005 |
| Are the three evidence lists present for each platform, with no blank entry? | SC-006 |
| Pick five claims about an application at random. Is each labelled, and does each documented one lead to a URL? | SC-007 |
| Is every platform's status backed by what section 13 lists as observed? | SC-009 |
| Does the report list changed files, commands, actual results and skipped checks with reasons? | SC-011 |
| Does every open question link to an issue? | SC-012 |

Then walk the prompt's own conditions:

1. `mail.search` is defined with an account-bound mailbox alias, a literal subject substring and
   a limit of 1 to 5.
2. Matching, timestamp format, tie-breaking, errors, result fields and opaque ID lifetime are
   each specified.
3. The fixtures hold six personal receipts, a newer matching work receipt, a nonmatch, a subject
   that looks like an instruction, and a tie.
4. The expected ordered IDs of the five-result search are written with stable labels.
5. For each native application: smallest permission, access beyond the grant, one-mailbox
   confinement and unread flags are recorded.
6. New Outlook is assessed separately.
7. JMAP is compared for vocabulary only.
8. Unsupported cases are documented, with no cloud fallback.
9. The contract is called passing only because the fixtures are deterministic and scoped, on the
   platforms where that was observed.
10. Observed, documented and untested results are separate for each platform, and no platform
    without a host is reported as anything but unverified.

## 8. The whole gate

```bash
cargo fmt --all -- --check && cargo clippy --all-targets --all-features --locked -- -D warnings && cargo test --all-features --locked
```

Expected: all three succeed. `--locked` succeeds only if `Cargo.lock` was committed together with
the new development dependency.

## Recording the result

Report each step as passed, failed or not run, with the command output for the mechanical steps
and the platform it was run on. A step that was not run is reported as not run, with the reason,
and never as passed. The five CI platforms other than the one at hand are `not-observed` until a
CI run on the pull request is read and recorded.
