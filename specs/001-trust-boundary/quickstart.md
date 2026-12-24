# Quickstart: Validating the Trust Boundary Decision

**Feature**: `specs/001-trust-boundary` | **Date**: 2026-12-23

How a reviewer checks that `docs/decisions/01-trust.md` meets the spec. Nothing here runs the
product, because this feature builds none. Structure is in
[contracts/decision-document.md](./contracts/decision-document.md); vocabulary in
[data-model.md](./data-model.md).

## Prerequisites

- A checkout of the `001-trust-boundary` branch with the document written.
- A shell with `git` and `grep`, and the repository's Rust toolchain for step 6.
- No account, credential, mail application or vendor product. If a step seems to need one, stop:
  that is outside this feature.

Run every command from the repository root.

## 1. The deliverable exists and nothing else changed

```bash
test -f docs/decisions/01-trust.md && echo present
git diff --name-only main...HEAD
```

Expected: `present`. The second command, run after the change is committed, lists only files
under `specs/001-trust-boundary/`, `docs/decisions/01-trust.md` and `CHANGELOG.md`. It lists nothing under
`src/`, and neither `Cargo.toml` nor `Cargo.lock` (SC-009).

## 2. Structure

```bash
grep -c '^```mermaid' docs/decisions/01-trust.md
grep -n '^## ' docs/decisions/01-trust.md
```

Expected: at least 3 diagrams (L1, L2, F1). The headings cover all sixteen sections of the
contract, in order.

## 3. Labels, sources and verdicts

```bash
grep -n -i -E 'not[- ]retrieved' docs/decisions/01-trust.md
grep -n -E '\b(proceed|revise|stop)\b' docs/decisions/01-trust.md
grep -n -i -E 'modelcontextprotocol|openclaw|grok' docs/decisions/01-trust.md
```

Check by reading:

- All three required primary sources appear in the source register with a status from
  `Source.status`. Any that is `not-retrieved` has a reason and no `documented` claim cites it.
- Each of L1, L2 and F1 has exactly one verdict from `Verdict.value` and at least one entry
  under evidence that would change it.
- The F1 table does not rest on the L1 or L2 verdict.
- No `proceed` rests only on `untested` claims or a `not-retrieved` source.

## 4. No blanks, no deferrals, no real data

```bash
grep -n -E '\|\s*\|' docs/decisions/01-trust.md
grep -n -i -E '\b(todo|tbd|fixme|xxx)\b' docs/decisions/01-trust.md
grep -n -E '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' docs/decisions/01-trust.md
```

Expected: the first finds no empty table cell (inspect any hit; a table's header separator row
is not a blank cell). The second finds nothing. Any address the third finds uses a reserved
example domain such as `example.com`.

## 5. Read-through against the success criteria

| Check | Criterion |
| --- | --- |
| Starting cold, can you say within ten minutes whose identity Sammy enforces locally and whether the local design passes? | SC-001 |
| Does every component row have owner, client, device, agent, proof and policy-control entries? | SC-002 |
| Are the five scenarios, the two separated adversaries, the independent-access bypass and the six boundary conditions each covered for every deployment they apply to? | SC-003 |
| Pick five claims at random. Is each labelled, and does each documented one lead to a URL? | SC-004 |
| Does each deployment have one verdict and evidence that would change it? | SC-005 |
| Can the local and federated verdicts each be justified without the other, and does the overall result mention only the local design? | SC-006 |
| Does the report list changed files, commands, actual results and skipped checks with reasons? | SC-008 |
| Does every open question link to an issue? | SC-010 |

Then walk the prompt's own pass conditions, one by one:

1. The local design has an enforceable owner-controlled policy for its stated threat model, or
   the document says it does not pass.
2. Where identity cannot be verified, a shared least-privilege profile or deny is specified.
3. A model-supplied name cannot select privileges.
4. Federation is evaluated independently.
5. No unobserved pass is claimed anywhere.

## 6. The existing build is unaffected

```bash
cargo fmt --all -- --check && cargo clippy --all-targets --all-features --locked -- -D warnings && cargo test --all-features --locked
```

Expected: all three succeed, as they do on `main`. This shows only that the documentation change
broke nothing. It is not evidence for any conclusion in the decision document.

## Recording the result

Report each step as passed, failed or not run, with the command output for the mechanical
steps. A step that was not run is reported as not run, with the reason, and never as passed.
