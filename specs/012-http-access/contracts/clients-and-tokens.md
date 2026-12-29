# Contract: clients and tokens

**Feature**: `specs/012-http-access` | **Spec**: FR-014 to FR-021, FR-030 to FR-034 | **Data**: [../data-model.md](../data-model.md) §2 to §4, §7

## 1. Owner commands (control socket and console only)

| Typed | Control line | Reply | Console shows |
| --- | --- | --- | --- |
| `client add <name>` | `client add <name>` | `{"ok":"client_added","name":…,"token":…}` | the name, then the token on a line of its own, then "shown once; it cannot be shown again" |
| `client list` | `client list` | `{"ok":"clients","clients":[{"name":…,"registered_at":…}]}` | one line per client, by name |
| `client revoke <name>` | `client revoke <name>` | `{"ok":"client_revoked","name":…,"closed":n}` | the name and how many waiting requests were closed |

Refusals, each a fixed word: `bad_name`, `name_taken`, `too_many_clients`, `no_such_client`,
`http_off` (the service was started without `--http-endpoint`), `store_failed` (the file could
not be written; nothing changed, except as said next for a revocation).

- **A revocation that cannot be stored** still takes effect at once: the token is refused and the
  client's waiting requests are closed for as long as the service runs. The answer is
  `store_failed` and the client stays in the list, because the file still holds it and the next
  start would accept it again; `client revoke` can be repeated. (Settled by the review of PR 1:
  FR-018, and a full disk must not keep a stolen token in use.)

- A control line stays within 256 bytes. The reply to `client add` is the only line that carries
  a token; it is written to the attached owner's connection and to nothing else.
- `client add` writes the file first and the table second: a client is never usable without
  being on disk, and a failed write registers nothing.
- The existing `revoke` (the policy) is unchanged and still stops both paths (FR-029).

## 2. The pending line

A waiting remote request is shown with `"caller":"remote-<name>"` where a local one shows
`"caller":"local-<n>"`, and the console prints "remote client <name>" beside it (FR-034).

## 3. Checking a token

`sha256(token bytes)` compared with each stored hash by the constant-time compare the greeting
uses, over all entries, without stopping. The time does not depend on which entry matched or on
how many leading digits were right (FR-021). A test counts comparisons; it does not time them.

## 4. Records

| When | event | caller | reason | count |
| --- | --- | --- | --- | --- |
| `client add` succeeded | `client_registered` | `remote-<name>` | `registered` | — |
| `client revoke` succeeded | `client_revoked` | `remote-<name>` | `client_revoked` | — |
| a waiting request closed by it | `call` | `remote-<name>` | `client_revoked`, outcome `abandoned` | — |
| tokens refused in a minute | `credentials_refused` | `service` | `unknown_credential` | n |
| a client's bound reached in a minute | `limit_reached` | `remote-<name>` | `rate_limit`, `waiting_limit` | n |
| the endpoint was full in a minute | `limit_reached` | `service` | `connection_limit` | n |

The caller member is "who the record is about" (`src/audit.rs`), so the two owner actions name
the client there. The two differ in what an unwritable record does. `client add` gives access, so
it is refused and nothing is registered. `client revoke` takes access away, so it stands, as the
owner's `revoke` stands (specs/006, `Service::revoke`): refusing it would keep a token in use
because of a full disk. (Changed by the review of PR 1; this section first said that both are
refused. Once a record could not be written, every call is denied in any case.)

A result the provider was still looking up when its client was revoked is dropped: the caller is
told `denied` and the `call` record, after the `client_revoked` one, says `suppressed` and keeps
the reason that had authorized the call, as after `revoke`. A result already released is not
recalled (residual risk RR5).

## 5. Never

A token or any part of one in a file, record, diagnostic, error or test output; a client name
chosen by anything but the owner; a client selected by a header or an argument.

## 6. Rows

CT01 add, list, revoke round trip; CT02 the token appears once and in no file (the directory is
searched); CT03 each refusal word; CT04 a revoked token is refused on the next request; CT05
revoking closes that client's waiting requests within 1 s and no other client's; CT06 the file
survives a restart; CT07 each defect of the file refuses the start; CT08 a file others can
access is refused; CT09 every compare visits every entry; CT10 the records of §4; CT11 nothing
on the remote endpoint or over MCP reaches these commands; CT12 SHA-256 equals the published
vectors.
