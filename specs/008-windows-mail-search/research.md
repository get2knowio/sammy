# Research: Implement Windows Mail Search

**Feature**: `specs/008-windows-mail-search` | **Spec**: [spec.md](./spec.md) | **Plan**: [plan.md](./plan.md)

Written in a Linux container on 2026-12-26, on branch `008-windows-mail-search` off `a194101`
(version 0.4.0). **No Windows host, no Outlook and no prepared profile existed, and the
maintainer has said none will be provided for this run. Nothing below was run against Outlook or
on Windows.** No design in this document has been executed: each decision is an expectation for
the implementation to test, and for a person to verify natively.

## How to read the labels

| Label | Meaning |
| --- | --- |
| **observed** | Seen in this run, with the command or the file named. In this document that can only be about the repository's code as read. |
| **documented** | Stated by a source that was retrieved in this run or in decision 02, named by its identifier. Not seen to be true. |
| **inferred** | A conclusion from documented statements. Not seen to be true. |
| **unverified** | From general familiarity only, or an expectation. No source was retrieved. To be treated as a guess until a native step or a CI leg observes it. |

A decision headed **Review** rests on an assumption made on the maintainer's behalf.

## What was read

- The prompt `specs/prompts/SP-008-windows-mail-search.md`; `AGENTS.md`, `README.md`,
  `SECURITY.md`, `.specify/memory/constitution.md`.
- `docs/decisions/02-mail.md`, sections 5, 10 to 14 (the Outlook findings and probe steps W1 to
  W13, O1 to O4); `docs/decisions/01-trust.md`, `03-mcp.md`.
- All of `specs/007-macos-mail-search/` and the code it produced: `crates/sammy-mail-apple/`,
  `src/provider.rs`, `src/cli.rs`, `src/diag.rs`, `src/main.rs`, `tests/provider_contract.rs`,
  `tests/apple_mail_provider.rs`, `tests/apple_mail_executable.rs`, `tests/support/`,
  `examples/apple_mail_native_check.rs`, `docs/verification/macos.md`.
- `specs/010-release-verification/contracts/` (scenario-matrix.md §0, §15, §16; verdict-rules.md
  §3, §6), `tests/release_claims.rs`, `tests/readiness/`, `docs/verification/readiness.md`.
- `tests/independence.rs`, `tests/workspace_layout.rs`, `.github/workflows/ci.yml`,
  `release-please-config.json`, `Cargo.toml`.
- Issues #14, #15, #48 and, for the analogous questions of spec 007, #13, #17, #19, #20, #21,
  #23, #49, #65 to #70 and #72, with their comments (GitHub REST).

## Sources

Decision 02's Microsoft sources keep their identifiers there (M1 to M27; status
`retrieved-from-mirror`, VBA-Docs commit `98410e36`). Retrieved in this run, from
`raw.githubusercontent.com` (the published pages on `learn.microsoft.com` are refused by this
session's network policy, so these are repository texts, not the published pages):

| Id | Page | Repository and commit |
| --- | --- | --- |
| X1 | `NameSpace.CurrentProfileName` | MicrosoftDocs/VBA-Docs `98410e36`, `api/Outlook.NameSpace.CurrentProfileName.md` |
| X2 | `NameSpace.GetFolderFromID` | same, `api/Outlook.NameSpace.GetFolderFromID.md` |
| X3 | `Folder.StoreID`, `Store.StoreID`, `Folder.EntryID` | same, `api/Outlook.Folder.StoreID.md`, `Outlook.Store.StoreID.md`, `Outlook.Folder.EntryID.md` |
| X4 | `Table.GetRowCount` | same, `api/Outlook.Table.GetRowCount.md` |
| X5 | `Table.GetNextRow`, `Table.EndOfTable`, `Row.GetValues` | same, `api/Outlook.Table.GetNextRow.md`, `Outlook.Table.EndOfTable.md`, `Outlook.Row.GetValues.md` |
| X6 | `Columns.Add`, `Columns.RemoveAll` | same, `api/Outlook.Columns.Add.md`, `Outlook.Columns.RemoveAll.md` |
| X7 | `NameSpace.CompareEntryIDs` | same, `api/Outlook.NameSpace.CompareEntryIDs.md` |
| X8 | `Store.GetSearchFolders` | same, `api/Outlook.Store.GetSearchFolders.md` |
| X9 | "Get and sign in to an instance of Outlook" | MicrosoftDocs/office-developer-client-docs `eedbd61c`, `docs/outlook/pia/how-to-get-and-log-on-to-an-instance-of-outlook.md` |
| X10 | `about_PowerShell_exe` (5.1) | MicrosoftDocs/PowerShell-Docs `7fc681d1`, `reference/5.1/Microsoft.PowerShell.Core/About/about_PowerShell_exe.md` |
| X11 | `about_Execution_Policies` (5.1) | same, `.../About/about_Execution_Policies.md` |
| X12 | `about_Language_Modes` (5.1) | same, `.../About/about_Language_Modes.md` |

Re-read in this run from decision 02's list: M1 (security behaviour), M2 (protected properties
and methods), M3 (security warnings), M5 (`Folder.GetTable`), M7 (default table columns), M8
(unsupported table properties), M9 (property value representation), M22 (`NameSpace.Logon`).

