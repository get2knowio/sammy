# Contract: selecting the provider

**Feature**: `specs/008-windows-mail-search` | **Research**: [R12, R13, R20](../research.md)

How the owner starts the service with classic Outlook, and what does not change. It extends
`specs/007-macos-mail-search/contracts/service-selection.md`; everything that contract and those
of specs 005 and 006 say about `bridge`, `owner`, the endpoints, the key file and the audit file
stands.

## 1. The command line

The usage line (`cli::USAGE`, one line; wrapped here for reading), with the bridge and owner
parts unchanged:

```text
sammy serve --endpoint <path> --policy <file>
  (--store <file> [--bodies <file>] | --apple-mail | --outlook <profile>)
  --device <id> --audit <file> [--control <path>] [--approval-wait <seconds>]
  [--exit-when-stdin-closes] | sammy bridge --endpoint <path> | sammy owner --control <path>
```

| Given | Result |
| --- | --- |
| `--store <file>`, with or without `--bodies <file>` | The synthetic store, exactly as before |
| `--apple-mail` | The Apple Mail provider, exactly as in spec 007 |
| `--outlook <profile>` | The classic Outlook provider, for that profile |
| `--outlook` with `--store`, with `--bodies` or with `--apple-mail` | Usage error, status 64 |
| None of `--store`, `--apple-mail`, `--outlook` | Usage error, status 64 |
| `--outlook` twice, or as the last word with no value | Usage error, status 64 |
| A profile that is empty, longer than 256 characters, not Unicode text, or holds a control character | Usage error, status 64 |
| `--outlook` on `bridge` or `owner` | Usage error, status 64 |

The profile is the next word, whatever it is, as for every other option that takes a value.
Options are accepted in any order. Nothing is read from the environment or from a configuration
file. The profile is never written to a diagnostic, an error or the audit log.

`cli::Source` gains `Outlook { profile: String }`. `cli.rs` applies the profile rule of this
table itself and holds the checked text; `main.rs` turns it into a `sammy_mail_outlook::Profile`
with `Profile::parse` and treats a refusal as a usage error. `tests/independence.rs` keeps the
crate's name out of every file of `src/` but `provider.rs` and `main.rs`.

## 2. Start-up with `--outlook`

The order of spec 007 (its service-selection.md §2).

- Outlook is **not** contacted at start: no process is looked for, no profile is compared, no
  store is listed, nothing is checked against the policy's bindings. The first contact is the
  first authorized search.
- On a target where `sammy_mail_outlook::SUPPORTED` is false (every target on which the service
  can run today), the line `sammy: outlook unsupported on this platform` is written before
  `sammy: serving`. The service serves; every `mail.search` and `mail.read` is answered
  `unsupported` by the policy core, with no provider call.
