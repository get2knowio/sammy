# Contract: the device link

**Feature**: `specs/009-paired-remote-device` | **Spec**: [../spec.md](../spec.md) FR-017 to FR-029 | **Research**: R4 to R7

Version 1. A prototype's protocol: it has no compatibility promise and no negotiation beyond the
version number each side states.

## 1. Transport and identity

| Aspect | Rule |
| --- | --- |
| Direction | The device opens a TCP connection to the gateway's link address. The device has no listener |
| Address | A loopback IP address and a port. The gateway refuses to bind anything else |
| TLS | 1.3 only, `rustls` with its default provider. No session resumption is relied on |
| Server name | The fixed name `gateway.sammy.invalid`, which is the gateway certificate's only subject alternative name. No DNS lookup is made |
| Gateway's identity | A self-signed certificate made by `rcgen` when the gateway's state directory is first used. The device's trust store holds exactly this certificate, taken from the offer and stored at pairing |
| Device's identity | A self-signed certificate made by `rcgen` on the device at pairing, subject alternative name `device.sammy.invalid`. The gateway's trust store holds exactly the certificates of the active pairings |
| Client authentication | Optional at the TLS layer. A connection **with** a certificate is a link: the certificate must verify against the trust store, and its SHA-256 selects the pairing. A connection **without** one may send `enrol` and nothing else. With no active pairing the gateway offers no client authentication at all |
| Fingerprint | Lowercase hexadecimal SHA-256 of the certificate's DER bytes |
| Random values | From the TLS provider's secure random source |

No verifier is written by hand and no `dangerous` configuration is used.

## 2. Framing

- One frame is one JSON object on one line, UTF-8, ended by a line feed. No line feed inside.
- A frame is at most 2 MiB (2 097 152 bytes) without its line feed.
- Every frame has the member `t`. The members of each frame are exactly those listed below: a
  missing, extra or wrongly typed member is a bad frame.
- A side holds at most 8 MiB of frames that the other has not taken, and gives up a write after
  20 s. The connector then closes the link; the gateway answers the call `-32001`, and closes the
  link when a write fails.
- A bad frame, an oversized frame, a frame of an unknown `t`, or a frame that the receiver's
  state does not allow closes the connection. Nothing of the frame is logged or echoed.

## 3. Enrolment (a connection without a client certificate)

| From | Frame | Members |
| --- | --- | --- |
| device | `enrol` | `v`: `1`; `code`: 32 lowercase hexadecimal characters; `device`: the device identifier (1 to 64 characters of lowercase letters, digits and hyphens, not starting or ending with a hyphen); `certificate`: the device certificate's DER bytes in standard base64 |
| gateway | `enrolled` | `pairing`: `p-<n>` |
| gateway | `refused` | `why`: `bad_code` |

The gateway reads one frame, answers one frame and closes. `bad_code` covers an unknown, used and
expired code, an unparseable certificate, and a device identifier or certificate that an active
pairing already has; the answer does not say which. A code is consumed by
the first `enrol` that presents it, whether or not the rest of the frame is accepted. The
comparison of codes does not depend on where they first differ (compare SHA-256 digests).

## 4. A link (a connection with a paired certificate)

### Opening

| From | Frame | Members |
| --- | --- | --- |
| device | `hello` | `v`: `1`; `device`: its identifier; `description`: the device description (§8) |
| gateway | `welcome` | `v`: `1`; `connection`: 32 lowercase hexadecimal characters; `pairing`: `p-<n>` |

The gateway closes the connection if the first frame is not a `hello` with `v` 1, or if `device`
differs from the identifier recorded at pairing. The device treats the link as up only after it
has read `welcome`; until then it accepts nothing else. A second link for the same pairing
replaces the first, which the gateway closes.

### Requests, from the gateway

| Frame | Members |
| --- | --- |
| `list` | `id`: 32 lowercase hexadecimal characters; `connection`; `device`; `ttl_ms`: integer 1 to 600 000 |
| `call` | the same four, and `tool`: a string of 1 to 64 characters; `arguments`: a JSON object |
| `cancel` | `id` |
| `retired` | none; the gateway then closes |

### Answers, from the device

| Frame | Members |
| --- | --- |
| `result` | `id`; `connection`; `reply`: an object with exactly one member, `result` or `error`, which is that member of the service's JSON-RPC reply, unchanged |
| `refused` | `id`; `why`: a reason code of §6 |

