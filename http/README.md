# `sammy-http`: the HTTP access point

The separate program that lets an agent which cannot start a local program reach Sammy's two
tools over HTTP ([spec 012](../specs/012-http-access/spec.md)). It is opt-in: nothing listens
unless the owner starts it, and `sammy serve` accepts it only with `--http-endpoint`. It is not a
gateway: it relays to no other machine.

It decides nothing about access. It refuses a request that is not well formed, and hands every
other one, byte for byte, with the caller's token, to the service on the same device. The service
decides, asks the owner and writes the record.

**Observed** on Linux x86_64 only, on loopback, with synthetic mail and with the client of the
official MCP SDK. **No real agent product, private network or second device has been tried**
([#119](https://github.com/get2knowio/sammy/issues/119);
[record and checklist](../docs/verification/http-access.md)).

## Start it

```bash
cargo build --locked --bin sammy
cargo build --locked --manifest-path http/Cargo.toml        # Rust 1.89 or later

# the service, with the second socket and a console for the owner
sammy serve --store <file> --policy <file> --audit <file> --device <id> \
  --endpoint run/s --control run/c --http-endpoint run/h
# the HTTP program
http/target/debug/sammy-http --listen 127.0.0.1:8732 --service run/h
# stderr: sammy-http: listening on http://127.0.0.1:8732/mcp

# at the device: register the agent; its token is shown once
sammy owner --control run/c
> client add laptop-agent
```

The caller sends `POST /mcp` with `Authorization: Bearer <token>`, `Content-Type:
application/json`, `Accept: application/json, text/event-stream`, `MCP-Protocol-Version:
2026-07-28`, `Mcp-Method`, and for a tool call `Mcp-Name`. Only MCP revision 2026-07-28 is
served, and only `server/discover`, `tools/list` and `tools/call`.

## Who is served, and who is not

`--listen` takes a loopback address and no other. So a caller is served if it runs on the owner's
machine, or if something the owner runs forwards to that address from the owner's private network.
`sammy-http` must run under the same account as `sammy serve`.
**An agent hosted in a vendor's data centre is not served.**

The token travels unencrypted on loopback. Sammy has no certificate option: between devices the
private network must encrypt.

## A forwarder

To reach the program from another device of a private network, the owner runs a forwarder that
accepts the connection there and passes it to the loopback address. The program answers only for a
`Host` it knows: its listen address, `localhost` with its port, and each `--host <name[:port]>`
given at start, compared without regard to case and otherwise exactly. No forwarder has been tried
with it, and none is named here as working.

A forwarder that keeps its own connection to Sammy open after its caller has left hides that the
caller has left (see below).

## Before you allow anything

1. The remote profile is empty and denies everything until the owner writes a rule under `remote`
   in the policy file ([how](../fixtures/policy/README.md#rules-for-remote-callers-remote-spec-012)).
2. "Ask" keeps the owner in the decision for each read.
3. "Allow" for `mail.read` there sends message bodies to whoever presents that client's token,
   with nobody asked and nothing shown at the device.
4. A token does not expire unless the owner asks when adding the client
   (`client add <name> expires=<days>`). Without that, an "allow" rule goes on working, with
   nobody there, for as long as the client is registered.
5. Revoking the client (`client revoke <name>`) is how to stop it.

## Expiry

`client add <name> expires=<days>` (1 to 3650 days of 24 hours) gives a token an end; there is no
way to change it later but to revoke the client and add it again. An expired token is answered 401,
as an unknown one is; only the audit log says `credential_expired`. A request of that client that
is waiting for the owner is closed, and what the provider was still looking up is dropped. Expiry
goes by the clock of the computer Sammy runs on (`SECURITY.md` says what a wrong one does). The
client stays in `client list` until it is revoked. `client list` also shows when each token was
last used since the service started; this is not kept across a restart.

## Limits

Fixed, compiled in, and the same for every client. No option changes them.

| Bound | Value | Past it |
| --- | --- | --- |
| HTTP connections at once | 32 | the connection is closed |
| Requests on one connection | 1 | the connection is closed after the answer |
| Time for the request line and headers | 5 s | the connection is closed |
| Header block | 16 KiB | 431, or the connection is closed |
| Time for the body | 5 s | 408 |
| Body | 1 MiB | 413 |
| Time for the answer to be taken | 5 s | the connection is closed |
| Bytes behind a request that waits | 64 KiB, thrown away | the connection is closed |
| Connections to the service's remote endpoint at once | 32 | 503 |
| Calls of one client in a minute | 60 | 429 |
| Requests of one client waiting for the owner at once | 2 | 429 |
| Requests of one client put before the owner in a minute | 6 | 429 |
| Registered clients | 32 | `client add` is refused |

For what a remote rule allows outright, the 60 calls a minute are the only one of these bounds for
each client: such calls are not put before the owner. A process or a peer without a token can hold
a connection for some seconds, and can do so again and again with all 32, which keeps other HTTP
callers out; local clients keep their own places.

## What is not noticed

A caller that leaves while its request waits for the owner is noticed when its connection closes,
and the request leaves the owner's list. Not noticed: a caller that leaves after the last check
(the message is read once, and the log says `served`), and a caller whose departure something
between it and Sammy hides by keeping its own connection open. Closing only the sending half of
the connection counts as leaving.

## Where HTTP and stdio differ

Six differences, held in [`tests/harness/differences.rs`](tests/harness/differences.rs), and no
other ([#124](https://github.com/get2knowio/sammy/issues/124)):

| | Over HTTP |
| --- | --- |
| D1 | unreadable or empty input, which stdio passes over in silence, is answered 400 |
| D2 | a notification or a response, which stdio passes over in silence, is answered 202 |
| D3 | an `id` that is no string and no plain integer within ±(2⁶³−1) is refused, with no `id` |
| D4 | errors have HTTP status codes |
| D5 | members of an answer may come in another order |
| D6 | there are refusals only HTTP has: credential, `Origin`, `Host`, headers, limits |

## Messages and counts

The program writes to standard error: where it listens, once when the service cannot be reached,
and on `SIGTERM` or `SIGINT` one line of counts of what it refused, by kind. It writes nothing of
a request and nothing of a token. `net` counts answers the SDK would have given by itself; it is
expected to be 0.

## What it is built from

Built on outside packages: the official MCP SDK (`rmcp`), `tokio`, `hyper` and what they need. On
Linux x86_64 the program is built from 81 packages from outside this repository; **they are not
audited, and 58 of them contain the word `unsafe`** in their sources. Sammy's own code has no
`unsafe`. The lock file names 140 packages, the rest for tests and other platforms. `sammy serve`,
`sammy bridge`, `sammy owner` and the policy core are not built from any of them.

## Gates

```bash
cargo fmt --all --manifest-path http/Cargo.toml -- --check
cargo clippy --manifest-path http/Cargo.toml --all-targets --all-features --locked -- -D warnings
cargo test --manifest-path http/Cargo.toml --all-features --locked
```
