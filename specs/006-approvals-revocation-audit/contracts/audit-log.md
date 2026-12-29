# Contract: the audit log

**Feature**: `specs/006-approvals-revocation-audit` | **Spec**: [../spec.md](../spec.md) FR-037 to FR-046 | **Research**: R13, R14, R15

## 1. What it is

One file on the owner's device, named by the owner with `sammy serve --audit <file>`, to which
the service appends one line per event. It records what was decided and what came of it. It
records nothing of what was asked for or returned.

It is not the diagnostics. Those stay on standard error, as spec 005 defines them, and say what
a caller was told. The audit log is never written to standard output or standard error.

## 2. The file

| Aspect | Rule |
| --- | --- |
| Where | Only where the owner says. `--audit` is required; there is no default location |
| Created | If absent: by `endpoint::private_append`, with mode `0600` |
| Reused | If present: it must be a regular file, not reached through a link, with no group or other permission bit, owned by the owner of its directory. Otherwise `sammy: audit file not restricted`, status 73, and nothing is served |
| Written | Appended only. One `write_all` of one whole line per record, under one lock, so lines from concurrent calls do not interleave. Never truncated or rewritten. Nothing is read back but the last byte of an existing file at the start: if it is not a line feed, because a run ended in a partial write, one is appended, so that the partial line does not swallow the next record |
| Flushed | Each record is handed to the operating system before the reply it belongs to is released. It is not forced to disk: an operating-system crash or power loss can lose the last records; killing the service does not lose records already written |
| Failure | If a record cannot be written: the reply of the call it belongs to becomes `denied` and its result is dropped; a flag is set; every later `tools/call` is answered `denied` before the policy is consulted and without a provider call, and so is a call that was waiting for the owner, even if it is then approved; `sammy: audit write failed` is written once. Only a restart clears the flag |
| Retention | Sammy never rotates, truncates or deletes the file. It grows by at most 512 bytes per record. The owner archives or removes it while the service is stopped; a service started on a moved or removed path creates a new file |
| Who can read it | The owner's account, and any process running as it. It is **not** protected from such a process and is **not** tamper-evident (issue #6) |
| Platform | The file's creation and check are `cfg(unix)`. The record's format and content are platform-neutral: `audit::AuditLog<W: Write>` writes to any writer |

## 3. The record

One JSON object on one line, UTF-8, ASCII only, ended by a line feed, with exactly these members
in this order:

| Member | Type | Values |
| --- | --- | --- |
| `v` | number | `1` |
| `seq` | number | 1, 2, 3, … within this run of the service, with no gap |
| `time` | string | `YYYY-MM-DDTHH:MM:SSZ`, UTC, from the service's clock |
| `event` | string | §4 |
| `caller` | string | `local-<n>` (§5), `owner`, or `service` |
| `tool` | string or null | `mail.search`, `mail.read`, `mail.send`, or `other` for any name that is not one of the three; null for events that are not about a tool |
| `decision` | string or null | `allow`, `ask`, `deny`; null for events that are not a decision |
| `reason` | string | §6 |
| `outcome` | string or null | `served`, `refused`, `failed`, `suppressed`, `abandoned` (amended by spec 011); null where nothing was dispatched or refused |
| `error` | string or null | a provider error code: `unknown_mailbox`, `unknown_message`, `unsupported`, `permission_required`, `unavailable`, `provider_failure` |
| `rule` | string or null | the identifier of the owner's rule that decided |
| `revision` | number or null | the policy revision that decided |
| `approval` | string or null | `a-<n>` |

A record is at most 512 bytes. Every value is a member of a closed set, a counter, a time, or an
identifier the owner wrote in the policy (`rule`, whose grammar is lowercase letters, digits and
hyphens, and `revision`). A rule identifier is the owner's text: if the owner spelled an alias
inside it, that spelling is in the record because the owner put it there, not because a caller
sent it.

**Amended by spec 011 (2026-12-27)** ([`specs/011-no-orphaned-work`](../../011-no-orphaned-work/contracts/abandoned-requests.md)):
`outcome` gained `abandoned` and `reason` gained `caller_gone` (§6). `served` means that the
result was released by the core towards the caller's connection, after the record was written.
It does not say that the caller received it: Sammy records no delivery, and a reply handed to the
operating system can still be lost with its reader. The sets of `reason` and `outcome` values may
gain members without a change of `v`; members, order and existing meanings do not change.

Once a record cannot be written nothing further is written, so a call refused because the
audit failed has no record; the last line of the file and the diagnostic are the evidence.

**Never in a record**: an argument value; a mailbox alias; a message identifier; the search
text; a tool name as sent; an unknown key; a claimed client name or version; a sender, subject,
body or received time; an account or mailbox name; a path; the key; text produced by a parser.