The device sends at most one answer per request identifier, and none after a `cancel` for it has
been read.

## 5. What the device checks, in order, before its service is asked anything

1. The frame is well formed (§2), else the link is closed.
2. `connection` equals this link's value, else `refused` `wrong_connection`.
3. `device` equals the device's own identifier, else `refused` `wrong_device`.
4. `id` has not been seen on this link, else `refused` `replayed`. The identifier is remembered
   whatever happens next. After 65 536 identifiers the device closes the link.
5. `ttl_ms` is in range (a value outside it is a bad frame, step 1). The device's timer for the
   request starts now, on a monotonic clock.
6. The pairing record this link was opened with is still the one in the state directory, else `refused` `retired`, and the
   connector closes the link and stops.
7. Fewer than 4 requests are in flight, else `refused` `busy`.

Only then is a `sammy bridge` started (§7). None of these checks reads `tool` or `arguments`: the
service decides about those.

## 6. Reason codes of `refused`

Closed set: `wrong_connection`, `wrong_device`, `replayed`, `busy`, `retired`, `expired` (the
request's time ran out on the device), `service_unavailable` (the bridge could not reach the
service, or ended before a reply), `service_failure` (the reply was not one line of JSON within
1 MiB, or not a reply to the message sent), `unsupported` (the bridge reported that the served
path does not exist on this platform).

## 7. From a request to the service and back

For each accepted request the connector starts one `sammy bridge --endpoint <path>`, with the
program path and the endpoint it was started with, an empty environment apart from what the
platform needs to start a program, and the three standard streams as pipes. It writes exactly one
line:

```json
{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/clientCapabilities":{},"io.modelcontextprotocol/clientInfo":{"name":"sammy-remote-device","version":"<connector version>"},"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}
```

or the same with `"method":"tools/call"` and, in `params`, `"name":<tool>,"arguments":<arguments>`.
`tool` and `arguments` are copied as JSON values; nothing else of the frame reaches the line. The
line must not exceed the service's bound of 1 MiB; a longer one is not sent and the request is
answered `refused` `service_failure`.

The connector reads one line of at most 1 MiB from the bridge's standard output. It must parse as
a JSON object with `"jsonrpc":"2.0"`, `"id":1` and exactly one of `result` and `error`. The
bridge's standard error is read and discarded. Then the bridge is ended.

Exit statuses of the bridge before a line arrived: 69 gives `unsupported`; anything else gives
`service_unavailable`.

**The last check.** After the reply is read and before `result` is written: the request has not
been cancelled, its time has not run out, the link is the one it arrived on and is still up, and
the pairing record is still this link's. If any fails, the reply is dropped and never sent, on this link
or another.

**Stopping.** On `cancel`, on the timer, when the link ends, and when the pairing is retired, the
connector kills the bridge of each request concerned. It sends `refused` `expired` for a timer and
nothing in the other cases.

## 8. The device description

An object with exactly: `platform` (`<os>-<arch>`, from the compiler's target constants);
`protocol` (`2026-07-28`); `tools` (the `name` of each tool in the service's `tools/list` reply
at the time the description is made, in the reply's order; an empty array if the service could
not be asked); `os_permission` (`not_reported`; the only value this version has).

It is made once at pairing, for the display, and once per connection, for `hello`. It is a
statement by the device about itself; the gateway shows it and decides nothing from it.

## 9. What the gateway does with a request

| Step | Rule |
| --- | --- |
| Identifier | 128 fresh random bits per forwarded request |
| Sending | once. Never again on this link, another link or another device |
| No link | answered at once (`-32001`); nothing is kept for later |
| Deadline | the same length as `ttl_ms` (the gateway's `--deadline`, default 60 s). When it passes: `-32002` to the client, `cancel` to the device, and a later `result` for that identifier is dropped |
| Client gone | `cancel` to the device; a later `result` is dropped |
| Link ends | every request in flight on it is answered `-32001` |
| `refused` | `-32003` to the client, with `{"why":<code>}` as the error's data |
| `result` | accepted only if `id` is in flight on this link and `connection` is this link's; else the link is closed |
| Retirement | the pairing's requests in flight are answered `-32001`; later frames from that link are not read |

## 10. What the link cannot do

There is no frame that approves or denies a waiting request, reads or writes policy, revokes,
creates or renews a pairing, names another endpoint, starts a program other than the one bridge,
or returns anything but the service's reply. The connector holds no path to the owner's endpoint
or its key (checked structurally, RS05).
