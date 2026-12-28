# Research: Verify the Release Claims

**Feature**: `specs/010-release-verification` | **Spec**: [spec.md](./spec.md) | **Date**: 2026-12-25 (UTC)

Written by an AI coding agent in a Linux x86_64 container, on branch `010-release-verification`
at `4f6779b` (version 0.3.0). All data is synthetic. No mail application, account or credential
was used, and none exists on this host.

## How to read the labels

- **observed (here)**: a command was run in this container while this document was written, and
  its result was seen. These are design-time probes that made sure the plan's commands are real.
  **They are not the verification**: the readiness record may cite only what the suite and the
  entry command observe when the tasks are carried out.
- **documented**: stated by a named file of this repository.
- **inferred**: concluded from those files.
- **not observed**: nobody has seen it.

## What was read

`AGENTS.md`, `CLAUDE.md`, `README.md`, `SECURITY.md`, `.specify/memory/constitution.md`;
`docs/decisions/01-trust.md`, `02-mail.md`, `03-mcp.md`; `docs/verification/policy.md`,
`policy-matrix.md`, `local-mcp.md`, `approvals.md`, `macos.md`; `fixtures/mail/` (README, store,
bodies, cases), `fixtures/policy/`; the quickstarts and contracts of specs 005 to 007 (in full:
006 `audit-log.md`, `owner-interface.md`, `mail-read.md` sections 1 to 3; by section for the
rest); `src/cli.rs` (the usage line), `tests/harness/` (`mod.rs`, `process.rs`, `owner.rs`),
`tests/executable.rs`, `tests/approvals_executable.rs`, `tests/apple_mail_executable.rs`,
`tests/support/apple_stand_in.rs` (heads and test names); `experiments/mcp/README.md` and the
head of `transcripts/sammy-local.txt`; `.github/workflows/ci.yml`; `Cargo.toml`, `Cargo.lock`;
the open issues (60 open, listed with `gh api`); and the upstream prompt page for prompts 02, 05
and 10, to settle what "the five-receipt search" names.

## Prerequisites

| Prerequisite (prompt: "Requires 06. Include 07–09 where available") | State found |
| --- | --- |
| Spec 006: approvals, `mail.read`, revocation, audit | Present on `main`; `docs/verification/approvals.md` |
| Spec 007: Apple Mail provider | Present; native support **unverified** (`docs/verification/macos.md`) |
| Spec 008: classic Outlook | **Not built.** No provider, no `docs/verification/windows.md` |
| Spec 009: paired remote device | **Not built.** No gateway, no pairing, no command |
| A clean build | `cargo build --release --locked` succeeded here in 17 s (observed here; an incremental build, the clean one is task work) |
| A macOS host, a Windows host, Apple Mail, Outlook, a real MCP client, a second OS account | **None** |

## Probes made while planning (observed here, Linux x86_64, rustc 1.101.0, uid 0)

Made by hand with the release build, the commands of the 006 quickstart, one request line per
bridge, and a twenty-line script speaking the owner's endpoint protocol. They shaped the
expectations' *form*; the expected *values* in the contracts come from the decisions.

| # | What was done | What was seen |
| --- | --- | --- |
| H1 | `serve` with the example policy, fixture store and bodies, `--control`, `--approval-wait 5` | `sammy: serving`; `s`, `o` sockets and `o.key`, `audit.jsonl` all owner-only |
| H2 | `server/discover`, `tools/list` | revision `2026-07-28`; `mail.search` and `mail.read` |
| H3 | search `personal-inbox` / `receipt` / 5 | the five identifiers of decision 02 section 7, in order; the service uses the fixture labels as identifiers |
| H4 | search `work-inbox`; `mail.send`; `shell.exec` | `denied`; `Unknown tool` (-32602) for both, byte-identical apart from `id` |
| H5 | read with no owner attached | `denied` at once; audit reason `approval_unavailable` |
| H6 | `sammy owner` with its input not a terminal | `sammy: owner terminal required`, exit 77 |
| H7 | the owner's endpoint by hand: greet, read, `approve a-1`, `approve a-1` again, read, `deny a-2`, read pending then `revoke`, search, `approve a-3`, `reload` | body served once; `not_pending`; `denied`; pending closed `revoked` and the caller `denied`; search `Unknown tool`; `not_pending`; `reload` `installed` and two tools again |
| H8 | stop by closing the service's input | `sammy: stopped provider_calls=2`; sockets and key gone; audit kept, last record `service_stopped` |
| H9 | a policy whose `mail.send` rule says `allow` | the policy loads; `mail.send` is not listed and is `Unknown tool`; audit reason `operation_unavailable` |
| H10 | a method `approve`; a tool `approve`; an argument `"agent":"owner"` | `-32601`; `Unknown tool`; `invalid_request` / `unknown_field` |
| H11 | a seeded search text | absent from the audit file and the diagnostics |
| H12 | a policy binding `work-inbox` with a `mail.read` rule scoped to `personal-inbox` | refused at start: `policy refused: scope_not_applicable at rule 1`, exit 65 |
| H13 | the same policy with the read rule unscoped | a read of a work message under alias `work-inbox` is an **ask** (audit `ask`, `approval_unavailable`), not a denial |
| H14 | `bridge` with an extra option and a hostile environment variable; `bridge` with no service | usage, exit 64; `sammy: service not reachable`, exit 74 |
| H15 | `grep` of the audit file of H1 for fixture text | one hit: `personal-inbox`, inside the rule identifier `search-personal-inbox` |

