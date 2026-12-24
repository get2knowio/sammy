# Verification: the policy engine (spec 004, SP-004)

**Date**: 2026-12-24. **Scope**: `crates/sammy-core`, the policy document loader, the example
owner policy and their tests. Nothing is served and no mail application is involved.

## Outcome

**Pass, observed on five of the six CI platforms; `macos-aarch64` is not observed (#38).** Against the
prompt's pass condition: the tests demonstrate the decision matrix (observed:
[policy-matrix.md](./policy-matrix.md), 47 rows, 13 revision scenarios), and unauthorized input
cannot reach a provider through a public dispatch path (observed: 42 disallowed rows with zero
provider calls, and 16 forbidden programs that do not compile). The second claim is about code
outside `sammy-core` that uses the engine the host built; see [Limits](#limits).

## Labels

| Label | Meaning |
| --- | --- |
| **observed** | Seen in the output of a command run with the committed code. Unless a row says otherwise: 2026-12-24, Linux x86_64, rustc and cargo 1.97.0 |
| **documented** | A file of this repository says it |
| **inferred** | Reasoned from observed or documented facts |
| **untested** | Neither observed nor documented |

## Prerequisites

| Prerequisite | State | Gap |
| --- | --- | --- |
| A viable local design from 01 | Documented: decision 01, `pass` at design level. PR #11 open (observed through the GitHub API) | Not accepted; the IPC it relies on is untested (#4). The engine does not depend on it |
| The fixture contract from 02 | Documented: decision 02, `pass` as a synthetic contract. PR #22 open | Not accepted; `macos-aarch64` not observed (#38) |
| A passing local probe from 03 | Documented: decision 03, local interoperability `pass`. PR #37 open. CR-1 to CR-6 are proposed, not accepted | `macos-aarch64` not observed (#38); `denied` provisional (#29) |

No prerequisite failed. This work is stacked on the three unmerged branches, on the assumption
that decisions 01 to 03 stand.

## Changed files

| Group | Files |
| --- | --- |
| Workspace | `Cargo.toml`, `Cargo.lock`; `.github/workflows/ci.yml` (one added job, `msrv`) |
| Policy core (new) | `crates/sammy-core/Cargo.toml`; `crates/sammy-core/src/` `lib.rs`, `caller.rs`, `decision.rs`, `device.rs`, `engine.rs`, `grammar.rs`, `host.rs`, `mail.rs`, `operation.rs`, `policy.rs` |
| Core tests (new) | `crates/sammy-core/tests/` `dispatch.rs`, `independence.rs`, `redaction.rs` |
| Loader (new) | `src/lib.rs`, `src/policy_file.rs` |
| Root tests (new) | `tests/` `policy_file.rs`, `policy_fixture_conformance.rs`, `policy_identity.rs`, `policy_matrix.rs`, `policy_revisions.rs`, `workspace_layout.rs`, `support/` `mod.rs`, `conformance.rs`, `scenarios.rs` |
| Example policy (new) | `fixtures/policy/` `example-owner-policy.json`, `README.md` |
| Records | `docs/verification/` `policy.md`, `policy-matrix.md`; `README.md`, `AGENTS.md`, `CHANGELOG.md` |
| Specification | `specs/004-policy-engine/` (the design artifacts; `tasks.md` checkboxes) |

Unchanged: `src/main.rs`, the other workflows, `experiments/`, `fixtures/mail/`, `tests/mail_contract.rs`,
`docs/decisions/`.

## Commands run

All observed, with `RUSTFLAGS="-D warnings"`, at the repository root.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --all-features --locked` | exit 0: root package 40 tests, `sammy-core` 24 unit and integration tests, 33 documentation tests (17 that run, 16 `compile_fail`); 0 failed, 0 ignored |
| `cargo build --release --locked` | exit 0 |
| `cargo run --locked` | `sammy 0.1.0: not implemented yet` (unchanged) |
| `cargo tree --locked -p sammy-core -e normal` | one line: `sammy-core` |
| The same fmt, clippy, test and release build with `--manifest-path experiments/mcp/Cargo.toml` | all exit 0; 28 tests |
| `cargo +1.85 check --workspace --all-targets --locked` | exit 0 |
| `cargo +1.85 test --locked` | exit 0, the same 97 tests |

**The existing CI commands cover both packages unchanged** (observed): the root
`cargo test` output lists `Doc-tests sammy_core` and the core's test binaries, because
`default-members` names both packages. `tests/workspace_layout.rs` holds that list equal to
`members`.

## Platforms

| CI leg | State |
| --- | --- |
| Linux x86_64 | Observed locally by the commands above. Observed in CI run [51480227012](https://github.com/get2knowio/sammy/actions/runs/51480227012) on commit `49a0048`, 2026-12-24: 97 workspace tests and 28 prototype tests pass |
| Linux aarch64 | Observed in CI run [51480227012](https://github.com/get2knowio/sammy/actions/runs/51480227012) on commit `49a0048`, 2026-12-24: 97 workspace tests and 28 prototype tests pass |
| macOS x86_64 | Observed in CI run [51480227012](https://github.com/get2knowio/sammy/actions/runs/51480227012) on commit `49a0048`, 2026-12-24: 97 workspace tests and 28 prototype tests pass |
| macOS aarch64 | Not observed. In the same run the job was cancelled because no hosted runner picked it up; it did not fail, it did not run (#38) |
| Windows x86_64 | Observed in CI run [51480227012](https://github.com/get2knowio/sammy/actions/runs/51480227012) on commit `49a0048`, 2026-12-24: 97 workspace tests and 28 prototype tests pass |
| Windows aarch64 | Observed in CI run [51480227012](https://github.com/get2knowio/sammy/actions/runs/51480227012) on commit `49a0048`, 2026-12-24: 97 workspace tests and 28 prototype tests pass |

The `lint` job and the `msrv` job (Rust 1.85) passed in the same run.

## Minimum toolchain

The declared 1.85 was observed locally, with cargo 1.85.1 on Linux x86_64. The six CI legs run
stable and do not exercise it. The `msrv` job added with this work runs
`cargo +1.85 check --workspace --all-targets --locked` on Linux; it has not been observed in CI.
It leaves out `experiments/mcp`, which declares 1.89 (#30). Clippy for 1.85 was not run. The first 1.85 run **failed**: a
`let` chain in `policy.rs`, which 1.97 accepted, is not stable in 1.85. It was rewritten and the
commands above are from after the change.

## The seal

Each block is a documentation test beside a twin that is the same program without the forbidden
construct. Stable rustdoc does not check the annotated code (observed: CF-12 still passed when
annotated E0599), and one error can hide another (observed: a type error and a privacy error
together reported only the type error). So each
forbidden block and each twin was also built as an ordinary program outside the repository,
depending on the core by path. Observed: every twin compiled, and every forbidden program gave
exactly one error, with the expected code.

| ID | On | Forbidden | Expected | Observed |
| --- | --- | --- | --- | --- |
| CF-1 | `Authorized` | struct literal | E0451 | E0451, fields private |
| CF-2 | `Authorized` | `Default::default()` | E0277 | E0277 |
| CF-3 | `Authorized` | `.into()` from `&SearchRequest` | E0277 | E0277 |
| CF-4 | `Authorized` | `.clone()` in a provider | E0599 | E0599 |
| CF-5 | `Authorized` | provider keeps it after the call | E0521 | E0521 |
| CF-6 | `MailProvider` | `search` with a `SearchRequest` | E0308 | E0308 |
| CF-7 | `MailProvider` | `search` with `&RawArguments` | E0308 | E0308 |
| CF-8 | `Permit` | struct literal | E0451 | E0451 |
| CF-9 | `Permit` | `.clone()` | E0599 | E0599 |
| CF-10 | `PendingApproval` | passed to `Engine::execute` | E0308 | E0308 |
| CF-11 | `VerifiedCaller` | from `ClaimedMetadata` | E0277 | E0277 |
| CF-12 | `Policy` | struct literal | E0451 | E0451 |
| CF-13 | `Call` | `&str` as `MailboxAlias` | E0308 | E0308 |
| CF-14 | `Call` | `u8` as `Limit` | E0308 | E0308 |
| CF-15 | `Call` | `ProviderSupport` as `OsPermission` | E0308 | E0308 |
| CF-16 | `Call` | `DeviceId` as `Caller` | E0308 | E0308 |

## Decision matrix

[policy-matrix.md](./policy-matrix.md) is rendered from the engine's answers and compared byte
for byte by `committed_matrix_is_current`. It was reviewed row by row against
`contracts/decision-matrix.md` §4 to §6; every row agreed.

| Case the prompt names | Where (every deny and ask row: 0 provider calls) |
| --- | --- |
| Disabled OS access | M40, M41, M42 |
| Unsupported operations | M08 to M12, M16, M43 to M45 |
| Unknown identity | M04 to M06 |
| Conflicting rules | M19, M35, M36, M38 |
| Malformed limits | M20 to M25 |
| Work mailbox access | M31 to M34 |
| Changed policy revision | V01 to V13 |
| Attempted `mail.send` | M13 to M15 |

## The policy that allowed the positive search

Row M01. Rule `search-personal-inbox`, revision 1, of
[`fixtures/policy/example-owner-policy.json`](../../fixtures/policy/example-owner-policy.json),
whose full text is reproduced in [policy-matrix.md](./policy-matrix.md#policies). The relevant
part:

```json
{ "id": "search-personal-inbox", "operation": "mail.search", "effect": "allow",
  "mailboxes": ["personal-inbox"] }
```

with the binding `personal-inbox` to account `personal`, mailbox `INBOX`. The request was
`mailbox` `personal-inbox`, `subject_contains` `receipt`, `limit` 5. The test fixture provider
was called once and returned `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`,
`p-receipt-02`, the IDs recorded for `five-personal-receipts`.

## Checks shown able to fail

Each change was made to the working tree, the whole suite was run, and the file was restored; a
digest of the sources, tests, fixtures and records was the same afterwards. Observed: every
change made the suite fail.

| # | Change | What failed |
| --- | --- | --- |
| B1 | skip the OS permission check | M40, M42; the matrix file; the zero-calls test |
| B2 | skip the support check | M43, M44; the matrix file; the zero-calls test |
| B2 | accept any name as `mail.search` | M08 to M12; invariant I1; redaction test |
| B3 | treat an unknown caller as local | M04 to M06; identity test; invariant I1 |
| B4 | first matching rule wins | M35, M38; rule-order test |
| B5 | clamp the limit into 1 to 5 | M20, M21, M23, M25, M30, M34; argument unit test; fixture conformance |
| B6 | ignore a rule's alias scope | M31 to M33, M39, M41, M45; identity and conformance tests |
| B7 | skip the recheck in `execute` | V01, V03 to V06, V08, V10, V11 |
| B8 | ignore an operation-wide deny | M13, M14, M19, M46; visible operations |
| B9 | make `Authorized`'s fields public | CF-1 (the `compile_fail` block compiled) |
| B10 | keep the old policy on a failed reload | V04, V08, V09; policy file test |
| B11 | derive `Debug` on `SubjectNeedle` | redaction test |
| B12 | edit one cell of the committed matrix | `committed_matrix_is_current` |
| X1 | allow when no rule matches | M31 to M33, M41, M45 |
| X2 | check the policy before the caller | M06; identity test |
| X3 | validate arguments before the grant check | M14, M18; invariants I1, I2 |
| X4 | OS permission before provider support | M44 |
| X5 | provider support before the rules | M43 to M45 |
| X6 | drop the "not granted" check | M15, M17, M18; visible operations; V scenarios |
| X7 | drop the request-contract check | M16; visible operations; invariant I1 |
| X8 | allow beats ask | M38; rule-order test |
| X9 | a pending approval stays current | revision scenarios |
| X10 | ignore which engine issued a permit | revision scenarios |
| X11 | accept a repeated key | policy file tests |
| X12 | accept an unknown field | policy file tests |
| X13 | read a missing revision as 1 | policy file tests |
| X14 | release a result longer than the limit | `a_result_longer_than_the_authorized_limit_is_not_released` |
| X15 | no size limit on the document | policy file tests |
| X16 | ask beats deny | rule-order test |

A review then made 56 further single changes in a copy, to the engine, the policy, the argument
rules and the loader (four of them to code the review added). Eleven survived the tests as first
written. Ten were gaps, and each now
makes a test fail: the caller, claims and rule recorded in a pending approval or a stale refusal
(three changes); the note in policy equality; `schema` 0; the longest rule identifier, and the
longest account and mailbox, counted in characters (three); the exact size bound, in bytes (two).
The eleventh changes the arm of `decide` for operations with no contract, which the grant check
makes unreachable.

The loader was also given 61 hostile documents written by hand and 400,000 generated by editing the
example (outside the repository): no panic, no marker text in an error, and none of the 52,010
accepted documents held a repeated or unknown key by an independent reading.

The guards were also shown to fail: adding `serde_json` to the core's manifest failed
`the_manifest_lists_no_dependency`, and adding a module to `engine.rs` failed
`the_engine_declares_no_child_module`. Removing `default-members` left the core's tests unrun and
failed `tests/workspace_layout.rs`; a public type without `Debug` failed clippy. Tests for the argument rules, `Policy::new`, the matrix,
the revision scenarios and the loader were each seen failing before the logic existed.

## Dependencies

`sammy-core` has none. The root package has two new runtime dependencies besides the core, both
for the loader. `Cargo.lock` gained the `sammy-core` package and the two edges from `sammy`; no
package was added from the registry and no version changed (observed by diffing the lock).

| Package | Version | Licence | Declared `rust-version` | Why |
| --- | --- | --- | --- | --- |
| `serde` (no default features, `std`; no `derive`) | 1.0.230 | MIT OR Apache-2.0 | 1.71 | a hand-written visitor that keeps repeated keys |
| `serde_json` (was a development dependency) | 1.0.157 | MIT OR Apache-2.0 | 1.71 | the JSON parser |
| `serde_core` (transitive) | 1.0.230 | MIT OR Apache-2.0 | 1.71 | |
| `itoa` (transitive) | 1.0.19 | MIT OR Apache-2.0 | 1.68 | |
| `memchr` (transitive) | 2.8.4 | Unlicense OR MIT | 1.61 | |
| `zmij` (transitive) | 1.0.23 | MIT | 1.71 | |

## Decision 03's revisions

The revisions are proposed, not accepted. Decision 03 is not edited.

| Revision | Here | Reason |
| --- | --- | --- |
| CR-1: scrub errors produced before Sammy's code | Not the core's | No core error or rendering carries a caller's value, so an adapter adds no leak by formatting one |
| CR-2: structured tool-level errors in the output schema | Extended (F1) | The five disclosure classes and the provider errors are what the schema must list |
| CR-3: a repeated argument key means its last occurrence | Unchanged, not decided | The core takes one value per key (#27) |
| CR-4: a denial is `denied`, after validation, before alias lookup | Confirmed | Also used for a permit made stale by a policy change (#29) |
| CR-5: an ungranted tool is indistinguishable from a nonexistent one | Confirmed, extended | Also an unknown caller, no policy, an operation denied as a whole, and an operation with no request contract |
| CR-6: requests are stateless | Unchanged | A decision depends on the call, the policy and the host state; a permit is bound to a policy generation, not a connection |

Findings:

- **F1.** The prototype's output schema lists three tool-level codes. The engine and providers can
  also produce `unsupported`, `permission_required`, `unavailable` and `provider_failure` (#44).
- **F2.** Two of the 23 recorded cases differ through the engine: `alias-not-bound` and
  `alias-for-unbound-mailbox` expect `unknown_mailbox`, and are `denied` with no provider call,
  because no policy can allow an undeclared alias. The fixtures are unchanged: they describe a
  provider. The other 21 agree (12 served, 9 `invalid_request`). `unknown_mailbox` is shown by
  row M47.
- **F3.** The prototype had no caller, policy-state, support or permission checks. No step it
  shares with the engine is reordered.
- **F4.** Only the first of decision 01's two rechecks (before the provider call) is implemented
  (#41).
- **F5.** The example policy's `mail.read: ask` cannot yet produce a pending approval (#40).

Error precedence implemented: no such operation, then `invalid_request`, then `denied`, then
`unsupported`, then `permission_required`, then the provider's own errors (#23).

## Differences from the plan

| Where | Plan | As built |
| --- | --- | --- |
| Fixture provider (T015) | substring by "simple lowercase mapping" | ASCII-only case folding, which is what decision 02 §5 says |
| Unit tests of dispatch (T024) | in `engine.rs` | `crates/sammy-core/tests/dispatch.rs`: a test module in `engine.rs` would be a child module, which could construct the sealed values and which T041 forbids |
| Redaction test (T040) | a list saying whether each type holds text | every public type is rendered, and the set of names is compared with the sources |
| Test support | `support/mod.rs` | also `conformance.rs` and `scenarios.rs`, shared with the matrix renderer |
| Bindings given to a provider (R20) | the provider keeps a copy of `Engine::bindings` | `Authorized::binding` names the one mailbox to search. The review showed that a provider with a copy searched the old mailbox after the owner bound the alias to another |
| Policy defects (policy-document.md) | 18 | 19: `DuplicateTarget`. The review showed that an allow for a second alias of one mailbox escaped a deny written for the first. Whether such a pair should be allowed is #25; until it is decided it is refused |
| CI (R21) | no change | the `msrv` job, because the 1.85 failure above passed on stable |
| Matrix file | rendered and compared | also rewritten when `SAMMY_REGENERATE_MATRIX` is set, for review |
| Restoring after breakages (T043) | `git diff --exit-code` | a digest of the files, because the new files were not yet committed |

## Skipped checks

| Check | Reason |
| --- | --- |
| `macos-aarch64` | The CI job got no hosted runner (#38). The other five platforms, `lint` and `msrv` were read from the pull request's run |
| The added `msrv` job in CI | It needs the pull request's CI run; its command was run locally |
| Clippy on 1.85 | Not installed |
| Error codes of `compile_fail` blocks on nightly rustdoc | Not run; each was checked once by building the block instead |
| A provider backed by a mail application, and any call over MCP | Out of scope (SP-005, SP-007, SP-008) |

## Limits

- The guarantee is about code outside the core using an engine the host built. Whoever constructs
  an `Engine` chooses its policy; code in the same process can build another engine with its own.
  A permit works only on the engine that issued it (research R3).
- The guarantee is about safe Rust as the compiler checks it. Code in the process that uses
  `unsafe` is outside it. So is code that exploits a known hole in the compiler: a program with no
  `unsafe` that uses rust-lang/rust#25860 kept an `Authorized` after the call (observed, rustc
  1.97.0). It had been handed a request the engine did allow, and what it kept dangles. An
  adapter's review has to look for this; the types cannot stop it.
- A permit has no expiry. Dispatch rechecks the engine and the policy, not the OS permission or
  the provider support seen when the call was decided. An adapter still reports a permission
  withdrawn since, as a provider error.
- The last revision is remembered by the engine value only. A host that builds a new engine, for
  example after a restart, can install an older policy (#6, #42).
- Rules match by alias. Two aliases bound to the same account and mailbox text are refused,
  because a deny for one would not cover the other. Two different texts that a mail application
  resolves to one mailbox are not recognised (#25).
- A `compile_fail` test passes for any compile error. A compiler change could make a block fail
  for a new reason while the intended one is lost; the twin limits this (research R4).
- A result already returned is not recalled. On one engine value a policy cannot be replaced
  during a provider call, and there is no second recheck before a result is released; sharing the
  engine between calls is not designed (research R15, #41).
- The core trusts the code that says a connection is verified, and the OS permission and provider
  support it is given. None of that is verified here (#4).
- Nothing reads an owner's policy at run time, and nothing protects a stored one (#6, #42).

## Issues

| Key | Number | Subject |
| --- | --- | --- |
| NI-1 | #39 | narrowing what `mail.search` returns |
| NI-2 | #40 | a request contract for `mail.read` |
| NI-3 | #41 | sharing the engine; recheck before release |
| NI-4 | #42 | the policy document format and where it is stored |
| NI-5 | #43 | the device identifier |
| NI-6 | #44 | the output schema's tool-level codes |

Commented on, none closed: #29, #23, #27, #30. Referenced: #4, #5, #6, #25, #38. Open issues were
listed before filing; none covered NI-1 to NI-6.

## Prompt checklist

| SP-004 asks | Met by | Label |
| --- | --- | --- |
| Rust core separate from MCP and OS libraries | `crates/sammy-core` with no dependency; `independence.rs` | observed |
| Follow repository conventions | workspace around the existing package; same commands and lints | observed (Linux x86_64) |
| Distinct types for caller, device, OS permission, provider support, operation, validated arguments | `sammy-core`; CF-11, CF-13 to CF-16 | observed |
| A revision for each policy | `PolicyRevision`; V01 to V13 | observed |
| Explicit denial takes precedence | M19, M35, M36; `dispatch.rs` | observed |
| Reject invalid policy | `Policy::new`, `policy_file`; `tests/policy_file.rs` | observed |
| Deny unknown operations | M08 to M12 | observed |
| Allow, deny and ask | `Decision`; M01, M31, M37 | observed |
| Only an authorized typed request enters a provider | `Authorized`; CF-1 to CF-10 | observed |
| An ask stays pending without execution | M37, M38; no function consumes `PendingApproval` | observed for `mail.search`; `mail.read` cannot yet be held (#40) |
| Neither a tool description nor client metadata grants access | invariant I5; `policy_identity.rs`. The core has no input for a tool description | observed; the second sentence inferred |
| One owner-controlled, least-privilege profile | `Profile::Local`; the example policy allows one search of one mailbox | observed |
| Table-driven tests for the eight cases, zero provider calls | the matrix and the scenarios | observed |
| A positive search and the policy that allowed it | above | observed |
| Example owner policy | `fixtures/policy/example-owner-policy.json` | observed to load |
| Pass: matrix demonstrated, unauthorized input cannot reach the adapter | the matrix; the seal | observed on Linux x86_64 |

## Next decision

The maintainer is asked to accept or change (the numbers are those of
[research.md](../../specs/004-policy-engine/research.md)):

- R1: a workspace with `default-members` and one core crate.
- R3, R4: the seal and the evidence for it.
- R5: the order of checks. R6: ask wins over allow.
- R7: `denied` and the five disclosure classes.
- R8, R9: the caller and device types.
- R13, R14: bindings inside the policy; a JSON document; the loader in the root package with two
  runtime dependencies.
- R15: a bad replacement leaves no policy in force.
- R16: the provider interface is defined here and is synchronous, and each authorized request
  carries the binding to search.
- Two aliases for one mailbox make a policy invalid until #25 is decided.
- The `msrv` CI job.
