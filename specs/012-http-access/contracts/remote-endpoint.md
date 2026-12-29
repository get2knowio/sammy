# Contract: the remote endpoint

**Feature**: `specs/012-http-access` | **Spec**: FR-035 to FR-037, FR-072 to FR-076 | **Research**: R-V3, R-V4

The channel between `sammy-http` and the service. Version 1.

## 1. The socket

- Opened by `sammy serve` only when `--http-endpoint <path>` is given. Without the option the
  service is exactly what it was.
- The same rules as the local endpoint: the directory is the owner's and mode 0700, the socket is
  mode 0600, an existing path is refused. Unix only; on Windows the option answers unsupported
  (exit 69) and nothing is created.
- At most **32** connections at once, counted apart from the local 16 and the control 4. The
  33rd is answered `busy` and closed.

## 2. One request

```text
"sammy-remote 1 " token " " length "\n" body
```

- `token`: exactly `sammy1-` and 64 lowercase hex digits.
- `length`: decimal, no sign, no leading zero, at most 1048576.
- `body`: exactly `length` bytes: the HTTP request body as the caller sent it.
- The header line is at most 128 bytes and must arrive within 5 s, the body within 5 s more.
  Anything else (another version, a bad length, a short body) closes the connection with no
  answer, is counted, and reaches nothing.
- The token is checked as soon as the header is there. One that is no client's is answered
  `credential` and the connection closed without reading the body, so a sender of a large body
  can find its write failing: it then reads the answer, as it must for `busy`.
- One request per connection. After the body the sender writes nothing and keeps the connection
  open until it has the answer or its caller has gone.

## 3. One answer

```text
word " " length "\n" bytes
```

| Word | Bytes | Means |
| --- | --- | --- |
| `reply` | one MCP reply, as `handle_line_watching` returned it | the strict layer and the engine answered |
| `silent` | none | the strict layer answers nothing (a notification, a response, an unreadable message) |
| `credential` | none | the token is no registered client's |
| `limit` | `calls`, `waiting` or `asked` | a per-client bound was reached |
| `busy` | none | no free place |

## 4. What the service does, in order

1. reads the header within its bounds;
2. hashes the token, compares with every stored hash in constant time; no match → `credential`,
   counted, and nothing else happens; then reads the body within its bounds and checks the token
   again in the same way, because the client may have been revoked meanwhile;
3. counts the call for that client; over a bound → `limit`;
4. declares `VerifiedCaller::remote_endpoint()` — **the second and last place that declares a
   caller verified**;
5. calls `Server::handle_line_watching` with that caller, the client's tag, the body, and the
   connection's reading side as the `Presence`;
6. writes the answer. The caller has 5 s to take all of it; then the connection is closed.

Steps 5 and 6 are the local path's own code. The engine sees profile `remote`.

## 5. Departure

While step 5 runs, end of input or an error on the connection means the caller has gone. It is
looked for before the owner is asked, every 25 ms of the wait, and once after an approval before
the message is read (spec 011, unchanged). `sammy-http` closes the connection when the SDK
cancels the request, and when it ends for any reason.

## 6. What the endpoint never does

It carries no command. `approve`, `deny`, `revoke`, `reload`, `client add`, `client list` and
`client revoke` exist only on the control socket. A frame cannot name a client, a profile or a
caller: only a token.

## 7. Who can connect

Any process of the owner's account, as with the local endpoint. Such a process gets nothing
without a registered token. This is the same boundary SECURITY.md already states for the key.

## 8. Rows

RE01 a frame is answered as the same line on the local endpoint, under equivalent rules;
RE02 an unknown, malformed or revoked token → `credential`, provider count 0;
RE03 a bad frame (version, length, short body, slow) → closed, counted, provider count 0;
RE04 33 connections → `busy`; meanwhile 16 local clients are all served;
RE05 closing the connection during a wait closes the request (`caller_gone`, `abandoned`);
RE06 a control word sent as a frame body is an unreadable MCP message and changes nothing;
RE07 without the option no second socket exists; RE08 Windows: unsupported, nothing created;
RE09 the socket and its directory are refused when others can access them.