In code, `audit::Record` has no field of type `String` or `&str` that can be filled with
arbitrary text: each field is an enum, a number, `Option<RuleId>`, `Option<PolicyRevision>` or a
counter. The line is built by `Record::line()`.

**Changed by spec 012** ([`specs/012-http-access`](../../012-http-access/contracts/clients-and-tokens.md) §4):
`caller` gained `remote-<name>`, a registered client of the remote endpoint, where `<name>` is
the owner's name for it (`[a-z][a-z0-9-]{0,31}`); `event` and `reason` gained the values of §10.
A record of one of the two counted events, and no other, has a fourteenth member after
`approval`: `count`, a number. Every other record is as it was.

## 4. Events

| `event` | Written | `caller` | Fields set |
| --- | --- | --- | --- |
| `service_started` | after the endpoints are in place | `service` | `reason` `started`; `revision` |
| `service_stopped` | on an orderly stop | `service` | `reason` `stopped` |
| `call` | once for every `tools/call` whose `name` is a string and whose `arguments` is an object, when its outcome is known and before its reply is released | `local-<n>` | all that apply |
| `approval_requested` | when a request starts waiting | `local-<n>` | `tool`; `decision` `ask`; `reason` `awaiting_owner`; `rule`; `revision`; `approval` |
| `approval_answered` | when the owner approves or denies | `owner` | `tool`; `reason` `approved` or `denied_by_owner`; `approval` |
| `revoked` | on the owner's `revoke` | `owner` | `reason` `revoked` |
| `policy_reloaded` | on the owner's `reload` | `owner` | `reason` `installed`, `unchanged` or `locked`; `revision` when installed |
| `owner_attached`, `owner_detached` | when an interface is accepted, and when it leaves | `owner` | `reason` `attached` or `detached` |
| `owner_rejected` | a connection to the owner's endpoint failed the greeting | `owner` | `reason` `bad_greeting` |

