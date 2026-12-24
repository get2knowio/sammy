# Quickstart: the first local MCP search

**Feature**: `specs/005-local-mcp-search` | **Spec**: [spec.md](./spec.md)

How a person with a fresh checkout reproduces the allowed search and the denied calls, and how a
reviewer checks the rest. Everything uses the synthetic fixtures. Nothing needs an API key, a
model, a mail application or a mail account, and nothing uses the network once dependencies are
fetched. Commands are run at the repository root.

Sections 2 to 4 need Linux or macOS. On Windows the two commands report
`sammy: unsupported on this platform` (section 7); sections 1, 5 and 6 apply everywhere.

These are the commands the implementation must make true. Until the verification record
(`docs/verification/local-mcp.md`) names a run in which they were seen to work, they are a plan,
not a result.

## 1. The whole gate

```bash
cargo fmt --all -- --check
RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features --locked -- -D warnings
RUSTFLAGS="-D warnings" cargo test --all-features --locked
cargo build --release --locked
cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check
RUSTFLAGS="-D warnings" cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings
RUSTFLAGS="-D warnings" cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked
```

Expected: all succeed. The root test run lists three packages (`sammy`, `sammy-core`,
`sammy-mail-memory`). The experiment's test run includes `sammy_local`, which builds the root
executable itself, starts the service, and reproduces the committed transcript.

If a 1.85 toolchain is installed: `cargo +1.85 check --workspace --all-targets --locked`.

## 2. Start the service (terminal 1)

```bash
cargo build --locked
mkdir -m 700 /tmp/sammy-demo
./target/debug/sammy serve \
  --endpoint /tmp/sammy-demo/s \
  --policy fixtures/policy/example-owner-policy.json \
  --store fixtures/mail/store.json \
  --device demo-device \
  --exit-when-stdin-closes
```

Expected on standard error: `sammy: serving`. Nothing on standard output. The terminal stays
attached; the service stops when its input ends (Ctrl-D), in section 4.

What just happened: the service read the owner's policy and the synthetic store, created a
socket that only the owner's account can reach (`ls -ld /tmp/sammy-demo /tmp/sammy-demo/s` shows
`drwx------` and `srw-------`), checked that, and only then began to listen.

If `/tmp/sammy-demo/s` is left over from a service that was killed, remove it first: the service
never takes over a path it did not create.

## 3. The independent client (terminal 2)

```bash
cargo build --locked --manifest-path experiments/mcp/Cargo.toml -p sammy-mcp-probe
./experiments/mcp/target/debug/sammy-mcp-probe \
  --scenario sammy-local \
  --server ./target/debug/sammy \
  --endpoint /tmp/sammy-demo/s \
  --cases fixtures/mail/cases.json \
  --server-version "$(cargo pkgid | sed 's/.*[#@]//')" \
  > /tmp/sammy-demo/transcript.txt
diff /tmp/sammy-demo/transcript.txt experiments/mcp/transcripts/sammy-local.txt
```

Expected: the probe exits 0 and `diff` prints nothing.

The probe shares no code with Sammy. It launches `sammy bridge --endpoint /tmp/sammy-demo/s`,
exactly as an MCP client would launch a stdio server, and checks every reply itself. Read
`experiments/mcp/transcripts/sammy-local.txt` for what was sent and received:

| Exchange | What it shows |
| --- | --- |
| `A02 list-tools` | exactly one tool, `mail.search`, with a strict schema |
| `A03 five-receipts` | the latest five personal receipts: `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, `p-receipt-02`; four fields each |
| `A04`, `A05`, `A06` | an unknown tool, a direct `mail.send` and a direct `mail.read` get the same reply |
| `A07 limit-six` | `invalid_request`, field `limit`; nothing is clamped |
| `A08`, `A09` | the work inbox and an alias the owner never declared get the same `denied` |
| `A11 injected-instruction` | doing what the first returned subject says is refused |
| `C01 cold-call` | a new bridge whose first request is the search: same result, no handshake |

By hand, without the probe (the request is one line):

```bash
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}},"name":"mail.search","arguments":{"mailbox":"work-inbox","subject_contains":"receipt","limit":5}}}' \
  | ./target/debug/sammy bridge --endpoint /tmp/sammy-demo/s
