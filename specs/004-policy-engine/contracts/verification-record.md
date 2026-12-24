# Contract: the verification record

**Feature**: `specs/004-policy-engine` | **Spec**: [../spec.md](../spec.md) FR-043, FR-047, FR-048

Two files are committed under `docs/verification/` by the implementation.

## 1. `docs/verification/policy-matrix.md`

Generated, never hand-edited. A test renders it from the engine's observed answers and compares
the committed file byte for byte. Content, in order:

1. A header saying the file is generated, by which test, and how to regenerate it.
2. The policies used: the example policy's text in full, and one line per test policy.
3. The matrix: one row per row of [decision-matrix.md](./decision-matrix.md) §4, columns
   ID, covers, policy, what differs, decision, reason, rule, revision, disclosure, provider calls.
4. The visible-operations table.
5. The revision scenarios V01–V13 with their observed outcomes and call counts.
6. The fixture conformance counts and the two named cases that differ.

Only synthetic values appear. LF line endings and a final newline; the repository's
`.gitattributes` (`* text=auto eol=lf`) keeps the committed bytes LF on every platform.

## 2. `docs/verification/policy.md`

| Section | Content |
| --- | --- |
| Outcome | One paragraph: pass, partial or fail against the prompt's pass condition, with the label of each claim |
| Labels | observed (command and platform), documented, inferred, untested |
| Prerequisites | The table of research.md, with gaps (#11, #22, #37 open; #38) |
| Changed files | Every file added or changed, grouped |
| Commands run | Each command, where it ran, its actual result (counts of tests, exit status) |
| Platforms | Six rows: observed with the CI run named, or not observed |
| Minimum toolchain | Whether 1.85 was run locally, and that CI does not run it (#30) |
| The seal | CF-1 to CF-16: expected code, observed code, how observed; the stated limit of `compile_fail` |
| Decision matrix | Link to the matrix; the eight named cases with their row IDs |
| The policy that allowed the positive search | The example policy text, the rule identifier, the revision, the five IDs returned |
| Checks shown able to fail | The breakage table of quickstart.md §5 with the observed failing test for each |
| Dependencies | Each added runtime dependency: version, licence, declared toolchain, why |
| Decision 03's revisions | CR-1 to CR-6 and findings F1–F5 |
| Skipped checks | Each with its reason |
| Limits | What the type-level guarantee does not cover (research R3, R4, R15) |
| Issues | Referenced, commented on, and filed (NI-1 to NI-6 with their numbers) |
| Prompt checklist | One row per requirement and pass criterion of SP-004, with where it is met |
| Next decision | What the maintainer is asked to accept (research, "Decisions a maintainer should review") |

Rules: no claim of a pass without a named observation; a platform is "observed" only with a run;
no real mailbox, account, credential or personal data; no inline deferral, only issue numbers.
