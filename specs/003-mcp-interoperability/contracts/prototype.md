# Contract: The Prototype under `experiments/mcp/`

**Feature**: `specs/003-mcp-interoperability` | **Date**: 2026-12-23

What the prototype consists of, what it may depend on, how it is launched, what it prints, which
tests it has and how CI runs them. The mapping is in [mcp-mapping.md](./mcp-mapping.md), the
transcript in [transcript.md](./transcript.md).

## 1. Layout and manifests

A Cargo workspace of its own, `experiments/mcp/Cargo.toml`, with members `mock` and `probe`,
`resolver = "3"`, its own committed `Cargo.lock`, and no reference to or from the root package.

| Setting | Value |
| --- | --- |
| Packages | `sammy-mcp-mock` (binaries `sammy-mcp-mock` and `sdk_echo`), `sammy-mcp-probe` (library and binary `sammy-mcp-probe`) |
| `edition`, `rust-version`, `license`, `publish` | `2024`, `1.89`, `AGPL-3.0-only`, `false` |
| Lints (workspace) | `unsafe_code = "forbid"`; clippy `all` warn; `unwrap_used` warn — the same as the root package |
| `mock` dependencies | `rmcp = { version = "=3.17.0", default-features = false, features = ["server", "transport-io"] }`; `tokio = { version = "1", features = ["rt", "macros", "io-std"] }`; `serde_json = "1"` |
| `mock` development dependencies | `sammy-mcp-probe` by path |
| `probe` dependencies | `serde_json = "1"` and nothing else, in any section |

Rules:

- No other dependency is added. If one seems necessary, the need is recorded as a finding first.
- Inside `mock`, only `main.rs`, `server.rs`, `scrub.rs` and `bin/sdk_echo.rs` may name the SDK. `grant.rs`, `mail.rs`, `schema.rs` (which returns `serde_json` values) and `diag.rs` may not.
- No `#[cfg(target_os)]`, no `#[cfg(unix)]`, no `#[ignore]`, no environment variable read, no file read at run time by the mock. The probe reads nothing but the server's output.
- The fixture store reaches the mock at build time: `include_str!` of `fixtures/mail/store.json` by relative path. `cases.json` is read only by tests, also by `include_str!`.
- No `unwrap` or `expect` outside tests. No `println!` in the mock other than through the SDK's transport; diagnostics go through `diag.rs`.
- The root `Cargo.toml`, `Cargo.lock`, `src/` and `tests/` are not changed.

## 2. Launch interface of the mock

```text
sammy-mcp-mock [--grant none|personal|all]
```

- No argument means `--grant none`.
- Any other argument: the line `mock: bad launch argument` on standard error, exit status 64, nothing on standard output.
- First diagnostic line: `mock: grant=<name>`.
- Exit status: 0 when standard input ends (before any request, after discovery only, or after serving); 2 with `mock: stopped before serving` when the SDK refuses the opening request (the older handshake); 3 with `mock: stopped` for any other end. An SDK error value is never formatted.
- Single-threaded runtime. No `tracing` subscriber.

`sdk_echo` takes no argument, serves no tool, has no scrubber and reads no fixture.

## 3. The mock provider and the grant

- `mail.rs` implements decision 02's rules for `mail.search` over the compiled-in store: validation in the recorded order, alias lookup, ASCII-case-insensitive literal substring match on the subject, order by `received_at` descending then `id` ascending bytewise, the limit, and the four-field summary. Message IDs are the fixture labels. It never modifies anything.
- `grant.rs` implements the table of `Grant` in the data model and nothing more.
- The provider is entered through one function. A counter around it, visible to unit tests only, is the spy of FR-023.
- Both are described in their module documentation as a mock and a stand-in, with pointers to SP-005 and SP-004.

## 4. Tests