```

Expected: one line whose `structuredContent` is `{"error":{"code":"denied"}}`.

## 4. Stop the service and read what it did (terminal 1)

Press Ctrl-D. Expected on standard error, after `sammy: serving`: one
`sammy: call outcome=<class>` line per call, in order, and last

```text
sammy: stopped provider_calls=3
```

Three is the number of `served` lines: `A03`, `A20` and `C01`. Every other call, the by-hand
one of section 3 included, was refused before the provider. The diagnostics contain no mailbox,
no search text and no message.

```bash
git status --short fixtures/        # prints nothing: the fixtures are unchanged
ls /tmp/sammy-demo                  # transcript.txt only: the socket was removed
```

## 5. The same thing, automated

```bash
cargo test --locked --test mcp_session          # the matrix, with a counting provider
cargo test --locked --test mcp_protocol         # malformed messages
cargo test --locked --test mcp_privacy          # nothing sent comes back; no work data
cargo test --locked --test mcp_schema           # both schemas; every listed code produced
cargo test --locked --test memory_provider      # the 23 recorded cases; filter before limit
cargo test --locked --test store_file
cargo test --locked --test executable           # the two commands, the endpoint, the bridge
cargo test --locked --test independence
cargo test --locked -p sammy-mail-memory
cargo test --locked --manifest-path experiments/mcp/Cargo.toml -p sammy-mcp-probe --test sammy_local
```

`mcp_session` is where "zero unauthorized provider calls" is asserted with a spy: every refused
row checks that the provider's count did not move. `sammy_local` checks the executable's own
reported count against the transcript.

## 6. Showing the checks can fail

Each change is made in the working tree, the named test is seen to fail, and the change is
reverted. None is committed. Afterwards `git diff --exit-code -- crates src tests experiments`
is clean.

| # | Break | Must fail |
| --- | --- | --- |
| B1 | In `Service::call`, replace the `mailbox` argument with `personal-inbox` before deciding | W05, W06 (served, count 1); `A08` |
| B2 | In the `tools/call` path, lower a `limit` above 5 to 5 before the core sees it | W04, W11; `A07` |
| B3 | In `mcp/reply.rs`, answer `CallReply::NoSuchOperation` with T3 instead of E1 | W07, W08, W09; `A04` to `A06` |
| B4 | In `tests/mcp_session.rs`, give row W12 the policy `example` instead of `empty` | W12 (the list is not empty and the call is served) |
| B5 | In `MemoryProvider::search`, sort and cut to the limit before filtering by subject | G1; W03 (fewer than five) |
| B6 | In `MemoryProvider::search`, ignore the binding's account | G2 |
| B7 | In `mcp/wire.rs`, keep the last occurrence of a repeated key | W28, W29, P18; `A12` |
| B8 | In `mcp/reply.rs`, put the tool name as sent into the E1 message | W08 (not identical to W07); I2; `A05` |
| B9 | In `endpoint/unix.rs`, skip the check of the parent directory's mode | X05 |
| B10 | In `bridge.rs`, write a fixed JSON-RPC error to standard output when the service is not reachable | X07 |
| B11 | In `mcp/schema.rs`, remove `provider_failure` from the output schema's codes | I4; D5 |
| B12 | Change one byte of `experiments/mcp/transcripts/sammy-local.txt` | H1 |
| B13 | Add `serde_json` to `crates/sammy-mail-memory/Cargo.toml` | D2 |
| B14 | In `Service::call`, answer `Decision::Ask` with a reply of its own (`Unsupported`) instead of `Denied` | W18 |
| B15 | In `diag.rs`, append any further text to the `call outcome` line | H3 |
| B16 | In `MemoryProvider::search`, do not count the call | H4; G5 |

B4 changes a test's input, not the product. A product change that served a hidden tool cannot
be written in this feature's code: only `Engine::decide` yields a permit, and the core's own
breakage table (spec 004) covers the engine. B4 shows that the row's outcome depends on the
policy and not on the listing.

## 7. Platforms

| Platform | Sections 2 to 4 | How it is reported |
| --- | --- | --- |
| Linux, macOS | apply | "observed" only with a named local command or CI run |
| Windows | `sammy serve` and `sammy bridge` print `sammy: unsupported on this platform` and exit 69 | "unsupported", with the run in which that report was observed; the pass condition is not met there |

What no section shows: that a second account on the machine is refused at the endpoint (the
check verifies modes and ownership; issue #4); that a real MCP client works through the bridge
(only the probe was run); any rate limit.
