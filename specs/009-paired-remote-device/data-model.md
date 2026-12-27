# Data Model: Prototype a Paired Remote Device

**Feature**: `specs/009-paired-remote-device` | **Spec**: [spec.md](./spec.md) | **Contracts**: [contracts/](./contracts/)

Everything here lives in `experiments/remote/`. The product's types (`Caller`, `Profile`,
`Policy`, `Authorized`, the audit record) are **not changed** and are not repeated.

## 1. Values

| Value | Form | Made by | Lifetime |
| --- | --- | --- | --- |
| `DeviceId` | 1 to 64 of `a-z`, `0-9`, `-`; no hyphen first or last (the product's grammar) | the owner, on `pair --device` | the pairing |
| `PairingId` | `p-<n>`, `n` from 1 | the gateway | the gateway's state |
| `Fingerprint` | 64 lowercase hexadecimal characters: SHA-256 of a certificate's DER | computed | — |
| `PairingCode` | 32 lowercase hexadecimal characters (128 random bits) | the gateway, on `offer` | 120 s or first use |
| `Credential` | 64 lowercase hexadecimal characters (256 random bits) | the gateway, at enrolment | until the pairing is retired |
| `CredentialHash` | SHA-256 of the credential | the gateway | stored |
| `ConnectionValue` | 32 lowercase hexadecimal characters | the gateway, per link | the link |
| `RequestId` | 32 lowercase hexadecimal characters | the gateway, per forwarded request | the request |
| `Ttl` | integer milliseconds, 1 to 600 000 | the gateway (`--deadline`) | the request |

`PairingCode`, `Credential`, private keys, tool arguments and replies are held in types whose
`Debug` prints a fixed word. None implements `Display`.

## 2. The gateway's state (`<state>/pairings.json`, `0600`)

```json
{
  "schema": 1,
  "next": 3,
  "pairings": [
    {
      "pairing": "p-1",
      "device": "demo-device",
      "certificate": "<base64 DER>",
      "credential_sha256": "<64 hex>",
      "allow": null,
      "state": "active"
    }
  ]
}
```

| Field | Rule |
| --- | --- |
| `pairing` | unique; never reused |
| `device` | a `DeviceId`; two active pairings may not share one (the second enrolment is refused `bad_code`) |
| `certificate` | the device's certificate; unique among active pairings |
| `credential_sha256` | unique |
| `allow` | `null` (forward whatever the device lists) or an array of tool names (forward only these) |
| `state` | `active` or `retired`. `active → retired` only. A retired pairing keeps its row and resolves nothing |

In memory only, never written: unused pairing codes (at most 8, each with its creation instant);
per active pairing the live link, if any (connection value, the latest device description, the
requests in flight by `RequestId`).

Also in `<state>`: `gateway-key.pem` (PKCS#8, `0600`), `gateway-cert.pem`. Made once; a gateway
started on an existing state keeps its identity, its pairings and its credentials' hashes.

## 3. The device's state (`<state>/`, `0700`)

| File | Content | Mode |
| --- | --- | --- |
| `device-key.pem` | the device's private key, PKCS#8 | `0600` |
| `device-cert.pem` | its self-signed certificate | `0600` |
| `pairing.json` | `{"schema":1,"pairing":"p-1","device":"demo-device","gateway":"127.0.0.1:<port>","gateway_certificate":"<base64 DER>"}` | `0600` |

`pairing.json` is written last at pairing and removed first at `unpair`: its presence means "a
pairing exists". The connector checks that presence before every request, before every
reconnection, and before sending a result.

## 4. The offer (a file the operator hands to the owner)

`{"offer":{"link":"127.0.0.1:<port>","certificate":"<base64 DER>","fingerprint":"<64 hex>","code":"<32 hex>","expires_s":120}}`

The device recomputes `fingerprint` from `certificate`, requires `link` to be a loopback address,
and uses `certificate` as its only trust anchor from then on.

## 5. The device description

`{"platform":"linux-x86_64","protocol":"2026-07-28","tools":["mail.read","mail.search"],"os_permission":"not_reported"}`
(link-protocol §8).

## 6. A request, on each side

**Gateway** (`InFlight`): `RequestId`, the pairing, the link's `ConnectionValue`, the instant of
its deadline, and the channel on which the HTTP handler waits. States:

```text
Sent ──result──▶ Answered      (the reply goes to the client)
Sent ──refused─▶ Refused       (-32003)
Sent ──deadline▶ Expired       (-32002; cancel sent; a later result is dropped)
Sent ──client gone▶ Cancelled  (cancel sent; a later result is dropped)
Sent ──link ends or pairing retired▶ Lost   (-32001)
```

Every transition out of `Sent` removes the entry; an answer for an identifier that is not in
`Sent` on that link closes the link.

**Device** (`Running`): `RequestId`, the bridge child, the instant its time runs out. States:

```text
Checked ──bridge started──▶ Running
Running ──reply read, last check passes──▶ Sent        (result written)
Running ──reply read, last check fails──▶ Dropped      (nothing written)
Running ──timer──▶ Expired                             (refused expired; bridge killed)
Running ──cancel, link end, pairing gone──▶ Stopped    (nothing written; bridge killed)
```

The set of identifiers seen on a link is separate from the set running, and only grows.

## 7. Frames

The closed set of link-protocol.md §3 and §4: `enrol`, `enrolled`, `hello`, `welcome`, `list`,
`call`, `cancel`, `retired`, `result`, `refused`. In code: one `enum Frame` in
`link/src/frame.rs` with a strict decoder (unknown, missing and extra members are errors) and an
encoder that always emits one line. `arguments` and `reply` are carried as opaque JSON values.

## 8. Who may build what

| Thing | Built only by |
| --- | --- |
| A link's TLS configuration | `link::tls`, from an identity and exactly one peer certificate (device side) or the active pairings' certificates (gateway side) |
| The MCP line sent to the service | `device::request`, from a tool name and an arguments value; no other input |
| A route (which pairing a request is for) | the gateway's credential layer, from the `Authorization` header alone |
| A pairing | the gateway's registry, from a redeemed code; the device's `pair`, after the confirmation |
| A consent | `device::pair`, from the line read after the display; there is no option or environment variable that supplies it |

## 9. Relation to the product's records

A remote call appears in the paired service's audit log as any local call does: caller
`local-<n>`, the product's events and reason codes. The log does not say that the call was
remote, which pairing it came through, or anything of the gateway. That the log is the paired
instance's own file is the only thing that marks its records as remote (research R3).
