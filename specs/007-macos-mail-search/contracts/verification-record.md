# Contract: the verification record

**Feature**: `specs/007-macos-mail-search` | **Deliverable**: `docs/verification/macos.md`

What the record must contain. It follows the shape of `docs/verification/approvals.md`.

## 1. Labels

| Label | Meaning |
| --- | --- |
| observed | Seen in this work: a command and its output, or a named CI run |
| documented | Stated by a named source (research.md, "Sources") |
| inferred | Concluded from sources or from the code |
| untested | Not seen by anyone |
| not observed | A native checklist row nobody has yet carried out |

Rules:

- A statement about Apple Mail, its scripting interface, or macOS consent is never `observed`
  unless a native row with a date, host and versions supports it.
- A result seen on Linux says nothing about macOS; a result on a macOS CI leg says nothing about
  Mail.
- A row that was not run says so and why.

## 2. Sections, in order

1. **Header**: date, branch, commit, who or what ran each part.
2. **Outcome**, in the first screen: "The Apple Mail provider is built and tested against a
   stand-in. **Native support for Apple Mail is unverified**: no step was run against Apple
   Mail." Then one line each for: what passed where; what the prompt's pass criterion requires
   that is missing; the next decision (research, assumption 1).
3. **Labels** (§1).
4. **Hosts**: the Linux container (OS, architecture, toolchain); the CI runners by job name; "no
   macOS host with Apple Mail".
5. **Prerequisites**: specs 002, 005, 006 present; the prepared profile missing, and what was
   done instead, in the prompt's words.
6. **What was built**: the crate, the selection flag, the tools, with paths.
7. **How Mail is reached**: the transport, the fixed script in full, the six arguments, and the
   table of what is documented, inferred and unverified about each (research R1 to R3).
8. **Commands run and their results**: every command of the quickstart's Linux part, with its
   observed output summary: test counts per binary, clippy, the MSRV check, the cross-target
   clippy for `aarch64-apple-darwin` (type-check only; say so).
9. **Row results**: one table per section of the scenario matrix (P, A, S, T, H, CL, X, F/E, D),
   each row `observed` on the Linux host or pointing at §11 for its platform.
10. **Breakages**: B1 to B12, each with the row seen to fail and the confirmation that the
    change was reverted.
11. **Per platform**: a table with one column per CI job (lint, MSRV, the six test legs,
    experiments) and rows for: clippy, tests (with the count), release build, which of T01 to
    T09, H01 to H07, X31 to X35 ran there. Filled from one named CI run after the pull request
    exists. Until then every cell says "not yet run".
12. **What the macOS legs show and do not show**: they compile and lint the macOS-only code, run
    the stand-in tests, and run the script's logic under `/usr/bin/osascript` against a
    JavaScript stand-in. They do not start, address or script Mail; they show nothing about
    Mail's dictionary, scope, consent, identifiers, dates or read state.
13. **Which executable receives the OS grant**: documented, unverified and "not observed", as
    research R2; rows N04, N05, N17.
14. **The native checklist**: contracts/native-checklist.md in full, every row "not observed".
15. **Scope and its limits**: what the provider can and cannot enforce: the fixed script; the
    breadth of the consent (N20); the 5,000-message bound; mailboxes that cannot be bound;
    identifiers per run; the deadline and the first prompt; one call at a time.
16. **Tests of earlier specs that changed**: the table of scenario-matrix.md §12 with the actual
    statements.
17. **Skipped checks**: every native row; anything else not run, with the reason.
18. **Issues**: those commented on and those opened, by number; a statement that no inline
    deferral marker remains (with the search command); #13 open.
19. **The next decision**: for the maintainer: the transport and the consent's attribution
    (NI-1, NI-2); who runs the native checklist, and on what profile.

## 3. Data rules

- Synthetic data only. No real account identifier, address, subject or host name. Account
  identifiers observed natively belong to throwaway test accounts and may be recorded.
- No output of the script runner's standard error.
- Counts and labels rather than message text, except fixture text.

## 4. Other documents

| File | Change |
| --- | --- |
| `README.md`, `AGENTS.md` | The status line: an Apple Mail adapter for `mail.search` is built and **unverified**; the fifth path dependency; the one place a program is started |
| `docs/verification/README.md` (if it lists records) | A line for `macos.md` |
| `docs/decisions/02-mail.md` | **Not edited.** Its Apple Mail coverage stays `open`, `unverified` |
| `fixtures/mail/README.md` | A paragraph on `eml/` and how it is checked |
| `CHANGELOG.md` | **Not edited** |
