# Quickstart: Prototype a Paired Remote Device

**Feature**: `specs/009-paired-remote-device` | **Contracts**: [contracts/](./contracts/)

§3 was walked through by hand on Linux x86_64 on 2026-12-26, with `curl` as the remote client,
and corrected from what was printed; §1 and §2 are the gates, whose results are in
[`docs/verification/remote.md`](../../docs/verification/remote.md). Synthetic data only. Loopback
only. Unix only: on Windows both programs report unsupported (#48).

This is a prototype outside the product. `sammy` itself has no gateway, no pairing and no network
code.

## 1. The gates

```bash
# the product, unchanged
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked

# the prototype
cargo fmt --all --manifest-path experiments/remote/Cargo.toml -- --check
cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked -- -D warnings
cargo test --manifest-path experiments/remote/Cargo.toml --all-features --locked

# the existing experiment, unchanged
cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked
```

`RUSTFLAGS=-D warnings` in the environment, as CI sets it.

## 2. That the product is untouched

```bash
git diff --exit-code main -- src crates Cargo.lock fixtures tests/release_claims.rs tests/readiness docs/decisions CHANGELOG.md experiments/mcp
cargo test --locked --test release_claims --test workspace_layout
```

## 3. By hand: one device, one remote search

Five terminals, all in the repository root. `$T` is a fresh directory only you can enter
(`T=$(mktemp -d)`; keep the path short, a socket path has a length limit).

```bash
cargo build --locked
cargo build --locked --manifest-path experiments/remote/Cargo.toml
G=experiments/remote/target/debug
```

**Terminal 1: the device's service for this pairing** (the "remote profile": its own policy,
its own owner's endpoint, its own audit log).

```bash
./target/debug/sammy serve --endpoint $T/r --control $T/rc --audit $T/r.audit \
  --policy fixtures/policy/example-owner-policy.json \
  --store fixtures/mail/store.json --bodies fixtures/mail/bodies.json --device demo-device
```

**Terminal 2: the owner console of that service.**

```bash
./target/debug/sammy owner --control $T/rc
```

**Terminal 3: the gateway.** It prints `{"ready":…}` with its two ports and its fingerprint.
Type `offer`; save the `{"offer":…}` line it prints as `$T/offer.json`.

```bash
$G/sammy-remote-gateway --state $T/gw --http 127.0.0.1:0 --link 127.0.0.1:0
```

**Terminal 4: pair, then connect.** Read the display. Check the fingerprint against terminal 3's
`ready` line. Type the confirmation it asks for.

```bash
$G/sammy-remote-device pair --state $T/dev --offer $T/offer.json \
  --sammy ./target/debug/sammy --endpoint $T/r --device demo-device
$G/sammy-remote-device run --state $T/dev --sammy ./target/debug/sammy --endpoint $T/r
```

Terminal 3 printed `{"paired":{… "credential":"…"}}` once: that is the remote client's secret.

**Terminal 5: a remote client.** Any MCP client that speaks Streamable HTTP at 2026-07-28. With
`curl`, `<http>` and `<credential>` from terminal 3:

```bash
curl -s http://<http>/mcp -H 'Authorization: Bearer <credential>' \
  -H 'Content-Type: application/json' -H 'Accept: application/json, text/event-stream' \
  -H 'MCP-Protocol-Version: 2026-07-28' -H 'Mcp-Method: tools/call' -H 'Mcp-Name: mail.search' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{},"io.modelcontextprotocol/clientInfo":{"name":"curl","version":"0"}},"name":"mail.search","arguments":{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}}}'
```

The last line of headers is required: without them the SDK's server answers HTTP 400 with error
`-32020` naming the missing header (`Mcp-Name` for `tools/call` only).

**The same question locally**, for comparison:

```bash
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{},"io.modelcontextprotocol/clientInfo":{"name":"hand","version":"0"}},"name":"mail.search","arguments":{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5}}}' \
  | ./target/debug/sammy bridge --endpoint $T/r
```

## 4. Things to try

| Try | Expect |
| --- | --- |
| A `mail.read` remotely | terminal 2 shows the request (claims name `sammy-remote-device`); `approve a-1` there releases the body once; nothing typed anywhere else can approve it |
| `revoke` in terminal 2, then the search again | `-32602` `Unknown tool`, as a local client gets; the tool list is empty |
| `allow p-1 mail.search` in terminal 3, then `mail.read` | `Unknown tool`; the device was not asked |
| Stop terminal 4, then the search | `Device unavailable` at once; nothing happens when the connector comes back |
| Stop terminal 3, then the local search | answered as before |
| `retire p-1` in terminal 3 | the credential gets `401`; the connector prints `pairing retired` and stops with status 0 |
| `sammy-remote-device unpair --state $T/dev` | the key is gone; `run` no longer starts |
| The gateway with `--http 0.0.0.0:8080` | a usage error; nothing listens |

## 5. Validation checklist for the implementer

- [X] §1 passes on the finished tree, and §2 shows no difference.
- [X] Every row of [contracts/scenario-matrix.md](./contracts/scenario-matrix.md) has a test, and the record lists each as observed or not observed with the reason.
- [X] RQ01 to RQ06 (parity) and RG01 to RG04 with RN02 (the gateway cannot override a denial) are observed, or the record says plainly that the pass conditions were not met.
- [X] BR01 to BR14 were each seen to fail their row and reverted.
- [X] `docs/verification/remote.md` has every section of [contracts/verification-record.md](./contracts/verification-record.md) §2.
- [X] No document says federation is supported; the federation verdict is still `revise`.
- [ ] After the pull request exists: CI was read, fixed forward, and its per-leg results recorded.
