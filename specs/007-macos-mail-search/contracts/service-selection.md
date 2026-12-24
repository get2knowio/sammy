# Contract: selecting the provider

**Feature**: `specs/007-macos-mail-search` | **Research**: [R11 to R13](../research.md)

How the owner starts the service with Apple Mail, and what does not change. It extends
`specs/005-local-mcp-search/contracts/cli-and-endpoint.md` and
`specs/006-approvals-revocation-audit/contracts/owner-interface.md` §3; everything those say
about `bridge`, `owner`, the endpoints, the key file and the audit file stands.

## 1. The command line

The usage line (`cli::USAGE`, one line; wrapped here for reading), with the bridge and owner
parts unchanged:

```text
sammy serve --endpoint <path> --policy <file> (--store <file> [--bodies <file>] | --apple-mail)
  --device <id> --audit <file> [--control <path>] [--approval-wait <seconds>]
  [--exit-when-stdin-closes] | sammy bridge --endpoint <path> | sammy owner --control <path>
```

| Given | Result |
| --- | --- |
| `--store <file>`, with or without `--bodies <file>` | The synthetic store, exactly as in spec 006 |
| `--apple-mail` | The Apple Mail provider |
| `--apple-mail` and `--store` | Usage error, status 64 |
| `--apple-mail` and `--bodies` | Usage error, status 64 |
| Neither `--store` nor `--apple-mail` | Usage error, status 64 |
| `--apple-mail` twice, or with a value | Usage error, status 64 |
| `--apple-mail` on `bridge` or `owner` | Usage error, status 64 |

`--apple-mail` takes no value. Options are accepted in any order, as today. Nothing is read from
the environment or from a configuration file.

`cli::Serve` replaces `store: PathBuf` and `bodies: Option<PathBuf>` with
`source: Source`, where `Source` is `Synthetic { store: PathBuf, bodies: Option<PathBuf> }` or
`AppleMail`.

## 2. Start-up with `--apple-mail`

The order of spec 006 (contracts/owner-interface.md §4) with the store steps left out: the
policy is read and accepted; the audit file is opened; the endpoint, and the owner's endpoint if
asked for, are made; the start is recorded; `sammy: serving`.

- Mail is **not** contacted at start. No account is listed, no consent is requested, nothing is
  checked against the policy's bindings. The first contact is the first authorized search.
- On a target where `sammy_mail_apple::SUPPORTED` is false, the line
  `sammy: apple mail unsupported on this platform` is written before `sammy: serving`. The
  service serves; every `mail.search` is answered `unsupported` by the policy core, with no
  provider call.
- On a target without a checked endpoint (Windows), `serve` reports
  `sammy: unsupported on this platform` and exits 69, as before, whichever source is given.

## 3. The policy document

Unchanged in format (`src/policy_file.rs` is not edited). For Apple Mail, a binding is read as:

| Field | Meaning for Apple Mail |
| --- | --- |
| `alias` | As always |
| `account` | Mail's identifier for the account, exactly as Mail reports it |
| `mailbox` | The mailbox's name within that account, exactly as Mail reports it |

A binding whose account or mailbox Mail does not have is not detected at start or at reload; a
search of its alias is answered `unknown_mailbox`. How the owner learns the identifiers is a
documented hand step (native-checklist.md N03) and an open issue (NI-4).

## 4. Inside the program

`src/provider.rs`, with no `cfg`:

| Item | Content |
| --- | --- |
| `Provider` | `Memory(MemoryProvider)` or `AppleMail(AppleMailProvider<SystemTransport>)`. Implements `MailProvider` by delegating `search`, `read` and `preview`. `calls() -> u64`. |
| `ProviderHost` | `Memory(MemoryHost)` or `AppleMail(AppleMailHost)`. Implements `service::Host`. |
| `AppleMailHost` | apple-mail-provider.md §9 |

`main.rs` builds `Service<Provider, ProviderHost>`. Nothing else in `src/` names
`sammy_mail_apple`. `src/` still contains no `Command`, no `cfg(` outside `endpoint/mod.rs`, and
no environment read.

## 5. What a caller sees

Nothing new. `tools/list` is decided by the policy as before. `mail.search` answers with the
schema of spec 005; every code the Apple Mail provider can cause (`unknown_mailbox`,
`unsupported`, `permission_required`, `unavailable`, `provider_failure`) already exists there.
`mail.read` is answered `unsupported` under any policy that allows or asks for it.

## 6. Diagnostics and the audit log

One new fixed line, `diag::Line::AppleMailUnsupported`. No other line, no new audit field, reason
or outcome. A refused consent is recorded as a call that was allowed and failed with
`permission_required`. The orderly stop line counts provider calls as before.