- On a target without a checked endpoint (Windows), `serve` reports
  `sammy: unsupported on this platform` and exits 69 before reading the policy or creating
  anything, whichever source is given (issue #48). This is the code as it is
  (`src/main.rs`, the first statement of `serve`) and this feature does not change it.

So the two facts never hold together today: where the provider is supported, the service does not
run; where the service runs, the provider is unsupported. **No agent can reach Outlook through
Sammy until issue #48 is settled.** The combination "service runs and provider is supported"
needs no code change in this feature's files when it becomes possible.

## 3. The policy document

Unchanged in format (`src/policy_file.rs` is not edited). For classic Outlook, a binding is read
as:

| Field | Meaning for classic Outlook |
| --- | --- |
| `alias` | As always |
| `account` | The store's fingerprint: SHA-256, as 64 lowercase hexadecimal digits, of the UTF-8 bytes of the store's `StoreID` text exactly as Outlook reports it |
| `mailbox` | The folder's `EntryID` text exactly as Outlook reports it (hexadecimal digits, at most 256) |

A binding of another form is accepted by the policy reader (it does not know which provider will
run) and a search of its alias is answered `unknown_mailbox` without contacting Outlook. A
binding whose store or folder Outlook does not have is likewise found at the search. The owner
obtains both values with `docs/verification/outlook-identifiers.ps1`, a read-only helper that is
not part of the product; a supported way is an open issue (NI-4). The native-check tool's `ids`
subcommand prints Sammy's message identifiers, not these.

## 4. Inside the program

`src/provider.rs`, with no `cfg`:

| Item | Content |
| --- | --- |
| `Provider` | gains `Outlook(OutlookProvider<SystemTransport>)`; delegates `search`, `read`, `preview`; `calls()` |
| `ProviderHost` | gains `Outlook(OutlookHost)` |
| `OutlookHost` | outlook-provider.md §9 |

`main.rs` builds the provider from `Source::Outlook` with `SystemTransport::new()`,
`ProcessKey::new()` and the profile. Nothing else in `src/` names `sammy_mail_outlook`. `src/`
still contains no `Command`, no `cfg(` outside `endpoint/mod.rs`, and no environment read.

## 5. What a caller sees

Nothing new. `tools/list` is decided by the policy as before. Every code the provider can cause
(`unknown_mailbox`, `unsupported`, `permission_required`, `unavailable`, `provider_failure`)
exists in the schema of spec 005. `mail.read` is answered `unsupported` under any policy that
allows or asks for it.

## 6. Diagnostics and the audit log

One new fixed line, `diag::Line::OutlookUnsupported`, text `outlook unsupported on this
platform`. No other line, no new audit field, reason or outcome. A refusal by the Object Model
Guard is recorded as a call that was allowed and failed with `permission_required`.

## 7. Release claims (amendments to spec 010's contracts)

`specs/010-release-verification/contracts/scenario-matrix.md` and `verdict-rules.md` are amended
in the statements below and no others; the rows keep their identifiers.

| Row | Class | Statement after this feature |
| --- | --- | --- |
| configuration `OL` | | `serve --outlook rc-profile`, with the policy file configuration `AM` uses (matrix §0); `tests/readiness/service.rs` gains `Config::Ol` |
| VO01 | A | The usage line names exactly three sources of mail: `--store`, `--apple-mail` and `--outlook <profile>`. (VF01 is the same test.) |
| VO02 to VO05 | N | Unchanged in wording; their state is "not observed" and their reference is `docs/verification/windows.md`, no longer "not built" |
| VO06, VO07 | as they are | Unchanged (#15, #48) |
| VO08 | A | In `OL`, on every platform where the service runs: the line `sammy: outlook unsupported on this platform`, then `sammy: serving` |
| VO09 | A | In `OL`: `mail.search` and `mail.read` under an allowing policy are answered `unsupported`; the orderly stop line counts zero provider calls. Every row the matrix marks `same` in its *AM* column (VN03) is also run in `OL`, on every Unix leg including macOS, by the same code |
| VO10 | A | On a target that is not Unix: `serve --outlook rc-profile` writes `sammy: unsupported on this platform`, exits 69 and creates nothing (added to VP07's commands) |
| VO11 | R | The Outlook contract suite and stand-in tests (`provider_contract::outlook_*`, `outlook_provider`, the crate's own tests) pass; cited as a class-R re-run, never as a native observation |
| VO12 | D | The transport to Outlook is the maintainer's open decision (NI-1) |
| VO13 | D | `mail.read` for classic Outlook is not built (NI-6) |

`verdict-rules.md`: the line that maps #14 and #20 to "OL `not built` → rule 3" becomes "OL rows
`not observed` → rule 4", and the sentence "OL and FED will be `revise` by rule 3" names FED
alone, with OL joining AM under rule 4. The verdict stays **revise**; the statement that no
release may claim classic Outlook stays. The row counts of the matrix's §19 change to match the
rows added. `docs/verification/readiness.md` is regenerated from a run of
`docs/verification/readiness.sh` on the finished tree and names that run; a count taken from an
older run is not kept.
