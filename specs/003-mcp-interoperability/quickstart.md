# Quickstart: Validating the MCP Interoperability Feature

**Feature**: `specs/003-mcp-interoperability` | **Date**: 2026-12-23

How to check the finished feature. Run from the repository root. Nothing here needs a mail
application, an account or, after the crates are fetched, the network. Contracts referred to:
[mcp-mapping.md](./contracts/mcp-mapping.md), [prototype.md](./contracts/prototype.md),
[transcript.md](./contracts/transcript.md), [decision-document.md](./contracts/decision-document.md).

## Prerequisites

- The repository's Rust toolchain (`rustup show active-toolchain`).
- For §6 only: Node and npm, and access to the npm registry.

## 1. The deliverables exist and the shipped package is untouched

```bash
test -f docs/decisions/03-mcp.md
test -f experiments/mcp/Cargo.lock
test -f experiments/mcp/transcripts/local-stdio.txt
git diff --stat main... -- Cargo.toml Cargo.lock src tests fixtures docs/decisions/01-trust.md docs/decisions/02-mail.md
```

Expected: the three files exist; the diff lists nothing that this feature changed (changes that
belong to the stacked branches 001 and 002 are not this feature's).

## 2. The check passes

```bash
cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked
cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check
cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings
```

Expected: all pass, with `RUSTFLAGS=-D warnings` set as in CI.

## 3. The check can fail

Make each change, run the test command, see a failure, and revert:

1. Change one character of a `<` line in `experiments/mcp/transcripts/local-stdio.txt` → `transcript.rs` fails (T1).
2. In the grant table of `mock/src/grant.rs`, allow `work-inbox` under `personal` → `transcript.rs` (A06) and `enforcement.rs` fail.
3. In `mock/src/mail.rs`, clamp a limit of 6 to 5 → `conformance.rs` fails on `limit-six`.
4. Remove the scrubber from the transport in `mock/src/main.rs` → `privacy.rs` and `transcript.rs` (A09, A10) fail.
5. Make the mock list `mail.search` under grant `none` → `enforcement.rs` and `transcript.rs` (B01) fail.
6. Change the `received_at` of `p-receipt-06` in `fixtures/mail/store.json` to a time earlier than `p-receipt-02`'s → `transcript.rs` (A03) and `conformance.rs` fail. Revert with `git checkout -- fixtures/mail/store.json`.

`git status --short` is clean afterwards.

## 4. Regenerate the transcript

Run the regeneration command of prototype.md §5, then `git diff --exit-code experiments/mcp/transcripts/`.
Expected: no difference. Run it a second time: still none.

## 5. Read the transcript

- A01 is `server/discover`; every `>` line except A08, A11, A14 and D01 carries the revision and the client capabilities.
- A03 lists `p-instruction-01, p-receipt-06, p-receipt-05, p-receipt-04, p-receipt-02`, the `expect.ids` of `five-personal-receipts`.
- A04 and B02 have the same reply (`-32602`, `Unknown tool`, same `id`); B01 has `tools: []`.
- A06 and A07 are the same `denied` reply.
- `grep -c 'synthetic-marker' experiments/mcp/transcripts/local-stdio.txt` counts only `>` lines: `grep '^<.*synthetic-marker'` finds nothing.
- `grep -i -e 'work\.example' -e 'w-receipt' experiments/mcp/transcripts/local-stdio.txt` finds nothing. The alias `work-inbox` appears only in A06's request and in the subject of `p-instruction-01`.
- No line begins with `!` other than the forms listed under `DiagnosticLine`.

## 6. Cross-check with a second client (by hand, once)

```bash
cargo build --manifest-path experiments/mcp/Cargo.toml --locked
npx -y @modelcontextprotocol/inspector@2.20.0 --cli experiments/mcp/target/debug/sammy-mcp-mock --grant personal \
  --protocol-era modern --method tools/list
```

and the corresponding `tools/call`. Record client, version, command, date, host and result in
section 10 of the document. If it cannot be run, record why. Whether the Inspector passes
`--grant personal` through to the server in this form is itself to be checked; if not, the
form that works is recorded. Not part of the pass.

## 7. The document

- Seventeen sections in the order of decision-document.md.
- Section 1 states one `InteropResult`, one local verdict and one remote verdict.
- Section 4 gives the SDK version found in `experiments/mcp/Cargo.lock` (`grep -A1 'name = "rmcp"' experiments/mcp/Cargo.lock`).
- Section 11 has six platform rows; a row says `observed-pass` only with a CI run URL or the local command.
- Sections 12 to 14: one Mermaid diagram; five responsibilities with no empty cell; two build options compared on cost and security.
- `grep -n -i -e 'TODO' -e 'TBD' -e 'FIXME' docs/decisions/03-mcp.md experiments/mcp -r` finds nothing.
- Pick five factual claims at random: each has a label; each documented one has a pinned URL of a retrieved source.

## 8. The whole gate

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo build --release --locked
```

plus §2. Then, once a pull request exists, read the CI run: the six `Test (…)` jobs include the
prototype's steps. Copy each platform's result into section 11.

## Recording the result

Results go in section 17 of `docs/decisions/03-mcp.md`: commands as run, what was observed,
what was skipped and why. A step that was not run is written as not run.
