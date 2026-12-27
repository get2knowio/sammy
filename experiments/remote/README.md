# experiments/remote: a paired remote device (prototype, spec 009)

**This is a prototype. It is not part of Sammy, and it is not a supported path.** Federation is
not built in the product, and its release verdict is `revise`.

It models the federated path of decisions 01 and 03 on one machine with synthetic mail: a gateway
serves MCP over Streamable HTTP on a loopback address, a device-side connector opens a mutually
authenticated connection outward to it, and every accepted request becomes one call to the
owner's real `sammy serve` through `sammy bridge`.

## What it is not

It does not show that any real MCP client or cloud service can use it; that it is safe on a real
network or against a hostile machine on that network; that the device can tell which remote
caller sent a request (it cannot); that a remote profile is a product feature (the policy core
knows one profile, `local`); anything about Windows, where the served path does not exist and
both programs report unsupported; anything about Apple Mail or Outlook; or that a gateway is
trustworthy. The gateway reads every argument and every result that passes through it.

## Parts

| Directory | What |
| --- | --- |
| `link/` | the frames, their bounded queue, the identities and the TLS configurations of the link |
| `gateway/` | `sammy-remote-gateway`: loopback only |
| `device/` | `sammy-remote-device`: starts `sammy bridge`; listens on nothing |
| `e2e/` | the harness and the end-to-end tests (test code only) |
| `fixtures/` | a second synthetic store and two extra policies |

## Commands

```bash
cargo fmt --all --manifest-path experiments/remote/Cargo.toml -- --check
cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked -- -D warnings
cargo test --manifest-path experiments/remote/Cargo.toml --all-features --locked
# the Windows stubs, linted from Linux (nothing is run):
cargo clippy --manifest-path experiments/remote/Cargo.toml --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings
```

A `tools/call` sent by hand needs the headers `MCP-Protocol-Version: 2026-07-28`,
`Mcp-Method: tools/call` and `Mcp-Name: <tool>`.

Two things behave differently from what you might expect: a read that waits for the owner stays
waiting after its caller has gone, and approving it reads the message although nobody receives it
([#89](https://github.com/get2knowio/sammy/issues/89)); and an argument key given twice is
refused locally but not remotely ([#27](https://github.com/get2knowio/sammy/issues/27)).

Running it by hand: `specs/009-paired-remote-device/quickstart.md`. What was observed, and what
was not: `docs/verification/remote.md`. The design: `specs/009-paired-remote-device/`.