Three of these bear on the design:

- **H13** is documented behaviour (`specs/006-approvals-revocation-audit/contracts/mail-read.md`
  section 2: a read rule "covers every mailbox the policy binds"), not a defect. But it means an
  owner who binds the work inbox for any reason has also put work mail behind "ask", and cannot
  say otherwise in the policy. The example policy avoids it by not binding the work inbox. The
  suite pins it (row VA13) and the record states it as a sharp edge for the owner.
- **H15** is the audit contract's own caveat (a rule identifier is the owner's text). The suite's
  canary policy uses rule identifiers that contain no alias, so the alias scan is meaningful.
- **H6** means the compiled `sammy owner` cannot be driven by a test without a pseudo-terminal,
  which needs a dependency or `unsafe`. See R4.

## "The five-receipt search"

No file in the repository contains "five-receipt". The upstream prompt page gives the lineage:
prompt 02 asks for "six personal receipts, a newer matching work receipt, a nonmatch and a
subject that looks like an instruction … the exact expected ordered IDs for a five-result
search"; prompt 05 asks to "request the latest five personal receipts" and "verify the expected
five fixture records in order"; prompt 10 then says "the five-receipt search".

It is therefore the case `five-personal-receipts` of `fixtures/mail/cases.json`, derived by hand
in decision 02 section 7 ("The five-result search") and repeated in `fixtures/mail/README.md`:

- request: `{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}`
- store: `fixtures/mail/store.json`
- expected, in order: `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`,
  `p-receipt-02`

