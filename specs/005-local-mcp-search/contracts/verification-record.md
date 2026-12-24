# Contract: the verification record

**Feature**: `specs/005-local-mcp-search` | **Spec**: [../spec.md](../spec.md) FR-040 to FR-044 | **Research**: R22

Two files are committed by the implementation.

## 1. `experiments/mcp/transcripts/sammy-local.txt`

Written by the probe's `sammy-local` scenario, never by hand. Format 1 of the experiment's
transcripts, with a header that says: which scenario wrote it; that the service was started
separately with the example owner policy and the fixture store; that `<version>` stands for the
server's version, which the probe checked against the value it was told; and how to capture it
again. It contains synthetic values only, no path and no time. LF line endings and a final
newline. `experiments/mcp/probe/tests/sammy_local.rs` reproduces it byte for byte.

## 2. `docs/verification/local-mcp.md`

| Section | Content |
| --- | --- |
| Outcome | One paragraph against the prompt's pass condition, **per platform group**: where the allowed and denied calls were reproduced with the documented commands; where Sammy reports unsupported; where nothing was observed. Each claim carries its label |
| Labels | observed (command and platform, or CI run), documented, inferred, untested |
| Prerequisites | The table of research.md with the status found at implementation, and gaps |
| Changed files | Every file added or changed, grouped |
| Commands run | Each command, where it ran, its actual result (exit status, test counts) |
| Platforms | Six rows. For each: the gate; the served path (`observed` with the run named, `unsupported` with the observed report named, or `not observed`); the independent client's run |
| Minimum toolchain | Whether 1.85 was run locally, what the `msrv` CI job ran, and that the declared minimum did not change |
| The allowed search | The policy text, the rule and revision that allowed it, the request, the five identifiers returned in order, the four fields |
| The denied calls | One row per case the prompt names, and the hidden-tool case: request, reply, scenario-matrix row, provider calls observed in process, and the executable's reported count |
| Zero unauthorized provider calls | The in-process count (asserted, a spy) and the executable's `provider_calls` (reported, compared with served calls), stated as two different kinds of evidence |
| Work data and bodies | What was searched for, in which outputs, and the result |
| Unchanged state | The store comparison and the fixture files' bytes |
| The identity boundary | What `serve` and `bridge` each take and do; what the endpoint check verifies; what it does not (a second account refused: untested) |
| Checks shown able to fail | The breakage table of quickstart.md §6 with the observed failing test for each |
| Dependencies | Every package added to any manifest or lock file: version, licence, declared toolchain, why. Expected: one path package, none from a registry |
| Decision 03 | Its local recommendation and CR-1 to CR-6: confirmed, extended or differs, with the reason; findings F1 to F6 of research.md |
| Open questions touched | One row per issue of FR-040: settled here, settled differently, or left open |
| Skipped checks | Each with its reason |
| Limits | What this does not show: no real MCP client was run; no second account; no rate limit; an "ask" cannot be approved; a killed service leaves its socket; Windows |
| Issues | Referenced, commented on, and filed (NI-1 to NI-5 replaced by their numbers) |
| Prompt checklist | One row per requirement and pass criterion of SP-005, with the file or test that meets it and its label |
| Next decision | The items of research.md "Assumptions the maintainer should review" |

Rules:

- No claim of a pass without a named observation. A platform is "observed" only with a CI run or
  a local command named; "unsupported" only where the unsupported report itself was observed.
- Where the served path is unsupported, the outcome paragraph says the prompt's pass condition
  is **not met** on that platform. It is never folded into an overall "pass".
- Observed, documented and untested results are reported separately.
- Synthetic data only: no real mailbox, account, credential or personal data; no path of the
  machine the commands ran on.
- No inline deferral; only issue numbers.
- `CHANGELOG.md` is not edited and is not listed as changed.