**Not retrieved** (unverified wherever they are relied on): any page on Windows Script Host,
AMSI, Windows Defender Application Control, COM activation across bitness, the Running Object
Table and integrity levels, the MAPI property tags used (R6), the numeric value of
`MAPI_E_NOT_SUPPORTED`, and anything about new Outlook beyond decision 02's M25.

## Prerequisites

| Prerequisite | State found (observed, by reading the tree at `a194101`) |
| --- | --- |
| Spec 002, the mail contract | present: `docs/decisions/02-mail.md`, `fixtures/mail/`, `tests/mail_contract.rs` |
| Spec 005, the served path | present on Linux and macOS; **unsupported on Windows** (`src/endpoint/mod.rs` chooses `unsupported.rs` for `cfg(not(unix))`; `src/main.rs` returns `Line::Unsupported`, status 69, before anything is opened; issue #48 open) |
| Spec 007, the adapter shape and the contract suite | present; natively unverified (`docs/verification/macos.md`) |
| Spec 010, the release-claims suite | present; pins "classic Outlook is not built" (VO01) |
| A Windows host with classic Outlook and a prepared profile | **missing**. Recorded as a gap; only independent checks continue |

## The code as it is

Each anchor was read on the branch.

| Anchor | What it is |
| --- | --- |
| `crates/sammy-core/src/mail.rs` | `MailProvider` (`search`, and `read`/`preview` with `Unsupported` defaults), `MailError`, `SearchRequest`, `SearchResult`, `MessageSummary::new`, `Sender::new`, `MessageId::parse`, `ReceivedAt` |
| `crates/sammy-core/src/policy.rs:33`, `:237` | `MAX_TARGET = 256`; `is_target`: a binding's account and mailbox are 1 to 256 characters with no control character |
| `crates/sammy-core/src/policy.rs:376-404` | `Binding::account()`, `Binding::mailbox()`: opaque text "in the form the provider understands" |
| `crates/sammy-mail-apple/src/provider.rs` | the model: lock, `Target` from `Authorized::binding()`, one `Transport::run`, strict parse, normalize, then read the request and filter, sort, truncate |
| `crates/sammy-mail-apple/src/transport/mod.rs` | `Transport`, `TransportError`, `Target`, `SystemTransport`; `runner` gated `cfg(any(target_os = "macos", all(unix, test)))`, `system` gated `cfg(target_os = "macos")` |
| `crates/sammy-mail-apple/src/transport/runner.rs` | the bounded runner and the workspace's only `Command::new`; private to that crate; working directory `/` |
| `crates/sammy-mail-apple/tests/independence.rs` | D11, D12: the manifest lists the core alone; one `Command::new`; `cfg(` only in `lib.rs` and `transport/mod.rs` |
| `src/provider.rs` | `Provider::{Memory, AppleMail}`, `ProviderHost`, `AppleMailHost` (permission `Granted`, search by `sammy_mail_apple::SUPPORTED`) |
| `src/cli.rs:11-14`, `:41-52`, `:159-218` | `USAGE`; `Source::{Synthetic, AppleMail}`; `parse` with the `(apple_mail, store, bodies)` match |
| `src/diag.rs:79`, `:130` | `Line::AppleMailUnsupported`, "apple mail unsupported on this platform" |
| `src/main.rs:134-136`, `:149-152`, `:209-211` | `serve` refuses first where `!endpoint::SUPPORTED`; builds the provider from `Source`; emits the unsupported line |
| `tests/support/provider_contract.rs` | `ProviderUnderTest { build, calls, OWN_IDS }`, `ContractStore`, the `contract!` macro with rows P01 to P14; engines come from `support::engine("all-bound")` and similar, whose bindings are the literal names `personal`, `work`, `INBOX`, `Archive` |
| `tests/independence.rs:41-66`, `:77-93`, `:97-108`, `:211-224` | five dependency names; no `Command::new`, `env::var` or `unsafe` under `src/`; `cfg(` only in `endpoint/mod.rs`; `sammy_mail_apple` named only in `provider.rs` and `main.rs` |
| `tests/workspace_layout.rs:35-44` | each member is a default member, by name |
| `tests/readiness/expect.rs:9`, `tests/executable.rs:12`, `tests/apple_mail_executable.rs:88`, `src/diag.rs:161`, `src/cli.rs:356`, `README.md:41` | every place that quotes the usage line |
| `tests/release_claims.rs:520-530`, `:532-`, `:3210-` | VO01/VF01 (the usage line), VP07 (not Unix: three commands unsupported), the module `apple_mail_off_macos` (VN01 to VN03) |
| `tests/readiness/service.rs:26-34` | `Config::{Ref, Can, CanSo, CanSa, CanWb, Am}` |
| `docs/verification/readiness.md` §3, §5, §8, the VO table | "classic Outlook: revise, rule 3"; "Spec 008: not built"; VO01 to VO07 |
| `release-please-config.json` | one `Cargo.lock` extra-file entry per workspace package |
| `.github/workflows/ci.yml` | six test legs, each clippy, test, release build; `windows-latest` and `windows-11-arm`. Not edited by this feature |

The local toolchain differs from CI's (spec 007 found clippy 1.101 on CI stricter than the
container's): the lint result that counts is CI's.

## Decisions

### R1. Outlook is reached through Windows PowerShell and one fixed script — Review, and an owner decision

**Decision.** The real transport, compiled into the product only for Windows, starts
`C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe` with the arguments `-NoLogo`,
`-NoProfile`, `-NonInteractive`, `-Sta`, `-Command` and the fixed script's text, in that order
and nothing after. The script obtains the running Outlook's object model through COM, reads one
table and writes one answer to its standard output.

**Why.** The prompt says "through the Outlook COM object model". Calling COM from Rust needs
either `unsafe` code or a crate that contains it (`windows`, `windows-sys`: both make every COM
call site `unsafe`). The workspace forbids the first (`unsafe_code = "forbid"`, constitution III)
and the feature may add no dependency (the core has none; the product has two). Spec 007 met the
same wall on macOS and chose the system's script runner with a fixed, compiled-in script; issue
#65 records that choice as the maintainer's, still open. The same reasoning and the same open
decision apply here.

**Alternatives considered.**

| Route | Why not |
| --- | --- |
| The `windows` or `windows-sys` crate, or raw FFI | `unsafe` at every call; a dependency. The maintainer's decision (proposed issue NI-1) |
| Windows Script Host (`cscript.exe //E:JScript`) | It runs a script **file** (unverified, from familiarity; no page retrieved), so the fixed text would have to be written to disk and could be replaced between the write and the run; the provider crate would also need file access, which its structure test forbids. Windows Script Host can be disabled per machine (unverified) |
| `powershell.exe -EncodedCommand` | Documented (X10) and free of quoting questions, but the readable script disappears from the process's command line, and encoded commands are what security products look for (unverified). The plain text is preferable for a tool whose claim is that it sends one reviewable request |
| `powershell.exe -Command -` (script on standard input) | Documented (X10): "the input is parsed and executed one statement at a time, as though they were typed". A multi-line function body typed at a prompt behaves differently from a script; too fragile to design blind |
| `powershell.exe -File` | Needs a file, and is subject to the execution policy (X11) |
| `pwsh` (PowerShell 7) | Not part of Windows; `Marshal.GetActiveObject` is absent from its runtime (unverified) |
| `mshta.exe`, `wmic`, `rundll32` | Not designed for this; user-interface hosts or deprecated |
| Return `unsupported` on Windows | Delivers no provider. The prompt reserves this for "the API cannot enforce the approved scope", which R7 and R8 address |

**What is documented.** A string given to `-Command` is executed as PowerShell code, and "all
arguments following it are interpreted as part of the command" (X10): this is why nothing follows
the script and why no value is ever an argument (R3). `-NoProfile` "doesn't load the PowerShell
profile"; `-NonInteractive` makes PowerShell's own prompts errors; `-Sta` is the default since
3.0 and is given explicitly (X10). Under the default `Restricted` execution policy PowerShell
"permits individual commands, but doesn't allow scripts", meaning script files (X11): a command
string is not a script file, so no execution-policy option is needed, and none is passed. Sammy
never passes `-ExecutionPolicy`.

**What is unverified** (each a row of the Windows CI harness, R17, or of the native checklist):
that the Rust standard library's argument quoting delivers a multi-line script text to
`powershell.exe` intact (the script therefore contains no double quote, backslash or backtick,
R8); that PowerShell starts with the fixed environment of R2; that nothing but the answer reaches
standard output; that Windows PowerShell 5.1 is at that path on every supported Windows,
including the ARM64 runners; that a console window does not appear when the service has no
console.

**What keeping it costs.** PowerShell is a general interpreter: the allow-list test (R8) is
reviewed text, not a sandbox. Security products may flag or block a program that starts
PowerShell with a long command (unverified; native row NW24). Under AppLocker or Windows Defender
Application Control PowerShell runs in ConstrainedLanguage mode, where "the user can't access
PowerShell, .NET, or COM APIs" (X12): there the helper cannot work, and the expected answer is
`provider_failure` (unverified; proposed issue NI-7 asks whether it should be `unsupported`).
Sammy never tries to leave that mode. **Whether to keep this route is the maintainer's decision
(NI-1).** The transport seam (R5) lets the provider's logic and tests survive either answer.

### R2. A fixed path and a fixed environment; nothing is read from Sammy's environment — Review

**Decision.** The program path is the constant above. The child's environment is cleared and set
to exactly: `SystemRoot=C:\Windows`, `windir=C:\Windows`, `SystemDrive=C:`, and the three
variables of R3. The working directory is `C:\Windows`. Standard input is null, standard error is
discarded unread, standard output is a pipe read up to the bound.

**Why.** Spec 007's rule: no search path chooses what runs, and nothing of the launching
environment reaches the helper. On Windows an inherited environment can carry variables that make
a .NET process load code (profiler variables; unverified) or change where PowerShell finds
modules. A cleared environment is known to break Windows programs that need `SystemRoot`
(unverified, from familiarity), so three constants that do not depend on the user are set. The
crate reads no environment variable (its structure test forbids `std::env`), and there is no safe
way to ask Windows where it is installed, so the location is a constant.

**Cost.** A Windows installed elsewhere than `C:\Windows` cannot be served: the program is not
found and the answer is `unavailable` (proposed issue NI-2). If PowerShell or COM needs a
per-user variable (`USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `TEMP`), the helper fails: the
Windows CI harness shows whether PowerShell itself starts and runs the script's logic this way;
only the native checklist (NW21) shows whether COM to Outlook works this way.

**If the harness fails on CI for this reason**, the implementer may add further constants that do
not depend on the user or the caller (for example `TEMP=C:\Windows\Temp`), recording each. A
variable that depends on the user may not be added: that requires reading the environment or
`unsafe` code, and is the maintainer's decision (NI-2).

### R3. The three values travel as environment variables, as hexadecimal text, never as arguments or script text — Review

**Decision.** `SAMMY_OUTLOOK_PROFILE` holds the owner's profile name as four lowercase
hexadecimal digits per UTF-16 code unit; `SAMMY_OUTLOOK_STORE` holds the binding's account, which
must be 64 lowercase hexadecimal digits; `SAMMY_OUTLOOK_FOLDER` holds the binding's mailbox,
which must be 2 to 256 hexadecimal digits. The provider checks the two binding values before
anything is started; a value of another form is `unknown_mailbox` with zero transport calls. The
script reads the three with the `$env:` syntax and compares them as text.

**Why.** Arguments after `-Command` become code (X10), so they cannot carry values. An
environment variable's value is data: PowerShell does not parse it. Making every value
hexadecimal means that even a mistake in the script could not turn a binding value into anything
but digits. The search text, the limit and the alias are not among the values at all: the
provider does not read the request until the transport has returned (the rule of spec 007, row
O03).

### R4. Sammy fetches the bound folder's headers through a read-only table and filters them itself — Review

**Decision.** The script calls `Folder.GetTable('', 0)` on the one resolved folder, replaces the
default columns with six, and reads every row. Matching, ordering, the tie-break and the limit
are applied in Rust, as in spec 007. A folder with more than 5,000 rows is `unsupported`.

**Why a table.** A `Table` is "a read-only dynamic rowset" (M6), the strongest read-only
statement in the object model, and it "returns items in the parent Folder" (M5): one folder by
construction. A blank filter returns all visible items (M5). No item object is created, so no
item property, body or attachment is within reach of the script's terms. `Items.Restrict`,
`Items.Find`, `Table.Restrict`, `Table.FindRow`, `Table.Sort` and `AdvancedSearch` are never
used: decision 02 records that an Outlook-side subject filter ignores "RE: " and "FW: " prefixes
and compares case in a way documented only by example, so filtering there could not meet the
contract, and a filter built from the agent's text would be exactly the "unescaped query
construction" the prompt forbids.

**What it costs.** `Columns.Add` is a protected method (M2): under the Object Model Guard it can
raise the address-book warning (R9). Table text is cut: "string values longer than 255 bytes will
be truncated at the first 255 characters" (M9). The contract's own bound is 255 characters, so if
the cut is by characters the table meets it exactly; if it is by bytes, a long non-ASCII subject
comes back shorter than the contract requires and a match could be missed. This is issue #18 and
native row NW17; if bytes are observed, the provider must read those subjects another way or
report `unsupported` (decision 02 §12). `GetRowCount` "may not be able to determine the number of
rows" on a large table and then returns an error (X4): that is `provider_failure`.

**The columns** (R6 gives the names): the entry identifier, the delivery time, the subject, the
sender's name, the sender's address type and the sender's address.

### R5. A transport seam: everything but the process start is platform-neutral

**Decision.** As spec 007: `Transport::run(&FixedScript, &Target) -> Result<Vec<u8>,
TransportError>` is the only thing that differs between a test and a Windows host.
`SystemTransport` exists on every target and returns `Unsupported` off Windows. The bounded
runner is compiled into the product only for Windows and, unlike spec 007's, into the crate's
unit tests on **every** target (`cfg(any(target_os = "windows", test))`), with the working
directory and the environment as parameters, so that its deadline, bound and reaping are tested
on Linux, where this run happens, as well as on the Windows legs.

### R6. The script's Outlook terms, and what each rests on

| Term | Used for | Label |
| --- | --- | --- |
| `Process.GetProcessesByName('OUTLOOK')`, `Marshal.GetActiveObject('Outlook.Application')` | attach to a running classic Outlook, never start one | documented (X9: Microsoft's own sample checks the process and then calls `GetActiveObject`) |
| `GetProcessesByName('olk')` | tell "new Outlook is running" from "nothing is" | inferred (M25: new Outlook is started as `olk.exe`) |
| `Application.Session` | the one MAPI session | documented (M22: one process, one profile, one session) |
| `NameSpace.CurrentProfileName` | the open profile's name | documented (X1) |
| `NameSpace.Stores`, `Store.StoreID` | every store of the profile and its identifier | documented (M17, M18, X3) |
| `NameSpace.GetFolderFromID(EntryIDFolder, EntryIDStore)` | the folder, in the named store | documented (X2) |
| `Folder.EntryID`, `Folder.StoreID` | confirm what was returned | documented (X3) |
| `Folder.GetTable('', 0)` | the visible items of the folder (`olUserItems` is 0: unverified) | documented (M5) |
| `Table.Columns`, `Columns.RemoveAll`, `Columns.Add` | choose the six columns | documented (X6); `Add` is protected (M2) |
| `Table.GetRowCount`, `Table.EndOfTable`, `Table.GetNextRow`, `Row.GetValues` | count and read the rows | documented (X4, X5) |
| Column `EntryID` | Outlook's identifier, as text when added by built-in name | documented (M7, M9) |
| Column `http://schemas.microsoft.com/mapi/proptag/0x0E060040` | delivery time, in UTC because added by namespace | documented that a date added by namespace is UTC (M9); **the tag itself is unverified** |
| Columns `.../0x0037001F`, `.../0x0C1A001F`, `.../0x0C1E001F`, `.../0x0C1F001F` | subject, sender name, sender address type, sender address | **unverified** tags (from familiarity); the form `http://schemas.microsoft.com/mapi/proptag/0x…` is documented (X6, the `GetArray` example) |

Unverified beyond the terms: how PowerShell presents a COM date (assumed a date value whose clock
reading is UTC), a missing value (assumed null) and the entry identifier (assumed upper-case
hexadecimal text); that reading a table leaves `UnRead` alone (decision 02: inferred); that
`Stores` and `StoreID` have no side effect such as mounting a store.

**The first native step after versions (NW02) compares every one of these terms with the host's
Object Browser. A difference stops the checklist; the script, its allow-list and the contract are
corrected together in one reviewed change.**

### R7. One profile, one store by fingerprint, one folder by identifier — Review

**Decision.**

- **Profile.** Outlook runs one process with one profile (M22). The owner names the profile on
  the command line (`--outlook <profile>`, R12). The script compares
  `Session.CurrentProfileName` with it exactly; another profile is `profile-mismatch`, answered
  `unavailable` (decision 02 §12: "no usable profile"). Sammy never calls `Logon` and never
  chooses or switches a profile. A profile switch is thus detected and refused on the next
  search, with nothing read.
- **Store.** The binding's `account` is the SHA-256 digest, as 64 lowercase hexadecimal digits,
  of the UTF-8 bytes of the store's `StoreID` text exactly as Outlook returns it. The script
  digests the `StoreID` of each store of the profile and requires exactly one match: none is
  `store-missing`, more than one `store-ambiguous`, both answered `unknown_mailbox`.
- **Folder.** The binding's `mailbox` is the folder's `EntryID` text exactly as Outlook returns
  it. The script calls `GetFolderFromID(folder, storeId)` with the matched store's identifier and
  then requires the returned folder's `EntryID` to equal the bound text and its `StoreID` to
  equal the matched store's, character for character; otherwise `folder-missing`, answered
  `unknown_mailbox`.

**Why a digest.** A binding value may be at most 256 characters (`MAX_TARGET`, observed in
`crates/sammy-core/src/policy.rs`), and the policy core is not edited. A `StoreID` embeds the
store provider's name and, for a data file, its path (unverified, from familiarity), and commonly
exceeds that. A folder's `EntryID` is expected to fit (unverified); one that does not cannot be
bound and the policy is refused by the core as written. SHA-256 is computed in the script with a
class that ships with the .NET Framework; the Windows CI harness checks it against published test
vectors without Outlook. The owner obtains both values from a read-only helper (R18).

**Why not names.** Two stores can share a display name ("Outlook Data File"), and folder names
repeat across stores: the prompt's "ambiguous stores". Identifiers cannot be confused that way,
and the prompt asks for "stable identifiers". With identifiers, an ambiguous store can arise only
if Outlook lists one identifier twice; the script still counts and refuses.

**Known weakness, stated.** Microsoft documents `CompareEntryIDs` for comparing entry identifiers
(X7), which implies that one object can have more than one identifier text. Exact text comparison
can therefore refuse a folder that is the right one. That fails closed (`unknown_mailbox`) and is
a native row (NW03, NW19); the correction, if needed, is `CompareEntryIDs`, made in the contract
and the script together. A folder identifier "changes on a move to another store" or folder (M11,
M12): after a move the binding no longer resolves, which is the safe direction. A bound search
folder would aggregate several folders of its store; decision 02 §12 wants `unknown_mailbox` for
it, and nothing in this design detects it (native row NW25; comment on #21).

### R8. The read-only guarantee is the script's text, checked three ways

1. **By construction.** The script creates no item object and holds only a session, stores (for
   their identifiers), one folder, its table and the table's columns.
2. **By an allow-list test on every platform** (`crates/sammy-mail-outlook/tests/script.rs`, rows
   PS01 to PS15): every bracketed type, static member, instance member, operator, bare word,
   variable and string literal is on a list; every `=` follows a local variable; the characters
   `"`, backtick, `|`, `&`, `;`, `<`, `>`, `%`, `?`, `\`, `@`, `#`, `~`, `!`, `^` and `*` do not
   occur; no word is a cmdlet, alias or program; a deny-list of terms (bodies, attachments,
   `Items`, `Restrict`, `Find`, `Sort`, `GetItemFromID`, `PropertyAccessor`, `Send`, `Delete`,
   `Move`, `Save`, `Display`, `UnRead`, `Logon`, `Quit`, `CreateItem`, `GetDefaultFolder`,
   `Folders`, `AdvancedSearch`, `SendKeys`, `Invoke`, `ScriptBlock`, registry and COM-creation
   terms) fails the test; and what is reached from the Outlook objects is exactly the documented
   sequence, in order, with the table filter the empty literal.
3. **Natively**, by a before-and-after snapshot (NW11 to NW13). Not done in this run.

A PowerShell text is harder to hold to a list than JavaScript: a bare word is a command. The
script is therefore written in a deliberately narrow subset (no pipeline, no cmdlet, no
double-quoted string, no comment), which is what makes rule 2 checkable with a small lexer.

### R9. Security prompts are never answered, dismissed or avoided by Sammy — Review

**Decision.** The script names no user-interface, input, window or registry facility, and Sammy
changes no Outlook or Windows setting. If the Object Model Guard shows its warning, the person at
the screen answers it. Deny "blocks the call ... and returns `MAPI_E_NOT_SUPPORTED`" (M3): the
script reports the error number and the provider answers `permission_required` for that one
number, `-2147221246` (the value is unverified; NW05). If nobody answers within the deadline, the
helper is stopped and the answer is `unavailable`; what the prompt on screen then does is
untested (NW04; proposed issue NI-5).

**What is documented and must be said to the owner.** There is no per-application grant. Under
default settings with healthy antivirus, cross-process callers "run without security warnings"
(M1): by default nothing asks the owner. "Allow access for" a period approves "all callers to the
object model, and not just the program that originally invoked the security warning" (M3). Only
`Columns.Add` among the script's terms is protected (M2). Outlook cannot tell the owner which
program is asking (M1: "the limitations of COM and Windows in identifying the specific
application"). The guard is therefore not a permission Sammy can rely on or report: the host
reports the operating system's permission as granted and a refusal is found at dispatch (as issue
#69 records for Apple Mail).

On a healthy prepared host the refusal path may be unobservable, because the checklist forbids
changing a security setting. The row then records "not observable under this host's settings".

### R10. COM apartment and lifetime: one short-lived single-threaded helper per search

**Decision.** Sammy's own process never initializes COM. Each search starts one helper with
`-Sta` (documented default, X10), which lives for that search alone. Every COM reference is
released when the helper exits; the runner kills and reaps the helper on every path, so no
apartment, proxy or process outlives a call. Calls are serialized by the provider's lock, so at
most one helper exists.

**Unverified.** That Outlook releases what a killed helper held; that a search leaves Outlook
able to exit normally when the owner closes it (NW22); that attaching fails cleanly, rather than
hanging, when Outlook runs with other privileges or in another session (expected: not reachable,
`unavailable`; NW21). Bitness: Outlook is an out-of-process server, so a 64-bit or ARM64 helper
is expected to work with a 32-bit or 64-bit Outlook (unverified; NW21). Stopping the service
during a search leaves the helper without its deadline, as issue #72 records for Apple Mail.

### R11. Never start Outlook; missing Outlook and new Outlook

**Decision.** The script first counts processes named `OUTLOOK`. None: if a process named `olk`
exists the kind is `new-outlook` (`unsupported`, decision 02 §11 and §12), otherwise
`not-running` (`unavailable`). Otherwise it calls `GetActiveObject`; any failure is
`not-reachable` (`unavailable`). `GetActiveObject` returns a running object and does not create
one (X9 uses it for exactly that; that it never starts Outlook is unverified, NW06). The script
contains no `New-Object`, `CreateObject`, `Activator` or `Logon`.

"Classic Outlook is not installed" and "it is installed and not running" give the same answer,
`unavailable`; decision 02 §12 gives them the same code. Whether new Outlook answers to
`Outlook.Application` is issue #15 (O2, O3): if a host with only new Outlook returned an object,
the script would go on to treat it as classic. Native row NW07 observes this before anything else
on such a host; it is stated as untested.

### R12. Selecting the provider: `--outlook <profile>`; the served path on Windows stays unsupported — Review

**Decision.** `sammy serve ... --outlook <profile>` in place of `--store` or `--apple-mail`.
Exactly one source. The profile is 1 to 256 characters of text without control characters, and is
never printed. Off Windows the service says `sammy: outlook unsupported on this platform`, serves
and answers `unsupported` (spec 007's behaviour for Apple Mail off macOS, and the reason is the
same: the option should be testable everywhere and should never silently fall back). On Windows
`serve` still fails first with `sammy: unsupported on this platform`, status 69 (observed in
`src/main.rs:134-136`), whatever the source.

**Why the flag takes a value.** Apple Mail has no profile; Outlook's profile is the first thing
that must be right, belongs to no single binding, and has nowhere else to go without a new policy
field (the policy document is not changed).

**Why no Windows endpoint here (issue #48).** A named pipe that Sammy restricts to the owner and
then checks needs the Windows security APIs, which are `unsafe` or need a dependency; the
standard library has no Unix-domain socket on Windows on the minimum toolchain; a loopback TCP
port with a key file would need an access-control list Sammy cannot set or check either. None is
small and none is safe to choose blind. Option (b) of the task ("include a Windows endpoint if
and only if it is small and safe") is therefore rejected, and #48 stays the blocker.

**Consequence, stated everywhere.** No agent can reach Outlook through Sammy on any platform.
The provider runs for real only under `examples/outlook_native_check.rs`, which goes through
`Engine` and the provider and needs no endpoint (R18). The maintainer decides under #48 whether
and how the served path comes to Windows; this feature's provider is ready for it and needs no
change when it does, except that `Line::OutlookUnsupported` then stops being printed there.

### R13. Errors, their order, and what the host reports — Review

The mapping is contracts/outlook-provider.md §6. The order when several apply, first wins
(proposed for issue #23, alongside the Apple Mail order): not Windows (`unsupported`); a binding
of the wrong form (`unknown_mailbox`); the helper cannot be started (`unavailable`); classic
Outlook absent (`unavailable`, or `unsupported` with new Outlook running); not reachable
(`unavailable`); another profile (`unavailable`); store (`unknown_mailbox`); folder
(`unknown_mailbox`); the guard's refusal (`permission_required`); over the bound (`unsupported`);
anything else (`provider_failure`). A missed deadline (`unavailable`) or an oversized answer
(`unsupported`) ends the call wherever it is.

`OutlookHost` reports search `Supported` exactly where the crate's `SUPPORTED` is true, reading
`Unsupported`, and the operating system's permission `Granted` (R9).

### R14. A deadline of 30 seconds, 5,000 rows, one call at a time

As spec 007 (its R14), for the same reasons and with the same caveat that both numbers are
guesses (issue #67 for Apple Mail; proposed issue NI-3 here). PowerShell's start-up time counts
against the deadline (unverified how long; NW18). The answer bound is 48 MiB.

### R15. The sender comes as three fields; an address is returned only when it is an internet address — Review

The name is returned as Outlook gives it; the address only when the address type is exactly
`SMTP`. For an Exchange account the address is expected to be an internal directory form
(unverified; issue #20), which is not an address a caller can use and is not returned. No text is
split or guessed, unlike Apple Mail's single sender text.

### R16. The shared contract suite gains one hook

The suite's engines bind the literal names `personal`, `work`, `INBOX`, `Archive` (observed).
This provider's bindings must be a digest and an identifier. `ProviderUnderTest` gains one method
that turns a store's account and mailbox names into binding values, the identity by default, and
the suite builds its policies through it. No row, expectation or comparison changes. The Outlook
stand-in derives its fake fingerprints and identifiers from the names with its own rule; it does
not compute SHA-256 (that is the script's, tested on Windows, R17).

### R17. On the Windows CI legs the script's logic runs under the real PowerShell, against a stand-in

As spec 007's H rows. The harness is the product's script body preceded by an entry that defines
the three locating functions over objects built in the harness text, which name no application.
It is run through the same private command builder, environment and runner as the system
transport, and parsed by the product's parser. It observes, without Outlook: that PowerShell
starts with the fixed environment; that the script text survives quoting; that the values arrive
through the environment; SHA-256 against published vectors; every error kind and their order;
text, dates and bounds; that standard output holds the answer and nothing else. It shows nothing
about Outlook. If the hosted Windows runners cannot run it, that is recorded and the rows are
reported as not observed, never removed.

### R18. What the native steps need: three tools and a checklist

- `examples/outlook_native_check.rs`: the comparison tool, as spec 007's, through `Engine` and
  `OutlookProvider<SystemTransport>`; subcommands `cases`, `once`, `ids`. It needs no endpoint,
  so it works on Windows today.
- `docs/verification/outlook-identifiers.ps1`: read-only; prints the profile name and, per store
  and folder, a fingerprint and an identifier, for writing the policy. Never part of the product.
- `docs/verification/outlook-snapshot.ps1`: read-only; prints counts, unread counts and each
  message's identifier and read flag per folder, for a before-and-after `diff`.

Both scripts are run by a person and have never been run. They are subject to the host's
execution policy, which the person may not lower for this purpose; the checklist says to paste
their text into a PowerShell window instead.

### R19. No workflow change; one release-please entry

`.github/workflows/ci.yml` already runs clippy, the tests and a release build on both Windows
legs for every default member. `release-please-config.json` gains the `Cargo.lock` entry for
`sammy-mail-outlook`, as it has for the other three path packages. `CHANGELOG.md` is not edited.

### R20. The release-claims suite and the readiness record change with the status — Review

VO01 pins "the usage line names `--store` and `--apple-mail` and no other", and the record says
"not built". Both become false. The matrix of spec 010 (§0, §16) and its area table
(verdict-rules.md §3) are amended: a configuration `OL` (`--outlook rc-profile`); VO01 pins three
sources; VO02 to VO05 become "not observed"; new rows VO08 (start in `OL` where the service runs:
the unsupported line, then serving), VO09 (searches and reads `unsupported`, zero provider calls,
and the rows spec 010 runs for Apple Mail off macOS also run in `OL`), VO10 (on Windows `serve
--outlook` is unsupported and creates nothing), VO11 (class R: the contract and stand-in tests
re-run), VO12 (the transport is the maintainer's open decision) and VO13 (`mail.read`:
unsupported, not built). The verdict moves from rule 3 ("no implementation") to rule 4 ("native
rows not observed"): still **revise**; "no release may claim classic Outlook" stays. The
readiness record is re-cited from a run of `docs/verification/readiness.sh` on the finished tree.

### R21. Showing the checks can fail

As spec 007's R21: each breakage of contracts/scenario-matrix.md §13 is made, a named row is seen
to fail, and it is reverted.

## Issues

Filed by the implementation on 2026-12-26, after checking that no issue covered them:

| Key | Title |
| --- | --- |
| NI-1 (#79) | Decide whether to keep the PowerShell transport to classic Outlook, or authorize a native COM binding |
| NI-2 (#80) | The Outlook helper's fixed path and environment: Windows installed elsewhere, and per-user variables |
| NI-3 (#81) | Outlook search on large folders: the 5,000-row bound, PowerShell start-up time and the deadline |
| NI-4 (#82) | Give the owner a way to list Outlook store fingerprints and folder identifiers |
| NI-5 (#83) | Outlook host reports the OS permission as granted: the Object Model Guard is found at dispatch, and a prompt runs against the deadline |
| NI-6 (#84) | `mail.read` for classic Outlook |
| NI-7 (#85) | Under script restrictions (ConstrainedLanguage, security software) the Outlook helper fails with `provider_failure`; decide the code |
| NI-8 (#86) | Two bounded runners, one per native provider: share one |

To be commented on: #14 (what now exists; stays open), #15 (R11), #48 (R12; stays open), #17
(identifiers), #18 (R4), #19 (loading fixtures into data files; unsettled), #20 (R15), #21 (R7,
rows without a delivery time, search folders), #23 (R13), #72 (R10).

## Assumptions the maintainer should review

1. **PowerShell as the route to COM** (R1), in place of `unsafe` code or a dependency. NI-1.
2. **The served path stays unsupported on Windows** (R12): this feature ships a provider no agent
   can reach until #48 is settled.
3. **`--outlook` takes the profile name** (R12), unlike `--apple-mail`.
4. **The binding holds a SHA-256 fingerprint of the store identifier and the folder's entry
   identifier** (R7), because the core's 256-character bound is not changed.
5. **A fixed `C:\Windows` path and a fixed three-variable environment** (R2).
6. **A table with a constant filter, six columns, filtered in Rust; 5,000 rows; 30 seconds**
   (R4, R14).
7. **The address is returned only for type `SMTP`** (R15).
8. **The guard is never worked around and never reported as a permission** (R9).
9. **Under script restrictions the answer is `provider_failure`** (R1). NI-7.
10. **A second process start in the workspace, with its own copy of the bounded runner** (R5),
    rather than a shared crate that would touch spec 007's code. NI-8.
11. **The contract suite's hook** (R16) and **the amended release matrix** (R20) change files of
    specs 007 and 010 in the statements listed and no others.
12. The hosted Windows runners have Windows PowerShell 5.1 at the fixed path and allow it to run
    a command string (R17).
