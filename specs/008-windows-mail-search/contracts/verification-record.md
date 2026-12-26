# Contract: the verification record

**Feature**: `specs/008-windows-mail-search` | **Deliverable**: `docs/verification/windows.md`

What the record must contain. It follows the shape of `docs/verification/macos.md`.

## 1. Labels

| Label | Meaning |
| --- | --- |
| observed | Seen in this work: a command and its output, or a named CI run |
| documented | Stated by a named source (research.md, "Sources") |
| inferred | Concluded from sources or from the code |
| untested | Not seen by anyone |
| not observed | A native checklist row nobody has yet carried out |

Rules:

- A statement about Outlook, its object model, the Object Model Guard, new Outlook or how Windows
  PowerShell reaches COM is never `observed` unless a native row with a date, host and versions
  supports it.
- A result seen on Linux says nothing about Windows; a result on a Windows CI leg says nothing
  about Outlook.
- A row that was not run says so and why.

## 2. Sections, in order

1. **Header**: date, branch, commit, who or what ran each part.
2. **Outcome**, in the first screen: "The classic Outlook provider is built and tested against a
   stand-in. **Native support for classic Outlook is unverified**: no step was run against
   Outlook. **The served path is unsupported on Windows (issue #48), so no agent can reach
   Outlook through Sammy on any platform.**" Then one line each for: what passed where; what the
   prompt's pass criterion requires that is missing; the next decisions (research, assumptions 1
   and 2).
3. **Labels** (§1).
4. **Hosts**: the Linux container (OS, architecture, toolchain); the CI runners by job name; "no
   Windows host with Outlook".
5. **Prerequisites**: specs 002, 005, 007 and 010 present; the served path on Windows missing
   (#48); the Windows host and prepared profile missing; what was done instead, in the prompt's
   words.
6. **What was built**: the crate, the selection option, the tools, with paths.
7. **How Outlook is reached**: the transport; the fixed script in full (identical to
   outlook-provider.md §3, row PS14); the six arguments; the six environment variables; and the
   table of what is documented, inferred and unverified about each (research R1 to R3, R6).
8. **The script host**: execution policy, language mode, security software, bitness, apartment,
   window: each documented, inferred or untested, with its native row (FR-019).
9. **Commands run and their results**: every command of the quickstart's Linux part, with its
   observed output summary: test counts per binary, clippy, the MSRV check, and the cross-target
   clippy for a Windows target if the container can run it (type-check only; say so, or say it
   could not be run and why).
10. **Row results**: one table per section of the scenario matrix (P, O, PS, TR, HW, CL, X, E,
    D), each row `observed` on the Linux host or pointing at §12 for its platform.
11. **Breakages**: BW1 to BW17, each with the row seen to fail and the confirmation that the
    change was reverted.
12. **Per platform**: a table with one column per CI job (lint, MSRV, the six test legs,
    experiments) and rows for: clippy, tests (with the count), release build, which of TR01 to
    TR14, HW01 to HW08, X41 to X45 ran there. Filled from one named CI run after the pull request
    exists. Until then every cell says "not yet run".
13. **What the Windows legs show and do not show**: they compile and lint the Windows-only code,
    run the stand-in tests, test the bounded runner with system programs, and run the script's
    logic under the system's PowerShell against a PowerShell stand-in. They do not start, address
    or script Outlook; they show nothing about the object model's terms, scope, the guard,
    identifiers, dates, sender fields or read state. They show that `serve` is unsupported there.
14. **What the host reports, and the Object Model Guard**: no per-application grant; default
    behaviour without a prompt; what Allow covers; which of the script's terms is protected;
    Sammy never answers a prompt (research R9); rows NW04, NW05, NW23.
15. **The served path**: unsupported on Windows; what that means for every claim; that the
    comparison tool does not need it (research R12).
16. **The native checklist**: contracts/native-checklist.md in full, every row "not observed".
17. **Scope and its limits**: what the provider can and cannot enforce: the fixed script; the
    breadth of the object model (NW20); profile, store fingerprint and folder identifier, and
    exact comparison; the 5,000-row bound; table text cut at 255 (#18); folders that cannot be
    bound; search folders (#21); identifiers per run; the deadline; one call at a time; the fixed
    `C:\Windows`.
18. **Tests and contracts of earlier specs that changed**: the table of scenario-matrix.md §12
    with the actual statements.
19. **Release claims**: the VO rows as they now stand, and the run of
    `docs/verification/readiness.sh` that `readiness.md` cites.
20. **Skipped checks**: every native row; every HW row if the Windows legs could not run it;
    anything else not run, with the reason.
21. **Issues**: those commented on and those opened, by number; a statement that no inline
    deferral marker remains (with the search command); #14, #15 and #48 open.
22. **The next decision**: for the maintainer: the transport (NI-1); the Windows endpoint (#48);
    who runs the native checklist, and on what profile.

## 3. Data rules

- Synthetic data only. No real account, address, subject, profile or host name. Store
  fingerprints and folder identifiers observed natively belong to throwaway test stores and may
  be recorded.
- No output of the script host's standard error, except in the diagnostic print of a failed HW
  row on CI, which holds harness text only.
- Counts and labels rather than message text, except fixture text.

## 4. Other documents

| File | Change |
| --- | --- |
| `README.md` | The status note: a classic Outlook adapter for `mail.search` (`serve --outlook <profile>`) is built and **unverified**, and cannot be reached on Windows while the served path is unsupported there; the usage line; a short "Classic Outlook (unverified)" paragraph beside the Apple Mail one; the roadmap row for 08 |
| `AGENTS.md` | The same status; `crates/sammy-mail-outlook/` in the layout; six path dependencies; the two places a program is started |
| `SECURITY.md` | The host section and the unverified-adapters paragraph name Outlook: its accounts and credentials stay in Outlook; the object model has no narrower grant |
| `fixtures/mail/README.md` | One sentence: the `eml/` files are also what the Windows checklist loads |
| `docs/verification/readiness.md`, `readiness-transcript.txt` | service-selection.md §7 |
| `specs/010-release-verification/contracts/scenario-matrix.md`, `verdict-rules.md` | service-selection.md §7 |
| `release-please-config.json` | The `Cargo.lock` extra-file entry for `sammy-mail-outlook` |
| `docs/decisions/02-mail.md` | **Not edited.** Its Outlook coverage stays `open`, `unverified` |
| `CHANGELOG.md` | **Not edited** |
| `.github/workflows/ci.yml` | **Not edited** |
