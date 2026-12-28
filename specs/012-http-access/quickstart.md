# Quickstart: HTTP Access

**Feature**: `specs/012-http-access` | **Plan**: [plan.md](./plan.md)

Synthetic mail and loopback only. Nothing here has been observed with a real agent.

## 1. Build

```bash
cargo build --locked --bin sammy
cargo build --locked --manifest-path http/Cargo.toml
```

## 2. Turn HTTP access on (one action, two commands)

```bash
sammy serve --store fixtures/store.json --policy policy.json --audit run/audit.jsonl \
  --endpoint run/d/s --control run/d/c --http-endpoint run/d/h
http/target/debug/sammy-http --listen 127.0.0.1:8732 --service run/d/h
# stderr: listening on http://127.0.0.1:8732/mcp
```

Without `--http-endpoint` the service is what it was. Without `sammy-http` nothing listens.

## 3. Register a client (at the device)

```text
$ sammy owner --control run/d/c
> client add laptop-agent
laptop-agent
sammy1-…            (shown once; it cannot be shown again)
> client list
laptop-agent  registered 2026-12-28T16:00:00Z
```

## 4. Allow something

By default every HTTP call is denied. Add to the policy file, then `reload`:

```json
"remote": { "rules": [ { "id": "remote-search", "operation": "mail.search", "effect": "allow", "mailboxes": ["personal-inbox"] } ] }
```

A rule that allows `mail.read` there lets whoever holds the token read mail unattended until
the client is revoked. `ask` is the safer effect.

## 5. Call it

```bash
curl -sS http://127.0.0.1:8732/mcp \
  -H 'Authorization: Bearer sammy1-…' -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -H 'MCP-Protocol-Version: 2026-07-28' -H 'Mcp-Method: tools/list' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}'
```

Check by hand: without the `Authorization` header → 401; with `-H 'Origin: https://example.test'`
→ 403; `client revoke laptop-agent` → the next call is 401.

## 6. Manual checklist: one real agent (issue #119)

For the maintainer, after the first version exists. Synthetic mail only. Every step is **not
observed** until a person writes otherwise in `docs/verification/http-access.md`.

1. Start the service with the synthetic store and `--http-endpoint`; start `sammy-http`. — not observed
2. `client add` a client for the agent; allow `mail.search` in the remote rules. — not observed
3. Configure one HTTP-capable agent with the address and the token as a fixed bearer token. Record the product and its version. — not observed
4. Does it connect? Record the MCP revision it asks for (the audit reason and the 400 answer show an unsupported one). — not observed
5. Does it send `initialize`, a session header, `GET`? Record what `sammy-http`'s counters say on exit (`strict`, `header`, `verb`). — not observed
6. Does it send an `Origin` header (counter `origin`)? — not observed
7. Does it accept a fixed token, or insist on a sign-in flow? — not observed
8. Run a search. Is the result shown as structured data? — not observed
9. Add an `ask` rule for `mail.read`; ask the agent to read. How long does it wait before giving up, and does the request leave the owner's list when it does? — not observed
10. Revoke the client during a wait. What does the agent show? — not observed
11. Repeat 3 to 8 from a second device through the private network's forwarder; record the `Host` header needed for `--host`. — not observed
12. Write each answer into the record and into #119; open #118 or #117 only if steps 4 to 6 call for it. — not observed

## 7. Gates

The list in plan.md, "Gates".
