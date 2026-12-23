# MCP interoperability experiment (spec 003)

**This is an experiment with a fake provider and synthetic data.** It is not part of the Sammy
program, and no MCP server is shipped.

It is **not**:

- the enforcement architecture: a server the client launches over stdio is `stop` as the place
  where an owner's policy is enforced ([decision 01](../../docs/decisions/01-trust.md), L1);
- the policy engine: the three grants chosen at launch are a stand-in (SP-004);
- a mail provider: the mock answers from [`fixtures/mail/`](../../fixtures/mail/README.md)
  (SP-005).

| Part | What it is |
| --- | --- |
| `mock/` | The smallest MCP server: `server/discover`, `tools/list`, `tools/call` of `mail.search`, over stdio. |
| `probe/` | An independent client. It depends on `serde_json` alone and shares no code with the mock. |
| `transcripts/` | The committed exchanges. The tests reproduce them byte for byte. |

## SDK and protocol revision

The official Rust SDK, `rmcp` 3.17.0 (pinned exactly), serving MCP revision 2026-07-28 and no
other. This is a separate Cargo workspace with its own lock file, so the shipped package gains no
dependency.

## Commands

Run from the repository root. Nothing needs a mail application, an account or, once the crates
are fetched, the network.

```bash
# the whole check
cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked

# the gates
cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check
cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings
```

To regenerate the transcripts (on Windows add `.exe` to the server path, and use a shell whose
`>` writes the bytes unchanged, such as Git Bash; Windows PowerShell re-encodes them):

```bash
cargo build --manifest-path experiments/mcp/Cargo.toml --locked

cargo run --manifest-path experiments/mcp/Cargo.toml --locked -p sammy-mcp-probe -- \
  --server experiments/mcp/target/debug/sammy-mcp-mock \
  --cases fixtures/mail/cases.json > experiments/mcp/transcripts/local-stdio.txt

# the failing example: the SDK repeating what a caller sent
cargo run --manifest-path experiments/mcp/Cargo.toml --locked -p sammy-mcp-probe -- \
  --scenario sdk-echo --server experiments/mcp/target/debug/sdk_echo \
  > experiments/mcp/transcripts/sdk-echo.txt
```

## The decision

[`docs/decisions/03-mcp.md`](../../docs/decisions/03-mcp.md).
