# Contract: the two programs

**Feature**: `specs/009-paired-remote-device` | **Spec**: [../spec.md](../spec.md) FR-001 to FR-016, FR-031 | **Research**: R2, R5, R6, R8, R9, R13, R14

Both programs are **prototypes** under `experiments/remote/`. Neither is `sammy`, and `sammy` has
no option that mentions them. Everything comes from the arguments: no environment variable,
configuration file or default location is read. An argument given twice, an unknown argument or a
missing one is a usage error.

On a target that is not Unix, every command of both programs writes
`<program>: unsupported on this platform` and ends with status 69 before reading or opening
anything (R13).

## 1. Exit statuses (both programs)

| Status | Meaning |
| --- | --- |
| 0 | orderly end |
| 64 | usage error, including a listening address that is not a loopback address |
| 66 | a file named by an argument cannot be read or is malformed (offer, state) |
| 69 | unsupported on this platform |
| 73 | the state directory or a file in it cannot be created, exists when it must not, or is not restricted to the owner |
| 74 | the device's service could not be reached (connector), or a listener could not be bound (gateway) |
| 77 | consent was not given (`pair`); or the gateway refused the device's certificate or code |

## 2. `sammy-remote-gateway`

```text
sammy-remote-gateway --state <dir> --http <ip:port> --link <ip:port> [--deadline <seconds>]
```

- `--http` and `--link` must be loopback addresses (`127.0.0.0/8` or `::1`); port 0 asks for any
  free port. Anything else, including `0.0.0.0`, `::` and a host name, is a usage error and
  nothing is bound.
- `--deadline` is a whole number of seconds from 1 to 600, default 60.
- `--state`: a directory. Created with mode `0700` if absent; if present it must be a directory
  of the caller's with no group or other permission, else status 73. In it:
  `gateway-key.pem` and `gateway-cert.pem` (made on first use, `0600`), `pairings.json` (`0600`,
  replaced by writing a new file and renaming it).

### Standard output: the operator's channel (JSON lines)

| Line | When |
| --- | --- |
| `{"ready":{"http":"<ip:port>","link":"<ip:port>","fingerprint":"<64 hex>"}}` | both listeners are bound; the actual ports |
| `{"offer":{"link":"<ip:port>","certificate":"<base64 DER>","fingerprint":"<64 hex>","code":"<32 hex>","expires_s":120}}` | answer to `offer` |
| `{"paired":{"pairing":"p-<n>","device":"<id>","credential":"<64 hex>"}}` | a device enrolled; the credential appears here once and nowhere else |
| `{"link":{"pairing":"p-<n>","state":"up"}}`, `…"down"` | a link came up or ended |
| `{"pairings":[{"pairing","device","state","connected","allow","description"}]}` | answer to `list`; `allow` is `null` or an array; `description` is `null` until a link has said `hello` |
| `{"ok":"allow","pairing":"p-<n>"}`, `{"ok":"retire","pairing":"p-<n>"}` | the command was applied |
| `{"error":"invalid"}`, `{"error":"unknown_pairing"}` | a command was not understood, or named no pairing |
| `{"error":"not_stored"}` | an `allow` or `retire` is in force but could not be written to `pairings.json`: a restart would undo it. The same command again tries to store it |

### Standard input: the operator's commands (one per line)

| Line | Effect |
| --- | --- |
| `offer` | mints a code and prints an offer. At most 8 unused codes exist; the oldest is dropped |
| `list` | prints the pairings |
| `allow <pairing> <tool>[,<tool>…]` | sets the pairing's allow-list: only these tool names are listed or forwarded |
| `allow <pairing> *` | removes the allow-list: whatever the device lists is forwarded |
| `retire <pairing>` | retires the pairing (link-protocol §9) |

The end of standard input stops the gateway in an orderly way. There is no network interface for
any of this: an operator's command cannot arrive over HTTP or the link.

### Standard error: diagnostics (closed set, fixed text)

`sammy-remote-gateway: serving`, `… link up`, `… link down`, `… link refused`,
`… request outcome=<class>` with class one of `forwarded`, `narrowed`, `unauthenticated`,
`unavailable`, `deadline`, `refused`, `cancelled`; `… paired`, `… retired`,
`… stopped requests=<n> connections=<m> frames=<k>` (`<n>` HTTP requests answered, `<m>` TCP
connections accepted on the link address, `<k>` `list` and `call` frames sent); the usage line;
`… unsupported on this platform`; `… state not restricted`; `… cannot bind`.

### The MCP surface (hop 1)

- One path, `/mcp`, served by the SDK's Streamable HTTP service at revision 2026-07-28.
- Every request must carry `Authorization: Bearer <credential>` whose SHA-256 is that of an
  **active** pairing; otherwise `401` with `WWW-Authenticate: Bearer` and an empty body, before
  the SDK sees the request. The pairing found is attached to the request; nothing else in the
  request can change it.