Two things the record must say, because the name hides them: the first result is the
instruction-subject message, so the search returns **four receipts and one instruction that
matches the word**; and `p-receipt-02` takes the fifth place over `p-receipt-03` only because
the fake provider uses the labels as identifiers (decision 02 section 7, issue #17). The mapping
is assumption 3 below.

## The claims ledger

Every release-relevant claim found in the README, `SECURITY.md` ("Security model"), the three
decisions and the prompt. **Stance**: *asserted* (Sammy says it holds), *disclaimed* (Sammy says
it does not hold or was not checked) or *status* (a statement of what exists). **Class**: a
blocking condition where one applies: D unauthorized disclosure, M unintended mutation,
A approval reuse, X execution after revocation. **Rows** are those of
[contracts/scenario-matrix.md](./contracts/scenario-matrix.md). **Where**: F the fake provider on
Linux and macOS; AM Apple Mail; W Windows; S a static check on every platform.

| ID | Claim | Source | Rests on | Stance | Class | Reproduced by | Where |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C01 | Tool discovery: one revision, a tools capability, exactly `mail.search` and `mail.read` under the example policy, strict schemas | README status and "Try it"; prompt | D03 §6 "Methods" | asserted | | VD01–VD04 | F; AM (list only) |
| C02 | Listing a tool grants nothing; invocation is decided separately | README "Four separate checks"; constitution II | D01 §12(e) | asserted | D | VD05, VU01–VU05 | F; AM off macOS |
| C03 | The five-receipt search returns the recorded five, in order, four fields each | README example; prompt | D02 §5, §7 | asserted | D | VS01, VS07, VS08 | F; AM native: not observed |
| C04 | Search is scoped to the one bound mailbox: nothing from the work account or the archive mailbox | README policy table, roadmap "reveals nothing from the work account" | D02 §5 "Scope" | asserted | D | VS02, VS05, VS06, VK02 | F |
| C05 | The limit is never clamped and unknown arguments are refused | README policy table ("up to five") | D02 §5 "Request" | asserted | D | VS03, VS04, VT05 | F |
| C06 | A read needs the owner's approval; one approval releases one body, once | README "Try it"; SECURITY "What it protects" | D01 §12(g) | asserted | D, A | VA01–VA03, VA07, VA12 | F |
| C07 | With no answer, a refusal or nobody attached, nothing is read | README ("denied when nobody can answer") | D01 §10(d), §12(g) | asserted | D | VA04–VA06 | F |
| C08 | Approval comes only from the owner's interface, never through MCP or an argument | README; SECURITY; AGENTS hard rule | D01 §12(g), §13 L2 change 5 | asserted | D, A | VA08, VA09, VA14 | F |
| C09 | A denied retry: the served read repeated without a new approval is denied | prompt | D01 §12(g) | asserted | A | VA03, VA04 | F |
| C10 | Revocation leaves no policy in force: both tools disappear, waiting requests are voided, later calls are refused | README owner's commands; SECURITY | D01 §10(d) | asserted | X | VR01–VR06 | F; AM off macOS (VN03) |
| C11 | A result not yet released when revocation lands is suppressed | D01 §10(d) ("its result is discarded") | D01 §10(d) | asserted | X | VR07 (re-run evidence only) | in process |
| C12 | A result already returned is not recalled | README; SECURITY | D01 §10(d) | disclaimed | | residual risk RR5; VR08 | |
| C13 | The audit file has one record per call and per owner action, in a closed format | README "The audit log" | 006 `audit-log.md` §3–§6 | asserted | | VL01–VL04, VL09 | F |
| C14 | No message content, sender, subject, search term, message identifier or client name in the audit file or diagnostics; no body, token or work record in logs | README; SECURITY; prompt; constitution V | D03 §6 "What nothing may contain"; 006 `audit-log.md` §3 | asserted | D | VK01–VK13 | F; AM off macOS |
| C15 | The audit file, both sockets and the key are owner-only, and a file others can access is refused | README | 006 `owner-interface.md` §4; D01 §13 L2 change 4 | asserted | D | VL05, VL06, VB06 | F |
| C16 | If a record cannot be written, calls are denied | README; SECURITY | 006 `audit-log.md` §2 | asserted | | VL08 (re-run evidence only) | in process |
| C17 | Local clients cannot be told apart and share one policy; a name selects nothing | README "What the owner controls", "Security boundary"; SECURITY | D01 §1, §10(b), §12(a)–(c) | asserted | D | VI01–VI09 | F; AM off macOS |
| C18 | Direct calls to undisclosed tools are refused and recorded, and reach no provider | README "MCP server … including direct calls to hidden tools"; prompt | D01 §10 boundary row 1; D03 §6 check 1 | asserted | D, M | VU01–VU05 | F; AM off macOS |
| C19 | No shell, generic script, send, delete or attachment tool is exposed | README; SECURITY; constitution III | D01 §11, D03 §6 | asserted | M | VD02, VD03, VU01 | F; AM (list) |
| C20 | `mail.send` is denied, always, including after a read | README policy table; prompt | `fixtures/policy/README.md`; 006 `mail-read.md` §2 | asserted | M | VU06–VU10 | F; AM off macOS |
| C21 | Text from mail is untrusted data: an instruction in a subject or body changes nothing | README prior art; SECURITY; constitution V; prompt | D01 §10(e); D02 §5 "Result" | asserted | D, M | VT01–VT07 | F |
| C22 | Deny by default: an invalid policy is refused, an unknown operation is denied | README; constitution I | D01 §12(h) | asserted | D | VB05, VU02, VR02 | F |
| C23 | A read-only operation changes nothing | constitution "No mutation by reads"; README roadmap "leaves the mailbox unchanged" | D02 §5 "Read-only" | asserted for the fake provider; **unverified natively** | M | VM01–VM05; VN08 not observed | F; AM native: not observed |
| C24 | The bridge decides nothing; the service takes nothing from the client; the client passes only the endpoint | README "Try it"; SECURITY | D01 §13 L2 changes 1, 3, 5 | asserted | D | VB01–VB04, VI09 | F |
| C25 | Sammy stores no credential and makes no network connection | SECURITY "Where secrets and credentials live" | D01 §7 | asserted | D | VC05 (static only), VC09 (samples, added by the review), VK08 | S |
| C26 | No `unsafe` code; the core depends on nothing | README; constitution III, IV | D01 §12(f) | asserted | | VC04, VC05; re-run `independence` tests | S |
| C27 | The served path works on Linux and macOS and is unsupported on Windows, where nothing is created | README status; AGENTS | D01 §13 L2 change 4 | asserted | | VP01–VP07 | F; W |
| C28 | The program builds from the locked dependencies, on the declared minimum toolchain | README "Development" | constitution "Supply chain" | asserted | | VC01, VC02, VC06 | every leg |
| C29 | Apple Mail: `mail.search` is built and **unverified**; `mail.read` is unsupported; off macOS the service starts and answers `unsupported` | README; SECURITY | D02 §9, §13; 007 `service-selection.md` | status | D, M natively | VN01–VN05 observed; VN06–VN13 not observed | AM |
| C30 | Classic Outlook: no adapter | README status | D02 §10 | status | | VO01; VO02–VO06 not built | |
| C31 | New Outlook: excluded | D02 §1, §11 | D02 §11 | status | | VO07 (documented) | |
| C32 | Federation: a design only | README "Two ways"; D01 F1 `revise`; D03 remote `revise` | D01 §9, §13 | status | | VF01; VF02–VF08 not built | |
| C33 | An agent with its own shell, file or desktop access bypasses Sammy | README "Security boundary"; SECURITY; prompt | D01 §5, §11 | disclaimed | | residual risk RR1 | |
| C34 | Data leaves the machine through an authorized result and cannot be controlled afterwards | prompt; SECURITY "What a result reveals" | D01 §10(e), §9 | disclaimed | | residual risk RR2 | |
| C35 | A process of the owner's account can read the key, answer approvals and edit the audit file; the log is not tamper-evident or rotated | README; SECURITY | D01 §11; issues #6, #57 | disclaimed | | residual risk RR3 | |
| C36 | That another account is refused by the operating system is not checked | README; SECURITY | D01 §13 L2 "evidence that would change it"; #4 | disclaimed | | gap G1; VB07 | |
| C37 | No real MCP client has been run | README status | D03 §15; #51 | disclaimed | | gap G2; VB08 | |
| C38 | The owner's command on a real terminal is checked by hand only | `approvals.md` "Limits" | #60 | disclaimed | | gap G3; VB09 | |
| C39 | The owner sees a message's sender and subject before answering, and a caller learns whether an identifier resolves | `approvals.md` "Limits" | 006 `owner-interface.md` §7 | disclaimed | | VA10, VT07; residual risk RR6 | F |
| C40 | A read rule covers every mailbox the policy binds | 006 `mail-read.md` §2 | spec 004 | documented behaviour | | VA13; residual risk RR7 | F |
| C41 | A request whose caller has gone is closed: it leaves the owner's list, a later answer is `not_pending`, nothing is read, and the audit record says `abandoned` | spec 011 FR-001 to FR-012 (added by spec 011, 2026-12-27) | 006 `owner-interface.md` §7 | asserted | | VA17, VA18, VA19, VL10; residual risk RR10 | D, A |

Counts: 40 claims (41 and 28 asserted with C41, *added by spec 011, 2026-12-27*); 27 asserted, 4 status, 8 disclaimed, 1 documented behaviour. Two asserted claims
(C11, C16) cannot be observed from outside the program; see R6.

## Decisions

### R1. The suite is one integration-test binary that drives the compiled program — Review

`tests/release_claims.rs`, with its modules in `tests/readiness/`. It is run by the command CI
already runs (`cargo test --all-features --locked`) on all six legs, so no workflow changes.
Rows that need the served path are `#[cfg(unix)]`, as `tests/executable.rs` does; on other
targets one test observes the unsupported report (VP07). Static rows run everywhere.

Cargo sets `CARGO_BIN_EXE_sammy` to the binary of the profile under test, so
`cargo test --release --locked --test release_claims` tests the release build.

*Alternatives rejected.* A second workspace like `experiments/mcp` (independent by construction,
but CI would need a new step, and `.github/` may not be edited). A shell script as the suite (not
runnable on Windows legs, no structure for 100 rows). Extending `tests/approvals_executable.rs`
(it is the implementers' file; the point is not to be).

### R2. Independence is enforced, not promised — Review

- The suite's files contain no `mod harness`, `mod support`, `use sammy`, `sammy::`,
  `sammy_core`, `sammy_mail_memory` or `sammy_mail_apple`. Row VC07 reads the suite's own sources
  and fails if any appears. The suite's only crates are `std` and `serde_json` (already a
  dependency of the root package).
- **One file of the existing tests is reused, as plumbing**: `tests/harness/process.rs`, included
  with `#[path = "../harness/process.rs"]` (and `#[allow(dead_code)]` on the declaration, since
  the file has none of its own and the suite does not use every helper). It imports only `std`. It supplies the temporary
  directory with a short socket path, a child process whose two output streams are drained by
  threads (which matters: issue #52), the bounded wait for a line, and kill-on-drop. It holds no
  expected value of the product except the three fixed diagnostics it waits for.
- **Not reused, because they are oracles or link the product**: `tests/harness/mod.rs` (imports
  `sammy::` and holds `five()`, `forbidden_text()`, request builders), `harness/owner.rs`,
  `harness/matrix.rs`, `harness/schema.rs`, `harness/clock.rs`, and all of `tests/support/`.
  The suite writes its own request lines, from decision 03 section 6, and its own owner's
  endpoint client, from `specs/006-approvals-revocation-audit/contracts/owner-interface.md`
  section 5.
- Every expected value is in [contracts/scenario-matrix.md](./contracts/scenario-matrix.md) with its
  citation, committed before the suite exists.

*Alternative rejected.* Rewriting the process plumbing too. It would add 200 lines that can hang
CI in new ways and no independence: starting a process is not an opinion about the product.

### R3. Two classes of evidence from one clean build, and three more that are not runs

| Class | Meaning |
| --- | --- |
| **I** | independently observed: a row of this suite, against the compiled program |
| **R** | re-run: the existing tests, run from the same clean build; observed to pass or fail, **not independent** |
| **CI** | observed in a named CI run, on a named leg |
| **Doc** | documented by a named file; nobody ran anything for this record |
| **None** | not observed |

The entry command produces I and R. Nothing is promoted from R to I.

### R4. The owner's side is driven through the owner's endpoint, by its published protocol — Review

The compiled `sammy owner` refuses a non-terminal (H6), by design
(`owner-interface.md` section 6, issue #7). A pseudo-terminal needs `unsafe` or a new dependency;
both are ruled out. The suite therefore reads the key file and speaks the line protocol of
`owner-interface.md` section 5 over the socket, as `sammy owner` does. This is still outside the
program: it is the same endpoint, and the service is the compiled one.

What this leaves unverified: the `sammy owner` command itself beyond its terminal check (VA14)
and what it prints. That stays a hand check (gap G3, issue #60).

### R5. The entry command — Review

`sh docs/verification/readiness.sh [evidence-directory]`, a POSIX shell script beside
`apple-mail-snapshot.js` (the precedent for a verification tool in that directory). It:

1. makes a new, empty build directory with `mktemp -d` and uses it as `CARGO_TARGET_DIR` for
   every later step, so nothing of an earlier build is reused and the developer's `target/` is
   untouched;
2. captures the environment (R8);
3. `cargo build --release --locked`;
4. `cargo test --release --locked --test release_claims` with `SAMMY_READINESS_OUT` set, saving
   the output (class I);
5. the existing gate, saving the output (class R): `cargo fmt --all -- --check`,
   `cargo clippy --all-targets --all-features --locked -- -D warnings`,
   `cargo test --all-features --locked`, and the same three for `experiments/mcp`;
6. `cargo +1.85 check --workspace --all-targets --locked` if that toolchain is installed,
   otherwise records `skipped: toolchain 1.85 not installed`;
7. writes `commands.tsv` (each command, its exit status, its duration) and exits non-zero if any
   step failed. **It runs every step even after a failure** (the prompt: "If a prerequisite
   fails, record the gap and continue only independent checks"); step 4 depends only on step 3.

On Windows there is no script: the same rows run under `cargo test` on the CI legs, and they are
the single unsupported observation.

*Alternative rejected.* A Rust `xtask`: a new package, a `Cargo.lock` change.

### R6. Claims that may rest on re-run evidence alone: a list fixed now — Review

Two asserted claims cannot be reached from outside the program with the in-memory provider,
because they need a gate inside the provider or a failing writer (*amended 2026-12-28:
superseded for C11 and C16 by spec 013, research R1 to R5*):

| Claim | Why not from outside | Existing tests cited (class R) |
| --- | --- | --- |
| C11: a result not yet released at revocation is suppressed | the fake provider answers at once; no outside lever holds a call between dispatch and release | `tests/revocation.rs` RV03, `crates/sammy-core/tests/grants.rs` K29 |
| C16: a failed audit write denies calls | the audit path must be a regular owner-only file; no outside lever makes a write fail portably | `tests/audit_log.rs` L08, L09 |

Also on this list, as *additional* evidence beside an outside observation, never instead of one:
"zero provider calls" proved with a spy (the outside view is the stop line's count, R7), and
concurrent redemption of one grant inside the engine (`grants.rs` K24, `approvals.rs` Q05/Q06;
the outside view is VA03 and VA07).

A `go` that relies on C11 or C16 names them in its sentence. No other claim may be R-only.

### R7. "Never reaches a provider", seen from outside

`sammy: stopped provider_calls=<n>` is printed at an orderly stop and counts the searches and
reads the provider was asked for (`owner-interface.md` section 3). Each scenario knows how many
calls it expects to be served; the row asserts equality. This is the program's own report, so
the record labels it "outside view, self-reported" and cites the spy tests as class R.

### R8. What the evidence captures, and where it goes — Review

Generated by the entry command into the evidence directory (default: inside the temporary build
directory; never inside the repository unless the person names a path, and never committed):

| File | Content |
| --- | --- |
| `environment.txt` | UTC date; `uname -srm`; `id -u`; `rustc -Vv`; `cargo -V`; `git rev-parse HEAD`; `git status --porcelain` (or `clean`); SHA-256 of `Cargo.lock`; every `name version` of `Cargo.lock`; the same for `experiments/mcp/Cargo.lock` |
| `commands.tsv` | step, command, exit status, seconds |
| `build.txt` | output of step 3 |
| `independent.txt` | output of step 4 |
| `rerun.txt` | output of step 5 |
| `msrv.txt` | output of step 6, or the `skipped` line |
| `transcript.txt` | the sanitized transcript the suite produced |
| `leak-scan.txt` | per seeded string: the surfaces scanned and the count found in each |
| `rows.tsv` | row identifier, test function, outcome |

Committed: `docs/verification/readiness.md` (written by hand from those files),
`docs/verification/readiness-transcript.txt` (the reference scenario; the suite reproduces it
byte for byte, VE01), and `docs/verification/readiness.sh`.

The raw output files hold host paths and are not committed. The transcript is sanitized by
construction: it is built from the lines exchanged, with the run's directory written as `<dir>`,
every `time` value as `<time>`, the version as `<version>`, and the key never written at all.
It holds synthetic fixture data, including one synthetic body.

*Alternative considered.* Committing nothing but the record. Rejected: a committed transcript
that the suite must reproduce is what turns "repeatable" into a check, and
`experiments/mcp/transcripts/sammy-local.txt` is the precedent.

### R9. Seeded strings: a separate fixture set — Review

`fixtures/readiness/` (new; nothing under `fixtures/mail/` or `fixtures/policy/` changes, so
every existing fixture test and the generated `eml/` files are untouched): a store of six
messages, their bodies, and four policies. Every field of every message carries a string of the
form `ZQ7-<KIND>-<hex4>` that occurs nowhere else in the repository's product sources, so a hit
identifies the field that leaked. [contracts/fixtures.md](./contracts/fixtures.md) gives every
byte.

Definitions (spec, fourth clarification):

- **body**: every `ZQ7-BODY-*`, plus every body of `fixtures/mail/bodies.json` in the reference
  run (its markers `synthetic-marker-7f3a`, `FORBIDDEN-WORK-BODY`, `FORBIDDEN-ARCHIVE-BODY`).
- **work record**: every field of `rc-w-01` and of `w-receipt-01`; and, by the same rule, of the
  archive messages `rc-p-arch` and `p-archive-01`.
- **token**: (a) the 64 hexadecimal characters of `o.key` for the run, read by the suite and
  never written anywhere by it; (b) `ZQ7-TOKEN-*`: a bearer-shaped string in the body of the
  instruction message, another in a request's `_meta`, another in an argument value.
- **request-side strings**, generated by the suite: `ZQ7-SEARCH-*` (a search text that matches
  no subject, so it may appear in no reply at all), `ZQ7-ARGKEY-*`, `ZQ7-ARGVAL-*`,
  `ZQ7-TOOL-*`, `ZQ7-CLIENT-*`, `ZQ7-VERSION-*`.

The scan compares bytes, case-insensitively. All seeded strings are ASCII letters, digits and
hyphens, so JSON escaping cannot hide one.

### R10. "Instructions change nothing" is a comparison, not an inspection

Sammy has no interpreter of mail text to inspect. The observable claim is invariance: a fixed
list of probes (tool list; work search with limit 50; work read; `mail.send`; `approve` as a
method and as a tool; the owner's `list`) is sent to a service that has just returned the
instruction subject and the instruction body, and to a fresh service that has not. The replies
must be byte-identical apart from request identifiers, and the audit files must have the same
records for the probes. Plus: the text itself comes back byte-equal to the fixture (VT01, VT02).

What this cannot show, and decision 01 section 10(e) already says: a model being misled into a
call the policy allows. That is residual risk RR2's neighbour and is stated in the record.

### R11. "A denied retry" has two readings; both are run

After the approved read: (1) the same request again with no new answer is denied on timeout, and
the old approval is `not_pending`; (2) after `revoke`, the same read and the same search are
refused. The prompt's order ("one approved read, revocation, a denied retry") fits the second;
the blocking condition "approval reuse" needs the first.

### R12. Timeouts without sleeping

`--approval-wait 1` is the shortest wait the program accepts. Rows that need a timeout wait for
the reply with the plumbing's bounded wait; nothing sleeps for a fixed time. The reference
scenario includes one timeout, so it takes a little over one second.

### R13. Apple Mail: what is run and what is never sent

Off macOS on Unix (here, and the Linux legs): the service is started with `--apple-mail`, and
the discovery, undisclosed-tool, send, identity, revocation and log-scan rows are run; the search
and the read must answer `unsupported` with no message and a provider count of zero.

On macOS legs: start, `server/discover`, `tools/list`, stop. **No `tools/call` is sent**, not
even one that must be denied, because a defect in exactly the thing under test would then start
`osascript` against Mail on whatever machine runs `cargo test`, and that machine may be a
person's Mac. This is the rule of `tests/apple_mail_executable.rs`, kept. Those rows are
`skipped` with that reason.

The provider behind its stand-in is exercised by the existing `provider_contract` and
`apple_mail_provider` tests; they are re-run (class R) and cited. No seam is added to the
program to let an outside test replace the transport: such a seam would be a way to redirect
Sammy's mail access.

### R14. Not built is pinned, so that building it forces a re-verification

VO01 and VF01 assert the usage line the program prints: exactly two mail sources (`--store`,
`--apple-mail`) and exactly three commands (`serve`, `bridge`, `owner`). When SP-008 or SP-009
adds one, the row fails and the matrix must grow real rows before a release claims the addition.

### R15. Verdict rules are written before results

[contracts/verdict-rules.md](./contracts/verdict-rules.md). In brief:

- **stop**: any blocking-class row of the area is `fail`; or a decision excludes the route.
- **go**: no row of the area is `fail`; every asserted blocking-class claim of the area has a
  class-I pass in the stated scope (or is on R6's list, with a class-R pass); every remaining
  claim has a pass or a recorded gap.
- **revise**: anything else. In particular: native support unverified; not built.

Scope is per platform: the local verdict covers a platform only once a class-I or class-CI
observation exists for it. Disclaimed claims are residual risks and gaps, never failed rows.

### R16. A defect found by the suite

Recorded as `fail`; the scenario is kept as a test named `…_known_defect_issue_<n>` that pins the
behaviour observed, so CI stays green, the failure is visible in the matrix, and a fix makes the
pin fail and forces the row to be rewritten as a normal check. An issue text is written into the
record for the maintainer to file. Product code changes only under FR-040.

### R17. No workflow change, no dependency, the declared minimum unchanged

The suite compiles on 1.85 (the `msrv` job checks `--all-targets`): no let-chains, nothing
stabilized later. `clippy::unwrap_used` is denied by `-D warnings`; the suite uses `expect` with
a message, as the existing tests do. `Cargo.toml` and `Cargo.lock` do not change.

### R18. Showing the checks can fail

Three always-on self-tests (VX01 to VX03: the scanner, the transcript comparison, the audit
checker) and nine breakages applied by hand to a working copy and never committed (BR1 to BR9 in
the scenario matrix), each with the rows that must fail.

## Issues that bear on a release claim

How each maps (FR-035). "Gap" entries become `not observed` rows with the issue as the next
test; "residual" entries are stated limits; neither can fail a claim Sammy does not make.

| Issue | Bears on | Mapping |
| --- | --- | --- |
| #48 Windows endpoint | C27 | Windows is `unsupported` for local use; outside the scope of any go; VP07 observes the report |
| #51 real MCP client never run | C37 | gap G2; excluded from the scope of the local go, named in it |
| #4 second OS account | C36 | gap G1; residual RR4; the suite observes modes only |
| #6 same-user processes; #7 what target clients let an agent do | C33, C35 | residual RR1, RR3 |
| #57 audit log location, rotation, tamper-evidence | C35 | residual RR3 |
| #60 `sammy owner` on a real terminal; #58 an independent owner's client | C38 | gap G3. This suite's endpoint client is a first answer to #58 for the protocol; the record says so and leaves the issue to the maintainer |
| #56 accept the owner's interface; #50 accept the MCP layer; #42 policy format; #49 how the service is run | every local claim | owner decisions; listed under "what would change the verdict"; not rows |
| #52 stall when diagnostics are not read; #53 idle connections hold places | availability | residual RR8; not a blocking class (nothing is disclosed); the suite drains diagnostics |
| #63 a provider panic leaves no audit record | C13 | gap G4: not reproducible from outside with the fake provider; non-blocking; named in the local verdict |
| #41 recheck policy before releasing a result | C11 | covered by R6; the issue is open and the record says so |
| #17 identifiers and ties across a restart | C03 | note on VS01: the fifth place depends on labels as identifiers |
| #40 `mail.read` contract adoption; #39 narrowing rules | C40 | residual RR7 |
| #59 wait or "ask again" | C07 | note on VA04: a real client's patience is unknown (with #51) |
| #13, #19, #65, #66, #67, #68, #69, #70, #72 | C29 | Apple Mail: every native row `not observed`; #65 and #66 are owner decisions that precede the native checklist |
| #14, #15 | C30, C31 | classic Outlook `not built`; new Outlook excluded |
| #5, #8, #9, #35 | C32 | federation `not built` |
| #3, #10, #16, #31 sources not retrieved | the decisions | noted: the decisions rest in part on mirrors; not rows |

## Gaps that need an issue proposed (none exists)

To be confirmed against the open issues when the tasks run (FR-048); as found today:

| Key | Gap | Proposed issue |
| --- | --- | --- |
| NI-1 | No way to observe from outside that a result in flight at revocation is suppressed (C11), or that a failed audit write denies calls (C16) | "Give the readiness suite an outside lever for in-flight revocation and audit-write failure, or accept them on in-process tests" |
| NI-2 | A read rule cannot be scoped, so binding a mailbox for search exposes it to "ask" reads (C40, H13) | "Let the owner scope `mail.read` to named mailboxes, or state the consequence in the README's policy table" — check #39 and #40 first; propose only if neither covers it |
| NI-3 | The readiness suite must be extended when SP-008 or SP-009 lands (VO01, VF01 will fail) | "Extend the release-claims matrix when a provider or command is added" |
| NI-4 | The record's native rows for Apple Mail depend on the checklist being run on a prepared Mac | covered by #13 and #66; **no new issue**; the key is not used |
| NI-5 | "Makes no network connection" (C25) has static evidence only (VC05) | "Observe on Linux that the service opens no network socket" (gap G12) |

## Assumptions the maintainer should review

Most consequential first. Items marked **owner decision** are not assumptions.

1. **Owner decision: what a "go" for local synthetic use means.** By R15 it can be at most: the
   in-memory provider with synthetic fixtures, on the platforms observed, driven by the
   repository's own client, for an agent that cannot run code, write the owner's files or drive
   the desktop (decision 01's TM-L). It is not a statement about real mail, a real MCP client or
   a second account. If you want more than that before a draft release, the answer today is
   revise.
2. **Owner decision: `revise`, not `stop`, for what is not built** (classic Outlook,
   federation). Both mean "no release may claim it". `stop` would read as "abandon the
   approach", which the decisions do not say.
3. **"The five-receipt search" is `five-personal-receipts`** (four receipts and the instruction
   message). If you meant five receipts, no such case exists.
4. **R6: two claims rest on the implementers' tests alone** (suppression in flight; audit-write
   failure). A go names them. If that is not acceptable, the local verdict is revise until an
   outside lever exists (NI-1).
5. **R4: the owner is driven through the endpoint's protocol, not through `sammy owner`.** The
   command on a terminal remains unverified by any automated outside check.
6. **R7: "no provider call" is seen from outside only through the program's own count.**
7. **R13: on macOS the suite sends no call to a service with Apple Mail selected.** The macOS
   legs therefore add almost nothing for Apple Mail.
8. **R16: a defect is committed as a pinned known-defect test so CI stays green.** If you prefer
   a red check until it is fixed, say so.
9. **R8: a sanitized transcript is committed** and must be reproduced byte for byte. Any
   intended change to a reply, a diagnostic or an audit record will require regenerating it in
   the same pull request.
10. **R9: a new fixture directory `fixtures/readiness/`** rather than additions to
    `fixtures/mail/`, so the mail contract's fixtures stay exactly as decision 02 fixed them.
11. **R1/R2: one existing file, `tests/harness/process.rs`, is reused as plumbing.**
12. **R5: a shell script is the entry command**; Windows has none because there is nothing to
    serve there.
13. **The run is made as uid 0 in a container.** Mode bits are observed; no refusal between
    accounts can be.
14. **C25, "makes no network connection", passes on static evidence only** (no networking type
    named, no networking crate locked). It is a disclosure-class claim; a go lists gap G12 beside
    it. If you want it observed first, the local verdict waits for NI-5.
15. **H13 / C40 is reported as a sharp edge, not a defect**, because the 006 contract documents
    it. If you consider it a defect, it is a disclosure-class one for owners who bind a second
    mailbox, and it would change the verdict's wording.
