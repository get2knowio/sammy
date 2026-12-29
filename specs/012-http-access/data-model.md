# Data Model: HTTP Access

**Feature**: `specs/012-http-access` | **Plan**: [plan.md](./plan.md)

## 1. Things

| Thing | Where it lives | Made by | Read by |
| --- | --- | --- | --- |
| Remote endpoint | a Unix socket at the path given to `sammy serve --http-endpoint` | the service | `sammy-http` |
| Clients file | `<that path>.clients`, owner-only | the service | the service |
| Client | an entry of the clients file and of the service's table | the owner, by `client add` | the service, the owner console |
| Token | shown once at the owner console; then only in the agent's own configuration | the service | the service, per request |
| Remote profile | the optional `remote` member of the policy document | the owner | the engine |
| Remote caller | `VerifiedCaller` with origin `RemoteEndpoint`, for one request | `endpoint::serve_remote` | the engine |
| Frame | one request and one answer on a remote-endpoint connection | `sammy-http` | the service |
| Counter | in the service's memory, per client and per minute | the service | the limits, the audit |

## 2. Client

| Member | Form | Rule |
| --- | --- | --- |
| `name` | `[a-z][a-z0-9-]{0,31}` | unique; the only thing about a client in a list, a record or a prompt |
| `registered_at` | `YYYY-MM-DDTHH:MM:SSZ` | the service's clock at `client add` |
| `token_sha256` | 64 lowercase hex digits | SHA-256 of the token's ASCII bytes |

In memory only, never written: calls this minute, requests waiting, requests asked this minute.

## 3. The clients file (schema 1)

```json
{"schema":1,"clients":[{"name":"laptop-agent","registered_at":"2026-12-28T16:00:00Z","token_sha256":"<64 hex>"}]}
```

- Strict: a repeated key, an unknown member, a wrong type, a repeated name, a repeated hash (one
  token under two names would outlive the revocation of one), more than 32 clients
  or a file over 16 KiB is a refusal to start (exit 73), never a partial load.
- Absent file: no clients. It is created by the first `client add`.
- Owner-only: created 0600 in a 0700 directory; a file others can access is refused, as the
  audit file is.
- Written whole to a new file in the same directory, then renamed over the old one.
- **Room for later.** Schema 1 refuses unknown members on purpose, so a later member cannot be
  silently ignored by an older program. Schema 2 (issues #116, #114) adds optional `expires_at`
  and `profile` per client; a schema-2 program reads schema 1 and writes schema 2 only after the
  owner uses a new command. "Last used" is not in this file: it would mean a write per request.

**Schema 2** (issue #116): as schema 1, and a client may have `"expires_at":"YYYY-MM-DDTHH:MM:SSZ"`.
Written while some client has one. In memory only, also: when the last request of a client was
accepted, whether its token has been found expired, and when it ends on the clock that never goes
back.

## 4. Token

`sammy1-` followed by 64 lowercase hex digits (32 random bytes). 71 characters. The prefix lets
the gate refuse a malformed credential without asking the service, and names the format's
version. Lifetime: until `client revoke`. States: issued → (revoked). No renewal: revoke and add.

## 5. The policy document

```json
{"schema":1,"revision":7,"profile":"local","mailboxes":[...],"rules":[...],
 "remote":{"rules":[{"id":"remote-search","operation":"mail.search","effect":"allow","mailboxes":["personal-inbox"]}]}}
```

`remote` is optional. Its `rules` have the form of the local rules and name the same mailbox
aliases. Rule ids are unique across both lists. Without `remote`, or with an empty list, every
remote call is denied with `operation_not_granted` (default deny), whatever the local rules say.

## 6. Core types (the only core changes)

| Type | Today | After |
| --- | --- | --- |
| `Origin` | `LocalEndpoint` | `LocalEndpoint`, `RemoteEndpoint` |
| `Profile` | `Local` | `Local`, `Remote` |
| `VerifiedCaller` | `local_endpoint()` | and `remote_endpoint()` |
| `PolicyDraft` | `rules` | and `remote_rules` (empty when the document has no `remote`) |
| `Policy` | one rule list | one per profile |

The core does not learn the client's name. The name travels beside the caller, in the service.

## 7. Audit

| Member | Change |
| --- | --- |
| `caller` | `remote-<name>` for a remote call; `local-<n>`, `owner`, `service` unchanged |
| `event` | new: `client_registered`, `client_revoked`, `credentials_refused`, `limit_reached` |
| `reason` | new: `registered`, `client_revoked`, `unknown_credential`, `rate_limit`, `waiting_limit`, `connection_limit`; `credential_expired` (issue #116) |
| `count` | a fourteenth member, a number, present only on `credentials_refused` and `limit_reached` |

A counted event is written when the first one of a minute happens and again at the end of that
minute if more followed, with the count for the minute. `limit_reached` names the client;
`credentials_refused` has caller `service`, because no client was identified.

## 8. States of a remote request

```text
accepted → credential checked → [refused: credential | limit | busy]
         → strict reading → [silent | refusal reply]
         → decided → allowed → provider → reply
                   → denied → reply
                   → ask → waiting → approved → (caller still there?) → provider → reply
                                   → denied | timed out | revoked | client revoked | caller gone → reply or nothing
```

Every waiting state ends by itself within the service's waiting time.

## 9. Requirements to things

| Requirement | Thing |
| --- | --- |
| FR-014 to FR-021 | client, token, clients file |
| FR-025 to FR-029 | policy document, core types |
| FR-030 to FR-033 | audit |
| FR-034 to FR-040 | states of a remote request |
| FR-041 to FR-044 | counters |
| FR-072 to FR-076 | remote endpoint, frame, remote caller |