- `server/discover`: answered by the gateway about itself (`sammy-remote-gateway`, its version,
  tools capability). It does not contact the device.
- `tools/list`: forwarded as `list`. The gateway removes the tools its allow-list does not name
  and changes nothing else of each tool.
- `tools/call`: if the allow-list does not name the tool, or the name is not 1 to 64 characters, `-32602` `Unknown tool`, and the device
  is not contacted. Otherwise forwarded as `call` with the caller's `name` and `arguments`.
- A device's `result` is returned as the tool result; a device's `error` is returned as the
  JSON-RPC error, code and message unchanged.
- Gateway errors (fixed messages, no caller text): `-32001` `Device unavailable`; `-32002`
  `Deadline exceeded`; `-32003` `Device refused`, data `{"why":<code>}`.
- No other method, no session, no server-to-client request.

## 3. `sammy-remote-device`

```text
sammy-remote-device pair     --state <dir> --offer <file> --sammy <program> --endpoint <path> --device <id>
sammy-remote-device run      --state <dir> --sammy <program> --endpoint <path>
sammy-remote-device describe --sammy <program> --endpoint <path> --device <id>
sammy-remote-device unpair   --state <dir>
```

`--sammy` is the path of the `sammy` executable; `--endpoint` is the MCP endpoint of the service
the owner started for this pairing. There is no option for an owner's endpoint or a key, and the
connector never derives one from `--endpoint`.

### `pair`

1. Reads the offer file (at most 64 KiB): the JSON object of the gateway's `offer` line. The
   fingerprint is recomputed from the certificate; a mismatch with the offer's `fingerprint`, a
   link address that is not loopback, or any other defect ends with status 66.
2. Refuses with status 73 if the state directory already holds a pairing.
3. Asks the service for its tools (link-protocol §7, a `tools/list`). If the service cannot be
   reached: status 74. Nothing has been created.
4. Prints to standard output, in this order and with these labels:

   ```text
   pairing this device with a gateway
     gateway      127.0.0.1:<port>
     fingerprint  <64 hex>
     device       <id>
     endpoint     <path>
     platform     <os>-<arch>
     tools        mail.read, mail.search        (what this device's service lists now)
     os access    not reported                  (the service has no way to ask; see the record)
     the gateway will be able to read the arguments and results of every remote call
     every call is still decided by this device's service and its owner console
     to pair, type: pair <last eight characters of the fingerprint>
   ```

5. Reads one line of standard input. Unless it is exactly `pair <those eight characters>`:
   prints `not paired`, status 77. Nothing was created; no connection was opened.
6. Creates the state directory (`0700`, or checks it as the gateway does), makes the key pair and
   certificate, writes `device-key.pem` (`0600`) and `device-cert.pem`, enrols (link-protocol §3)
   and writes `pairing.json` (`0600`). If enrolment fails for any reason the files written in
   this step are removed, and the status is 77.
7. Prints `paired as <pairing>`, status 0.

### `run`

Reads the state directory (status 66 if no pairing; 73 if not restricted). Connects, greets,
serves requests (link-protocol §4 to §7). Reconnects after a lost link with a delay that starts
at 0.1 s, doubles, and stays at 5 s; before each attempt it checks that the pairing record still
exists. A record replaced by a new pairing is not the old link's: that link ends as if the record
were gone. Ends with status 0 when standard input ends, when the gateway says `retired`, or when the
pairing record is gone; with status 77 when the gateway refuses its certificate.

### `describe`

Prints the device description as the `pair` display shows it (lines `device` to `os access`),
and nothing else. Status 74 if the service cannot be reached.

### `unpair`

Removes `pairing.json`, `device-key.pem` and `device-cert.pem`, in that order, and the directory
if it is then empty. Status 0 whether or not a pairing existed. It contacts nobody: the gateway
learns of it when the connector stops answering.

### Standard error: diagnostics (closed set, fixed text)

`sammy-remote-device: link up`, `… link down`, `… link refused`,
`… request outcome=<class>` with class one of `answered`, `wrong_connection`, `wrong_device`,
`replayed`, `busy`, `retired`, `expired`, `cancelled`, `dropped`, `service_unavailable`,
`service_failure`, `unsupported`; `… pairing retired`; `… stopped requests=<n> bridges=<m>`
(`<m>` counts the bridge processes started); the usage line; `… unsupported on this platform`;
`… state not restricted`; `… service not reachable`.

## 4. What neither program does

Neither starts `sammy serve` or `sammy owner`, reads a policy, an audit log, a key file or a
mail store, opens a listener on a non-loopback address, contacts a host other than the loopback
address it was given, reads an environment variable, writes outside its state directory, or
prints an argument, a result, a credential, a code or a key to standard error.