A call that is not a `tools/call`, or whose shape the MCP layer refuses before a tool is named
(spec 005's E2, E4, E6), writes no record: nothing was decided.

A call the MCP layer refuses for a repeated argument key writes a `call` record with `decision`
`deny`, `reason` `invalid_request`, `outcome` `refused`.

## 5. The pseudonymous caller

`local-<n>`: `n` is the ordinal, from 1, of the MCP connection the call arrived on, counted by
the service since it started. It is assigned when the connection is accepted, beside the
verified caller, and is the same for every record of that connection. It contains nothing the
client sent. It does not identify a client across connections or across runs; the
`service_started` record separates runs.

## 6. Reasons

For a `call`, by decision:

| `decision` | `reason` | `outcome` |
| --- | --- | --- |
| `allow` | `allowed_by_rule` | `served`, `failed` (with `error`), `refused` (`reason` then `policy_changed`), `suppressed` |
| `ask` | `approved` | `served`, `failed`, `suppressed`; or `refused` with `reason` `grant_expired`, `grant_mismatch`, `policy_changed`, `unsupported` or `permission_required` in place of `approved` |
| `ask` | `denied_by_owner`, `approval_timeout`, `approval_unavailable`, `revoked`, `policy_changed` | `refused` |
| `ask` | `preview_failed` (with `error`) | `refused` |
| `ask` | `caller_gone` (the caller's input ended; amended by spec 011) | `abandoned` |
| `deny` | a reason code of the core: `unknown_caller`, `policy_unavailable`, `unknown_operation`, `operation_not_granted`, `operation_denied`, `operation_unavailable`, `invalid_request`, `denied_by_rule`, `no_matching_rule`, `unsupported`, `permission_required` | `refused` |

**Amended by spec 011 (2026-12-27).** A request whose caller has gone has one `call` record with
`caller_gone` and `abandoned`, and its `approval` number if one was given: none if the caller was
gone before the owner was asked (and then there is no `approval_requested` record either). If the
owner's approval was accepted before the departure was noticed, the `approval_answered` record
with `approved` stands and the `call` record follows it with `caller_gone` and `abandoned`; no
record says `served`. `abandoned` is used with `caller_gone` and with nothing else, and
`caller_gone` on a `call` record and nowhere else.

`invalid_request` does not carry the field name. A `suppressed` outcome keeps the reason that
authorized the dispatch (`allowed_by_rule` or `approved`): what suppressed it is the `revoked` or
`policy_reloaded` record that precedes it.

The complete set of `reason` values is the union of this table, §4, and the core's
`Reason::code()` values. `audit::ReasonCode` is one enum; a test lists it against this file.

**Amended by spec 012.** `abandoned` is also used on a `call` record of a remote caller whose
client the owner revoked while the call was on its way, with `reason` `client_revoked`; so
`abandoned` goes with `caller_gone` or with that, and with nothing else. A result that the
provider was still looking up when the client was revoked is `suppressed`, and what suppressed it
is the `client_revoked` record before it.

## 7. Example

```text
{"v":1,"seq":1,"time":"2026-12-24T10:00:00Z","event":"service_started","caller":"service","tool":null,"decision":null,"reason":"started","outcome":null,"error":null,"rule":null,"revision":1,"approval":null}
{"v":1,"seq":2,"time":"2026-12-24T10:00:05Z","event":"owner_attached","caller":"owner","tool":null,"decision":null,"reason":"attached","outcome":null,"error":null,"rule":null,"revision":null,"approval":null}
{"v":1,"seq":3,"time":"2026-12-24T10:00:09Z","event":"call","caller":"local-1","tool":"mail.search","decision":"allow","reason":"allowed_by_rule","outcome":"served","error":null,"rule":"search-personal-inbox","revision":1,"approval":null}
{"v":1,"seq":4,"time":"2026-12-24T10:00:12Z","event":"approval_requested","caller":"local-1","tool":"mail.read","decision":"ask","reason":"awaiting_owner","outcome":null,"error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-1"}
{"v":1,"seq":5,"time":"2026-12-24T10:00:20Z","event":"approval_answered","caller":"owner","tool":"mail.read","decision":null,"reason":"approved","outcome":null,"error":null,"rule":null,"revision":null,"approval":"a-1"}
{"v":1,"seq":6,"time":"2026-12-24T10:00:20Z","event":"call","caller":"local-1","tool":"mail.read","decision":"ask","reason":"approved","outcome":"served","error":null,"rule":"read-asks-each-time","revision":1,"approval":"a-1"}
{"v":1,"seq":7,"time":"2026-12-24T10:00:31Z","event":"call","caller":"local-1","tool":"other","decision":"deny","reason":"unknown_operation","outcome":"refused","error":null,"rule":null,"revision":1,"approval":null}
```

## 8. Reading it

The file is for the owner: any tool that reads JSON lines. Sammy has no command that reads,
searches or exports it.

## 9. The scan

`tests/audit_log.rs` S01 runs one session containing every outcome of §6 with these seeded
strings, each distinct and each containing `synthetic-marker-7f3a`:

| Position | Seeded in |
| --- | --- |
| argument value | the `subject_contains` of a search; the `id` of a read (in identifier syntax) |
| argument key | an unknown key of a refused call |
| tool name | an unknown tool's name |
| claimed name, claimed version | `clientInfo` |
| message subject, sender name, sender address, body | a store built for the test |
| owner's endpoint | a wrong key in a rejected greeting |

It then asserts that none of them, and no `id`, `subject`, sender `name`, sender `address` or
body of any message of the test's store and of the fixture store, occurs in: the audit bytes;
every diagnostic line; and every reply that is an error (protocol or tool-level). It also
asserts that every record parses, has exactly the thirteen members in order, uses only values of
§3 to §6, is at most 512 bytes, and that the `call` records equal in number the calls made.

## 10. What spec 012 adds

*Changed by spec 012.*

| `event` | Written | `caller` | `reason` | `count` |
| --- | --- | --- | --- | --- |
| `client_registered` | a client was registered. If it cannot be written, the client is not registered | `remote-<name>` | `registered` | — |
| `client_revoked` | a client was revoked. Like `revoked`, the act stands whether or not it can be written; it is also written when the clients file could not be, because the client is then out of use until the service stops | `remote-<name>` | `client_revoked` | — |
| `call` | a request closed, or refused, because its client was revoked; `outcome` `abandoned` | `remote-<name>` | `client_revoked` | — |
| `credentials_refused` | tokens that are no client's | `service` | `unknown_credential` | how many |
| `credentials_refused` | a registered client's token presented after it expired (issue #116) | `remote-<name>` | `credential_expired` | how many |
| `call` | a request closed, or refused, because its client's token expired; `outcome` `abandoned`, or `suppressed` for a result or an error the provider gave (the error is not recorded) | `remote-<name>` | `credential_expired` | — |
| `limit_reached` | a client's bound on calls in a minute, or on requests put before the owner in a minute | `remote-<name>` | `rate_limit` | how many |
| `limit_reached` | a client's bound on requests waiting at once | `remote-<name>` | `waiting_limit` | how many |
| `limit_reached` | the remote endpoint had no free place | `service` | `connection_limit` | how many |

A counted event is written when the first one of a minute happens, with `count` 1, and again at
the end of that minute if more followed, with the count for the whole minute. A minute not yet
over at an orderly stop is written then; one not yet over when the service is killed loses the
second record. A call refused by a bound has no `call` record. A connection that sends no
request at all (contracts/remote-endpoint.md §2) has no record: it is counted in memory only.

`tool` and `decision` of a remote caller's records are as for a local one.
