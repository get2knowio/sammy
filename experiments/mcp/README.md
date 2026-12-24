# MCP interoperability experiment (spec 003)

**This is an experiment with a fake provider and synthetic data.** The mock is not part of the
Sammy program. The probe is also the independent client that checks the program's own served
path (spec 005): see [The product scenario](#the-product-scenario).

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

## The product scenario

`sammy-local` runs the probe against the compiled `sammy` executable. The probe launches
`sammy bridge --endpoint <path>`, as an MCP client launches a stdio server, and **never starts
the service**: whoever runs the probe starts `sammy serve` first, as the owner would, with the
example policy, the fixture store, the fixture bodies (`--bodies fixtures/mail/bodies.json`) and
an `--audit` file, and attaches no owner's interface (see the
[quickstart](../../specs/006-approvals-revocation-audit/quickstart.md), which gives the
commands).

The probe checks that both tools, `mail.search` and `mail.read`, are listed with its own copies
of their schemas, and that a read is `denied` when nobody can approve it. It does not implement
the owner's protocol, so it never sees an approved read
([#58](https://github.com/get2knowio/sammy/issues/58)).

```bash
cargo build --locked
cargo build --manifest-path experiments/mcp/Cargo.toml --locked -p sammy-mcp-probe
./experiments/mcp/target/debug/sammy-mcp-probe --scenario sammy-local \
  --server ./target/debug/sammy --endpoint <path> --cases fixtures/mail/cases.json \
  --server-version "$(cargo pkgid | sed 's/.*[#@]//')" \
  > experiments/mcp/transcripts/sammy-local.txt
```

| Flag | Meaning |
| --- | --- |
| `--server` | the `sammy` executable |
| `--endpoint` | the running service's endpoint |
| `--cases` | the recorded cases, for the expected identifiers |
| `--server-version` | the version discovery must report; written as `<version>` in the transcript |

`probe/tests/sammy_local.rs` builds the executable, starts the service and reproduces the
committed transcript, so `cargo test` needs no running service. The mock and its transcripts are
unchanged: they remain the record of the SDK's behaviour.

## The decision

[`docs/decisions/03-mcp.md`](../../docs/decisions/03-mcp.md).