| File | Checks | Requirements |
| --- | --- | --- |
| `mock/tests/transcript.rs` | T1 to T6 of transcript.md | FR-027 to FR-031 |
| `mock/tests/conformance.rs` | Under grant `all`, each of the 23 requests of `cases.json` is sent through `tools/call`; an `expect.ids` case must return exactly those IDs in order with `isError: false`; an `expect.error` case must return that code (and field) with `isError: true`. The number of cases run is asserted to equal the number in the file. | FR-014, FR-017, SC-003 |
| `mock/tests/enforcement.rs` | B01/B02 and A04 replies identical apart from `id`; A06 and A07 identical; the tool list is identical across two requests and two launches of the same grant; replies to S are identical when `clientInfo` is absent, is `{"name":"owner","version":"9"}` or names another client; an extra argument claiming ownership is `invalid_request` / `unknown_field`. Protocol edge cases of mapping §5 not in the transcript: a request with a null `id` and a batch each get `-32600` with no `id`; a notification gets no reply (shown by ordering); `limit: 5.0` is served as 5. Added in review: no launch argument or an unknown one grants nothing; the length bounds of decision 02; misshapen requests, an oversized line and a response sent by the client. | FR-020 to FR-024, SC-004 |
| `mock/tests/privacy.rs` | For a set of refused and malformed requests each carrying the marker in a different place (tool name, each argument, method, `arguments` as a string, an unparseable line), no reply and no diagnostic line contains the marker; under grant `personal`, no reply or diagnostic for any request in the test contains a work-account value from `store.json`; every stdout line is one JSON object. | FR-011, FR-016, FR-029, SC-005, SC-006 |
| `mock/tests/sdk_echo.rs` | Against `sdk_echo`: `"arguments": "<marker>"` returns an error containing the marker, and the capture equals `transcripts/sdk-echo.txt`. If a later SDK stops echoing, this test fails and the scrubber is reconsidered. | FR-008 |
| unit tests in `mock/src/mail.rs`, `grant.rs` | The spy: provider entered zero times for `unknown_tool`, `invalid_request`, `denied`; once for `unknown_mailbox` and `served`. `5.0` accepted as 5. | FR-023, FR-017 |
| `probe/tests/independence.rs` | The probe's manifest, read with `include_str!`, has exactly one dependency line under `[dependencies]`, `serde_json`, and no `[dev-dependencies]` or `[build-dependencies]`; no file under `probe/src/` contains the SDK's crate name. | FR-025 |

Tests find the binaries through `CARGO_BIN_EXE_sammy-mcp-mock` and `CARGO_BIN_EXE_sdk_echo`.
Every test returns `Result` and uses no `unwrap`.

## 5. Commands

```bash
# the whole check (the one documented command)
cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked

# the gates
cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check
cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings

# regenerate the transcript (path of the built server; add .exe on Windows)
cargo build --manifest-path experiments/mcp/Cargo.toml --locked
cargo run --manifest-path experiments/mcp/Cargo.toml --locked -p sammy-mcp-probe -- \
  --server experiments/mcp/target/debug/sammy-mcp-mock \
  --cases fixtures/mail/cases.json > experiments/mcp/transcripts/local-stdio.txt
```

The probe binary reads the expected IDs from the `--cases` file it is given, so that it carries
no copy of them; the path given is not written to the transcript.

```bash
# regenerate the failing example's exchange
cargo run --manifest-path experiments/mcp/Cargo.toml --locked -p sammy-mcp-probe -- \
  --scenario sdk-echo --server experiments/mcp/target/debug/sdk_echo > experiments/mcp/transcripts/sdk-echo.txt
```

`--scenario` takes `local-stdio` (the default, which needs `--cases`) or `sdk-echo`. Nothing else
is accepted.

## 6. CI (`.github/workflows/ci.yml`)

- `lint` job: after the existing two commands, the fmt and clippy commands of §5.
- `test` job (six platforms): after the existing three commands, the clippy and test commands of §5.
- `Swatinem/rust-cache` is given both workspaces (`workspaces: |` with `. -> target` and `experiments/mcp -> target`).
- No new action, no new permission, no network use beyond fetching the locked crates. `RUSTFLAGS: -D warnings` already applies.
- `.github/dependabot.yml` gains a `cargo` entry for `/experiments/mcp` with the same schedule, cooldown and commit prefix as the root entry.

## 7. `experiments/mcp/README.md`

Must say, in this order: that this is an experiment with a fake provider and synthetic data; that
it is not the enforcement architecture (decision 01, L1), not the policy engine and not a mail
provider; the SDK and revision; the commands of §5; where the decision is
(`docs/decisions/03-mcp.md`).
